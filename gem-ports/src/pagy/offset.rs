//! Offset pagination with configurable overflow, limits and series.

use super::request::Request;
use super::{
    PageSlot, PagyError, DEFAULT_LIMIT, DEFAULT_LIMIT_KEY, DEFAULT_PAGE_KEY, MAX_OFFSET,
    SERIES_SLOTS,
};

/// Behaviour when a requested page is past the last page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Overflow {
    /// Return an empty page at the end of the collection (Pagy default).
    #[default]
    EmptyPage,
    /// Clamp the page to the last page.
    LastPage,
    /// Return a range error.
    Exception,
    /// Return the legacy page-overflow error.
    Error,
}

impl Overflow {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "empty_page" | "empty" => Some(Self::EmptyPage),
            "last_page" | "last" => Some(Self::LastPage),
            "exception" => Some(Self::Exception),
            "error" => Some(Self::Error),
            _ => None,
        }
    }
}

/// Options for offset-family paginators.
#[derive(Debug, Clone, PartialEq)]
pub struct OffsetOptions {
    pub count: usize,
    /// True when the count came from an explicit option rather than a default.
    pub count_explicit: bool,
    pub page: usize,
    /// True when the page came from an explicit option rather than a default.
    pub page_explicit: bool,
    pub limit: usize,
    pub client_limit: Option<usize>,
    pub page_key: String,
    pub limit_key: String,
    pub root_key: Option<String>,
    pub jsonapi: bool,
    pub overflow: Overflow,
    pub raise_range_error: bool,
    pub max_pages: Option<usize>,
    pub headless: bool,
    /// Known last page hint for countless pagination.
    pub last: Option<usize>,
    pub ttl: Option<u64>,
    pub epoch: Option<u64>,
    pub slots: usize,
    pub compact: bool,
    pub calendar: bool,
    pub path: Option<String>,
    pub absolute: bool,
    pub fragment: Option<String>,
    pub request: Option<Request>,
}

impl Default for OffsetOptions {
    fn default() -> Self {
        Self {
            count: 0,
            count_explicit: false,
            page: 1,
            page_explicit: false,
            limit: DEFAULT_LIMIT,
            client_limit: None,
            page_key: DEFAULT_PAGE_KEY.to_string(),
            limit_key: DEFAULT_LIMIT_KEY.to_string(),
            root_key: None,
            jsonapi: false,
            overflow: Overflow::EmptyPage,
            raise_range_error: false,
            max_pages: None,
            headless: false,
            last: None,
            ttl: None,
            epoch: None,
            slots: SERIES_SLOTS,
            compact: false,
            calendar: false,
            path: None,
            absolute: false,
            fragment: None,
            request: None,
        }
    }
}

impl OffsetOptions {
    pub fn new(count: usize, page: usize, limit: usize) -> Self {
        Self {
            count,
            page,
            limit,
            ..Self::default()
        }
    }

    pub fn with_count(mut self, count: usize) -> Self {
        self.count = count;
        self.count_explicit = true;
        self
    }

    pub fn with_page(mut self, page: usize) -> Self {
        self.page = page;
        self.page_explicit = true;
        self
    }

    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    pub fn with_client_limit(mut self, client_limit: usize) -> Self {
        self.client_limit = Some(client_limit);
        self
    }

    pub fn with_page_key(mut self, page_key: &str) -> Self {
        self.page_key = page_key.to_string();
        self
    }

    pub fn with_limit_key(mut self, limit_key: &str) -> Self {
        self.limit_key = limit_key.to_string();
        self
    }

    pub fn with_root_key(mut self, root_key: &str) -> Self {
        self.root_key = Some(root_key.to_string());
        self
    }

    pub fn with_jsonapi(mut self, jsonapi: bool) -> Self {
        self.jsonapi = jsonapi;
        self
    }

    pub fn with_overflow(mut self, overflow: Overflow) -> Self {
        self.overflow = overflow;
        self
    }

    pub fn with_raise_range_error(mut self, raise: bool) -> Self {
        self.raise_range_error = raise;
        self
    }

    pub fn with_max_pages(mut self, max_pages: usize) -> Self {
        self.max_pages = Some(max_pages);
        self
    }

    pub fn with_headless(mut self, headless: bool) -> Self {
        self.headless = headless;
        self
    }

    pub fn with_last(mut self, last: usize) -> Self {
        self.last = Some(last);
        self
    }

    pub fn with_ttl(mut self, ttl: u64) -> Self {
        self.ttl = Some(ttl);
        self
    }

