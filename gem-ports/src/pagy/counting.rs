//! Countish and countless offset pagination.

use super::offset::{Offset, OffsetOptions};
use super::request::{ruby_to_i128, Request};
use super::{PagyError, MAX_OFFSET};

fn composite_tokens(param: &str) -> Vec<&str> {
    param
        .split(|ch: char| ch.is_whitespace() || ch == '+')
        .filter(|token| !token.is_empty())
        .collect()
}

fn parse_page_token(token: Option<&&str>) -> usize {
    let Some(token) = token else {
        return 1;
    };
    let value = ruby_to_i128(token);
    if value > 0 {
        value.min(usize::MAX as i128) as usize
    } else {
        1
    }
}

/// Parsed `page+count[+epoch]` parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountishParse {
    pub page: usize,
    pub count: Option<usize>,
    pub epoch: Option<i64>,
}

/// Parse a countish page parameter. Bad counts become `None`.
pub fn parse_countish_param(param: &str) -> CountishParse {
    let tokens = composite_tokens(param);
    let page = parse_page_token(tokens.first());
    let count = tokens.get(1).and_then(|token| {
        let value = ruby_to_i128(token);
        (value >= 0 && value < MAX_OFFSET as i128).then_some(value as usize)
    });
    let epoch = tokens.get(2).map(|token| {
        let value = ruby_to_i128(token);
        value.clamp(i64::MIN as i128, i64::MAX as i128) as i64
    });
    CountishParse { page, count, epoch }
}

/// Resolved count and cache epoch for countish pagination.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountishResolution {
    pub count: usize,
    pub epoch: Option<u64>,
}

/// Resolve a cached count, respecting `ttl` and an explicit count override.
pub fn resolve_countish_count(
    parsed: &CountishParse,
    collection_count: usize,
    ttl: Option<u64>,
    now: u64,
    explicit_count: Option<usize>,
) -> CountishResolution {
    let ongoing = match ttl {
        None => true,
        Some(ttl) => parsed.epoch.is_some_and(|epoch| {
            epoch >= 0 && {
                let epoch = epoch as u64;
                epoch <= now && now < epoch.saturating_add(ttl)
            }
        }),
    };
    if let Some(count) = explicit_count {
        return CountishResolution {
            count,
            epoch: ttl.map(|_| now),
        };
    }
    if ongoing {
        if let Some(count) = parsed.count {
            return CountishResolution {
                count,
                epoch: if ttl.is_some() {
                    parsed.epoch.and_then(|epoch| u64::try_from(epoch).ok())
                } else {
                    None
                },
            };
        }
    }
    CountishResolution {
        count: collection_count,
        epoch: ttl.map(|_| now),
    }
}

/// Offset pagination with a memoized count carried in the page parameter.
#[derive(Debug, Clone, PartialEq)]
pub struct Countish {
    pub offset: Offset,
    pub epoch: Option<u64>,
}

impl Countish {
    pub fn new(options: OffsetOptions) -> Result<Self, PagyError> {
        let epoch = options.epoch;
        let offset = Offset::new(options)?;
        Ok(Self { offset, epoch })
    }

    pub fn from_count(count: usize, page: usize, limit: usize) -> Result<Self, PagyError> {
        Self::new(OffsetOptions::new(count, page, limit))
    }

    /// Compose Pagy's `page+count[+epoch]` page parameter.
    pub fn compose_page_param(&self, page: Option<usize>) -> String {
        let mut value = format!("{}+{}", page.unwrap_or(1), self.offset.count);
        if let Some(epoch) = self.epoch {
            value.push('+');
            value.push_str(&epoch.to_string());
        }
        value
    }

    pub fn count(&self) -> usize {
        self.offset.count
    }

    pub fn page(&self) -> usize {
        self.offset.page
    }

    pub fn limit(&self) -> usize {
        self.offset.limit
    }

    pub fn last(&self) -> usize {
        self.offset.last
    }

    pub fn pages(&self) -> usize {
        self.offset.last
    }

    pub fn offset(&self) -> usize {
        self.offset.offset
    }

