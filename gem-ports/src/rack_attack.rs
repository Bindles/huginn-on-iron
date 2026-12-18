//! A Rust port of Rack::Attack's request blocking and throttling rules.
//!
//! [`Configuration`] provides the full rule model: safelists, blocklists,
//! fixed-window throttles, tracks, Fail2Ban/Allow2Ban, injectable cache stores,
//! match data, responses and events. Time is always supplied by the caller.
//! The older [`Policy`] type remains available for simple policy checks.

mod cache;
mod core;
mod engine;
mod evaluate;

use std::collections::HashMap;

pub use cache::{Allow2Ban, BanKind, BanOptions, Cache, CacheStore, Fail2Ban, MemoryStore};
pub use core::{
    normalize_path, AttackError, DetailedRequest, IpNetwork, MatchType, Matcher, Request,
    RequestView, Response, ThrottleData,
};
pub use engine::{
    Configuration, Decision, Discriminator, Evaluation, Event, EventRecorder, MatchContext,
    Notifier, ThrottleOptions,
};

/// A named blocklist rule for the legacy [`Policy`] API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockRule {
    pub name: String,
    pub matcher: Matcher,
}

/// A named throttle rule for the legacy [`Policy`] API. Each matching request
/// counts toward the bucket for `(rule name, request ip)` within `period_secs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThrottleRule {
    pub name: String,
    pub limit: usize,
    pub period_secs: u64,
    pub matcher: Matcher,
}

/// A mutable legacy policy with in-memory sliding-window throttle buckets.
#[derive(Debug, Default)]
pub struct Policy {
    safelisted: Vec<Matcher>,
    blocklisted: Vec<BlockRule>,
    throttles: Vec<ThrottleRule>,
    hits: HashMap<(String, String), Vec<u64>>,
}

impl Policy {
    pub fn new() -> Self {
        Self::default()
    }

    /// Safelisted requests skip all blocklist and throttle checks.
    pub fn safelist(mut self, matcher: Matcher) -> Self {
        self.safelisted.push(matcher);
        self
    }

    pub fn blocklist(mut self, name: &str, matcher: Matcher) -> Self {
        self.blocklisted.push(BlockRule {
            name: name.to_string(),
            matcher,
        });
        self
    }

    /// Add a throttle rule. A zero period is treated as one second.
    pub fn throttle(
        mut self,
        name: &str,
        limit: usize,
        period_secs: u64,
        matcher: Matcher,
    ) -> Self {
        self.throttles.push(ThrottleRule {
            name: name.to_string(),
            limit,
            period_secs,
            matcher,
        });
        self
    }

