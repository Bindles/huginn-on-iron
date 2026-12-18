//! Policy configuration: rules, throttles, responders, events and state.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use super::cache::{ban_reset, BanKind, BanOptions, Cache};
use super::core::{
    AttackError, DetailedRequest, MatchType, Matcher, RequestView, Response, ThrottleData,
};

pub(super) type CheckFn = Rc<dyn Fn(&DetailedRequest) -> bool>;

pub(super) type Responder = Box<dyn Fn(&DetailedRequest, &MatchContext) -> Response>;
pub(super) type DiscriminatorFn = Box<dyn Fn(&DetailedRequest) -> Option<String>>;
pub(super) type NormalizerFn = Box<dyn Fn(&str) -> String>;

pub(super) enum DynamicU64 {
    Fixed(u64),
    Dynamic(Box<dyn Fn(&DetailedRequest) -> u64>),
}

impl DynamicU64 {
    pub(super) fn evaluate(&self, request: &DetailedRequest) -> u64 {
        match self {
            DynamicU64::Fixed(value) => *value,
            DynamicU64::Dynamic(function) => function(request),
        }
    }
}

/// Limit and period options for a throttle. Both can be fixed values or
/// functions of the request.
pub struct ThrottleOptions {
    pub(super) limit: DynamicU64,
    pub(super) period: DynamicU64,
}

impl ThrottleOptions {
    pub fn new(limit: u64, period: u64) -> Self {
        Self {
            limit: DynamicU64::Fixed(limit),
            period: DynamicU64::Fixed(period),
        }
    }

    pub fn with_limit_fn<F>(mut self, limit: F) -> Self
    where
        F: Fn(&DetailedRequest) -> u64 + 'static,
    {
        self.limit = DynamicU64::Dynamic(Box::new(limit));
        self
    }

    pub fn with_period_fn<F>(mut self, period: F) -> Self
    where
        F: Fn(&DetailedRequest) -> u64 + 'static,
    {
        self.period = DynamicU64::Dynamic(Box::new(period));
        self
    }
}

/// Returns the bucket key for a throttled request, or `None` to skip it.
pub enum Discriminator {
    Ip,
    Path,
    QueryParam(String),
    Header(String),
    Custom(DiscriminatorFn),
}

impl Discriminator {
    pub fn custom<F>(function: F) -> Self
    where
        F: Fn(&DetailedRequest) -> Option<String> + 'static,
    {
        Self::Custom(Box::new(function))
    }

    pub fn resolve(&self, request: &DetailedRequest) -> Option<String> {
        match self {
            Discriminator::Ip => (!request.ip.is_empty()).then(|| request.ip.clone()),
            Discriminator::Path => Some(request.path.clone()),
            Discriminator::QueryParam(name) => request.param(name).map(str::to_string),
            Discriminator::Header(name) => request.header(name).map(str::to_string),
            Discriminator::Custom(function) => function(request),
        }
    }
}

pub(super) struct CheckRule {
    pub(super) name: Option<String>,
    pub(super) predicate: CheckFn,
}

pub(super) struct BanAction {
    pub(super) kind: BanKind,
    pub(super) options: BanOptions,
    pub(super) discriminator: Discriminator,
}

pub(super) struct BlockRule {
    pub(super) name: Option<String>,
    pub(super) predicate: CheckFn,
    pub(super) ban: Option<BanAction>,
}

pub(super) struct ThrottleRule {
    pub(super) name: String,
    pub(super) options: ThrottleOptions,
    pub(super) discriminator: Discriminator,
}

pub(super) enum TrackKind {
    Plain(CheckFn),
    Limited {
        options: ThrottleOptions,
        discriminator: Discriminator,
    },
}

pub(super) struct TrackRule {
    pub(super) name: String,
    pub(super) kind: TrackKind,
}

/// The decision for one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Blocked { rule: String },
    Throttled { rule: String, retry_after_secs: u64 },
}

/// One rule notification emitted for a matched request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// `<type>.rack_attack` for the specific event, or the legacy `rack.attack`.
    pub name: String,
    pub match_type: MatchType,
    pub matched: Option<String>,
    pub discriminator: Option<String>,
    pub data: Option<ThrottleData>,
}

/// Receives instrumentation events for matched rules.
pub trait Notifier {
    fn notify(&mut self, event: &Event);
}

/// A shareable collector for events, useful in tests and monitoring.
#[derive(Debug, Clone, Default)]
pub struct EventRecorder {
    events: Arc<Mutex<Vec<Event>>>,
}

