//! Request views, IP networks, matchers, responses and match annotations.

use std::collections::BTreeMap;
use std::fmt;
use std::net::IpAddr;
use std::str::FromStr;

/// Errors raised by cache or rule configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttackError {
    MissingStore,
    IncompatibleStore(String),
    InvalidNetwork(String),
    InvalidConfiguration(String),
}

impl fmt::Display for AttackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AttackError::MissingStore => write!(f, "Rack::Attack cache store is missing"),
            AttackError::IncompatibleStore(message) => write!(f, "{message}"),
            AttackError::InvalidNetwork(value) => write!(f, "invalid IP network {value:?}"),
            AttackError::InvalidConfiguration(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for AttackError {}

/// The legacy, minimal request used by [`crate::rack_attack::Policy`].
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

/// Read access shared by the legacy and detailed requests.
pub trait RequestView {
    fn method(&self) -> &str;
    fn path(&self) -> &str;
    fn ip(&self) -> &str;

    fn query_string(&self) -> &str {
        ""
    }

    fn header(&self, _name: &str) -> Option<&str> {
        None
    }

    fn param(&self, _name: &str) -> Option<&str> {
        None
    }

    fn user_agent(&self) -> Option<&str> {
        self.header("user-agent")
    }

    fn referer(&self) -> Option<&str> {
        self.header("referer")
    }

    fn env(&self, key: &str) -> Option<String> {
        match key.to_ascii_uppercase().as_str() {
            "REMOTE_ADDR" => Some(self.ip().to_string()),
            "PATH_INFO" => Some(self.path().to_string()),
            "QUERY_STRING" => Some(self.query_string().to_string()),
            _ => self.header(key).map(str::to_string),
        }
    }
}

impl RequestView for Request {
    fn method(&self) -> &str {
        &self.method
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn ip(&self) -> &str {
        &self.ip
    }

    fn query_string(&self) -> &str {
        self.path.split_once('?').map_or("", |(_, query)| query)
    }
}

/// Normalize an HTTP header or Rack env name for lookup.
pub(crate) fn normalize_header_name(name: &str) -> String {
    let lower = name.trim().to_ascii_lowercase().replace('_', "-");
    lower.strip_prefix("http-").unwrap_or(&lower).to_string()
}

/// A full Rack-like request with query parameters, headers and env.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailedRequest {
    pub method: String,
    pub path: String,
    pub ip: String,
    pub query_string: String,
    pub headers: BTreeMap<String, String>,
    pub params: BTreeMap<String, String>,
}

impl DetailedRequest {
    pub fn new(method: &str, path_or_url: &str, ip: &str) -> Self {
        let (path, query) = path_or_url
            .split_once('?')
            .map_or((path_or_url, ""), |(path, query)| (path, query));
        Self {
            method: method.to_ascii_uppercase(),
            path: path.to_string(),
            ip: ip.to_string(),
            query_string: query.to_string(),
            headers: BTreeMap::new(),
            params: parse_query(query),
        }
    }

    /// Build a request from Rack-style env pairs.
    pub fn from_env<I, K, V>(env: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut method = "GET".to_string();
        let mut path = "/".to_string();
        let mut ip = String::new();
        let mut query = String::new();
        let mut headers = BTreeMap::new();
        for (key, value) in env {
            let key = key.as_ref();
            let value = value.as_ref();
            match key.to_ascii_uppercase().as_str() {
                "REQUEST_METHOD" => method = value.to_ascii_uppercase(),
                "PATH_INFO" | "PATH" => path = value.to_string(),
                "QUERY_STRING" => query = value.to_string(),
                "REMOTE_ADDR" => ip = value.to_string(),
                _ => {
                    let upper = key.to_ascii_uppercase();
                    if upper.starts_with("HTTP_")
                        || upper == "CONTENT_TYPE"
                        || upper == "CONTENT_LENGTH"
                        || key.contains('-')
                    {
                        headers.insert(normalize_header_name(key), value.to_string());
                    }
                }
            }
        }
        let mut request = Self::new(&method, &path, &ip);
        request.query_string = query.clone();
        request.params = parse_query(&query);
        request.headers = headers;
        request
    }

    pub fn with_header(mut self, name: &str, value: &str) -> Self {
        self.headers
            .insert(normalize_header_name(name), value.to_string());
        self
    }

    pub fn with_param(mut self, name: &str, value: &str) -> Self {
        self.params.insert(name.to_string(), value.to_string());
        self
    }

    pub fn with_query(mut self, query: &str) -> Self {
        self.query_string = query.to_string();
        self.params.extend(parse_query(query));
        self
    }

    pub fn with_path(mut self, path: &str) -> Self {
        self.path = path.to_string();
        self
    }

    pub fn post(&self) -> bool {
        self.method.eq_ignore_ascii_case("POST")
    }

    pub fn get(&self) -> bool {
        self.method.eq_ignore_ascii_case("GET")
    }

    pub fn full_path(&self) -> String {
        if self.query_string.is_empty() {
            self.path.clone()
        } else {
            format!("{}?{}", self.path, self.query_string)
        }
    }
}

impl RequestView for DetailedRequest {
    fn method(&self) -> &str {
        &self.method
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn ip(&self) -> &str {
        &self.ip
    }

    fn query_string(&self) -> &str {
        &self.query_string
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&normalize_header_name(name))
            .map(String::as_str)
    }

    fn param(&self, name: &str) -> Option<&str> {
        self.params.get(name).map(String::as_str)
    }

    fn env(&self, key: &str) -> Option<String> {
        match key.to_ascii_uppercase().as_str() {
            "REMOTE_ADDR" => Some(self.ip.clone()),
            "PATH_INFO" => Some(self.path.clone()),
            "QUERY_STRING" => Some(self.query_string.clone()),
            "REQUEST_METHOD" => Some(self.method.clone()),
            _ => self.header(key).map(str::to_string),
        }
    }
}

fn parse_query(query: &str) -> BTreeMap<String, String> {
    let mut params = BTreeMap::new();
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        params.insert(percent_decode(key), percent_decode(value));
    }
    params
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let high = hex_value(bytes[i + 1]);
                let low = hex_value(bytes[i + 2]);
                if let (Some(high), Some(low)) = (high, low) {
                    out.push((high << 4) | low);
                    i += 3;
                    continue;
                }
                out.push(bytes[i]);
            }
            byte => out.push(byte),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// An IPv4 or IPv6 address with a prefix length.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IpNetwork {
    addr: IpAddr,
    prefix: u8,
}

