//! Calendar pagination units with pure civil-date math.

use super::offset::Overflow;
use super::request::{build_nested_query, ParamValue, Params, Request};
use super::url::UrlOptions;
use super::{PageSlot, PagyError, DEFAULT_PAGE_KEY, SERIES_SLOTS};

const SECS_PER_DAY: i64 = 86_400;

/// Calendar page order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarOrder {
    #[default]
    Asc,
    Desc,
}

/// First weekday used by week units and week formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WeekStart {
    #[default]
    Monday,
    Sunday,
}

/// Proleptic Gregorian civil date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl CalendarDate {
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        if !(1..=12).contains(&month) {
            return None;
        }
        let max_day = days_in_month(year, month as u8);
        if day == 0 || day > u32::from(max_day) {
            return None;
        }
        Some(Self {
            year,
            month: month as u8,
            day: day as u8,
        })
    }

    pub fn from_days(days: i64) -> Self {
        let (year, month, day) = civil_from_days(days);
        Self {
            year,
            month: month as u8,
            day: day as u8,
        }
    }

    pub fn to_days(self) -> i64 {
        days_from_civil(self.year, u32::from(self.month), u32::from(self.day))
    }

    pub fn weekday_monday(self) -> u8 {
        weekday_monday(self.to_days()) as u8
    }
}

/// Calendar unit duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CalendarUnitKind {
    Year,
    Quarter,
    Month,
    Week,
    Day,
}

impl CalendarUnitKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Year => "year",
            Self::Quarter => "quarter",
            Self::Month => "month",
            Self::Week => "week",
            Self::Day => "day",
        }
    }

    fn default_slots(self) -> usize {
        match self {
            Self::Year => 10,
            Self::Quarter => 4,
            Self::Month => 12,
            Self::Week => SERIES_SLOTS,
            Self::Day => 31,
        }
    }

    fn default_compact(self) -> bool {
        !matches!(self, Self::Week)
    }

    fn default_format(self) -> &'static str {
        match self {
            Self::Year => "%Y",
            Self::Quarter => "Q%q",
            Self::Month => "%b",
            Self::Week => "%Y-%W",
            Self::Day => "%d",
        }
    }
}

/// Options for one calendar unit.
#[derive(Debug, Clone, PartialEq)]
pub struct CalendarUnitOptions {
    /// Inclusive period bounds as Unix seconds in UTC.
    pub period: (i64, i64),
    pub page: usize,
    pub order: CalendarOrder,
    pub slots: Option<usize>,
    pub compact: Option<bool>,
    pub format: Option<String>,
    pub week_start: WeekStart,
    /// Offset added to local time, in seconds (for example -18000 for UTC-5).
    pub utc_offset_secs: i32,
    pub raise_range_error: bool,
    pub overflow: Overflow,
    pub request: Option<Request>,
    pub page_key: Option<String>,
}

impl CalendarUnitOptions {
    pub fn new(start: i64, end: i64) -> Self {
        Self {
            period: (start, end),
            page: 1,
            order: CalendarOrder::Asc,
            slots: None,
            compact: None,
            format: None,
            week_start: WeekStart::Monday,
            utc_offset_secs: 0,
            raise_range_error: false,
            overflow: Overflow::EmptyPage,
            request: None,
            page_key: None,
        }
    }

    pub fn with_page(mut self, page: usize) -> Self {
        self.page = page;
        self
    }

    pub fn with_order(mut self, order: CalendarOrder) -> Self {
        self.order = order;
        self
    }

    pub fn with_slots(mut self, slots: usize) -> Self {
        self.slots = Some(slots);
        self
    }

    pub fn with_compact(mut self, compact: bool) -> Self {
        self.compact = Some(compact);
        self
    }

    pub fn with_format(mut self, format: &str) -> Self {
        self.format = Some(format.to_string());
        self
    }

    pub fn with_week_start(mut self, week_start: WeekStart) -> Self {
        self.week_start = week_start;
        self
    }

