//! Request evaluation, rule ordering, instrumentation and default responses.

use super::cache::{ban_filter, BanKind};
use super::core::{
    normalize_path, AttackError, DetailedRequest, MatchType, Response, ThrottleData,
};
use super::engine::{Configuration, Decision, Evaluation, Event, MatchContext, TrackKind};

type BlockOutcome = Option<(Option<String>, Option<MatchContext>)>;

fn is_over(count: i64, limit: u64) -> bool {
    count > i64::try_from(limit).unwrap_or(i64::MAX)
}

impl Configuration {
    pub(super) fn normalize_discriminator(&self, raw: &str) -> String {
        match &self.discriminator_normalizer {
            Some(normalizer) => normalizer(raw),
            None => raw.to_string(),
        }
    }

    pub(super) fn emit(
        &mut self,
        rule: Option<&str>,
        match_type: MatchType,
        discriminator: Option<&str>,
        data: Option<&ThrottleData>,
    ) {
        if self.notifier.is_none() {
            return;
        }
        let base = Event {
            name: String::new(),
            match_type,
            matched: rule.map(str::to_string),
            discriminator: discriminator.map(str::to_string),
            data: data.cloned(),
        };
        let names = [
            format!("{}.rack_attack", match_type.as_str()),
            "rack.attack".to_string(),
        ];
        for name in names {
            let event = Event {
                name,
                ..base.clone()
            };
            if let Some(notifier) = self.notifier.as_mut() {
                notifier.notify(&event);
            }
        }
    }

    fn blocked_response(&self, request: &DetailedRequest, context: &MatchContext) -> Response {
        match &self.blocklisted_responder {
            Some(responder) => responder(request, context),
            None => Response::new(403, "Forbidden\n"),
        }
    }

    fn throttled_response(
        &self,
        request: &DetailedRequest,
        context: &MatchContext,
        now: u64,
    ) -> Response {
        if let Some(responder) = &self.throttled_responder {
            return responder(request, context);
        }
        let mut response = Response::new(429, "Retry later\n");
        if self.throttled_retry_after_header {
            let period = context
                .data
                .as_ref()
                .map(|data| data.period.max(1))
                .unwrap_or(1);
            let retry_after = period - (now % period);
            response
                .headers
                .insert("retry-after".to_string(), retry_after.to_string());
        }
        response
    }

    fn apply_ban(
        &mut self,
        kind: BanKind,
        discriminator: &str,
        options: super::cache::BanOptions,
        failure: bool,
        now: u64,
    ) -> Result<bool, AttackError> {
        ban_filter(&mut self.cache, kind, discriminator, options, now, || {
            failure
        })
    }

    fn evaluate_block_rule(
        &mut self,
        anonymous: bool,
        index: usize,
        request: &DetailedRequest,
        now: u64,
    ) -> Result<BlockOutcome, AttackError> {
        let prepared = {
            let rule = if anonymous {
                &self.anonymous_blocklists[index]
            } else {
                &self.blocklists[index]
            };
            let failure = (rule.predicate)(request);
            let ban = rule.ban.as_ref().map(|action| {
                let discriminator = action
                    .discriminator
                    .resolve(request)
                    .unwrap_or_else(|| request.ip.clone());
                (action.kind, action.options, discriminator)
            });
            (rule.name.clone(), failure, ban)
        };
        let (name, failure, ban) = prepared;
        let matched = if let Some((kind, options, discriminator)) = ban {
            self.apply_ban(kind, &discriminator, options, failure, now)?
        } else {
            failure
        };
        if !matched {
            return Ok(None);
        }
        let context = MatchContext {
            rule: name.clone(),
            match_type: MatchType::Blocklist,
            discriminator: None,
            data: None,
        };
        self.emit(name.as_deref(), MatchType::Blocklist, None, None);
        Ok(Some((name, Some(context))))
    }

