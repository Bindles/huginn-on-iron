//! Page URLs, link/header generation and URL option filtering.

use super::counting::{Countish, Countless};
use super::offset::{Offset, OffsetOptions};
use super::request::{build_nested_query, ParamValue, Params, Request};
use super::{JSONAPI_ROOT, PAGE_TOKEN};

/// Default response header names for Pagy metadata.
pub const DEFAULT_HEADERS_MAP: &[(&str, Option<&str>)] = &[
    ("page", Some("current-page")),
    ("limit", Some("page-limit")),
    ("count", Some("total-count")),
    ("pages", Some("total-pages")),
];

/// Default keys produced by `data_hash`.
pub const DEFAULT_DATA_KEYS: &[&str] = &[
    "url_template",
    "first_url",
    "previous_url",
    "current_url",
    "page_url",
    "next_url",
    "last_url",
    "count",
    "page",
    "limit",
    "last",
    "in",
    "from",
    "to",
    "previous",
    "next",
    "options",
    "series",
];

/// Per-call URL overrides.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UrlOptions {
    pub absolute: bool,
    pub path: Option<String>,
    pub fragment: Option<String>,
    pub page_key: Option<String>,
    pub limit_key: Option<String>,
    pub root_key: Option<String>,
    pub client_limit: Option<usize>,
    pub limit: Option<usize>,
    pub jsonapi: Option<bool>,
}

impl UrlOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_absolute(mut self, absolute: bool) -> Self {
        self.absolute = absolute;
        self
    }

    pub fn with_path(mut self, path: &str) -> Self {
        self.path = Some(path.to_string());
        self
    }

    pub fn with_fragment(mut self, fragment: &str) -> Self {
        self.fragment = Some(fragment.to_string());
        self
    }

    pub fn with_page_key(mut self, page_key: &str) -> Self {
        self.page_key = Some(page_key.to_string());
        self
    }

    pub fn with_limit_key(mut self, limit_key: &str) -> Self {
        self.limit_key = Some(limit_key.to_string());
        self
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
        self.limit = Some(limit);
        self
    }

    pub fn with_jsonapi(mut self, jsonapi: bool) -> Self {
        self.jsonapi = Some(jsonapi);
        self
    }
}

/// Target passed to `page_url`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageSelector {
    First,
    Current,
    Page(usize),
    Previous,
    Next,
    Last,
}

/// Links for the current pagination state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlsHash {
    pub first: String,
    pub previous: Option<String>,
    pub next: Option<String>,
    pub last: Option<String>,
    pub jsonapi: bool,
}

impl UrlsHash {
    pub fn get(&self, key: &str) -> Option<&str> {
        match key {
            "first" => Some(&self.first),
            "previous" | "prev" => self.previous.as_deref(),
            "next" => self.next.as_deref(),
            "last" => self.last.as_deref(),
            _ => None,
        }
    }

    pub fn pairs(&self) -> Vec<(String, String)> {
        let previous_key = if self.jsonapi { "prev" } else { "previous" };
        let mut pairs = vec![("first".to_string(), self.first.clone())];
        if let Some(previous) = &self.previous {
            pairs.push((previous_key.to_string(), previous.clone()));
        }
        if let Some(next) = &self.next {
            pairs.push(("next".to_string(), next.clone()));
        }
        if let Some(last) = &self.last {
            pairs.push(("last".to_string(), last.clone()));
        }
        pairs
    }

    pub fn into_pairs(self) -> Vec<(String, String)> {
        self.pairs()
    }
}

/// Ordered response metadata headers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Headers {
    entries: Vec<(String, String)>,
}

impl Headers {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn contains(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn keys(&self) -> Vec<&str> {
        self.entries.iter().map(|(key, _)| key.as_str()).collect()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }

    pub fn into_entries(self) -> Vec<(String, String)> {
        self.entries
    }

    fn push(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.entries.push((key.into(), value.into()));
    }
}

/// One value in a `data_hash`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataValue {
    Number(usize),
    Text(String),
}

impl DataValue {
    pub fn as_usize(&self) -> Option<usize> {
        match self {
            Self::Number(value) => Some(*value),
            Self::Text(_) => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Text(value) => Some(value),
            Self::Number(_) => None,
        }
    }
}

/// Ordered data values generated for client-side helpers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DataHash {
    entries: Vec<(String, DataValue)>,
}