    pub fn with_utc_offset(mut self, seconds: i32) -> Self {
        self.utc_offset_secs = seconds;
        self
    }

    pub fn with_raise_range_error(mut self, raise: bool) -> Self {
        self.raise_range_error = raise;
        self
    }

    pub fn with_overflow(mut self, overflow: Overflow) -> Self {
        self.overflow = overflow;
        self
    }

    pub fn with_request(mut self, request: Request) -> Self {
        self.request = Some(request);
        self
    }
}

enum Bounds {
    Day {
        initial_day: i64,
        final_day: i64,
    },
    Week {
        initial_day: i64,
        final_day: i64,
    },
    Month {
        initial_index: i64,
        final_index: i64,
    },
    Quarter {
        initial_index: i64,
        final_index: i64,
    },
    Year {
        initial_year: i32,
        final_year: i32,
    },
}

impl Bounds {
    fn last(&self) -> usize {
        match self {
            Self::Day {
                initial_day,
                final_day,
            } => (final_day - initial_day).max(1) as usize,
            Self::Week {
                initial_day,
                final_day,
            } => ((final_day - initial_day) / 7).max(1) as usize,
            Self::Month {
                initial_index,
                final_index,
            } => (final_index - initial_index).max(1) as usize,
            Self::Quarter {
                initial_index,
                final_index,
            } => (final_index - initial_index).max(1) as usize,
            Self::Year {
                initial_year,
                final_year,
            } => (final_year - initial_year).max(1) as usize,
        }
    }

    fn initial_day(&self) -> i64 {
        match self {
            Self::Day { initial_day, .. } | Self::Week { initial_day, .. } => *initial_day,
            Self::Month { initial_index, .. } => month_first_day(*initial_index),
            Self::Quarter { initial_index, .. } => quarter_first_day(*initial_index),
            Self::Year { initial_year, .. } => days_from_civil(*initial_year, 1, 1),
        }
    }

    fn final_day(&self) -> i64 {
        match self {
            Self::Day { final_day, .. } | Self::Week { final_day, .. } => *final_day,
            Self::Month { final_index, .. } => month_first_day(*final_index),
            Self::Quarter { final_index, .. } => quarter_first_day(*final_index),
            Self::Year { final_year, .. } => days_from_civil(*final_year, 1, 1),
        }
    }

    fn unit_days(&self, offset: usize) -> (i64, i64) {
        let offset = offset as i64;
        match self {
            Self::Day { initial_day, .. } => {
                let from = initial_day + offset;
                (from, from + 1)
            }
            Self::Week { initial_day, .. } => {
                let from = initial_day + offset * 7;
                (from, from + 7)
            }
            Self::Month { initial_index, .. } => {
                let from = month_first_day(initial_index + offset);
                (from, month_first_day(initial_index + offset + 1))
            }
            Self::Quarter { initial_index, .. } => {
                let from = quarter_first_day(initial_index + offset);
                (from, quarter_first_day(initial_index + offset + 1))
            }
            Self::Year { initial_year, .. } => {
                let year = *initial_year + offset as i32;
                (days_from_civil(year, 1, 1), days_from_civil(year + 1, 1, 1))
            }
        }
    }

    fn page_offset(&self, local_day: i64, week_start: WeekStart) -> i64 {
        match self {
            Self::Day { initial_day, .. } => local_day - initial_day,
            Self::Week { initial_day, .. } => {
                (week_start_day(local_day, week_start) - initial_day) / 7
            }
            Self::Month { initial_index, .. } => month_index_of_day(local_day) - initial_index,
            Self::Quarter { initial_index, .. } => quarter_index_of_day(local_day) - initial_index,
            Self::Year { initial_year, .. } => {
                i64::from(CivilTime::from_local_seconds(local_day * SECS_PER_DAY).year)
                    - i64::from(*initial_year)
            }
        }
    }
}