impl IpNetwork {
    pub fn parse(value: &str) -> Result<Self, AttackError> {
        let value = value.trim();
        let (addr_text, prefix_text) = match value.split_once('/') {
            Some((addr, prefix)) => (addr, Some(prefix)),
            None => (value, None),
        };
        let original: IpAddr = addr_text
            .parse()
            .map_err(|_| AttackError::InvalidNetwork(value.to_string()))?;
        let max = if original.is_ipv4() { 32 } else { 128 };
        let prefix = match prefix_text {
            Some(text) => text
                .parse::<u8>()
                .map_err(|_| AttackError::InvalidNetwork(value.to_string()))?,
            None => max,
        };
        if prefix > max {
            return Err(AttackError::InvalidNetwork(value.to_string()));
        }
        let addr = match (original, normalize_ip(original)) {
            (IpAddr::V6(_), IpAddr::V4(mapped)) if prefix >= 96 => {
                return Ok(Self {
                    addr: IpAddr::V4(mapped),
                    prefix: prefix - 96,
                });
            }
            (IpAddr::V6(v6), IpAddr::V4(_)) => IpAddr::V6(v6),
            (_, normalized) => normalized,
        };
        Ok(Self { addr, prefix })
    }

    pub fn addr(&self) -> IpAddr {
        self.addr
    }