    /// Check one request at logical time `now` in seconds.
    ///
    /// A throttled request does not consume a hit in any bucket.
    pub fn check(&mut self, request: &Request, now: u64) -> Decision {
        if self
            .safelisted
            .iter()
            .any(|matcher| matcher.matches(request))
        {
            return Decision::Allow;
        }
        if let Some(rule) = self
            .blocklisted
            .iter()
            .find(|rule| rule.matcher.matches(request))
        {
            return Decision::Blocked {
                rule: rule.name.clone(),
            };
        }

        let mut matched = Vec::new();
        for (index, rule) in self.throttles.iter().enumerate() {
            if !rule.matcher.matches(request) {
                continue;
            }
            let period = rule.period_secs.max(1);
            let key = (rule.name.clone(), request.ip.clone());
            let hits = self.hits.entry(key).or_default();
            hits.retain(|stamp| *stamp <= now && now - *stamp < period);
            if hits.len() >= rule.limit {
                let oldest = hits.iter().min().copied().unwrap_or(now);
                let retry_after_secs = (oldest + period).saturating_sub(now).max(1);
                return Decision::Throttled {
                    rule: rule.name.clone(),
                    retry_after_secs,
                };
            }
            matched.push(index);
        }

        for index in matched {
            let rule = &self.throttles[index];
            let key = (rule.name.clone(), request.ip.clone());
            self.hits.entry(key).or_default().push(now);
        }
        Decision::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safelist_wins_over_blocklist_and_throttle() {
        let mut policy = Policy::new()
            .blocklist("block-api", Matcher::PathPrefix("/api".into()))
            .throttle("all", 1, 60, Matcher::All)
            .safelist(Matcher::Ip("10.0.0.1".into()));

        let safe = Request::new("GET", "/api/health", "10.0.0.1");
        assert_eq!(policy.check(&safe, 0), Decision::Allow);
        assert_eq!(policy.check(&safe, 1), Decision::Allow);

        let blocked = Request::new("GET", "/api/secret", "10.0.0.2");
        assert_eq!(
            policy.check(&blocked, 0),
            Decision::Blocked {
                rule: "block-api".into()
            }
        );
    }

    #[test]
    fn blocklist_matches_method_ip_and_path() {
        let mut policy = Policy::new()
            .blocklist("bad-ip", Matcher::Ip("203.0.113.9".into()))
            .blocklist("delete", Matcher::Method("delete".into()))
            .blocklist("exact", Matcher::PathEquals("/admin".into()));

        assert_eq!(
            policy.check(&Request::new("GET", "/", "203.0.113.9"), 0),
            Decision::Blocked {
                rule: "bad-ip".into()
            }
        );
        assert_eq!(
            policy.check(&Request::new("DELETE", "/posts/1", "198.51.100.1"), 0),
            Decision::Blocked {
                rule: "delete".into()
            }
        );
        assert_eq!(
            policy.check(&Request::new("GET", "/admin", "198.51.100.1"), 0),
            Decision::Blocked {
                rule: "exact".into()
            }
        );
        assert_eq!(
            policy.check(&Request::new("GET", "/admin/users", "198.51.100.1"), 0),
            Decision::Allow
        );
    }

    #[test]
    fn throttle_allows_limit_then_reports_retry_after() {
        let mut policy =
            Policy::new().throttle("login", 2, 60, Matcher::PathPrefix("/login".into()));
        let request = Request::new("POST", "/login", "192.0.2.10");

        assert_eq!(policy.check(&request, 100), Decision::Allow);
        assert_eq!(policy.check(&request, 105), Decision::Allow);
        assert_eq!(
            policy.check(&request, 110),
            Decision::Throttled {
                rule: "login".into(),
                retry_after_secs: 50
            }
        );
        // The denied request did not consume a hit, and the window expires at 160.
        assert_eq!(
            policy.check(&request, 159),
            Decision::Throttled {
                rule: "login".into(),
                retry_after_secs: 1
            }
        );
        assert_eq!(policy.check(&request, 160), Decision::Allow);
    }

    #[test]
    fn throttle_buckets_are_separate_per_ip_and_rule() {
        let mut policy = Policy::new()
            .throttle("login", 1, 60, Matcher::PathPrefix("/login".into()))
            .throttle("search", 1, 60, Matcher::PathPrefix("/search".into()));

        let a = Request::new("GET", "/login", "192.0.2.1");
        let b = Request::new("GET", "/login", "192.0.2.2");
        assert_eq!(policy.check(&a, 0), Decision::Allow);
        assert_eq!(policy.check(&b, 0), Decision::Allow);
        assert!(matches!(policy.check(&a, 1), Decision::Throttled { .. }));

        let search = Request::new("GET", "/search?q=x", "192.0.2.1");
        assert_eq!(policy.check(&search, 2), Decision::Allow);

        let other = Request::new("GET", "/about", "192.0.2.1");
        assert_eq!(policy.check(&other, 2), Decision::Allow);
    }

    #[test]
    fn zero_limit_and_zero_period_are_safe() {
        let mut policy = Policy::new().throttle("never", 0, 0, Matcher::All);
        let request = Request::new("GET", "/", "192.0.2.1");
        assert_eq!(
            policy.check(&request, 0),
            Decision::Throttled {
                rule: "never".into(),
                retry_after_secs: 1
            }
        );
    }

    #[test]
    fn config_safelist_wins_over_blocklist() {
        let mut config = Configuration::new();
        config
            .blocklist("ip 1.2.3.4", |request| request.ip() == "1.2.3.4")
            .safelist("good ua", |request| request.user_agent() == Some("GoodUA"));
        assert_eq!(config.safelist_names(), vec!["good ua"]);
        assert_eq!(config.blocklist_names(), vec!["ip 1.2.3.4"]);

        let safe = DetailedRequest::new("GET", "/", "1.2.3.4").with_header("User-Agent", "GoodUA");
        let result = config.evaluate(&safe, 0).unwrap();
        assert!(result.is_allowed());
        assert_eq!(result.rule.as_deref(), Some("good ua"));
        assert_eq!(result.match_type, Some(MatchType::Safelist));

        let blocked = config
            .evaluate(&DetailedRequest::new("GET", "/", "1.2.3.4"), 0)
            .unwrap();
        assert_eq!(
            blocked.decision,
            Decision::Blocked {
                rule: "ip 1.2.3.4".into()
            }
        );
    }

    #[test]
    fn blocklist_ip_and_safelist_ip_match_subnets() {
        let mut config = Configuration::new();
        config.blocklist("admin", |request| request.path() == "/admin");
        config.blocklist_ip("1.2.3.4/31").unwrap();
        config.safelist_ip("5.6.0.0/16").unwrap();

        let admin = config
            .evaluate(&DetailedRequest::new("GET", "/admin", "8.8.8.8"), 0)
            .unwrap();
        assert_eq!(
            admin.decision,
            Decision::Blocked {
                rule: "admin".into()
            }
        );
        for ip in ["1.2.3.4", "1.2.3.5"] {
            let result = config
                .evaluate(&DetailedRequest::new("GET", "/", ip), 0)
                .unwrap();
            assert!(matches!(result.decision, Decision::Blocked { .. }));
            assert_eq!(result.rule, None);
        }
        assert!(config
            .evaluate(&DetailedRequest::new("GET", "/", "1.2.3.6"), 0)
            .unwrap()
            .is_allowed());
        assert!(config
            .evaluate(&DetailedRequest::new("GET", "/admin", "5.6.255.255"), 0)
            .unwrap()
            .is_allowed());
        assert!(config
            .evaluate(&DetailedRequest::new("GET", "/admin", "5.7.0.0"), 0)
            .unwrap()
            .decision
            .eq(&Decision::Blocked {
                rule: "admin".into()
            }));
        assert!(config.blocklist_ip("1.2.3.0/33").is_err());
    }

    #[test]
    fn responses_match_defaults_retry_after_and_custom_handlers() {
        let mut config = Configuration::new();
        config.blocklist_ip("1.2.3.4").unwrap();
        let blocked = config
            .evaluate(&DetailedRequest::new("GET", "/", "1.2.3.4"), 0)
            .unwrap();
        let response = blocked.response.unwrap();
        assert_eq!(response.status, 403);
        assert_eq!(response.body, "Forbidden\n");
        assert_eq!(response.header("content-type"), Some("text/plain"));

        let mut throttled = Configuration::new();
        throttled.throttle_ip("by ip", ThrottleOptions::new(1, 60));
        let request = DetailedRequest::new("GET", "/", "1.2.3.4");
        assert!(throttled.evaluate(&request, 0).unwrap().is_allowed());
        let second = throttled.evaluate(&request, 25).unwrap();
        let response = second.response.clone().unwrap();
        assert_eq!(response.status, 429);
        assert_eq!(response.body, "Retry later\n");
        assert_eq!(response.header("retry-after"), None);
        let data = second.match_data.unwrap();
        assert_eq!(data.count, 2);
        assert_eq!(data.limit, 1);
        assert_eq!(data.period, 60);
        assert_eq!(data.discriminator, "1.2.3.4");
        assert_eq!(data.epoch_time, 25);

        let mut with_header = Configuration::new();
        with_header
            .set_throttled_retry_after_header(true)
            .throttle_ip("by ip", ThrottleOptions::new(1, 60));
        assert!(with_header.evaluate(&request, 0).unwrap().is_allowed());
        let response = with_header
            .evaluate(&request, 25)
            .unwrap()
            .response
            .unwrap();
        assert_eq!(response.header("retry-after"), Some("35"));

        let mut custom = Configuration::new();
        custom
            .blocklist_ip("1.2.3.4")
            .unwrap()
            .set_blocklisted_responder(|_request, context| {
                Response::new(503, "Blocked")
                    .with_header("x-rule", context.rule.clone().unwrap_or_default())
            })
            .set_throttled_responder(|_request, _context| Response::new(503, "Throttled"));
        let response = custom
            .evaluate(&DetailedRequest::new("GET", "/", "1.2.3.4"), 0)
            .unwrap()
            .response
            .unwrap();
        assert_eq!(response.status, 503);
        assert_eq!(response.body, "Blocked");
        assert_eq!(response.header("x-rule"), Some(""));
    }

    #[test]
    fn call_runs_next_only_for_allowed_requests() {
        let mut config = Configuration::new();
        config.blocklist_ip("1.2.3.4").unwrap();
        let blocked = config
            .call(&DetailedRequest::new("GET", "/", "1.2.3.4"), 0, |_| {
                panic!("next must not run")
            })
            .unwrap();
        assert_eq!(blocked.status, 403);
        let allowed = config
            .call(
                &DetailedRequest::new("GET", "/ok", "5.6.7.8"),
                0,
                |request| Response::new(200, request.path.clone()),
            )
            .unwrap();
        assert_eq!(allowed.status, 200);
        assert_eq!(allowed.body, "/ok");
    }

    #[test]
    fn fixed_window_counts_and_resets_at_window_boundary() {
        let mut config = Configuration::new();
        config.throttle_ip("by ip", ThrottleOptions::new(1, 30));
        let request = DetailedRequest::new("GET", "/", "1.2.3.4");
        let first = config.evaluate(&request, 0).unwrap();
        assert!(first.is_allowed());
        assert_eq!(first.throttle_data["by ip"].count, 1);
        assert_eq!(
            config.evaluate(&request, 29).unwrap().decision,
            Decision::Throttled {
                rule: "by ip".into(),
                retry_after_secs: 1
            }
        );
        let at_boundary = config.evaluate(&request, 30).unwrap();
        assert!(at_boundary.is_allowed());
        assert_eq!(at_boundary.throttle_data["by ip"].count, 1);
        assert_eq!(config.cache().last_epoch_time(), 30);
        assert_eq!(config.cache().read("1:by ip:1.2.3.4", 30).unwrap(), Some(1));
        assert_eq!(config.cache().read("0:by ip:1.2.3.4", 30).unwrap(), Some(2));

        // A throttled request still increments the fixed-window counter.
        let repeated = config.evaluate(&request, 31).unwrap();
        assert_eq!(
            repeated.decision,
            Decision::Throttled {
                rule: "by ip".into(),
                retry_after_secs: 29
            }
        );
        assert_eq!(repeated.throttle_data["by ip"].count, 2);
        assert_eq!(config.cache().read("1:by ip:1.2.3.4", 31).unwrap(), Some(2));
    }

    #[test]
    fn dynamic_limit_and_period_use_the_request() {
        let options = ThrottleOptions::new(1, 30)
            .with_limit_fn(|request| {
                if request.header("X-APIKey") == Some("private-secret") {
                    2
                } else {
                    1
                }
            })
            .with_period_fn(|request| {
                if request.header("X-APIKey") == Some("private-secret") {
                    10
                } else {
                    30
                }
            });
        let mut config = Configuration::new();
        config.throttle_ip("by ip", options);
        let normal = DetailedRequest::new("GET", "/", "1.2.3.4");
        assert!(config.evaluate(&normal, 0).unwrap().is_allowed());
        assert!(matches!(
            config.evaluate(&normal, 1).unwrap().decision,
            Decision::Throttled { .. }
        ));
        assert!(config.evaluate(&normal, 30).unwrap().is_allowed());

        let secret =
            DetailedRequest::new("GET", "/", "5.6.7.8").with_header("X-APIKey", "private-secret");
        assert!(config.evaluate(&secret, 0).unwrap().is_allowed());
        assert!(config.evaluate(&secret, 1).unwrap().is_allowed());
        let third = config.evaluate(&secret, 2).unwrap();
        assert!(matches!(third.decision, Decision::Throttled { .. }));
        assert_eq!(third.throttle_data["by ip"].period, 10);
        assert_eq!(third.throttle_data["by ip"].limit, 2);
        assert!(config.evaluate(&secret, 10).unwrap().is_allowed());
    }

    #[test]
    fn discriminator_normalizer_groups_and_disabling_separates() {
        let variants = [
            "person@example.com",
            "PERSON@example.com ",
            " person@example.com\r\n  ",
        ];
        let mut config = Configuration::new();
        config.throttle("logins/email", ThrottleOptions::new(4, 60), |request| {
            (request.path() == "/login" && request.post())
                .then(|| request.param("email").map(str::to_string))
                .flatten()
        });
        for email in variants {
            let request =
                DetailedRequest::new("POST", "/login", "1.2.3.4").with_param("email", email);
            assert!(config.evaluate(&request, 0).unwrap().is_allowed());
        }
        assert_eq!(
            config
                .cache()
                .read("0:logins/email:person@example.com", 0)
                .unwrap(),
            Some(3)
        );

        let mut raw = Configuration::new();
        raw.disable_discriminator_normalizer().throttle(
            "logins/email",
            ThrottleOptions::new(4, 60),
            |request| request.param("email").map(str::to_string),
        );
        for email in variants {
            let request =
                DetailedRequest::new("POST", "/login", "2.3.4.5").with_param("email", email);
            assert!(raw.evaluate(&request, 0).unwrap().is_allowed());
        }
        assert_eq!(
            raw.cache()
                .read("0:logins/email:PERSON@example.com ", 0)
                .unwrap(),
            Some(1)
        );
        assert_eq!(
            raw.cache()
                .read("0:logins/email: person@example.com\r\n  ", 0)
                .unwrap(),
            Some(1)
        );
    }

    #[test]
    fn nil_discriminator_skips_throttle_counting() {
        let mut config = Configuration::new();
        config.throttle("never", ThrottleOptions::new(1, 60), |_request| None);
        let result = config
            .evaluate(&DetailedRequest::new("GET", "/", "1.2.3.4"), 10)
            .unwrap();
        assert!(result.is_allowed());
        assert!(result.throttle_data.is_empty());
        assert_eq!(config.cache().last_epoch_time(), 0);
        assert_eq!(config.cache().read("0:never:1.2.3.4", 10).unwrap(), None);
    }

    #[test]
    fn multiple_throttles_and_throttle_data_populate() {
        let mut config = Configuration::new();
        config
            .throttle("by ip", ThrottleOptions::new(2, 60), |request| {
                Some(request.ip().to_string())
            })
            .throttle("large login", ThrottleOptions::new(1, 60), |request| {
                (request.path() == "/login").then(|| request.ip().to_string())
            });
        let login = DetailedRequest::new("POST", "/login", "1.2.3.4");
        let first = config.evaluate(&login, 0).unwrap();
        assert!(first.is_allowed());
        assert_eq!(first.throttle_data.len(), 2);
        assert_eq!(first.throttle_data["by ip"].count, 1);
        assert_eq!(first.throttle_data["large login"].count, 1);

        let second = config.evaluate(&login, 1).unwrap();
        assert_eq!(
            second.decision,
            Decision::Throttled {
                rule: "large login".into(),
                retry_after_secs: 59
            }
        );
        assert_eq!(second.throttle_data["by ip"].count, 2);
        assert_eq!(second.throttle_data["large login"].count, 2);
        assert_eq!(second.discriminator.as_deref(), Some("1.2.3.4"));
    }

    #[test]
    fn tracks_emit_events_without_blocking() {
        let recorder = EventRecorder::new();
        let mut config = Configuration::new();
        config
            .set_notifier(recorder.clone())
            .track("everything", |_request| true)
            .track("homepage", |request| request.path() == "/");
        let result = config
            .evaluate(&DetailedRequest::new("GET", "/", "1.2.3.4"), 0)
            .unwrap();
        assert!(result.is_allowed());
        assert_eq!(result.rule.as_deref(), Some("homepage"));
        assert_eq!(result.match_type, Some(MatchType::Track));
        let events = recorder.events();
        let track_events: Vec<&Event> = events
            .iter()
            .filter(|event| event.name == "track.rack_attack")
            .collect();
        assert_eq!(track_events.len(), 2);
        assert_eq!(track_events[0].matched.as_deref(), Some("everything"));
        assert_eq!(track_events[1].matched.as_deref(), Some("homepage"));
        assert_eq!(
            events
                .iter()
                .filter(|event| event.name == "rack.attack")
                .count(),
            2
        );

        let limited_recorder = EventRecorder::new();
        let mut limited = Configuration::new();
        limited
            .set_notifier(limited_recorder.clone())
            .track_limited("by ip", ThrottleOptions::new(1, 60), |request| {
                Some(request.ip().to_string())
            });
        let request = DetailedRequest::new("GET", "/", "1.2.3.4");
        let first = limited.evaluate(&request, 0).unwrap();
        assert!(first.is_allowed());
        assert_eq!(first.match_type, None);
        assert!(limited_recorder.is_empty());
        let second = limited.evaluate(&request, 1).unwrap();
        assert!(second.is_allowed());
        assert_eq!(second.match_type, Some(MatchType::Track));
        assert_eq!(second.match_data.unwrap().count, 2);
        assert_eq!(
            limited_recorder
                .events()
                .iter()
                .filter(|event| event.name == "track.rack_attack")
                .count(),
            1
        );
        assert!(limited.evaluate(&request, 60).unwrap().is_allowed());
    }

    #[test]
    fn fail2ban_blocks_bans_resets_and_expires() {
        let options = BanOptions::new(60, 30, 2);
        let mut config = Configuration::new();
        config.blocklist_fail2ban("fail2ban pentesters", options, |request| {
            request.path().contains("private-place")
        });
        let bad = DetailedRequest::new("GET", "/private-place", "1.2.3.4");
        let okay = DetailedRequest::new("GET", "/", "1.2.3.4");
        assert!(config.evaluate(&okay, 0).unwrap().is_allowed());
        let first = config.evaluate(&bad, 0).unwrap();
        assert_eq!(
            first.decision,
            Decision::Blocked {
                rule: "fail2ban pentesters".into()
            }
        );
        assert!(config.evaluate(&okay, 1).unwrap().is_allowed());
        assert!(matches!(
            config.evaluate(&bad, 1).unwrap().decision,
            Decision::Blocked { .. }
        ));
        assert_eq!(
            config.cache().read("fail2ban:ban:1.2.3.4", 2).unwrap(),
            Some(1)
        );
        assert_eq!(
            config.cache().read("0:fail2ban:count:1.2.3.4", 2).unwrap(),
            Some(2)
        );
        assert!(matches!(
            config.evaluate(&okay, 2).unwrap().decision,
            Decision::Blocked { .. }
        ));
        assert!(config
            .evaluate(&DetailedRequest::new("GET", "/", "5.6.7.8"), 2)
            .unwrap()
            .is_allowed());
        assert!(config.evaluate(&okay, 61).unwrap().is_allowed());

        let mut findtime = Configuration::new();
        findtime.blocklist_fail2ban("slow failures", options, |request| {
            request.path().contains("private-place")
        });
        let old_ip = DetailedRequest::new("GET", "/private-place", "9.9.9.9");
        assert!(matches!(
            findtime.evaluate(&old_ip, 0).unwrap().decision,
            Decision::Blocked { .. }
        ));
        assert!(matches!(
            findtime.evaluate(&old_ip, 31).unwrap().decision,
            Decision::Blocked { .. }
        ));
        assert!(findtime
            .evaluate(&DetailedRequest::new("GET", "/", "9.9.9.9"), 31)
            .unwrap()
            .is_allowed());

        let mut standalone = Cache::new();
        assert!(Fail2Ban::filter(&mut standalone, "1.2.3.4", options, 0, || true).unwrap());
        assert!(!Fail2Ban::banned(&standalone, "1.2.3.4", 0).unwrap());
        assert!(Fail2Ban::filter(&mut standalone, "1.2.3.4", options, 1, || true).unwrap());
        assert!(Fail2Ban::banned(&standalone, "1.2.3.4", 1).unwrap());
        Fail2Ban::reset(&mut standalone, "1.2.3.4", options, 1).unwrap();
        assert!(!Fail2Ban::banned(&standalone, "1.2.3.4", 1).unwrap());
    }

    #[test]
    fn allow2ban_allows_until_limit_then_bans_following_requests() {
        let options = BanOptions::new(60, 30, 2);
        let mut config = Configuration::new();
        config.blocklist_allow2ban("allow2ban pentesters", options, |request| {
            request.path().contains("scarce-resource")
        });
        let scarce = DetailedRequest::new("GET", "/scarce-resource", "1.2.3.4");
        let other = DetailedRequest::new("GET", "/", "1.2.3.4");
        assert!(config.evaluate(&scarce, 0).unwrap().is_allowed());
        assert!(config.evaluate(&scarce, 1).unwrap().is_allowed());
        assert_eq!(
            config.cache().read("0:allow2ban:count:1.2.3.4", 2).unwrap(),
            Some(2)
        );
        assert!(matches!(
            config.evaluate(&scarce, 2).unwrap().decision,
            Decision::Blocked { .. }
        ));
        assert!(matches!(
            config.evaluate(&other, 3).unwrap().decision,
            Decision::Blocked { .. }
        ));
        assert!(config
            .evaluate(&DetailedRequest::new("GET", "/", "2.2.3.4"), 3)
            .unwrap()
            .is_allowed());
        assert!(config.evaluate(&other, 63).unwrap().is_allowed());

        let mut standalone = Cache::new();
        assert!(!Allow2Ban::filter(&mut standalone, "1.2.3.4", options, 0, || true).unwrap());
        assert!(!Allow2Ban::filter(&mut standalone, "1.2.3.4", options, 1, || true).unwrap());
        assert!(Allow2Ban::filter(&mut standalone, "1.2.3.4", options, 2, || false).unwrap());
        assert!(Allow2Ban::banned(&standalone, "1.2.3.4", 2).unwrap());
    }

    #[test]
    fn cache_reset_removes_only_prefixed_keys_and_reports_bad_store() {
        #[derive(Default)]
        struct MinimalStore;
        impl CacheStore for MinimalStore {
            fn read(&self, _key: &str, _now: u64) -> Option<i64> {
                None
            }
            fn write(&mut self, _key: &str, _value: i64, _expires_in: u64, _now: u64) {}
            fn increment(
                &mut self,
                _key: &str,
                _amount: i64,
                _expires_in: u64,
                _now: u64,
            ) -> Option<i64> {
                None
            }
            fn delete(&mut self, _key: &str) {}
        }
        let mut cache = Cache::with_store(MinimalStore);
        cache.write("key", 1, 60, 0).unwrap();
        let error = cache.reset().unwrap_err();
        assert!(matches!(error, AttackError::IncompatibleStore(_)));

        let mut store = MemoryStore::new();
        store.write("key", 7, 60, 0);
        store.write("rack::attack:key", 1, 60, 0);
        store.delete_matched("rack::attack").unwrap();
        assert_eq!(store.read("key", 0), Some(7));
        assert_eq!(store.read("rack::attack:key", 0), None);

        let mut memory_cache = Cache::new();
        memory_cache.write("key", 1, 60, 0).unwrap();
        memory_cache.reset().unwrap();
        assert_eq!(memory_cache.read("key", 0).unwrap(), None);

        let empty = Cache::empty();
        assert_eq!(empty.read("key", 0), Err(AttackError::MissingStore));
    }

    #[test]
    fn request_env_matchers_ipv6_glob_and_trailing_slash() {
        let request = DetailedRequest::from_env([
            ("REQUEST_METHOD", "POST"),
            ("PATH_INFO", "/api/v1/users/"),
            ("REMOTE_ADDR", "2001:db8::1"),
            ("HTTP_USER_AGENT", "TestUA"),
            ("HTTP_X_APIKEY", "secret"),
            ("QUERY_STRING", "q=hello+world&x=1"),
        ]);
        assert_eq!(request.method(), "POST");
        assert_eq!(request.path(), "/api/v1/users/");
        assert_eq!(request.ip(), "2001:db8::1");
        assert_eq!(request.user_agent(), Some("TestUA"));
        assert_eq!(request.header("X-APIKey"), Some("secret"));
        assert_eq!(request.env("X-APIKey").as_deref(), Some("secret"));
        assert_eq!(request.param("q"), Some("hello world"));
        assert_eq!(request.param("x"), Some("1"));

        let network = IpNetwork::parse("2001:db8::/32").unwrap();
        assert!(network.contains("2001:db8:ffff::2".parse().unwrap()));
        assert!(!network.contains("2001:db9::1".parse().unwrap()));
        assert!(IpNetwork::parse("::ffff:192.0.2.1")
            .unwrap()
            .contains("192.0.2.1".parse().unwrap()));
        let mapped = IpNetwork::parse("::ffff:192.0.2.0/120").unwrap();
        assert!(mapped.contains("192.0.2.1".parse().unwrap()));
        assert!(!mapped.contains("192.0.3.1".parse().unwrap()));
        assert!(IpNetwork::parse("::ffff:192.0.2.0/64")
            .unwrap()
            .contains("::ffff:192.0.2.1".parse().unwrap()));
        assert!(IpNetwork::parse("192.0.2.0/33").is_err());
        let malformed_query = DetailedRequest::new("GET", "/?bad=%é&ok=%41", "1.2.3.4");
        assert_eq!(malformed_query.param("bad"), Some("%é"));
        assert_eq!(malformed_query.param("ok"), Some("A"));

        let mut config = Configuration::new();
        config
            .set_strip_trailing_slash(true)
            .blocklist_matcher("admin", Matcher::PathEquals("/admin".into()))
            .blocklist_matcher("api", Matcher::PathGlob("/api/**".into()))
            .blocklist_matcher(
                "param",
                Matcher::QueryParamEquals {
                    name: "q".into(),
                    value: "hello world".into(),
                },
            )
            .blocklist_matcher(
                "header",
                Matcher::HeaderEquals {
                    name: "X-APIKey".into(),
                    value: "secret".into(),
                },
            )
            .blocklist_matcher("ua", Matcher::UserAgentContains("Test".into()));
        assert!(matches!(
            config
                .evaluate(&DetailedRequest::new("GET", "/admin/", "1.1.1.1"), 0)
                .unwrap()
                .decision,
            Decision::Blocked { .. }
        ));
        assert!(Matcher::PathGlob("/api/**".into()).matches(&request));
        assert!(Matcher::HeaderEquals {
            name: "x-apikey".into(),
            value: "secret".into()
        }
        .matches(&request));
        assert!(Matcher::AnyOf(vec![
            Matcher::Method("POST".into()),
            Matcher::PathEquals("/no".into())
        ])
        .matches(&request));
        assert!(Matcher::Not(Box::new(Matcher::Method("GET".into()))).matches(&request));
        assert!(Matcher::AllOf(vec![
            Matcher::QueryParamPresent("q".into()),
            Matcher::EnvEquals {
                name: "REQUEST_METHOD".into(),
                value: "POST".into()
            }
        ])
        .matches(&request));
        assert!(Matcher::ip_network("2001:db8::/32")
            .unwrap()
            .matches(&request));
        assert_eq!(normalize_path("/foo/"), "/foo");
        assert_eq!(normalize_path("/"), "/");

        let mut no_strip = Configuration::new();
        no_strip
            .blocklist_matcher("admin", Matcher::PathEquals("/admin".into()))
            .blocklist_matcher("api", Matcher::PathGlob("/api/*".into()));
        assert!(no_strip
            .evaluate(&DetailedRequest::new("GET", "/admin/", "1.1.1.1"), 0)
            .unwrap()
            .is_allowed());
        assert!(!Matcher::PathGlob("/api/*".into()).matches(&request));
    }

    #[test]
    fn enabled_and_clear_configuration_control_checks() {
        let mut config = Configuration::new();
        config
            .blocklist_ip("1.2.3.4")
            .unwrap()
            .set_throttled_retry_after_header(true);
        let request = DetailedRequest::new("GET", "/", "1.2.3.4");
        config.set_enabled(false);
        assert!(config.evaluate(&request, 0).unwrap().is_allowed());
        config.set_enabled(true);
        assert!(matches!(
            config.evaluate(&request, 0).unwrap().decision,
            Decision::Blocked { .. }
        ));
        config.clear_configuration();
        assert!(config.safelist_names().is_empty());
        assert!(config.blocklist_names().is_empty());
        assert!(config.throttle_names().is_empty());
        assert!(config.track_names().is_empty());
        assert!(!config.throttled_retry_after_header());
        assert!(config.evaluate(&request, 0).unwrap().is_allowed());
        assert!(config.enabled());
    }

    #[test]
    fn safelist_events_include_name_and_type() {
        let recorder = EventRecorder::new();
        let mut config = Configuration::new();
        config
            .set_notifier(recorder.clone())
            .blocklist("block", |_request| true)
            .safelist("safe path", |request| request.path() == "/safe_space");
        let result = config
            .evaluate(&DetailedRequest::new("GET", "/safe_space", "1.2.3.4"), 0)
            .unwrap();
        assert!(result.is_allowed());
        let events = recorder.events();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].name, "safelist.rack_attack");
        assert_eq!(events[0].matched.as_deref(), Some("safe path"));
        assert_eq!(events[0].match_type, MatchType::Safelist);
        assert_eq!(events[1].name, "rack.attack");
    }
}
