//! Request parameters, query escaping and request-independent resolution.

use super::{DEFAULT_LIMIT, DEFAULT_LIMIT_KEY, DEFAULT_PAGE_KEY};

/// One value in an ordered request parameter map.
#[derive(Debug, Clone, PartialEq)]
pub enum ParamValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    /// A value that must be inserted in a query without percent-escaping.
    Escaped(String),
    Array(Vec<ParamValue>),
    Map(Params),
}

impl ParamValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) | Self::Escaped(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_map(&self) -> Option<&Params> {
        match self {
            Self::Map(map) => Some(map),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(value) => Some(*value),
            _ => None,
        }
    }

    fn scalar_string(&self) -> Option<String> {
        match self {
            Self::Null | Self::Array(_) | Self::Map(_) => None,
            Self::Bool(value) => Some(value.to_string()),
            Self::Int(value) => Some(value.to_string()),
            Self::Float(value) => Some(float_to_string(*value)),
            Self::String(value) | Self::Escaped(value) => Some(value.clone()),
        }
    }
}

impl From<&str> for ParamValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_string())
    }
}

impl From<String> for ParamValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<i64> for ParamValue {
    fn from(value: i64) -> Self {
        Self::Int(value)
    }
}

impl From<usize> for ParamValue {
    fn from(value: usize) -> Self {
        Self::Int(i64::try_from(value).unwrap_or(i64::MAX))
    }
}

impl From<bool> for ParamValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<Params> for ParamValue {
    fn from(value: Params) -> Self {
        Self::Map(value)
    }
}

impl From<Vec<ParamValue>> for ParamValue {
    fn from(value: Vec<ParamValue>) -> Self {
        Self::Array(value)
    }
}

/// Ordered key/value parameters, like a Ruby Hash.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Params {
    entries: Vec<(String, ParamValue)>,
}