impl EventRecorder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn events(&self) -> Vec<Event> {
        self.events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn names(&self) -> Vec<String> {
        self.events().into_iter().map(|event| event.name).collect()
    }

    pub fn len(&self) -> usize {
        self.events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&self) {
        self.events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clear();
    }
}

impl Notifier for EventRecorder {
    fn notify(&mut self, event: &Event) {
        self.events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(event.clone());
    }
}

/// Details exposed to custom responders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchContext {
    pub rule: Option<String>,
    pub match_type: MatchType,
    pub discriminator: Option<String>,
    pub data: Option<ThrottleData>,
}

/// Full result of evaluating one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluation {
    pub decision: Decision,
    pub rule: Option<String>,
    pub match_type: Option<MatchType>,
    pub discriminator: Option<String>,
    pub match_data: Option<ThrottleData>,
    pub throttle_data: BTreeMap<String, ThrottleData>,
    pub response: Option<Response>,
}

impl Evaluation {
    pub(super) fn allowed() -> Self {
        Self {
            decision: Decision::Allow,
            rule: None,
            match_type: None,
            discriminator: None,
            match_data: None,
            throttle_data: BTreeMap::new(),
            response: None,
        }
    }

    pub fn is_allowed(&self) -> bool {
        matches!(self.decision, Decision::Allow)
    }

    pub fn context(&self) -> Option<MatchContext> {
        self.match_type.map(|match_type| MatchContext {
            rule: self.rule.clone(),
            match_type,
            discriminator: self.discriminator.clone(),
            data: self.match_data.clone(),
        })
    }
}

/// A complete Rack::Attack configuration with rules and in-memory state.
pub struct Configuration {
    pub(super) enabled: bool,
    pub(super) safelists: Vec<CheckRule>,
    pub(super) anonymous_safelists: Vec<CheckRule>,
    pub(super) blocklists: Vec<BlockRule>,
    pub(super) anonymous_blocklists: Vec<BlockRule>,
    pub(super) throttles: Vec<ThrottleRule>,
    pub(super) tracks: Vec<TrackRule>,
    pub(super) cache: Cache,
    pub(super) blocklisted_responder: Option<Responder>,
    pub(super) throttled_responder: Option<Responder>,
    pub(super) throttled_retry_after_header: bool,
    pub(super) discriminator_normalizer: Option<NormalizerFn>,
    pub(super) notifier: Option<Box<dyn Notifier>>,
    pub(super) strip_trailing_slash: bool,
}

impl Default for Configuration {
    fn default() -> Self {
        Self::new()
    }
}

