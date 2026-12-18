//! HTML helpers and data hashes for offset-family paginators.

use super::counting::{Countish, Countless};
use super::offset::Offset;
use super::url::{DataHash, DataValue, PageSelector, UrlOptions, DEFAULT_DATA_KEYS};
use super::{PageSlot, Pagy, PagyError};
use crate::html::escape_attr;

struct DataParts<'a> {
    count: Option<usize>,
    page: usize,
    limit: Option<usize>,
    last: Option<usize>,
    in_count: Option<usize>,
    from: Option<usize>,
    to: Option<usize>,
    previous: Option<usize>,
    next: Option<usize>,
    calendar: bool,
    series: String,
    options: String,
    keys: Option<&'a [&'a str]>,
}

fn build_data_hash(
    parts: &DataParts<'_>,
    template: &str,
    urls: &super::url::UrlsHash,
    current_url: &str,
) -> Result<DataHash, PagyError> {
    let keys = parts.keys.unwrap_or(DEFAULT_DATA_KEYS);
    let mut data = DataHash::default();
    for &key in keys {
        let text = match key {
            "url_template" => Some(template.to_string()),
            "first_url" => Some(urls.first.clone()),
            "previous_url" => urls.previous.clone(),
            "current_url" | "page_url" => Some(current_url.to_string()),
            "next_url" => urls.next.clone(),
            "last_url" => urls.last.clone(),
            _ => None,
        };
        if let Some(text) = text {
            data.push(key, DataValue::Text(text));
            continue;
        }
        let number = match key {
            "count" if !parts.calendar => parts.count,
            "page" => Some(parts.page),
            "limit" if !parts.calendar => parts.limit,
            "last" => parts.last,
            "in" => parts.in_count,
            "from" => parts.from,
            "to" => parts.to,
            "previous" => parts.previous,
            "next" => parts.next,
            _ => None,
        };
        if let Some(number) = number {
            data.push(key, DataValue::Number(number));
            continue;
        }
        match key {
            "options" => data.push(key, DataValue::Text(parts.options.clone())),
            "series" => data.push(key, DataValue::Text(parts.series.clone())),
            "count" | "limit" if parts.calendar => {}
            "previous_url" | "next_url" | "last_url" | "previous" | "next" | "last" | "count"
            | "limit" => {}
            "url_template" | "first_url" | "current_url" | "page_url" | "in" | "from" | "to"
            | "page" => {}
            other => {
                return Err(PagyError::option(
                    "data_keys",
                    "to contain known keys/methods",
                    other,
                ));
            }
        }
    }
    Ok(data)
}

pub(crate) struct InfoTag<'a> {
    pub count: Option<usize>,
    pub page: usize,
    pub last: Option<usize>,
    pub in_count: usize,
    pub from: usize,
    pub to: usize,
    pub id: Option<&'a str>,
    pub item_name: Option<&'a str>,
}

pub(crate) fn info_tag_html(info: InfoTag<'_>) -> String {
    let default_name = |count: usize| {
        if count == 1 {
            "item".to_string()
        } else {
            "items".to_string()
        }
    };
    let message = match info.count {
        None => format!("Page {} of {}", info.page, info.last.unwrap_or_default()),
        Some(0) => format!(
            "No {} found",
            info.item_name
                .map(str::to_string)
                .unwrap_or_else(|| default_name(0))
        ),
        Some(count) if info.in_count == count => format!(
            "Displaying {count} {}",
            info.item_name
                .map(str::to_string)
                .unwrap_or_else(|| default_name(count))
        ),
        Some(count) => format!(
            "Displaying {} {}-{} of {count} in total",
            info.item_name
                .map(str::to_string)
                .unwrap_or_else(|| default_name(count)),
            info.from,
            info.to
        ),
    };
    let id = info
        .id
        .map(|id| format!(" id=\"{id}\""))
        .unwrap_or_default();
    format!("<span{id} class=\"pagy info\">{message}</span>")
}

fn previous_disabled() -> String {
    "<a role=\"link\" aria-disabled=\"true\" aria-label=\"Previous\">&lt;</a>".to_string()
}

fn next_disabled() -> String {
    "<a role=\"link\" aria-disabled=\"true\" aria-label=\"Next\">&gt;</a>".to_string()
}