    /// Evaluate a request against safelists, blocklists, throttles and tracks.
    ///
    /// `now` is the current wall-clock time in seconds. Time must be supplied
    /// by the caller so that replay and tests are deterministic.
    pub fn evaluate(
        &mut self,
        request: &DetailedRequest,
        now: u64,
    ) -> Result<Evaluation, AttackError> {
        let mut evaluation = Evaluation::allowed();
        if !self.enabled {
            return Ok(evaluation);
        }

        let normalized;
        let request = if self.strip_trailing_slash {
            let path = normalize_path(&request.path);
            if path != request.path {
                normalized = request.clone().with_path(&path);
                &normalized
            } else {
                request
            }
        } else {
            request
        };

        // Safelists: anonymous first, then named rules in insertion order.
        for anonymous in [true, false] {
            let count = if anonymous {
                self.anonymous_safelists.len()
            } else {
                self.safelists.len()
            };
            for index in 0..count {
                let name = {
                    let rule = if anonymous {
                        &self.anonymous_safelists[index]
                    } else {
                        &self.safelists[index]
                    };
                    if !(rule.predicate)(request) {
                        continue;
                    }
                    rule.name.clone()
                };
                self.emit(name.as_deref(), MatchType::Safelist, None, None);
                evaluation.rule = name;
                evaluation.match_type = Some(MatchType::Safelist);
                return Ok(evaluation);
            }
        }

        // Blocklists: anonymous first, then named rules.
        for anonymous in [true, false] {
            let count = if anonymous {
                self.anonymous_blocklists.len()
            } else {
                self.blocklists.len()
            };
            for index in 0..count {
                if let Some((name, context)) =
                    self.evaluate_block_rule(anonymous, index, request, now)?
                {
                    evaluation.decision = Decision::Blocked {
                        rule: name.clone().unwrap_or_default(),
                    };
                    evaluation.rule = name;
                    evaluation.match_type = Some(MatchType::Blocklist);
                    evaluation.response = context
                        .as_ref()
                        .map(|context| self.blocked_response(request, context));
                    return Ok(evaluation);
                }
            }
        }

        // Throttles: first throttle over its limit rejects the request.
        for index in 0..self.throttles.len() {
            let prepared = {
                let rule = &self.throttles[index];
                rule.discriminator.resolve(request).map(|raw| {
                    (
                        rule.name.clone(),
                        raw,
                        rule.options.limit.evaluate(request),
                        rule.options.period.evaluate(request),
                    )
                })
            };
            let Some((name, raw, limit, period)) = prepared else {
                continue;
            };
            let discriminator = self.normalize_discriminator(&raw);
            let period = period.max(1);
            let key = format!("{name}:{discriminator}");
            let count = self.cache.count(&key, period, now)?;
            let data = ThrottleData {
                discriminator: discriminator.clone(),
                count,
                period,
                limit,
                epoch_time: self.cache.last_epoch_time(),
            };
            evaluation.throttle_data.insert(name.clone(), data.clone());
            if !is_over(count, limit) {
                continue;
            }
            let retry_after_secs = period - (now % period);
            let context = MatchContext {
                rule: Some(name.clone()),
                match_type: MatchType::Throttle,
                discriminator: Some(discriminator.clone()),
                data: Some(data.clone()),
            };
            self.emit(
                Some(&name),
                MatchType::Throttle,
                Some(&discriminator),
                Some(&data),
            );
            evaluation.decision = Decision::Throttled {
                rule: name.clone(),
                retry_after_secs,
            };
            evaluation.rule = Some(name);
            evaluation.match_type = Some(MatchType::Throttle);
            evaluation.discriminator = Some(discriminator);
            evaluation.match_data = Some(data);
            evaluation.response = Some(self.throttled_response(request, &context, now));
            return Ok(evaluation);
        }

        // Tracks: every track is inspected, and tracks never reject requests.
        for index in 0..self.tracks.len() {
            let plain = {
                let rule = &self.tracks[index];
                match &rule.kind {
                    TrackKind::Plain(predicate) => Some((rule.name.clone(), predicate(request))),
                    TrackKind::Limited { .. } => None,
                }
            };
            if let Some((name, matched)) = plain {
                if matched {
                    self.emit(Some(&name), MatchType::Track, None, None);
                    evaluation.rule = Some(name);
                    evaluation.match_type = Some(MatchType::Track);
                    evaluation.discriminator = None;
                    evaluation.match_data = None;
                }
                continue;
            }

            let prepared = {
                let rule = &self.tracks[index];
                match &rule.kind {
                    TrackKind::Limited {
                        options,
                        discriminator,
                    } => discriminator.resolve(request).map(|raw| {
                        (
                            rule.name.clone(),
                            raw,
                            options.limit.evaluate(request),
                            options.period.evaluate(request),
                        )
                    }),
                    TrackKind::Plain(_) => None,
                }
            };
            let Some((name, raw, limit, period)) = prepared else {
                continue;
            };
            let discriminator = self.normalize_discriminator(&raw);
            let period = period.max(1);
            let key = format!("{name}:{discriminator}");
            let count = self.cache.count(&key, period, now)?;
            let data = ThrottleData {
                discriminator: discriminator.clone(),
                count,
                period,
                limit,
                epoch_time: self.cache.last_epoch_time(),
            };
            evaluation.throttle_data.insert(name.clone(), data.clone());
            if !is_over(count, limit) {
                continue;
            }
            self.emit(
                Some(&name),
                MatchType::Track,
                Some(&discriminator),
                Some(&data),
            );
            evaluation.rule = Some(name);
            evaluation.match_type = Some(MatchType::Track);
            evaluation.discriminator = Some(discriminator);
            evaluation.match_data = Some(data);
        }

        Ok(evaluation)
    }

    /// Evaluate and return either the block/throttle response or `next(request)`.
    pub fn call<F>(
        &mut self,
        request: &DetailedRequest,
        now: u64,
        next: F,
    ) -> Result<Response, AttackError>
    where
        F: FnOnce(&DetailedRequest) -> Response,
    {
        let evaluation = self.evaluate(request, now)?;
        match evaluation.response {
            Some(response) => Ok(response),
            None => Ok(next(request)),
        }
    }
}