impl Configuration {
    pub fn new() -> Self {
        Self {
            enabled: true,
            safelists: Vec::new(),
            anonymous_safelists: Vec::new(),
            blocklists: Vec::new(),
            anonymous_blocklists: Vec::new(),
            throttles: Vec::new(),
            tracks: Vec::new(),
            cache: Cache::new(),
            blocklisted_responder: None,
            throttled_responder: None,
            throttled_retry_after_header: false,
            discriminator_normalizer: Some(Box::new(|value: &str| {
                value.trim().to_ascii_lowercase()
            })),
            notifier: None,
            strip_trailing_slash: false,
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) -> &mut Self {
        self.enabled = enabled;
        self
    }

    pub fn cache(&self) -> &Cache {
        &self.cache
    }

    pub fn cache_mut(&mut self) -> &mut Cache {
        &mut self.cache
    }

    pub fn set_cache(&mut self, cache: Cache) -> &mut Self {
        self.cache = cache;
        self
    }

    pub fn reset_cache(&mut self) -> Result<(), AttackError> {
        self.cache.reset()
    }

    pub fn clear_configuration(&mut self) -> &mut Self {
        self.safelists.clear();
        self.anonymous_safelists.clear();
        self.blocklists.clear();
        self.anonymous_blocklists.clear();
        self.throttles.clear();
        self.tracks.clear();
        self.blocklisted_responder = None;
        self.throttled_responder = None;
        self.throttled_retry_after_header = false;
        self
    }

    pub fn safelist<F>(&mut self, name: &str, predicate: F) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> bool + 'static,
    {
        self.safelists.push(CheckRule {
            name: Some(name.to_string()),
            predicate: Rc::new(predicate),
        });
        self
    }

    pub fn safelist_anonymous<F>(&mut self, predicate: F) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> bool + 'static,
    {
        self.anonymous_safelists.push(CheckRule {
            name: None,
            predicate: Rc::new(predicate),
        });
        self
    }

    pub fn safelist_matcher(&mut self, name: &str, matcher: Matcher) -> &mut Self {
        self.safelist(name, move |request| matcher.matches(request))
    }

    pub fn safelist_ip(&mut self, network: &str) -> Result<&mut Self, AttackError> {
        let matcher = Matcher::ip_network(network)?;
        self.anonymous_safelists.push(CheckRule {
            name: None,
            predicate: Rc::new(move |request| matcher.matches(request)),
        });
        Ok(self)
    }

    pub fn blocklist<F>(&mut self, name: &str, predicate: F) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> bool + 'static,
    {
        self.blocklists.push(BlockRule {
            name: Some(name.to_string()),
            predicate: Rc::new(predicate),
            ban: None,
        });
        self
    }

    pub fn blocklist_anonymous<F>(&mut self, predicate: F) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> bool + 'static,
    {
        self.anonymous_blocklists.push(BlockRule {
            name: None,
            predicate: Rc::new(predicate),
            ban: None,
        });
        self
    }

    pub fn blocklist_matcher(&mut self, name: &str, matcher: Matcher) -> &mut Self {
        self.blocklist(name, move |request| matcher.matches(request))
    }

    pub fn blocklist_ip(&mut self, network: &str) -> Result<&mut Self, AttackError> {
        let matcher = Matcher::ip_network(network)?;
        self.anonymous_blocklists.push(BlockRule {
            name: None,
            predicate: Rc::new(move |request| matcher.matches(request)),
            ban: None,
        });
        Ok(self)
    }

    fn push_ban_rule(
        &mut self,
        anonymous: bool,
        name: Option<&str>,
        kind: BanKind,
        options: BanOptions,
        failure: CheckFn,
        discriminator: Discriminator,
    ) {
        let rule = BlockRule {
            name: name.map(str::to_string),
            predicate: failure,
            ban: Some(BanAction {
                kind,
                options,
                discriminator,
            }),
        };
        if anonymous {
            self.anonymous_blocklists.push(rule);
        } else {
            self.blocklists.push(rule);
        }
    }

    pub fn blocklist_fail2ban<F>(
        &mut self,
        name: &str,
        options: BanOptions,
        failure: F,
    ) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> bool + 'static,
    {
        self.blocklist_fail2ban_by(name, options, failure, Discriminator::Ip)
    }

    pub fn blocklist_fail2ban_by<F>(
        &mut self,
        name: &str,
        options: BanOptions,
        failure: F,
        discriminator: Discriminator,
    ) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> bool + 'static,
    {
        self.push_ban_rule(
            false,
            Some(name),
            BanKind::Fail2Ban,
            options,
            Rc::new(failure),
            discriminator,
        );
        self
    }

    pub fn blocklist_fail2ban_anonymous<F>(
        &mut self,
        options: BanOptions,
        failure: F,
        discriminator: Discriminator,
    ) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> bool + 'static,
    {
        self.push_ban_rule(
            true,
            None,
            BanKind::Fail2Ban,
            options,
            Rc::new(failure),
            discriminator,
        );
        self
    }

    pub fn blocklist_allow2ban<F>(
        &mut self,
        name: &str,
        options: BanOptions,
        failure: F,
    ) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> bool + 'static,
    {
        self.blocklist_allow2ban_by(name, options, failure, Discriminator::Ip)
    }

    pub fn blocklist_allow2ban_by<F>(
        &mut self,
        name: &str,
        options: BanOptions,
        failure: F,
        discriminator: Discriminator,
    ) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> bool + 'static,
    {
        self.push_ban_rule(
            false,
            Some(name),
            BanKind::Allow2Ban,
            options,
            Rc::new(failure),
            discriminator,
        );
        self
    }

    pub fn blocklist_allow2ban_anonymous<F>(
        &mut self,
        options: BanOptions,
        failure: F,
        discriminator: Discriminator,
    ) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> bool + 'static,
    {
        self.push_ban_rule(
            true,
            None,
            BanKind::Allow2Ban,
            options,
            Rc::new(failure),
            discriminator,
        );
        self
    }

    pub fn throttle<F>(
        &mut self,
        name: &str,
        options: ThrottleOptions,
        discriminator: F,
    ) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> Option<String> + 'static,
    {
        self.throttles.push(ThrottleRule {
            name: name.to_string(),
            options,
            discriminator: Discriminator::custom(discriminator),
        });
        self
    }

    pub fn throttle_matcher(
        &mut self,
        name: &str,
        options: ThrottleOptions,
        matcher: Matcher,
        discriminator: Discriminator,
    ) -> &mut Self {
        self.throttle(name, options, move |request| {
            if matcher.matches(request) {
                discriminator.resolve(request)
            } else {
                None
            }
        })
    }

    pub fn throttle_ip(&mut self, name: &str, options: ThrottleOptions) -> &mut Self {
        self.throttle_matcher(name, options, Matcher::All, Discriminator::Ip)
    }

    pub fn track<F>(&mut self, name: &str, predicate: F) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> bool + 'static,
    {
        self.tracks.push(TrackRule {
            name: name.to_string(),
            kind: TrackKind::Plain(Rc::new(predicate)),
        });
        self
    }

    pub fn track_matcher(&mut self, name: &str, matcher: Matcher) -> &mut Self {
        self.track(name, move |request| matcher.matches(request))
    }

    pub fn track_limited<F>(
        &mut self,
        name: &str,
        options: ThrottleOptions,
        discriminator: F,
    ) -> &mut Self
    where
        F: Fn(&DetailedRequest) -> Option<String> + 'static,
    {
        self.tracks.push(TrackRule {
            name: name.to_string(),
            kind: TrackKind::Limited {
                options,
                discriminator: Discriminator::custom(discriminator),
            },
        });
        self
    }

    pub fn track_limited_matcher(
        &mut self,
        name: &str,
        options: ThrottleOptions,
        matcher: Matcher,
        discriminator: Discriminator,
    ) -> &mut Self {
        self.track_limited(name, options, move |request| {
            if matcher.matches(request) {
                discriminator.resolve(request)
            } else {
                None
            }
        })
    }

    pub fn set_blocklisted_responder<F>(&mut self, responder: F) -> &mut Self
    where
        F: Fn(&DetailedRequest, &MatchContext) -> Response + 'static,
    {
        self.blocklisted_responder = Some(Box::new(responder));
        self
    }

    pub fn set_throttled_responder<F>(&mut self, responder: F) -> &mut Self
    where
        F: Fn(&DetailedRequest, &MatchContext) -> Response + 'static,
    {
        self.throttled_responder = Some(Box::new(responder));
        self
    }

    pub fn clear_responders(&mut self) -> &mut Self {
        self.blocklisted_responder = None;
        self.throttled_responder = None;
        self
    }

    pub fn set_throttled_retry_after_header(&mut self, enabled: bool) -> &mut Self {
        self.throttled_retry_after_header = enabled;
        self
    }

    pub fn throttled_retry_after_header(&self) -> bool {
        self.throttled_retry_after_header
    }

    pub fn set_discriminator_normalizer<F>(&mut self, normalizer: F) -> &mut Self
    where
        F: Fn(&str) -> String + 'static,
    {
        self.discriminator_normalizer = Some(Box::new(normalizer));
        self
    }

    pub fn disable_discriminator_normalizer(&mut self) -> &mut Self {
        self.discriminator_normalizer = None;
        self
    }

    pub fn set_notifier<N: Notifier + 'static>(&mut self, notifier: N) -> &mut Self {
        self.notifier = Some(Box::new(notifier));
        self
    }

    pub fn clear_notifier(&mut self) -> &mut Self {
        self.notifier = None;
        self
    }

    pub fn set_strip_trailing_slash(&mut self, enabled: bool) -> &mut Self {
        self.strip_trailing_slash = enabled;
        self
    }

    pub fn safelist_names(&self) -> Vec<&str> {
        self.safelists
            .iter()
            .filter_map(|rule| rule.name.as_deref())
            .collect()
    }

    pub fn blocklist_names(&self) -> Vec<&str> {
        self.blocklists
            .iter()
            .filter_map(|rule| rule.name.as_deref())
            .collect()
    }

    pub fn throttle_names(&self) -> Vec<&str> {
        self.throttles
            .iter()
            .map(|rule| rule.name.as_str())
            .collect()
    }

    pub fn track_names(&self) -> Vec<&str> {
        self.tracks.iter().map(|rule| rule.name.as_str()).collect()
    }

    pub fn ban_reset(
        &mut self,
        kind: BanKind,
        discriminator: &str,
        options: BanOptions,
        now: u64,
    ) -> Result<(), AttackError> {
        ban_reset(&mut self.cache, kind, discriminator, options, now)
    }
}