fn anchor(href: &str, text: &str, rel: Option<&str>) -> String {
    let rel = rel.map(|rel| format!(" rel=\"{rel}\"")).unwrap_or_default();
    format!("<a href=\"{}\"{rel}>{text}</a>", escape_attr(href))
}

fn series_nav_html(
    page: usize,
    last: Option<usize>,
    previous: Option<usize>,
    next: Option<usize>,
    slots: &[PageSlot],
    compose: impl Fn(usize) -> String,
) -> String {
    let mut html = match previous {
        Some(previous) => anchor(&compose(previous), "&lt;", Some("prev")),
        None => previous_disabled(),
    };
    for slot in slots {
        match slot {
            PageSlot::Page(number) if *number == page => html.push_str(&format!(
                "<a role=\"link\" aria-disabled=\"true\" aria-current=\"page\">{number}</a>"
            )),
            PageSlot::Page(number) => {
                let rel = if Some(*number) == previous {
                    Some("prev")
                } else if Some(*number) == next {
                    Some("next")
                } else {
                    None
                };
                html.push_str(&anchor(&compose(*number), &number.to_string(), rel));
            }
            PageSlot::Gap => {
                html.push_str("<a role=\"separator\" aria-disabled=\"true\">&hellip;</a>")
            }
        }
    }
    html.push_str(&match next {
        Some(next) => anchor(&compose(next), "&gt;", Some("next")),
        None => next_disabled(),
    });
    let _ = last;
    html
}

impl Offset {
    pub fn info_tag(&self, id: Option<&str>, item_name: Option<&str>) -> String {
        info_tag_html(InfoTag {
            count: Some(self.count),
            page: self.page,
            last: Some(self.last),
            in_count: self.in_count,
            from: self.from,
            to: self.to,
            id,
            item_name,
        })
    }

    pub fn previous_tag(&self, opts: &UrlOptions) -> String {
        match self.previous {
            Some(_) => {
                let href = self
                    .page_url(PageSelector::Previous, opts)
                    .unwrap_or_default();
                format!(
                    "<a href=\"{}\" rel=\"prev\" aria-label=\"Previous\">&lt;</a>",
                    escape_attr(&href)
                )
            }
            None => previous_disabled(),
        }
    }

    pub fn next_tag(&self, opts: &UrlOptions) -> String {
        match self.next {
            Some(_) => {
                let href = self.page_url(PageSelector::Next, opts).unwrap_or_default();
                format!(
                    "<a href=\"{}\" rel=\"next\" aria-label=\"Next\">&gt;</a>",
                    escape_attr(&href)
                )
            }
            None => next_disabled(),
        }
    }

    pub fn series_nav(&self, opts: &UrlOptions) -> String {
        let slots = self.series_from_options();
        let html = series_nav_html(
            self.page,
            Some(self.last),
            self.previous,
            self.next,
            &slots,
            |page| self.compose_page_url(Some(page), opts),
        );
        let label = if self.last == 1 { "Page" } else { "Pages" };
        format!("<nav class=\"pagy series-nav\" aria-label=\"{label}\">{html}</nav>")
    }

    pub fn data_hash(
        &self,
        data_keys: Option<&[&str]>,
        opts: &UrlOptions,
    ) -> Result<DataHash, PagyError> {
        let urls = self.urls_hash_with(opts);
        let template = self.compose_page_template(opts);
        let current = self.compose_page_url(Some(self.page), opts);
        let parts = DataParts {
            count: Some(self.count),
            page: self.page,
            limit: Some(self.limit),
            last: Some(self.last),
            in_count: Some(self.in_count),
            from: Some(self.from),
            to: Some(self.to),
            previous: self.previous,
            next: self.next,
            calendar: self.options.calendar,
            series: format!("{:?}", self.series_from_options()),
            options: format!("{:?}", self.options),
            keys: data_keys,
        };
        build_data_hash(&parts, &template, &urls, &current)
    }
}

impl Countish {
    pub fn info_tag(&self, id: Option<&str>, item_name: Option<&str>) -> String {
        info_tag_html(InfoTag {
            count: Some(self.offset.count),
            page: self.offset.page,
            last: Some(self.offset.last),
            in_count: self.offset.in_count,
            from: self.offset.from,
            to: self.offset.to,
            id,
            item_name,
        })
    }

