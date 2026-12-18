//! A pure-Rust port of the Pagy pagination gem.
//!
//! The legacy [`Pagy`] type keeps its strict counters and page series. The
//! [`Offset`] family follows Pagy 43: options, empty/last/exception overflow,
//! countish and countless modes, request parameter resolution, URL and header
//! generation, keyset cursors and calendar units. There is no framework or
//! database coupling.

use std::fmt;

pub mod calendar;
pub mod counting;
pub mod keyset;
pub mod offset;
mod render;
pub mod request;
pub mod url;

#[cfg(test)]
mod parity_more_tests;
#[cfg(test)]
mod parity_offset_tests;

pub use calendar::{
    Calendar, CalendarDate, CalendarOrder, CalendarUnit, CalendarUnitKind, CalendarUnitOptions,
    WeekStart,
};
pub use counting::{
    parse_countish_param, parse_countless_param, resolve_countish_count, Countish, CountishParse,
    CountishResolution, Countless,
};
pub use keyset::{
    b64_decode, b64_encode, b64_urlsafe_decode, b64_urlsafe_encode, decode_page, encode_page,
    keyset_page, KeysetPage, KeysetPlan, KeysetValue, SortDirection,
};
pub use offset::{Offset, OffsetOptions, Overflow};
pub use request::{parse_query, percent_escape, ParamValue, Params, Request, RequestOptions};
pub use url::{
    DataHash, DataValue, Headers, PageSelector, UrlOptions, UrlsHash, DEFAULT_DATA_KEYS,
    DEFAULT_HEADERS_MAP,
};

/// Default page size used by Pagy.
pub const DEFAULT_LIMIT: usize = 20;
/// Default page parameter name.
pub const DEFAULT_PAGE_KEY: &str = "page";
/// Default limit parameter name.
pub const DEFAULT_LIMIT_KEY: &str = "limit";
/// Largest offset accepted by common SQL databases.
pub const MAX_OFFSET: usize = i64::MAX as usize;
/// Number of series slots in Pagy's default series.
pub const SERIES_SLOTS: usize = 7;
/// Placeholder token used in URL templates.
pub const PAGE_TOKEN: &str = "P ";
/// Root key enforced by the `jsonapi` option.
pub const JSONAPI_ROOT: &str = "page";

/// One item in a compact pagination series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageSlot {
    Page(usize),
    Gap,
}

/// Errors returned when pagination arguments are invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PagyError {
    ZeroPerPage,
    PageOverflow {
        page: usize,
        last_page: usize,
    },
    /// An option has a value outside its accepted range or shape.
    Option {
        option: String,
        description: String,
        value: String,
    },
    /// A page or calendar time is outside its valid range.
    Range {
        option: String,
        expected: String,
        got: String,
    },
    /// An internal consistency error, such as an unordered keyset.
    Internal(String),
}

impl PagyError {
    pub(crate) fn option(option: &str, description: &str, value: impl fmt::Display) -> Self {
        Self::Option {
            option: option.to_string(),
            description: description.to_string(),
            value: value.to_string(),
        }
    }

    pub(crate) fn range(option: &str, expected: impl Into<String>, got: impl fmt::Display) -> Self {
        Self::Range {
            option: option.to_string(),
            expected: expected.into(),
            got: got.to_string(),
        }
    }
}

impl fmt::Display for PagyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PagyError::ZeroPerPage => write!(f, "expected :limit >= 1; got 0"),
            PagyError::PageOverflow { page, last_page } => {
                write!(f, "expected :page in 1..{last_page}; got {page}")
            }
            PagyError::Option {
                option,
                description,
                value,
            } => write!(f, "expected :{option} {description}; got {value}"),
            PagyError::Range {
                option,
                expected,
                got,
            } => write!(f, "expected :{option} {expected}; got {got}"),
            PagyError::Internal(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for PagyError {}

/// Validated pagination state for a result count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pagy {
    count: usize,
    page: usize,
    per_page: usize,
}