impl Params {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_pairs<I, K, V>(pairs: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<ParamValue>,
    {
        let mut params = Self::new();
        for (key, value) in pairs {
            params.insert(key, value);
        }
        params
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, key: &str) -> Option<&ParamValue> {
        self.entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut ParamValue> {
        self.entries
            .iter_mut()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<ParamValue>) {
        let key = key.into();
        let value = value.into();
        if let Some((_, current)) = self.entries.iter_mut().find(|(name, _)| *name == key) {
            *current = value;
        } else {
            self.entries.push((key, value));
        }
    }

    pub fn remove(&mut self, key: &str) -> Option<ParamValue> {
        let index = self.entries.iter().position(|(name, _)| name == key)?;
        Some(self.entries.remove(index).1)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &ParamValue)> {
        self.entries
            .iter()
            .map(|(key, value)| (key.as_str(), value))
    }

    pub fn get_in(&self, path: &[&str]) -> Option<&ParamValue> {
        let (first, rest) = path.split_first()?;
        let mut current = self.get(first)?;
        for key in rest {
            current = current.as_map()?.get(key)?;
        }
        Some(current)
    }

    /// Build an `application/x-www-form-urlencoded` query string.
    pub fn to_query(&self) -> String {
        build_nested_query(self)
    }
}

fn float_to_string(value: f64) -> String {
    if value.is_finite() && value.fract() == 0.0 {
        format!("{value:.1}")
    } else {
        value.to_string()
    }
}

/// Parse the leading integer of a string like Ruby's `String#to_i`.
pub(crate) fn ruby_to_i128(input: &str) -> i128 {
    let trimmed = input.trim_start();
    let (negative, digits) = match trimmed.as_bytes().first() {
        Some(b'-') => (true, &trimmed[1..]),
        Some(b'+') => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    let mut value: i128 = 0;
    let mut found = false;
    for byte in digits.bytes() {
        if !byte.is_ascii_digit() {
            break;
        }
        found = true;
        value = value
            .saturating_mul(10)
            .saturating_add(i128::from(byte - b'0'));
    }
    if !found {
        return 0;
    }
    if negative {
        value.saturating_neg()
    } else {
        value
    }
}

/// Escape one query component like Ruby's `URI.encode_www_form_component`.
///
/// `*`, `-`, `.`, `_` and ASCII alphanumerics stay literal. Space becomes
/// `+`. Every other byte becomes uppercase `%XX`.
pub fn percent_escape(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len());
    for &byte in input.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'*') {
            out.push(char::from(byte));
        } else if byte == b' ' {
            out.push('+');
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
    }
    out
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let high = (bytes[index + 1] as char).to_digit(16);
                let low = (bytes[index + 2] as char).to_digit(16);
                if let (Some(high), Some(low)) = (high, low) {
                    out.push(((high << 4) | low) as u8);
                    index += 3;
                } else {
                    out.push(bytes[index]);
                    index += 1;
                }
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn append_query(prefix: &str, value: &ParamValue, out: &mut Vec<String>) {
    match value {
        ParamValue::Array(items) => {
            let next = format!("{prefix}[]");
            for item in items {
                append_query(&next, item, out);
            }
        }
        ParamValue::Map(map) => {
            for (key, item) in map.iter() {
                append_query(&format!("{prefix}[{key}]"), item, out);
            }
        }
        ParamValue::Null => out.push(percent_escape(prefix)),
        ParamValue::Escaped(value) => {
            out.push(format!("{}={value}", percent_escape(prefix)));
        }
        _ => {
            let value = value.scalar_string().unwrap_or_default();
            out.push(format!(
                "{}={}",
                percent_escape(prefix),
                percent_escape(&value)
            ));
        }
    }
}

/// Build a nested query string from ordered parameters.
pub fn build_nested_query(params: &Params) -> String {
    let mut pairs = Vec::new();
    for (key, value) in params.iter() {
        append_query(key, value, &mut pairs);
    }
    pairs.join("&")
}

/// Parse an `application/x-www-form-urlencoded` query string into parameters.
pub fn parse_query(query: &str) -> Params {
    let query = query.strip_prefix('?').unwrap_or(query);
    let mut params = Params::new();
    for part in query.split('&') {
        if part.is_empty() {
            continue;
        }
        let (raw_key, value) = match part.split_once('=') {
            Some((key, value)) => (
                percent_decode(key),
                ParamValue::String(percent_decode(value)),
            ),
            None => (percent_decode(part), ParamValue::Null),
        };
        let Some(open) = raw_key.find('[') else {
            params.insert(raw_key, value);
            continue;
        };
        let root = raw_key[..open].to_string();
        let mut segments = Vec::new();
        let mut rest = &raw_key[open..];
        while let Some(after_open) = rest.strip_prefix('[') {
            let Some(close) = after_open.find(']') else {
                break;
            };
            segments.push(after_open[..close].to_string());
            rest = &after_open[close + 1..];
        }
        insert_nested(&mut params, &root, &segments, value);
    }
    params
}

fn insert_nested(map: &mut Params, key: &str, segments: &[String], value: ParamValue) {
    if segments.is_empty() {
        map.insert(key, value);
        return;
    }
    let segment = &segments[0];
    if segment.is_empty() {
        if segments.len() == 1 {
            let array = match map.get_mut(key) {
                Some(ParamValue::Array(items)) => items,
                _ => {
                    map.insert(key.to_string(), ParamValue::Array(Vec::new()));
                    match map.get_mut(key) {
                        Some(ParamValue::Array(items)) => items,
                        _ => return,
                    }
                }
            };
            array.push(value);
        }
        return;
    }
    if !matches!(map.get(key), Some(ParamValue::Map(_))) {
        map.insert(key.to_string(), ParamValue::Map(Params::new()));
    }
    if let Some(ParamValue::Map(nested)) = map.get_mut(key) {
        insert_nested(nested, segment, &segments[1..], value);
    }
}

/// Configuration for a request wrapper.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestOptions {
    pub base_url: String,
    pub path: String,
    pub params: Params,
    pub cookie: Option<String>,
    pub page_key: String,
    pub limit_key: String,
    pub root_key: Option<String>,
    pub limit: usize,
    pub client_limit: Option<usize>,
    pub jsonapi: bool,
}

impl Default for RequestOptions {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            path: String::new(),
            params: Params::new(),
            cookie: None,
            page_key: DEFAULT_PAGE_KEY.to_string(),
            limit_key: DEFAULT_LIMIT_KEY.to_string(),
            root_key: None,
            limit: DEFAULT_LIMIT,
            client_limit: None,
            jsonapi: false,
        }
    }
}

impl RequestOptions {
    pub fn new(base_url: &str, path: &str, params: Params) -> Self {
        Self {
            base_url: base_url.to_string(),
            path: path.to_string(),
            params,
            ..Self::default()
        }
    }

    pub fn with_root_key(mut self, root_key: &str) -> Self {
        self.root_key = Some(root_key.to_string());
        self
    }

    pub fn with_client_limit(mut self, client_limit: usize) -> Self {
        self.client_limit = Some(client_limit);
        self
    }

    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    pub fn with_jsonapi(mut self, jsonapi: bool) -> Self {
        self.jsonapi = jsonapi;
        self
    }
}