    pub fn from(&self) -> usize {
        self.offset.from
    }

    pub fn to(&self) -> usize {
        self.offset.to
    }

    pub fn in_count(&self) -> usize {
        self.offset.in_count
    }

    pub fn previous(&self) -> Option<usize> {
        self.offset.previous
    }

    pub fn next(&self) -> Option<usize> {
        self.offset.next
    }

    pub fn slice<'a, T>(&self, items: &'a [T]) -> &'a [T] {
        self.offset.slice(items)
    }

    /// Paginate a slice using the count carried in the request's page param.
    pub fn paginate_slice<'a, T>(
        items: &'a [T],
        request: &Request,
        mut options: OffsetOptions,
        now: u64,
    ) -> Result<(Self, &'a [T]), PagyError> {
        let raw = request.resolve_page_raw();
        let parsed = raw
            .as_deref()
            .map(parse_countish_param)
            .unwrap_or(CountishParse {
                page: options.page,
                count: None,
                epoch: None,
            });
        let page = if options.page_explicit {
            options.page
        } else if raw.is_some() {
            parsed.page
        } else {
            options.page
        };
        let explicit_count = if options.count_explicit || options.count > 0 {
            Some(options.count)
        } else {
            None
        };
        let resolution =
            resolve_countish_count(&parsed, items.len(), options.ttl, now, explicit_count);
        let default_limit = if options.limit == 0 {
            request.limit
        } else {
            options.limit
        };
        let limit = request.resolve_limit_for(
            &options.limit_key,
            default_limit,
            options.client_limit.or(request.client_limit),
        );
        options.count = resolution.count;
        options.page = page;
        options.limit = limit;
        options.epoch = resolution.epoch.or(options.epoch);
        if options.root_key.is_none() {
            options.root_key = request
                .root_key
                .clone()
                .or_else(|| request.jsonapi.then(|| super::JSONAPI_ROOT.to_string()));
        }
        options.jsonapi = options.jsonapi || request.jsonapi;
        options.request = Some(request.clone());
        let pagy = Self::new(options)?;
        let records = pagy.slice(items);
        Ok((pagy, records))
    }
}

/// Pagination without a COUNT query. The client receives a page and last hint.
#[derive(Debug, Clone, PartialEq)]
pub struct Countless {
    pub count: Option<usize>,
    pub page: usize,
    pub limit: usize,
    pub last: Option<usize>,
    pub offset: usize,
    pub from: usize,
    pub to: usize,
    pub in_count: usize,
    pub previous: Option<usize>,
    pub next: Option<usize>,
    pub headless: bool,
    pub options: OffsetOptions,
}

/// Parse a countless page parameter: `page[+last]`.
pub fn parse_countless_param(param: &str) -> (usize, Option<usize>) {
    let tokens = composite_tokens(param);
    let page = parse_page_token(tokens.first());
    let last = tokens.get(1).and_then(|token| {
        let value = ruby_to_i128(token);
        if value > 0 {
            Some(value.min(usize::MAX as i128) as usize)
        } else {
            None
        }
    });
    (page, last)
}

impl Countless {
    pub fn new(options: OffsetOptions) -> Result<Self, PagyError> {
        if options.limit == 0 {
            return Err(PagyError::option("limit", ">= 1", 0));
        }
        if options.page == 0 {
            return Err(PagyError::option("page", ">= 1", 0));
        }
        let page = options.page;
        let limit = options.limit;
        let headless = options.headless;
        let last = if headless { None } else { options.last };
        let offset = limit.saturating_mul(page.saturating_sub(1)).min(MAX_OFFSET);
        Ok(Self {
            count: None,
            page,
            limit,
            last,
            offset,
            from: 0,
            to: 0,
            in_count: 0,
            previous: None,
            next: None,
            headless,
            options,
        })
    }

    pub fn from_count(page: usize, limit: usize) -> Result<Self, PagyError> {
        Self::new(OffsetOptions {
            page,
            page_explicit: true,
            limit,
            ..OffsetOptions::default()
        })
    }