    pub fn with_epoch(mut self, epoch: u64) -> Self {
        self.epoch = Some(epoch);
        self
    }

    pub fn with_slots(mut self, slots: usize) -> Self {
        self.slots = slots;
        self
    }

    pub fn with_compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn with_request(mut self, request: Request) -> Self {
        self.request = Some(request);
        self
    }

    pub fn with_path(mut self, path: &str) -> Self {
        self.path = Some(path.to_string());
        self
    }

    pub fn with_absolute(mut self, absolute: bool) -> Self {
        self.absolute = absolute;
        self
    }

    pub fn with_fragment(mut self, fragment: &str) -> Self {
        self.fragment = Some(fragment.to_string());
        self
    }
}

/// Validated offset pagination state.
#[derive(Debug, Clone, PartialEq)]
pub struct Offset {
    pub count: usize,
    pub page: usize,
    pub limit: usize,
    pub last: usize,
    pub offset: usize,
    pub from: usize,
    pub to: usize,
    pub in_count: usize,
    pub previous: Option<usize>,
    pub next: Option<usize>,
    pub options: OffsetOptions,
}

impl Offset {
    pub fn new(options: OffsetOptions) -> Result<Self, PagyError> {
        if options.limit == 0 {
            return Err(PagyError::option("limit", ">= 1", 0));
        }
        if options.page == 0 {
            return Err(PagyError::option("page", ">= 1", 0));
        }
        let count = options.count;
        let limit = options.limit;
        // Pagy computes `[(@count.to_f / @limit).ceil, 1].max`, so very large
        // counts follow IEEE-754 rounding just like Ruby's Float division.
        let natural_last = if count == 0 {
            1
        } else {
            ((count as f64 / limit as f64).ceil() as usize).max(1)
        };
        let last = match options.max_pages {
            Some(cap) => natural_last.min(cap.max(1)),
            None => natural_last,
        };
        let requested_page = options.page;
        if requested_page > last {
            if options.raise_range_error || options.overflow == Overflow::Exception {
                return Err(PagyError::range(
                    "page",
                    format!("in 1..{last}"),
                    requested_page,
                ));
            }
            match options.overflow {
                Overflow::Error => {
                    return Err(PagyError::PageOverflow {
                        page: requested_page,
                        last_page: last,
                    });
                }
                Overflow::EmptyPage => {
                    return Ok(Self::empty_page(options, count, limit, last));
                }
                Overflow::LastPage => {
                    let mut options = options;
                    options.page = last;
                    return Ok(Self::build_valid(options, count, limit, last, last));
                }
                Overflow::Exception => unreachable!("handled above"),
            }
        }
        Ok(Self::build_valid(
            options,
            count,
            limit,
            last,
            requested_page,
        ))
    }

    pub fn from_count(count: usize, page: usize, limit: usize) -> Result<Self, PagyError> {
        Self::new(OffsetOptions::new(count, page, limit))
    }

    /// Resolve page and limit from a request, then paginate `count` rows.
    pub fn from_request(
        count: usize,
        request: &Request,
        mut options: OffsetOptions,
    ) -> Result<Self, PagyError> {
        let page = if options.page_explicit {
            options.page
        } else if request.resolve_page_raw_for(&options.page_key).is_some() {
            request.resolve_page_for(&options.page_key)
        } else {
            options.page
        };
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
        options.count = count;
        options.page = page;
        options.limit = limit;
        if options.root_key.is_none() {
            options.root_key = request
                .root_key
                .clone()
                .or_else(|| request.jsonapi.then(|| super::JSONAPI_ROOT.to_string()));
        }
        options.jsonapi = options.jsonapi || request.jsonapi;
        options.request = Some(request.clone());
        Self::new(options)
    }