/// One calendar pagination unit.
#[derive(Debug, Clone, PartialEq)]
pub struct CalendarUnit {
    pub kind: CalendarUnitKind,
    pub page: usize,
    pub last: usize,
    pub from: i64,
    pub to: i64,
    pub initial: i64,
    pub final_ts: i64,
    pub in_count: Option<usize>,
    pub previous: Option<usize>,
    pub next: Option<usize>,
    pub order: CalendarOrder,
    pub options: CalendarUnitOptions,
}

impl CalendarUnit {
    pub fn new(kind: CalendarUnitKind, options: CalendarUnitOptions) -> Result<Self, PagyError> {
        if options.page == 0 {
            return Err(PagyError::option("page", ">= 1", 0));
        }
        if options.period.0 > options.period.1 {
            return Err(PagyError::option(
                "period",
                "to be an Array of min and max TimeWithZone instances",
                format!("({}, {})", options.period.0, options.period.1),
            ));
        }
        let offset = i64::from(options.utc_offset_secs);
        let start_local = options.period.0 + offset;
        let end_local = options.period.1 + offset;
        let start_day = start_local.div_euclid(SECS_PER_DAY);
        let end_day = end_local.div_euclid(SECS_PER_DAY);
        let bounds = match kind {
            CalendarUnitKind::Day => Bounds::Day {
                initial_day: start_day,
                final_day: end_day + 1,
            },
            CalendarUnitKind::Week => Bounds::Week {
                initial_day: week_start_day(start_day, options.week_start),
                final_day: week_start_day(end_day, options.week_start) + 7,
            },
            CalendarUnitKind::Month => Bounds::Month {
                initial_index: month_index_of_day(start_day),
                final_index: month_index_of_day(end_day) + 1,
            },
            CalendarUnitKind::Quarter => Bounds::Quarter {
                initial_index: quarter_index_of_day(start_day),
                final_index: quarter_index_of_day(end_day) + 1,
            },
            CalendarUnitKind::Year => Bounds::Year {
                initial_year: CivilTime::from_local_seconds(start_local).year,
                final_year: CivilTime::from_local_seconds(end_local).year + 1,
            },
        };
        let last = bounds.last();
        let initial = bounds.initial_day() * SECS_PER_DAY - offset;
        let final_ts = bounds.final_day() * SECS_PER_DAY - offset;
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
                Overflow::LastPage => {
                    let mut options = options;
                    options.page = last;
                    return Self::build(
                        kind, options, bounds, initial, final_ts, offset, last, last,
                    );
                }
                Overflow::EmptyPage => {
                    let edge = if options.order == CalendarOrder::Asc {
                        final_ts
                    } else {
                        initial
                    };
                    return Ok(Self {
                        kind,
                        page: requested_page,
                        last,
                        from: edge,
                        to: edge,
                        initial,
                        final_ts,
                        in_count: Some(0),
                        previous: Some(last),
                        next: None,
                        order: options.order,
                        options,
                    });
                }
                Overflow::Exception => unreachable!("handled above"),
            }
        }
        Self::build(
            kind,
            options,
            bounds,
            initial,
            final_ts,
            offset,
            last,
            requested_page,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        kind: CalendarUnitKind,
        options: CalendarUnitOptions,
        bounds: Bounds,
        initial: i64,
        final_ts: i64,
        offset: i64,
        last: usize,
        page: usize,
    ) -> Result<Self, PagyError> {
        let order = options.order;
        let offset_units = time_offset_for(order, last, page);
        let (from_day, to_day) = bounds.unit_days(offset_units);
        let from = from_day * SECS_PER_DAY - offset;
        let to = to_day * SECS_PER_DAY - offset;
        let previous = (page > 1).then_some(page - 1);
        let next = (page < last).then_some(page + 1);
        Ok(Self {
            kind,
            page,
            last,
            from,
            to,
            initial,
            final_ts,
            in_count: None,
            previous,
            next,
            order,
            options,
        })
    }

    pub fn year(options: CalendarUnitOptions) -> Result<Self, PagyError> {
        Self::new(CalendarUnitKind::Year, options)
    }

    pub fn quarter(options: CalendarUnitOptions) -> Result<Self, PagyError> {
        Self::new(CalendarUnitKind::Quarter, options)
    }

    pub fn month(options: CalendarUnitOptions) -> Result<Self, PagyError> {
        Self::new(CalendarUnitKind::Month, options)
    }

    pub fn week(options: CalendarUnitOptions) -> Result<Self, PagyError> {
        Self::new(CalendarUnitKind::Week, options)
    }

    pub fn day(options: CalendarUnitOptions) -> Result<Self, PagyError> {
        Self::new(CalendarUnitKind::Day, options)
    }

    pub fn kind(&self) -> CalendarUnitKind {
        self.kind
    }

    pub fn page(&self) -> usize {
        self.page
    }

    pub fn last(&self) -> usize {
        self.last
    }

    pub fn pages(&self) -> usize {
        self.last
    }

    pub fn from(&self) -> i64 {
        self.from
    }

    pub fn to(&self) -> i64 {
        self.to
    }

    pub fn initial(&self) -> i64 {
        self.initial
    }

    pub fn final_time(&self) -> i64 {
        self.final_ts
    }

    pub fn previous(&self) -> Option<usize> {
        self.previous
    }

    pub fn next(&self) -> Option<usize> {
        self.next
    }

    pub fn order(&self) -> CalendarOrder {
        self.order
    }

    pub fn in_count(&self) -> Option<usize> {
        self.in_count
    }

    pub fn calendar_pagination(&self) -> bool {
        true
    }

    /// Return the page containing `time`, optionally fitting out-of-range times.
    pub fn page_at(&self, time: i64, fit_time: bool) -> Result<usize, PagyError> {
        let mut time = time;
        if time < self.initial || time >= self.final_ts {
            if !fit_time {
                let offset = i64::from(self.options.utc_offset_secs);
                let expected = format!(
                    "in {}...{}",
                    format_iso(self.initial, offset),
                    format_iso(self.final_ts, offset)
                );
                return Err(PagyError::range("time", expected, format_iso(time, offset)));
            }
            time = if time < self.initial {
                self.initial
            } else {
                self.final_ts - 1
            };
        }
        let offset_secs = i64::from(self.options.utc_offset_secs);
        let local_day = (time + offset_secs).div_euclid(SECS_PER_DAY);
        let bounds = self.bounds();
        let page_offset = bounds.page_offset(local_day, self.options.week_start);
        let page = match self.order {
            CalendarOrder::Asc => page_offset + 1,
            CalendarOrder::Desc => self.last as i64 - page_offset,
        };
        if page < 1 || page > self.last as i64 {
            return Err(PagyError::range(
                "time",
                format!("in 1..{}", self.last),
                time,
            ));
        }
        Ok(page as usize)
    }

    fn bounds(&self) -> Bounds {
        let offset = i64::from(self.options.utc_offset_secs);
        let initial_day = (self.initial + offset).div_euclid(SECS_PER_DAY);
        let final_day = (self.final_ts + offset).div_euclid(SECS_PER_DAY);
        match self.kind {
            CalendarUnitKind::Day => Bounds::Day {
                initial_day,
                final_day,
            },
            CalendarUnitKind::Week => Bounds::Week {
                initial_day,
                final_day,
            },
            CalendarUnitKind::Month => Bounds::Month {
                initial_index: month_index_of_day(initial_day),
                final_index: month_index_of_day(final_day),
            },
            CalendarUnitKind::Quarter => Bounds::Quarter {
                initial_index: quarter_index_of_day(initial_day),
                final_index: quarter_index_of_day(final_day),
            },
            CalendarUnitKind::Year => Bounds::Year {
                initial_year: CivilTime::from_local_seconds(initial_day * SECS_PER_DAY).year,
                final_year: CivilTime::from_local_seconds(final_day * SECS_PER_DAY).year,
            },
        }
    }

    fn starting_time_for(&self, page: usize) -> i64 {
        let offset_units = time_offset_for(self.order, self.last, page.max(1));
        let offset = i64::from(self.options.utc_offset_secs);
        let (from_day, _) = self.bounds().unit_days(offset_units);
        from_day * SECS_PER_DAY - offset
    }

    /// Format a timestamp using the unit's format (or an override).
    pub fn localize(&self, time: i64, format: Option<&str>) -> String {
        let format = format
            .or(self.options.format.as_deref())
            .unwrap_or_else(|| self.kind.default_format());
        format_time(time, i64::from(self.options.utc_offset_secs), format)
    }

    /// Label for a page number.
    pub fn page_label(&self, page: usize) -> String {
        let time = self.starting_time_for(page);
        self.localize(time, None)
    }

    /// The period clipped to the page and the configured period.
    pub fn active_period(&self) -> (i64, i64) {
        let start = self.options.period.0.max(self.from);
        let end = (self.to - 1).min(self.options.period.1);
        (start, end)
    }

    /// Pagy calls this `time_offset_for`.
    pub fn time_offset_for(&self, page: usize) -> usize {
        time_offset_for(self.order, self.last, page)
    }

    pub fn series_slots(&self, slots: usize, compact: bool) -> Vec<PageSlot> {
        slot_series(self.page, self.last, slots, compact)
    }

    pub fn series_from_options(&self) -> Vec<PageSlot> {
        let slots = self
            .options
            .slots
            .unwrap_or_else(|| self.kind.default_slots());
        let compact = self
            .options
            .compact
            .unwrap_or_else(|| self.kind.default_compact());
        self.series_slots(slots, compact)
    }

    pub fn showtime(&self) -> i64 {
        self.from
    }

    pub fn request(&self) -> Option<&Request> {
        self.options.request.as_ref()
    }
}