/// A request independent of Rack or any web framework.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub base_url: String,
    pub path: String,
    pub params: Params,
    pub cookie: Option<String>,
    pub page_key: String,
    pub limit_key: String,
    pub root_key: Option<String>,
    pub limit: usize,
    pub client_limit: Option<usize>,
    pub jsonapi: bool,
}

impl Request {
    pub fn new(base_url: &str, path: &str, params: Params) -> Self {
        Self::from_options(RequestOptions::new(base_url, path, params))
    }

    pub fn from_options(mut options: RequestOptions) -> Self {
        let root = if options.root_key.is_none() && options.jsonapi {
            Some(super::JSONAPI_ROOT.to_string())
        } else {
            options.root_key.take()
        };
        if let Some(root_key) = &root {
            if let Some(value) = options.params.get(root_key) {
                if !matches!(value, ParamValue::Map(_)) {
                    options.params.remove(root_key);
                }
            }
        }
        Self {
            base_url: options.base_url,
            path: options.path,
            params: options.params,
            cookie: options.cookie,
            page_key: options.page_key,
            limit_key: options.limit_key,
            root_key: root,
            limit: options.limit,
            client_limit: options.client_limit,
            jsonapi: options.jsonapi,
        }
    }

    pub fn from_get_post(
        base_url: &str,
        path: &str,
        get: &Params,
        post: &Params,
        cookie: Option<&str>,
    ) -> Self {
        let mut params = get.clone();
        for (key, value) in post.iter() {
            params.insert(key.to_string(), value.clone());
        }
        let mut options = RequestOptions::new(base_url, path, params);
        options.cookie = cookie.map(str::to_string);
        Self::from_options(options)
    }

    pub fn from_query(base_url: &str, target: &str, cookie: Option<&str>) -> Self {
        let (path, query) = match target.split_once('?') {
            Some((path, query)) => (path, query),
            None => (target, ""),
        };
        let mut options = RequestOptions::new(base_url, path, parse_query(query));
        options.cookie = cookie.map(str::to_string);
        Self::from_options(options)
    }

    pub fn resolve_page(&self) -> usize {
        self.resolve_page_for(&self.page_key)
    }

    /// Return the raw page parameter when it is a non-empty string-like value.
    pub fn resolve_page_raw(&self) -> Option<String> {
        self.resolve_page_raw_for(&self.page_key)
    }

    pub fn resolve_page_raw_for(&self, page_key: &str) -> Option<String> {
        let nested = self
            .root_key
            .as_deref()
            .and_then(|root| self.params.get(root))
            .and_then(ParamValue::as_map)
            .and_then(|map| map.get(page_key));
        let value = nested.or_else(|| self.params.get(page_key));
        match value {
            Some(value @ (ParamValue::String(_) | ParamValue::Escaped(_))) => {
                let text = value.as_str().unwrap_or_default();
                if text.is_empty() {
                    None
                } else {
                    Some(text.to_string())
                }
            }
            Some(value @ (ParamValue::Int(_) | ParamValue::Float(_) | ParamValue::Bool(_))) => {
                value.scalar_string()
            }
            _ => None,
        }
    }

    pub fn resolve_page_for(&self, page_key: &str) -> usize {
        let Some(raw) = self.resolve_page_raw_for(page_key) else {
            return 1;
        };
        let value = ruby_to_i128(&raw);
        if value > 0 {
            value.min(usize::MAX as i128) as usize
        } else {
            1
        }
    }

    pub fn resolve_limit(&self) -> usize {
        self.resolve_limit_for(&self.limit_key, self.limit, self.client_limit)
    }

    pub fn resolve_limit_for(
        &self,
        limit_key: &str,
        default_limit: usize,
        client_limit: Option<usize>,
    ) -> usize {
        let Some(client_limit) = client_limit else {
            return default_limit;
        };
        let nested = self
            .root_key
            .as_deref()
            .and_then(|root| self.params.get(root))
            .and_then(ParamValue::as_map)
            .and_then(|map| map.get(limit_key));
        let value = nested.or_else(|| self.params.get(limit_key));
        let parsed = value
            .and_then(ParamValue::scalar_string)
            .map(|text| ruby_to_i128(&text))
            .unwrap_or(0);
        if parsed > 0 {
            parsed.min(client_limit as i128) as usize
        } else {
            default_limit
        }
    }

    pub fn params_are_frozen(&self) -> bool {
        true
    }
}