    /// Paginate a slice using request parameters.
    pub fn paginate_slice<'a, T>(
        items: &'a [T],
        request: &Request,
        options: OffsetOptions,
    ) -> Result<(Self, &'a [T]), PagyError> {
        let pagy = Self::from_request(items.len(), request, options)?;
        let records = pagy.slice(items);
        Ok((pagy, records))
    }

    fn build_valid(
        options: OffsetOptions,
        count: usize,
        limit: usize,
        last: usize,
        page: usize,
    ) -> Self {
        let raw_offset = limit.saturating_mul(page.saturating_sub(1));
        let offset = raw_offset.min(MAX_OFFSET);
        let from = (offset.saturating_add(1)).min(count);
        let to = offset.saturating_add(limit).min(count);
        let in_count = if count == 0 || to < from {
            0
        } else {
            to.saturating_sub(from).saturating_add(1).min(count)
        };
        let previous = (page > 1).then_some(page - 1);
        let next = (page < last).then_some(page + 1);
        Self {
            count,
            page,
            limit,
            last,
            offset,
            from,
            to,
            in_count,
            previous,
            next,
            options,
        }
    }

    fn empty_page(options: OffsetOptions, count: usize, limit: usize, last: usize) -> Self {
        Self {
            count,
            page: options.page,
            limit,
            last,
            offset: count.min(MAX_OFFSET),
            from: 0,
            to: 0,
            in_count: 0,
            previous: Some(last),
            next: None,
            options,
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn page(&self) -> usize {
        self.page
    }

    pub fn limit(&self) -> usize {
        self.limit
    }

    pub fn pages(&self) -> usize {
        self.last
    }

    pub fn last(&self) -> usize {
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

    /// Pagy calls this counter `in`.
    pub fn in_count(&self) -> usize {
        self.in_count
    }

    pub fn previous(&self) -> Option<usize> {
        self.previous
    }

    pub fn next(&self) -> Option<usize> {
        self.next
    }

    pub fn offset_pagination(&self) -> bool {
        true
    }

    pub fn calendar_pagination(&self) -> bool {
        false
    }

    pub fn is_empty_page(&self) -> bool {
        self.in_count == 0
    }

    /// The `(offset, limit)` pair to apply to a collection.
    pub fn offset_limit(&self) -> (usize, usize) {
        (self.offset, self.limit)
    }

    /// Slice a collection with this page's offset and limit.
    pub fn slice<'a, T>(&self, items: &'a [T]) -> &'a [T] {
        if self.in_count == 0 || self.offset >= items.len() {
            return &items[0..0];
        }
        let end = self.offset.saturating_add(self.limit).min(items.len());
        &items[self.offset..end]
    }

    pub fn records<T: Clone>(&self, items: &[T]) -> Vec<T> {
        self.slice(items).to_vec()
    }

    /// Legacy radius series kept for API compatibility.
    ///
    /// Keeps `radius` pages on each side of the current page, then adds first
    /// and last pages with gap markers.
    pub fn series(&self, radius: usize) -> Vec<PageSlot> {
        let last = self.last;
        if last <= 1 {
            return vec![PageSlot::Page(1)];
        }
        let left = self.page.saturating_sub(radius).max(2);
        let right = self.page.saturating_add(radius).min(last - 1);
        let mut slots = vec![PageSlot::Page(1)];
        if left > 2 {
            slots.push(PageSlot::Gap);
        }
        for page in left..=right {
            slots.push(PageSlot::Page(page));
        }
        if right + 1 < last {
            slots.push(PageSlot::Gap);
        }
        slots.push(PageSlot::Page(last));
        slots
    }

    /// Pagy 43 slot-based series around the current page.
    ///
    /// `slots` is the total number of slots. When `compact` is false and
    /// `slots >= 7`, the series shows first, last and gap markers.
    pub fn series_slots(&self, slots: usize, compact: bool) -> Vec<PageSlot> {
        if slots == 0 {
            return Vec::new();
        }
        let last = self.last;
        if slots >= last {
            return (1..=last).map(PageSlot::Page).collect();
        }
        let half = (slots - 1) / 2;
        let start = if self.page <= half {
            1
        } else if self.page > last - slots + half {
            last - slots + 1
        } else {
            self.page - half
        };
        let mut series: Vec<PageSlot> = (start..start + slots).map(PageSlot::Page).collect();
        if !compact && slots >= SERIES_SLOTS {
            series[0] = PageSlot::Page(1);
            if series[1] != PageSlot::Page(2) {
                series[1] = PageSlot::Gap;
            }
            if series[slots - 2] != PageSlot::Page(last - 1) {
                series[slots - 2] = PageSlot::Gap;
            }
            series[slots - 1] = PageSlot::Page(last);
        }
        series
    }

    pub fn series_from_options(&self) -> Vec<PageSlot> {
        self.series_slots(self.options.slots, self.options.compact)
    }

    /// Convert the legacy strict type into an offset paginator.
    pub fn from_legacy(pagy: &super::Pagy) -> Result<Self, PagyError> {
        Self::from_count(pagy.count(), pagy.page(), pagy.per_page())
    }
}