/// A set of nested calendar units, ordered from longest to shortest.
#[derive(Debug, Clone, PartialEq)]
pub struct Calendar {
    pub units: Vec<(CalendarUnitKind, CalendarUnit)>,
    pub page_key: String,
}

impl Calendar {
    /// Build selected units in canonical order, nesting each period in the
    /// active period of the previous unit.
    pub fn new(
        selected: &[CalendarUnitKind],
        options: CalendarUnitOptions,
    ) -> Result<Self, PagyError> {
        let page_key = options
            .page_key
            .clone()
            .unwrap_or_else(|| DEFAULT_PAGE_KEY.to_string());
        let order = [
            CalendarUnitKind::Year,
            CalendarUnitKind::Quarter,
            CalendarUnitKind::Month,
            CalendarUnitKind::Week,
            CalendarUnitKind::Day,
        ];
        let request = options.request.clone();
        let mut period = options.period;
        let mut units = Vec::new();
        for kind in order {
            if !selected.contains(&kind) {
                continue;
            }
            let unit_page_key = format!("{}_{}", kind.as_str(), page_key);
            let page = match &request {
                Some(request) if request.resolve_page_raw_for(&unit_page_key).is_some() => {
                    request.resolve_page_for(&unit_page_key)
                }
                _ => 1,
            };
            let mut unit_options = options.clone();
            unit_options.period = period;
            unit_options.page = page;
            unit_options.page_key = Some(unit_page_key);
            let unit = CalendarUnit::new(kind, unit_options)?;
            period = unit.active_period();
            units.push((kind, unit));
        }
        if units.is_empty() {
            return Err(PagyError::Internal("calendar units cannot be empty".into()));
        }
        Ok(Self { units, page_key })
    }

