//! A focused port of Rack::Attack.
//!
//! Supports safelists, blocklists and fixed-window throttles per rule and IP
//! with a caller-supplied clock. It is a library policy checker, not Rack
//! middleware; caching and response rendering are left to the caller.

use std::collections::HashMap;

/// The request fields used by the policy matchers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub ip: String,
}

impl Request {
    pub fn new(method: &str, path: &str, ip: &str) -> Self {
        Self {
            method: method.to_ascii_uppercase(),
            path: path.to_string(),
            ip: ip.to_string(),
        }
    }
}

/// A simple request matcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Matcher {
    All,
    PathPrefix(String),
    PathEquals(String),
    Ip(String),
    Method(String),
}

impl Matcher {
    fn matches(&self, request: &Request) -> bool {
        match self {
            Matcher::All => true,
            Matcher::PathPrefix(prefix) => request.path.starts_with(prefix),
            Matcher::PathEquals(path) => request.path == *path,
            Matcher::Ip(ip) => request.ip == *ip,
            Matcher::Method(method) => request.method.eq_ignore_ascii_case(method),
        }
    }
}

/// A named blocklist rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockRule {
    pub name: String,
    pub matcher: Matcher,
}

/// A named throttle rule. Each matching request counts toward the bucket for
/// `(rule name, request ip)` within `period_secs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThrottleRule {
    pub name: String,
    pub limit: usize,
    pub period_secs: u64,
    pub matcher: Matcher,
}

/// The policy decision for one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Blocked { rule: String },
    Throttled { rule: String, retry_after_secs: u64 },
}

/// A mutable policy with in-memory throttle buckets.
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
}