    pub fn previous_tag(&self, opts: &UrlOptions) -> String {
        match self.offset.previous {
            Some(_) => {
                let href = self
                    .page_url(PageSelector::Previous, opts)
                    .unwrap_or_default();
                format!(
                    "<a href=\"{}\" rel=\"prev\" aria-label=\"Previous\">&lt;</a>",
                    escape_attr(&href)
                )
            }
            None => previous_disabled(),
        }
    }

    pub fn next_tag(&self, opts: &UrlOptions) -> String {
        match self.offset.next {
            Some(_) => {
                let href = self.page_url(PageSelector::Next, opts).unwrap_or_default();
                format!(
                    "<a href=\"{}\" rel=\"next\" aria-label=\"Next\">&gt;</a>",
                    escape_attr(&href)
                )
            }
            None => next_disabled(),
        }
    }

    pub fn series_nav(&self, opts: &UrlOptions) -> String {
        let slots = self.offset.series_from_options();
        let html = series_nav_html(
            self.offset.page,
            Some(self.offset.last),
            self.offset.previous,
            self.offset.next,
            &slots,
            |page| self.compose_page_url(Some(page), opts),
        );
        let label = if self.offset.last == 1 {
            "Page"
        } else {
            "Pages"
        };
        format!("<nav class=\"pagy series-nav\" aria-label=\"{label}\">{html}</nav>")
    }

    pub fn data_hash(
        &self,
        data_keys: Option<&[&str]>,
        opts: &UrlOptions,
    ) -> Result<DataHash, PagyError> {
        let urls = self.urls_hash_with(opts);
        let template = self.compose_page_template(opts);
        let current = self.compose_page_url(Some(self.offset.page), opts);
        let parts = DataParts {
            count: Some(self.offset.count),
            page: self.offset.page,
            limit: Some(self.offset.limit),
            last: Some(self.offset.last),
            in_count: Some(self.offset.in_count),
            from: Some(self.offset.from),
            to: Some(self.offset.to),
            previous: self.offset.previous,
            next: self.offset.next,
            calendar: false,
            series: format!("{:?}", self.offset.series_from_options()),
            options: format!("{:?}", self.offset.options),
            keys: data_keys,
        };
        build_data_hash(&parts, &template, &urls, &current)
    }
}

impl Countless {
    pub fn info_tag(&self, id: Option<&str>, item_name: Option<&str>) -> String {
        info_tag_html(InfoTag {
            count: self.count,
            page: self.page,
            last: self.last,
            in_count: self.in_count,
            from: self.from,
            to: self.to,
            id,
            item_name,
        })
    }

    pub fn previous_tag(&self, opts: &UrlOptions) -> String {
        match self.previous {
            Some(_) => {
                let href = self
                    .page_url(PageSelector::Previous, opts)
                    .unwrap_or_default();
                format!(
                    "<a href=\"{}\" rel=\"prev\" aria-label=\"Previous\">&lt;</a>",
                    escape_attr(&href)
                )
            }
            None => previous_disabled(),
        }
    }

    pub fn next_tag(&self, opts: &UrlOptions) -> String {
        match self.next {
            Some(_) => {
                let href = self.page_url(PageSelector::Next, opts).unwrap_or_default();
                format!(
                    "<a href=\"{}\" rel=\"next\" aria-label=\"Next\">&gt;</a>",
                    escape_attr(&href)
                )
            }
            None => next_disabled(),
        }
    }

    pub fn data_hash(
        &self,
        data_keys: Option<&[&str]>,
        opts: &UrlOptions,
    ) -> Result<DataHash, PagyError> {
        let urls = self.urls_hash_with(opts);
        let template = self.compose_page_template(opts);
        let current = self.compose_page_url(Some(self.page), opts);
        let parts = DataParts {
            count: self.count,
            page: self.page,
            limit: Some(self.limit),
            last: self.last,
            in_count: Some(self.in_count),
            from: Some(self.from),
            to: Some(self.to),
            previous: self.previous,
            next: self.next,
            calendar: false,
            series: String::new(),
            options: format!("{:?}", self.options),
            keys: data_keys,
        };
        build_data_hash(&parts, &template, &urls, &current)
    }
}

impl Pagy {
    /// Convert the legacy strict paginator into the Pagy 43 offset type.
    pub fn to_offset(&self) -> Offset {
        Offset::from_legacy(self).expect("legacy Pagy is validated")
    }

    pub fn info_tag(&self, id: Option<&str>, item_name: Option<&str>) -> String {
        self.to_offset().info_tag(id, item_name)
    }
}