impl Pagy {
    /// Create pagination for `count` rows.
    ///
    /// A zero page is treated as page 1. A page past the last page returns
    /// [`PagyError::PageOverflow`], matching Pagy's default overflow error.
    pub fn new(count: usize, page: usize, per_page: usize) -> Result<Self, PagyError> {
        if per_page == 0 {
            return Err(PagyError::ZeroPerPage);
        }
        let page = page.max(1);
        let last_page = if count == 0 {
            1
        } else {
            count.div_ceil(per_page)
        };
        if page > last_page {
            return Err(PagyError::PageOverflow { page, last_page });
        }
        Ok(Self {
            count,
            page,
            per_page,
        })
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn page(&self) -> usize {
        self.page
    }

    pub fn per_page(&self) -> usize {
        self.per_page
    }

    pub fn pages(&self) -> usize {
        self.last_page()
    }

    /// Pagy calls the number of rows on the current page `in`.
    pub fn in_count(&self) -> usize {
        self.page_items()
    }

    pub fn last_page(&self) -> usize {
        if self.count == 0 {
            1
        } else {
            self.count.div_ceil(self.per_page)
        }
    }

    pub fn offset(&self) -> usize {
        (self.page - 1).saturating_mul(self.per_page)
    }

    pub fn limit(&self) -> usize {
        self.per_page
    }

    pub fn page_items(&self) -> usize {
        self.count.saturating_sub(self.offset()).min(self.per_page)
    }

    pub fn records<T: Clone>(&self, items: &[T]) -> Vec<T> {
        self.to_offset().slice(items).to_vec()
    }

    /// One-based number of the first row on this page, or 0 when empty.
    pub fn from(&self) -> usize {
        if self.count == 0 || self.page_items() == 0 {
            0
        } else {
            self.offset() + 1
        }
    }

    /// One-based number of the last row on this page, or 0 when empty.
    pub fn to(&self) -> usize {
        if self.count == 0 || self.page_items() == 0 {
            0
        } else {
            self.offset() + self.page_items()
        }
    }

    pub fn next_page(&self) -> Option<usize> {
        (self.page < self.last_page()).then_some(self.page + 1)
    }

    pub fn prev_page(&self) -> Option<usize> {
        (self.page > 1).then_some(self.page - 1)
    }

    /// Build a compact series of page slots around the current page.
    ///
    /// The first and last pages are always present. A gap marker sits between
    /// non-adjacent page numbers. `radius` is the number of links kept on each
    /// side of the current page.
    pub fn series(&self, radius: usize) -> Vec<PageSlot> {
        let last = self.last_page();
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_for_first_middle_and_empty_pages() {
        let first = Pagy::new(25, 1, 10).unwrap();
        assert_eq!(first.last_page(), 3);
        assert_eq!(first.offset(), 0);
        assert_eq!(first.page_items(), 10);
        assert_eq!((first.from(), first.to()), (1, 10));
        assert_eq!(first.next_page(), Some(2));
        assert_eq!(first.prev_page(), None);

        let middle = Pagy::new(25, 2, 10).unwrap();
        assert_eq!(middle.offset(), 10);
        assert_eq!((middle.from(), middle.to()), (11, 20));
        assert_eq!(middle.prev_page(), Some(1));

        let last = Pagy::new(25, 3, 10).unwrap();
        assert_eq!(last.page_items(), 5);
        assert_eq!((last.from(), last.to()), (21, 25));
        assert_eq!(last.next_page(), None);

        let empty = Pagy::new(0, 1, 10).unwrap();
        assert_eq!(empty.last_page(), 1);
        assert_eq!((empty.from(), empty.to()), (0, 0));
        assert_eq!(empty.next_page(), None);
    }

    #[test]
    fn rejects_zero_per_page_and_overflow() {
        assert_eq!(Pagy::new(10, 1, 0), Err(PagyError::ZeroPerPage));
        assert_eq!(
            Pagy::new(10, 3, 10),
            Err(PagyError::PageOverflow {
                page: 3,
                last_page: 1
            })
        );
        assert_eq!(Pagy::new(10, 0, 10).unwrap().page(), 1);
    }

    #[test]
    fn series_hides_empty_gaps_at_the_edges() {
        let inner = Pagy::new(60, 3, 10).unwrap();
        assert_eq!(
            inner.series(1),
            vec![
                PageSlot::Page(1),
                PageSlot::Page(2),
                PageSlot::Page(3),
                PageSlot::Page(4),
                PageSlot::Gap,
                PageSlot::Page(6),
            ]
        );

        let first = Pagy::new(100, 1, 10).unwrap();
        assert_eq!(
            first.series(1),
            vec![
                PageSlot::Page(1),
                PageSlot::Page(2),
                PageSlot::Gap,
                PageSlot::Page(10),
            ]
        );
        assert_eq!(
            Pagy::new(5, 1, 10).unwrap().series(2),
            vec![PageSlot::Page(1)]
        );
    }

    #[test]
    fn series_with_wide_radius_lists_every_page() {
        let pagy = Pagy::new(40, 2, 10).unwrap();
        assert_eq!(
            pagy.series(5),
            vec![
                PageSlot::Page(1),
                PageSlot::Page(2),
                PageSlot::Page(3),
                PageSlot::Page(4),
            ]
        );
    }
}