    pub fn prefix(&self) -> u8 {
        self.prefix
    }

    pub fn contains(&self, ip: IpAddr) -> bool {
        let ip = match self.addr {
            IpAddr::V4(_) => normalize_ip(ip),
            IpAddr::V6(_) => ip,
        };
        match (self.addr, ip) {
            (IpAddr::V4(network), IpAddr::V4(ip)) => {
                prefix_matches(&network.octets(), &ip.octets(), self.prefix)
            }
            (IpAddr::V6(network), IpAddr::V6(ip)) => {
                prefix_matches(&network.octets(), &ip.octets(), self.prefix)
            }
            _ => false,
        }
    }
}

impl FromStr for IpNetwork {
    type Err = AttackError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

fn normalize_ip(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(IpAddr::V6(v6), IpAddr::V4),
        other => other,
    }
}

fn prefix_matches(network: &[u8], ip: &[u8], prefix: u8) -> bool {
    let full = usize::from(prefix / 8);
    if network[..full] != ip[..full] {
        return false;
    }
    let rest = prefix % 8;
    if rest == 0 {
        return true;
    }
    let mask = 0xFFu8 << (8 - rest);
    (network[full] & mask) == (ip[full] & mask)
}

/// A declarative request matcher. Closures remain available on rule methods.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Matcher {
    All,
    PathPrefix(String),
    PathEquals(String),
    Ip(String),
    Method(String),
    PathSuffix(String),
    PathContains(String),
    PathGlob(String),
    IpCidr(IpNetwork),
    HeaderEquals { name: String, value: String },
    HeaderPrefix { name: String, prefix: String },
    HeaderContains { name: String, value: String },
    HeaderPresent(String),
    QueryParamEquals { name: String, value: String },
    QueryParamPresent(String),
    UserAgentEquals(String),
    UserAgentContains(String),
    EnvEquals { name: String, value: String },
    EnvPresent(String),
    AllOf(Vec<Matcher>),
    AnyOf(Vec<Matcher>),
    Not(Box<Matcher>),
}

impl Matcher {
    pub fn ip_network(value: &str) -> Result<Self, AttackError> {
        Ok(Matcher::IpCidr(IpNetwork::parse(value)?))
    }

    pub fn matches<R: RequestView + ?Sized>(&self, request: &R) -> bool {
        match self {
            Matcher::All => true,
            Matcher::PathPrefix(prefix) => request.path().starts_with(prefix),
            Matcher::PathEquals(path) => request.path() == path,
            Matcher::Ip(ip) => request.ip() == ip,
            Matcher::Method(method) => request.method().eq_ignore_ascii_case(method),
            Matcher::PathSuffix(suffix) => request.path().ends_with(suffix),
            Matcher::PathContains(fragment) => request.path().contains(fragment),
            Matcher::PathGlob(pattern) => glob_match(pattern, request.path()),
            Matcher::IpCidr(network) => request
                .ip()
                .trim()
                .parse::<IpAddr>()
                .map(|ip| network.contains(ip))
                .unwrap_or(false),
            Matcher::HeaderEquals { name, value } => {
                request.header(name).is_some_and(|actual| actual == value)
            }
            Matcher::HeaderPrefix { name, prefix } => request
                .header(name)
                .is_some_and(|actual| actual.starts_with(prefix)),
            Matcher::HeaderContains { name, value } => request
                .header(name)
                .is_some_and(|actual| actual.contains(value)),
            Matcher::HeaderPresent(name) => request.header(name).is_some(),
            Matcher::QueryParamEquals { name, value } => {
                request.param(name).is_some_and(|actual| actual == value)
            }
            Matcher::QueryParamPresent(name) => request.param(name).is_some(),
            Matcher::UserAgentEquals(agent) => {
                request.user_agent().is_some_and(|actual| actual == agent)
            }
            Matcher::UserAgentContains(agent) => request
                .user_agent()
                .is_some_and(|actual| actual.contains(agent)),
            Matcher::EnvEquals { name, value } => {
                request.env(name).is_some_and(|actual| actual == *value)
            }
            Matcher::EnvPresent(name) => request.env(name).is_some(),
            Matcher::AllOf(matchers) => matchers.iter().all(|matcher| matcher.matches(request)),
            Matcher::AnyOf(matchers) => matchers.iter().any(|matcher| matcher.matches(request)),
            Matcher::Not(matcher) => !matcher.matches(request),
        }
    }
}