impl DataHash {
    pub fn get(&self, key: &str) -> Option<&DataValue> {
        self.entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    pub fn keys(&self) -> Vec<&str> {
        self.entries.iter().map(|(key, _)| key.as_str()).collect()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &DataValue)> {
        self.entries
            .iter()
            .map(|(key, value)| (key.as_str(), value))
    }

    pub fn into_entries(self) -> Vec<(String, DataValue)> {
        self.entries
    }

    pub(crate) fn push(&mut self, key: &str, value: DataValue) {
        self.entries.push((key.to_string(), value));
    }
}

#[derive(Debug, Clone)]
pub(crate) struct UrlDefaults {
    pub page_key: String,
    pub limit_key: String,
    pub root_key: Option<String>,
    pub client_limit: Option<usize>,
    pub limit: usize,
    pub jsonapi: bool,
    pub absolute: bool,
    pub path: Option<String>,
    pub fragment: Option<String>,
}

impl UrlDefaults {
    pub(crate) fn from_offset_options(options: &OffsetOptions) -> Self {
        Self {
            page_key: options.page_key.clone(),
            limit_key: options.limit_key.clone(),
            root_key: options.root_key.clone(),
            client_limit: options.client_limit,
            limit: options.limit,
            jsonapi: options.jsonapi,
            absolute: options.absolute,
            path: options.path.clone(),
            fragment: options.fragment.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum PageParam {
    None,
    Value(String),
    Escaped(String),
}

fn apply_page_and_limit(
    params: &mut Params,
    page_key: &str,
    limit_key: &str,
    page: &PageParam,
    limit_to_insert: Option<usize>,
) {
    match page {
        PageParam::None => {
            params.remove(page_key);
        }
        PageParam::Value(value) => params.insert(page_key, ParamValue::String(value.clone())),
        PageParam::Escaped(value) => params.insert(page_key, ParamValue::Escaped(value.clone())),
    }
    match limit_to_insert {
        Some(limit) => params.insert(limit_key, ParamValue::String(limit.to_string())),
        None => {
            params.remove(limit_key);
        }
    }
}

pub(crate) fn compose_url_core<Q: FnOnce(&mut Params)>(
    request: &Request,
    defaults: &UrlDefaults,
    page_param: PageParam,
    opts: &UrlOptions,
    querify: Option<Q>,
) -> String {
    let page_key = opts
        .page_key
        .as_deref()
        .unwrap_or(defaults.page_key.as_str());
    let limit_key = opts
        .limit_key
        .as_deref()
        .unwrap_or(defaults.limit_key.as_str());
    let jsonapi = opts.jsonapi.unwrap_or(defaults.jsonapi);
    let root_key = opts
        .root_key
        .clone()
        .or_else(|| defaults.root_key.clone())
        .or_else(|| jsonapi.then(|| JSONAPI_ROOT.to_string()));
    let client_limit = opts.client_limit.or(defaults.client_limit);
    let limit = opts.limit.unwrap_or(defaults.limit);
    let limit_to_insert = client_limit.map(|_| limit);

    let mut params = request.params.clone();
    if let Some(root_key) = &root_key {
        let mut container = match params.get(root_key) {
            Some(ParamValue::Map(map)) => map.clone(),
            _ => Params::new(),
        };
        apply_page_and_limit(
            &mut container,
            page_key,
            limit_key,
            &page_param,
            limit_to_insert,
        );
        params.insert(root_key.clone(), ParamValue::Map(container));
    } else {
        apply_page_and_limit(
            &mut params,
            page_key,
            limit_key,
            &page_param,
            limit_to_insert,
        );
    }

    if let Some(querify) = querify {
        querify(&mut params);
    }

    let absolute = opts.absolute || defaults.absolute;
    let path = opts
        .path
        .clone()
        .or_else(|| defaults.path.clone())
        .unwrap_or_else(|| request.path.clone());
    let fragment = opts.fragment.clone().or_else(|| defaults.fragment.clone());
    let query = build_nested_query(&params);
    let query = if query.is_empty() {
        String::new()
    } else {
        format!("?{query}")
    };
    let fragment = match fragment {
        Some(fragment) if !fragment.is_empty() => {
            if fragment.starts_with('#') {
                fragment
            } else {
                format!("#{fragment}")
            }
        }
        _ => String::new(),
    };
    let base = if absolute {
        request.base_url.as_str()
    } else {
        ""
    };
    format!("{base}{path}{query}{fragment}")
}

fn build_urls<F>(
    compose: F,
    previous: Option<usize>,
    next: Option<usize>,
    last: Option<usize>,
    jsonapi: bool,
) -> UrlsHash
where
    F: Fn(Option<usize>) -> String,
{
    UrlsHash {
        first: compose(None),
        previous: previous.map(|page| compose(Some(page))),
        next: next.map(|page| compose(Some(page))),
        last: last.map(|page| compose(Some(page))),
        jsonapi,
    }
}

pub(crate) fn build_headers(
    urls: &UrlsHash,
    page: usize,
    limit: Option<usize>,
    pages: Option<usize>,
    count: Option<usize>,
    count_known: bool,
    headers_map: &[(&str, Option<&str>)],
) -> Headers {
    let mut headers = Headers::new();
    let link = urls
        .pairs()
        .into_iter()
        .map(|(key, url)| {
            let rel = if key == "previous" {
                "prev"
            } else {
                key.as_str()
            };
            format!("<{url}>; rel=\"{rel}\"")
        })
        .collect::<Vec<_>>()
        .join(", ");
    headers.push("link", link);
    for &(kind, name) in headers_map {
        let Some(name) = name else {
            continue;
        };
        let value = match kind {
            "page" => Some(page.to_string()),
            "limit" => limit.map(|value| value.to_string()),
            "pages" if count_known => pages.map(|value| value.to_string()),
            "count" if count_known => count.map(|value| value.to_string()),
            _ => None,
        };
        if let Some(value) = value {
            headers.push(name, value);
        }
    }
    headers
}

fn absolute_options(opts: &UrlOptions) -> UrlOptions {
    let mut absolute = opts.clone();
    absolute.absolute = true;
    absolute
}

impl Offset {
    pub fn compose_page_param(&self, page: Option<usize>) -> Option<String> {
        page.map(|page| page.to_string())
    }

    fn page_param(&self, page: Option<usize>) -> PageParam {
        match self.compose_page_param(page) {
            Some(value) => PageParam::Value(value),
            None => PageParam::None,
        }
    }

    fn template_param(&self) -> PageParam {
        PageParam::Escaped(PAGE_TOKEN.to_string())
    }

    fn defaults(&self) -> UrlDefaults {
        UrlDefaults::from_offset_options(&self.options)
    }

    fn compose_with_param<Q: FnOnce(&mut Params)>(
        &self,
        param: PageParam,
        opts: &UrlOptions,
        querify: Option<Q>,
    ) -> String {
        let request = self
            .options
            .request
            .clone()
            .unwrap_or_else(|| Request::new("", "", Params::new()));
        compose_url_core(&request, &self.defaults(), param, opts, querify)
    }

    pub fn compose_page_url(&self, page: Option<usize>, opts: &UrlOptions) -> String {
        self.compose_with_param(self.page_param(page), opts, None::<fn(&mut Params)>)
    }

    pub fn compose_page_url_with<F: FnOnce(&mut Params)>(
        &self,
        page: Option<usize>,
        opts: &UrlOptions,
        querify: F,
    ) -> String {
        self.compose_with_param(self.page_param(page), opts, Some(querify))
    }

    pub fn compose_page_template(&self, opts: &UrlOptions) -> String {
        self.compose_with_param(self.template_param(), opts, None::<fn(&mut Params)>)
    }

    pub fn page_url(&self, target: PageSelector, opts: &UrlOptions) -> Option<String> {
        match target {
            PageSelector::First => Some(self.compose_page_url(None, opts)),
            PageSelector::Current => Some(self.compose_page_url(Some(self.page), opts)),
            PageSelector::Page(page) => Some(self.compose_page_url(Some(page), opts)),
            PageSelector::Previous => self
                .previous
                .map(|page| self.compose_page_url(Some(page), opts)),
            PageSelector::Next => self
                .next
                .map(|page| self.compose_page_url(Some(page), opts)),
            PageSelector::Last => Some(self.compose_page_url(Some(self.last), opts)),
        }
    }

    fn urls_with(&self, opts: &UrlOptions) -> UrlsHash {
        let jsonapi = opts.jsonapi.unwrap_or(self.options.jsonapi);
        build_urls(
            |page| self.compose_page_url(page, opts),
            self.previous,
            self.next,
            Some(self.last),
            jsonapi,
        )
    }

    pub fn urls_hash(&self) -> UrlsHash {
        self.urls_with(&UrlOptions::default())
    }

    pub fn urls_hash_with(&self, opts: &UrlOptions) -> UrlsHash {
        self.urls_with(opts)
    }

    pub fn headers_hash(&self) -> Headers {
        self.headers_hash_with(DEFAULT_HEADERS_MAP, &UrlOptions::default())
    }

    pub fn headers_hash_map(&self, headers_map: &[(&str, Option<&str>)]) -> Headers {
        self.headers_hash_with(headers_map, &UrlOptions::default())
    }

    pub fn headers_hash_with(
        &self,
        headers_map: &[(&str, Option<&str>)],
        opts: &UrlOptions,
    ) -> Headers {
        let urls = self.urls_with(&absolute_options(opts));
        let limit = if self.options.calendar {
            None
        } else {
            Some(self.limit)
        };
        build_headers(
            &urls,
            self.page,
            limit,
            Some(self.last),
            Some(self.count),
            true,
            headers_map,
        )
    }
}

impl Countish {
    fn defaults(&self) -> UrlDefaults {
        UrlDefaults::from_offset_options(&self.offset.options)
    }

    fn page_param(&self, page: Option<usize>) -> PageParam {
        PageParam::Escaped(self.compose_page_param(page))
    }

    fn compose_with_param<Q: FnOnce(&mut Params)>(
        &self,
        page: Option<usize>,
        opts: &UrlOptions,
        querify: Option<Q>,
    ) -> String {
        let request = self
            .offset
            .options
            .request
            .clone()
            .unwrap_or_else(|| Request::new("", "", Params::new()));
        compose_url_core(
            &request,
            &self.defaults(),
            self.page_param(page),
            opts,
            querify,
        )
    }

    pub fn compose_page_url(&self, page: Option<usize>, opts: &UrlOptions) -> String {
        self.compose_with_param(page, opts, None::<fn(&mut Params)>)
    }

    pub fn compose_page_url_with<F: FnOnce(&mut Params)>(
        &self,
        page: Option<usize>,
        opts: &UrlOptions,
        querify: F,
    ) -> String {
        self.compose_with_param(page, opts, Some(querify))
    }

    pub fn page_url(&self, target: PageSelector, opts: &UrlOptions) -> Option<String> {
        match target {
            PageSelector::First => Some(self.compose_page_url(None, opts)),
            PageSelector::Current => Some(self.compose_page_url(Some(self.offset.page), opts)),
            PageSelector::Page(page) => Some(self.compose_page_url(Some(page), opts)),
            PageSelector::Previous => self
                .offset
                .previous
                .map(|page| self.compose_page_url(Some(page), opts)),
            PageSelector::Next => self
                .offset
                .next
                .map(|page| self.compose_page_url(Some(page), opts)),
            PageSelector::Last => Some(self.compose_page_url(Some(self.offset.last), opts)),
        }
    }

    /// URL containing the [`PAGE_TOKEN`] placeholder for client helpers.
    pub fn compose_page_template(&self, opts: &UrlOptions) -> String {
        let mut raw = PAGE_TOKEN.to_string();
        raw.push('+');
        raw.push_str(&self.offset.count.to_string());
        if let Some(epoch) = self.epoch {
            raw.push('+');
            raw.push_str(&epoch.to_string());
        }
        let request = self
            .offset
            .options
            .request
            .clone()
            .unwrap_or_else(|| Request::new("", "", Params::new()));
        compose_url_core(
            &request,
            &self.defaults(),
            PageParam::Escaped(raw),
            opts,
            None::<fn(&mut Params)>,
        )
    }

    fn urls_with(&self, opts: &UrlOptions) -> UrlsHash {
        let jsonapi = opts.jsonapi.unwrap_or(self.offset.options.jsonapi);
        build_urls(
            |page| self.compose_page_url(page, opts),
            self.offset.previous,
            self.offset.next,
            Some(self.offset.last),
            jsonapi,
        )
    }

    pub fn urls_hash(&self) -> UrlsHash {
        self.urls_with(&UrlOptions::default())
    }

    pub fn urls_hash_with(&self, opts: &UrlOptions) -> UrlsHash {
        self.urls_with(opts)
    }

    pub fn headers_hash(&self) -> Headers {
        self.headers_hash_with(DEFAULT_HEADERS_MAP, &UrlOptions::default())
    }

    pub fn headers_hash_with(
        &self,
        headers_map: &[(&str, Option<&str>)],
        opts: &UrlOptions,
    ) -> Headers {
        let urls = self.urls_with(&absolute_options(opts));
        build_headers(
            &urls,
            self.offset.page,
            Some(self.offset.limit),
            Some(self.offset.last),
            Some(self.offset.count),
            true,
            headers_map,
        )
    }
}

impl Countless {
    fn defaults(&self) -> UrlDefaults {
        UrlDefaults::from_offset_options(&self.options)
    }

    fn page_param(&self, page: Option<usize>) -> PageParam {
        PageParam::Escaped(self.compose_page_param(page))
    }

    fn compose_with_param<Q: FnOnce(&mut Params)>(
        &self,
        page: Option<usize>,
        opts: &UrlOptions,
        querify: Option<Q>,
    ) -> String {
        let request = self
            .options
            .request
            .clone()
            .unwrap_or_else(|| Request::new("", "", Params::new()));
        compose_url_core(
            &request,
            &self.defaults(),
            self.page_param(page),
            opts,
            querify,
        )
    }

    pub fn compose_page_url(&self, page: Option<usize>, opts: &UrlOptions) -> String {
        self.compose_with_param(page, opts, None::<fn(&mut Params)>)
    }

    pub fn compose_page_url_with<F: FnOnce(&mut Params)>(
        &self,
        page: Option<usize>,
        opts: &UrlOptions,
        querify: F,
    ) -> String {
        self.compose_with_param(page, opts, Some(querify))
    }

    pub fn page_url(&self, target: PageSelector, opts: &UrlOptions) -> Option<String> {
        match target {
            PageSelector::First => Some(self.compose_page_url(None, opts)),
            PageSelector::Current => Some(self.compose_page_url(Some(self.page), opts)),
            PageSelector::Page(page) => Some(self.compose_page_url(Some(page), opts)),
            PageSelector::Previous => self
                .previous
                .map(|page| self.compose_page_url(Some(page), opts)),
            PageSelector::Next => self
                .next
                .map(|page| self.compose_page_url(Some(page), opts)),
            PageSelector::Last => self
                .last
                .map(|page| self.compose_page_url(Some(page), opts)),
        }
    }

    /// URL containing the [`PAGE_TOKEN`] placeholder for client helpers.
    pub fn compose_page_template(&self, opts: &UrlOptions) -> String {
        let last = self.last.map(|last| last.to_string()).unwrap_or_default();
        let raw = format!("{PAGE_TOKEN}+{last}");
        let request = self
            .options
            .request
            .clone()
            .unwrap_or_else(|| Request::new("", "", Params::new()));
        compose_url_core(
            &request,
            &self.defaults(),
            PageParam::Escaped(raw),
            opts,
            None::<fn(&mut Params)>,
        )
    }

    fn urls_with(&self, opts: &UrlOptions) -> UrlsHash {
        let jsonapi = opts.jsonapi.unwrap_or(self.options.jsonapi);
        let last = if self.count.is_some() {
            self.last
        } else {
            None
        };
        build_urls(
            |page| self.compose_page_url(page, opts),
            self.previous,
            self.next,
            last,
            jsonapi,
        )
    }

    pub fn urls_hash(&self) -> UrlsHash {
        self.urls_with(&UrlOptions::default())
    }

    pub fn urls_hash_with(&self, opts: &UrlOptions) -> UrlsHash {
        self.urls_with(opts)
    }

    pub fn headers_hash(&self) -> Headers {
        self.headers_hash_with(DEFAULT_HEADERS_MAP, &UrlOptions::default())
    }

    pub fn headers_hash_with(
        &self,
        headers_map: &[(&str, Option<&str>)],
        opts: &UrlOptions,
    ) -> Headers {
        let urls = self.urls_with(&absolute_options(opts));
        build_headers(
            &urls,
            self.page,
            Some(self.limit),
            self.last,
            self.count,
            self.count.is_some(),
            headers_map,
        )
    }
}