    /// Finalize the state after fetching `limit + 1` or fewer records.
    pub fn finalize(&mut self, fetched_size: usize) {
        if fetched_size == 0 && self.page == 1 {
            self.count = Some(0);
        }
        if !(fetched_size > 0 || self.page == 1) || self.headless {
            if self.headless {
                return;
            }
            self.in_count = 0;
            self.from = 0;
            self.to = 0;
            let target_last = self.page.saturating_sub(1).max(1);
            self.last = Some(self.last.map_or(target_last, |last| last.min(target_last)));
            self.previous = self.last;
            self.next = None;
            return;
        }
        let past = self.last.is_some_and(|last| self.page < last);
        let more = fetched_size > self.limit;
        if !(past && more) {
            self.last = Some(if more { self.page + 1 } else { self.page });
        }
        self.in_count = fetched_size.min(self.limit);
        self.from = if self.in_count == 0 {
            0
        } else {
            self.offset.saturating_add(1)
        };
        self.to = self.offset.saturating_add(self.in_count);
        self.previous = (self.page > 1).then_some(self.page - 1);
        self.next = self
            .last
            .and_then(|last| (self.page < last).then_some(self.page + 1));
    }

    /// Paginate a slice by reading at most `limit + 1` rows.
    pub fn records<'a, T>(&mut self, items: &'a [T]) -> &'a [T] {
        if self.headless {
            if self.offset >= items.len() {
                return &items[0..0];
            }
            let end = self.offset.saturating_add(self.limit).min(items.len());
            return &items[self.offset..end];
        }
        let available = items
            .len()
            .saturating_sub(self.offset)
            .min(self.limit.saturating_add(1));
        self.finalize(available);
        if self.in_count == 0 || self.offset >= items.len() {
            return &items[0..0];
        }
        let end = self.offset.saturating_add(self.in_count).min(items.len());
        &items[self.offset..end]
    }

    pub fn records_vec<T: Clone>(&mut self, items: &[T]) -> Vec<T> {
        self.records(items).to_vec()
    }

    pub fn compose_page_param(&self, page: Option<usize>) -> String {
        format!(
            "{}+{}",
            page.unwrap_or(1),
            self.last.map(|last| last.to_string()).unwrap_or_default()
        )
    }

    pub fn page(&self) -> usize {
        self.page
    }

    pub fn limit(&self) -> usize {
        self.limit
    }

    pub fn count(&self) -> Option<usize> {
        self.count
    }

    pub fn last(&self) -> Option<usize> {
        self.last
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    pub fn from(&self) -> usize {
        self.from
    }

    pub fn to(&self) -> usize {
        self.to
    }

    pub fn in_count(&self) -> usize {
        self.in_count
    }

    pub fn previous(&self) -> Option<usize> {
        self.previous
    }

    pub fn next(&self) -> Option<usize> {
        self.next
    }

    pub fn countless_pagination(&self) -> bool {
        true
    }

    /// Paginate a slice, resolving page and last hints from the request.
    pub fn paginate_slice<'a, T>(
        items: &'a [T],
        request: &Request,
        mut options: OffsetOptions,
    ) -> Result<(Self, &'a [T]), PagyError> {
        let raw = request.resolve_page_raw();
        if let Some(raw) = raw {
            let (page, last) = parse_countless_param(&raw);
            if !options.page_explicit {
                options.page = page;
            }
            if let Some(last) = last {
                options.last = Some(last);
            }
        }
        let default_limit = if options.limit == 0 {
            request.limit
        } else {
            options.limit
        };
        options.limit = request.resolve_limit_for(
            &options.limit_key,
            default_limit,
            options.client_limit.or(request.client_limit),
        );
        if options.root_key.is_none() {
            options.root_key = request
                .root_key
                .clone()
                .or_else(|| request.jsonapi.then(|| super::JSONAPI_ROOT.to_string()));
        }
        options.jsonapi = options.jsonapi || request.jsonapi;
        options.request = Some(request.clone());
        let mut pagy = Self::new(options)?;
        let records = pagy.records(items);
        Ok((pagy, records))
    }
}