/// Path glob supporting `*`, `**`, `?` and backslash escapes.
pub(crate) fn glob_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let mut memo = vec![vec![None; text.len() + 1]; pattern.len() + 1];
    glob_go(&pattern, &text, 0, 0, &mut memo)
}

fn glob_go(
    pattern: &[char],
    text: &[char],
    pi: usize,
    ti: usize,
    memo: &mut [Vec<Option<bool>>],
) -> bool {
    if let Some(result) = memo[pi][ti] {
        return result;
    }
    let result = if pi == pattern.len() {
        ti == text.len()
    } else {
        match pattern[pi] {
            '\\' if pi + 1 < pattern.len() => {
                pattern[pi + 1] == text.get(ti).copied().unwrap_or('\0')
                    && ti < text.len()
                    && glob_go(pattern, text, pi + 2, ti + 1, memo)
            }
            '*' if pi + 1 < pattern.len() && pattern[pi + 1] == '*' => {
                let after = pi + 2;
                let skip_dir = pattern.get(after) == Some(&'/');
                (skip_dir && glob_go(pattern, text, after + 1, ti, memo))
                    || (ti < text.len() && glob_go(pattern, text, pi, ti + 1, memo))
                    || glob_go(pattern, text, after, ti, memo)
            }
            '*' => {
                glob_go(pattern, text, pi + 1, ti, memo)
                    || (ti < text.len()
                        && text[ti] != '/'
                        && glob_go(pattern, text, pi, ti + 1, memo))
            }
            '?' => {
                ti < text.len() && text[ti] != '/' && glob_go(pattern, text, pi + 1, ti + 1, memo)
            }
            literal => {
                ti < text.len()
                    && text[ti] == literal
                    && glob_go(pattern, text, pi + 1, ti + 1, memo)
            }
        }
    };
    memo[pi][ti] = Some(result);
    result
}

/// The type of a matched rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatchType {
    Safelist,
    Blocklist,
    Throttle,
    Track,
}

impl MatchType {
    pub fn as_str(self) -> &'static str {
        match self {
            MatchType::Safelist => "safelist",
            MatchType::Blocklist => "blocklist",
            MatchType::Throttle => "throttle",
            MatchType::Track => "track",
        }
    }
}

impl fmt::Display for MatchType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Per-throttle data recorded for every request that reaches a throttle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThrottleData {
    pub discriminator: String,
    pub count: i64,
    pub period: u64,
    pub limit: u64,
    pub epoch_time: u64,
}

/// HTTP response returned by a block or throttle action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: String,
}

impl Response {
    pub fn new(status: u16, body: impl Into<String>) -> Self {
        let mut headers = BTreeMap::new();
        headers.insert("content-type".to_string(), "text/plain".to_string());
        Self {
            status,
            headers,
            body: body.into(),
        }
    }

    pub fn with_header(mut self, name: &str, value: impl Into<String>) -> Self {
        self.headers.insert(name.to_ascii_lowercase(), value.into());
        self
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }
}

/// Normalize a path like the Rails router: strip trailing slashes.
pub fn normalize_path(path: &str) -> String {
    if path.len() <= 1 {
        return path.to_string();
    }
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        "/".to_string()
    } else {
        trimmed.to_string()
    }
}