    pub fn unit(&self, kind: CalendarUnitKind) -> Option<&CalendarUnit> {
        self.units
            .iter()
            .find(|(unit_kind, _)| *unit_kind == kind)
            .map(|(_, unit)| unit)
    }

    pub fn showtime(&self) -> Option<i64> {
        self.units.last().map(|(_, unit)| unit.from)
    }

    pub fn from(&self) -> Option<i64> {
        self.units.last().map(|(_, unit)| unit.from)
    }

    pub fn to(&self) -> Option<i64> {
        self.units.last().map(|(_, unit)| unit.to)
    }

    /// Build a URL selecting the pages at `time`.
    pub fn url_at(&self, time: i64, options: &UrlOptions) -> Result<String, PagyError> {
        self.url_at_with(time, false, options)
    }

    pub fn url_at_with(
        &self,
        time: i64,
        fit_time: bool,
        options: &UrlOptions,
    ) -> Result<String, PagyError> {
        let mut pages = Vec::with_capacity(self.units.len());
        for (kind, unit) in &self.units {
            let key = format!("{}_{}", kind.as_str(), self.page_key);
            pages.push((key, unit.page_at(time, fit_time)?));
        }
        let request = self
            .units
            .last()
            .and_then(|(_, unit)| unit.options.request.clone())
            .unwrap_or_else(|| Request::new("", "", Params::new()));
        let mut params = request.params.clone();
        let offset_key = request.page_key.clone();
        if let Some(root_key) = &request.root_key {
            if let Some(ParamValue::Map(map)) = params.get_mut(root_key) {
                map.remove(&offset_key);
            }
        } else {
            params.remove(&offset_key);
        }
        for (key, page) in pages {
            params.insert(key, ParamValue::String(page.to_string()));
        }
        let absolute = options.absolute;
        let path = options.path.clone().unwrap_or_else(|| request.path.clone());
        let query = build_nested_query(&params);
        let query = if query.is_empty() {
            String::new()
        } else {
            format!("?{query}")
        };
        let fragment = match options.fragment.as_deref() {
            Some(fragment) if !fragment.is_empty() => {
                if fragment.starts_with('#') {
                    fragment.to_string()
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
        Ok(format!("{base}{path}{query}{fragment}"))
    }
}

fn time_offset_for(order: CalendarOrder, last: usize, page: usize) -> usize {
    match order {
        CalendarOrder::Asc => page.saturating_sub(1),
        CalendarOrder::Desc => last.saturating_sub(page),
    }
}

pub(crate) fn slot_series(page: usize, last: usize, slots: usize, compact: bool) -> Vec<PageSlot> {
    if slots == 0 {
        return Vec::new();
    }
    if slots >= last {
        return (1..=last).map(PageSlot::Page).collect();
    }
    let half = (slots - 1) / 2;
    let start = if page <= half {
        1
    } else if page > last - slots + half {
        last - slots + 1
    } else {
        page - half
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

pub(crate) fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

pub(crate) fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let year = i64::from(year) - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let month = i64::from(month);
    let shifted = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * shifted + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub(crate) fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = year + i64::from(month <= 2);
    (year as i32, month as u32, day as u32)
}

fn weekday_monday(days: i64) -> i64 {
    (days + 3).rem_euclid(7)
}

fn week_start_day(days: i64, week_start: WeekStart) -> i64 {
    let offset = match week_start {
        WeekStart::Monday => weekday_monday(days),
        WeekStart::Sunday => (weekday_monday(days) + 1).rem_euclid(7),
    };
    days - offset
}

fn month_index(year: i32, month: u32) -> i64 {
    i64::from(year) * 12 + i64::from(month) - 1
}

fn month_index_of_day(days: i64) -> i64 {
    let (year, month, _) = civil_from_days(days);
    month_index(year, month)
}

fn month_first_day(index: i64) -> i64 {
    let year = index.div_euclid(12) as i32;
    let month = index.rem_euclid(12) as u32 + 1;
    days_from_civil(year, month, 1)
}

fn quarter_index(year: i32, month: u32) -> i64 {
    i64::from(year) * 4 + i64::from((month - 1) / 3)
}

fn quarter_index_of_day(days: i64) -> i64 {
    let (year, month, _) = civil_from_days(days);
    quarter_index(year, month)
}

fn quarter_first_day(index: i64) -> i64 {
    let year = index.div_euclid(4) as i32;
    let quarter = index.rem_euclid(4) as u32;
    days_from_civil(year, quarter * 3 + 1, 1)
}

struct CivilTime {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    day_of_year: u32,
}

impl CivilTime {
    fn from_local_seconds(seconds: i64) -> Self {
        let days = seconds.div_euclid(SECS_PER_DAY);
        let secs = seconds.rem_euclid(SECS_PER_DAY);
        let (year, month, day) = civil_from_days(days);
        let jan1 = days_from_civil(year, 1, 1);
        Self {
            year,
            month,
            day,
            hour: (secs / 3600) as u32,
            minute: ((secs % 3600) / 60) as u32,
            second: (secs % 60) as u32,
            day_of_year: (days - jan1 + 1) as u32,
        }
    }
}

fn month_short(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "",
    }
}

fn month_long(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "",
    }
}

pub(crate) fn format_time(timestamp: i64, utc_offset: i64, format: &str) -> String {
    let local = timestamp + utc_offset;
    let civil = CivilTime::from_local_seconds(local);
    let mut out = String::new();
    let mut chars = format.chars();
    while let Some(ch) = chars.next() {
        if ch != '%' {
            out.push(ch);
            continue;
        }
        let Some(token) = chars.next() else {
            out.push('%');
            break;
        };
        match token {
            'Y' => out.push_str(&format!("{:04}", civil.year)),
            'y' => out.push_str(&format!("{:02}", civil.year.rem_euclid(100))),
            'm' => out.push_str(&format!("{:02}", civil.month)),
            'd' => out.push_str(&format!("{:02}", civil.day)),
            'e' => out.push_str(&format!("{:2}", civil.day)),
            'b' | 'h' => out.push_str(month_short(civil.month)),
            'B' => out.push_str(month_long(civil.month)),
            'q' => out.push_str(&format!("{}", (civil.month - 1) / 3 + 1)),
            'W' => {
                let jan1 = days_from_civil(civil.year, 1, 1);
                let yday0 = (civil.day_of_year - 1) as i64;
                let wd = weekday_monday(jan1 + yday0);
                let week = (yday0 + 7 - wd) / 7;
                out.push_str(&format!("{week:02}"));
            }
            'U' => {
                let jan1 = days_from_civil(civil.year, 1, 1);
                let yday0 = (civil.day_of_year - 1) as i64;
                let wd = (weekday_monday(jan1 + yday0) + 1).rem_euclid(7);
                let week = (yday0 + 7 - wd) / 7;
                out.push_str(&format!("{week:02}"));
            }
            'j' => out.push_str(&format!("{:03}", civil.day_of_year)),
            'H' => out.push_str(&format!("{:02}", civil.hour)),
            'M' => out.push_str(&format!("{:02}", civil.minute)),
            'S' => out.push_str(&format!("{:02}", civil.second)),
            's' => out.push_str(&timestamp.to_string()),
            '%' => out.push('%'),
            other => {
                out.push('%');
                out.push(other);
            }
        }
    }
    out
}

fn offset_suffix(utc_offset: i64) -> String {
    let sign = if utc_offset < 0 { '-' } else { '+' };
    let absolute = utc_offset.abs();
    let hours = absolute / 3600;
    let minutes = (absolute % 3600) / 60;
    format!("{sign}{hours:02}{minutes:02}")
}

pub(crate) fn format_iso(timestamp: i64, utc_offset: i64) -> String {
    let local = timestamp + utc_offset;
    let civil = CivilTime::from_local_seconds(local);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} {}",
        civil.year,
        civil.month,
        civil.day,
        civil.hour,
        civil.minute,
        civil.second,
        offset_suffix(utc_offset)
    )
}
