//! A focused port of the Pagy pagination gem.
//!
//! It calculates page metadata, offsets, counters, next/previous pages and a
//! compact page series. It does not render HTML or read request parameters.

use std::fmt;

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
    PageOverflow { page: usize, last_page: usize },
}

impl fmt::Display for PagyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PagyError::ZeroPerPage => write!(f, "per_page must be at least 1"),
            PagyError::PageOverflow { page, last_page } => {
                write!(f, "page {page} is past last page {last_page}")
            }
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
