//! A pure-Rust port of the Rinku autolinking gem.
//!
//! [`auto_link`] matches the upstream default of linking safe URLs and email
//! addresses in trusted HTML. Existing tags are left alone when they are in the
//! skip list (`a`, `pre`, `code`, `kbd` and `script` by default). Rinku expects
//! HTML input to be escaped already and preserves it except for double quotes
//! inside generated `href` attributes, which become `&quot;`.
//!
//! [`AutoLinkOptions`] covers mode selection, link attributes, custom skip
//! tags, short domains, callback links, and the global skip-tag setting.
//! [`auto_link_plain`] is a separate safe helper that treats its input as plain
//! text and HTML-escapes all literal text.

use crate::html::{escape_attr, escape_text};

/// Default HTML elements whose content Rinku does not autolink.
pub const DEFAULT_SKIP_TAGS: &[&str] = &["a", "pre", "code", "kbd", "script"];

/// Flag that allows URLs without a dot in the host, such as `http://google`.
pub const AUTOLINK_SHORT_DOMAINS: u32 = 1;

/// Which kinds of links to generate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutoLinkMode {
    /// Link both safe URLs and email addresses.
    #[default]
    All,
    /// Link only URLs (`www.`, `http://`, `https://`, `ftp://`, and similar).
    Urls,
    /// Link only email addresses.
    EmailAddresses,
}

impl AutoLinkMode {
    fn links_urls(self) -> bool {
        matches!(self, AutoLinkMode::All | AutoLinkMode::Urls)
    }

    fn links_emails(self) -> bool {
        matches!(self, AutoLinkMode::All | AutoLinkMode::EmailAddresses)
    }
}

/// Options for the trusted-HTML autolinker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoLinkOptions {
    /// Kinds of links to find.
    pub mode: AutoLinkMode,
    /// Raw attributes appended to each generated anchor. Leading ASCII
    /// whitespace is removed as in Rinku; the rest is inserted unchanged.
    pub link_attr: Option<String>,
    /// Tags whose content is skipped. `None` uses the global override when
    /// set, and otherwise [`DEFAULT_SKIP_TAGS`]. `Some(vec![])` skips none.
    pub skip_tags: Option<Vec<String>>,
    /// Bit flags, such as [`AUTOLINK_SHORT_DOMAINS`].
    pub flags: u32,
}

impl Default for AutoLinkOptions {
    fn default() -> Self {
        Self {
            mode: AutoLinkMode::All,
            link_attr: None,
            skip_tags: None,
            flags: 0,
        }
    }
}

impl AutoLinkOptions {
    /// Options for one linking mode with default skip tags.
    pub fn new(mode: AutoLinkMode) -> Self {
        Self {
            mode,
            ..Self::default()
        }
    }

    /// Set the attributes added to generated anchors.
    pub fn with_link_attr(mut self, attr: impl Into<String>) -> Self {
        self.link_attr = Some(attr.into());
        self
    }

    /// Set explicit skip tags.
    pub fn with_skip_tags<I, S>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.skip_tags = Some(tags.into_iter().map(Into::into).collect());
        self
    }

    /// Set the linking flags.
    pub fn with_flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }
}

mod global_skip_tags {
    #![allow(clippy::missing_const_for_thread_local)]
    use std::cell::RefCell;

    thread_local! {
        static GLOBAL_SKIP_TAGS: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    }

    pub(super) fn get() -> Option<Vec<String>> {
        GLOBAL_SKIP_TAGS.with(|cell| cell.borrow().clone())
    }

    pub(super) fn set(tags: Option<Vec<String>>) {
        GLOBAL_SKIP_TAGS.with(|cell| *cell.borrow_mut() = tags);
    }
}

/// Get the thread-local global skip-tag override.
///
/// Like `Rinku.skip_tags` in Ruby, a `None` value selects the default tags.
/// Explicit per-call skip tags take precedence over this value.
pub fn skip_tags() -> Option<Vec<String>> {
    global_skip_tags::get()
}

/// Set the thread-local global skip-tag override.
pub fn set_skip_tags(tags: Option<Vec<String>>) {
    global_skip_tags::set(tags);
}

fn resolved_skip_tags(options: &AutoLinkOptions) -> Vec<String> {
    if let Some(tags) = &options.skip_tags {
        return tags.clone();
    }
    if let Some(tags) = skip_tags() {
        return tags;
    }
    DEFAULT_SKIP_TAGS
        .iter()
        .map(|tag| (*tag).to_string())
        .collect()
}

#[derive(Debug, Clone, Copy)]
struct LinkPos {
    start: usize,
    end: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    None,
    SkipTag,
    Www,
    Email,
    Url,
}

fn active_action(byte: u8, mode: AutoLinkMode) -> Action {
    match byte {
        b'<' => Action::SkipTag,
        b'@' if mode.links_emails() => Action::Email,
        b'w' | b'W' if mode.links_urls() => Action::Www,
        b':' if mode.links_urls() => Action::Url,
        _ => Action::None,
    }
}

// Rinku's byte classification table covers ASCII only for these helpers.
fn rinku_isalnum_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
}

fn rinku_isalpha_byte(byte: u8) -> bool {
    byte.is_ascii_alphabetic()
}

fn rinku_isspace_byte(byte: u8) -> bool {
    matches!(byte, 9..=13 | 32)
}

fn rinku_ispunct_byte(byte: u8) -> bool {
    matches!(byte, 33..=47 | 58..=64 | 91..=96 | 123..=126)
}

fn utf8_class(byte: u8) -> usize {
    match byte {
        0x00..=0x7f => 1,
        0x80..=0xbf => 0,
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        _ => 0,
    }
}

fn decode_at(data: &[u8], pos: usize) -> (u32, usize) {
    let Some(&first) = data.get(pos) else {
        return (0, 0);
    };
    let length = utf8_class(first);
    let code = match length {
        1 => first as u32,
        2 => {
            let second = data.get(pos + 1).copied().unwrap_or(0);
            (((first & 0x1f) as u32) << 6) | ((second & 0x3f) as u32)
        }
        3 => {
            let second = data.get(pos + 1).copied().unwrap_or(0);
            let third = data.get(pos + 2).copied().unwrap_or(0);
            (((first & 0x0f) as u32) << 12)
                | (((second & 0x3f) as u32) << 6)
                | ((third & 0x3f) as u32)
        }
        4 => {
            let second = data.get(pos + 1).copied().unwrap_or(0);
            let third = data.get(pos + 2).copied().unwrap_or(0);
            let fourth = data.get(pos + 3).copied().unwrap_or(0);
            (((first & 0x07) as u32) << 18)
                | (((second & 0x3f) as u32) << 12)
                | (((third & 0x3f) as u32) << 6)
                | ((fourth & 0x3f) as u32)
        }
        _ => 0xfffd,
    };
    (code, length)
}

fn rewind_at(data: &[u8], pos: usize) -> (usize, u32) {
    if pos == 0 {
        return (0, 0);
    }
    let previous = data[pos - 1];
    if previous & 0x80 == 0 {
        return (1, previous as u32);
    }
    let mut length = 0;
    if pos > 1 && utf8_class(data[pos - 2]) == 2 {
        length = 2;
    } else if pos > 2 && utf8_class(data[pos - 3]) == 3 {
        length = 3;
    } else if pos > 3 && utf8_class(data[pos - 4]) == 4 {
        length = 4;
    }
    if length == 0 {
        return (0, 0xfffd);
    }
    (length, decode_at(data, pos - length).0)
}

fn rewind_codepoint(data: &[u8], pos: usize) -> u32 {
    rewind_at(data, pos).1
}

fn back_step(data: &[u8], pos: &mut usize) -> u32 {
    let (length, code) = rewind_at(data, *pos);
    *pos -= length;
    code
}

fn find_space(data: &[u8], mut pos: usize, size: usize) -> usize {
    while pos < size {
        let last = pos;
        let (code, length) = decode_at(data, pos);
        pos += length;
        if code == 0xfffd {
            return size;
        }
        if unicode_is_space(code) {
            return last;
        }
    }
    size
}

fn unicode_is_space(code: u32) -> bool {
    matches!(
        code,
        9 | 10 | 12 | 13 | 32 | 160 | 5760 | 8192..=8202 | 8239 | 8287 | 12288
    )
}

#[rustfmt::skip]
fn unicode_is_punctuation(code: u32) -> bool {
    if code < 128 {
        return rinku_ispunct_byte(code as u8);
    }
    matches!(
        code,
        161 | 167 | 171 | 182 | 183 | 187 | 191 | 894 | 903
            | 1370..=1375 | 1417 | 1418 | 1470 | 1472 | 1475 | 1478
            | 1523 | 1524 | 1545 | 1546 | 1548 | 1549 | 1563 | 1566 | 1567
            | 1642..=1645 | 1748 | 1792..=1805 | 2039..=2041 | 2096..=2110
            | 2142 | 2404 | 2405 | 2416 | 2800 | 3572 | 3663 | 3674 | 3675
            | 3844..=3858 | 3860 | 3898..=3901 | 3973 | 4048..=4052 | 4057
            | 4058 | 4170..=4175 | 4347 | 4960..=4968 | 5120 | 5741 | 5742
            | 5787 | 5788 | 5867..=5869 | 5941 | 5942 | 6100..=6102
            | 6104..=6106 | 6144..=6154 | 6468 | 6469 | 6686 | 6687
            | 6816..=6822 | 6824..=6829 | 7002..=7008 | 7164..=7167
            | 7227..=7231 | 7294 | 7295 | 7360..=7367 | 7379 | 8208..=8231
            | 8240..=8259 | 8261..=8273 | 8275..=8286 | 8317 | 8318 | 8333
            | 8334 | 8968..=8971 | 9001 | 9002 | 10088..=10101 | 10181
            | 10182 | 10214..=10223 | 10627..=10648 | 10712..=10715
            | 10748 | 10749 | 11513..=11516 | 11518 | 11519 | 11632
            | 11776..=11822 | 11824..=11842 | 12289..=12291 | 12296..=12305
            | 12308..=12319 | 12336 | 12349 | 12448 | 12539 | 42238 | 42239
            | 42509..=42511 | 42611 | 42622 | 42738..=42743 | 43124..=43127
            | 43214 | 43215 | 43256..=43258 | 43310 | 43311 | 43359
            | 43457..=43469 | 43486 | 43487 | 43612..=43615 | 43742 | 43743
            | 43760 | 43761 | 44011 | 64830 | 64831 | 65040..=65049
            | 65072..=65106 | 65108..=65121 | 65123 | 65128 | 65130 | 65131
            | 65281..=65283 | 65285..=65290 | 65292..=65295 | 65306 | 65307
            | 65311 | 65312 | 65339..=65341 | 65343 | 65371 | 65373
            | 65375..=65381 | 65792..=65794 | 66463 | 66512 | 66927 | 67671
            | 67871 | 67903 | 68176..=68184 | 68223 | 68336..=68342
            | 68409..=68415 | 68505..=68508 | 69703..=69709 | 69819 | 69820
            | 69822..=69825 | 69952..=69955 | 70004 | 70005 | 70085..=70088
            | 70093 | 70200..=70205 | 70854 | 71105..=71113 | 71233..=71235
            | 74864..=74868 | 92782 | 92783 | 92917 | 92983..=92987
            | 92996 | 113823
    )
}

fn open_paren_character(close: u32) -> u32 {
    match close {
        0x22 => 0x22,   // "
        0x27 => 0x27,   // '
        0x29 => 0x28,   // ) -> (
        0x5d => 0x5b,   // ] -> [
        0x7d => 0x7b,   // } -> {
        65289 => 65288, // （）
        12305 => 12304, // 【】
        12303 => 12302, // 『』
        12301 => 12300, // 「」
        12299 => 12298, // 《》
        12297 => 12296, // 〈〉
        _ => 0,
    }
}

fn is_valid_hostchar(data: &[u8], pos: usize) -> bool {
    let (code, _) = decode_at(data, pos);
    !unicode_is_space(code) && !unicode_is_punctuation(code)
}

fn check_domain(data: &[u8], size: usize, link: &mut LinkPos, allow_short: bool) -> bool {
    if link.start >= size || !rinku_isalnum_byte(data[link.start]) {
        return false;
    }
    let mut dots = 0usize;
    let mut previous_underscores = 0usize;
    let mut current_underscores = 0usize;
    let mut i = link.start + 1;
    while i + 1 < size {
        let byte = data[i];
        if byte == b'_' {
            current_underscores += 1;
        } else if byte == b'.' {
            previous_underscores = current_underscores;
            current_underscores = 0;
            dots += 1;
        } else if !is_valid_hostchar(data, i) && byte != b'-' {
            break;
        }
        i += 1;
    }
    if previous_underscores > 0 || current_underscores > 0 {
        return false;
    }
    link.end = i;
    allow_short || dots > 0
}

fn autolink_issafe(link: &[u8]) -> bool {
    const SAFE_PREFIXES: [&[u8]; 5] = [b"/", b"http://", b"https://", b"ftp://", b"mailto:"];
    SAFE_PREFIXES.iter().any(|prefix| {
        let len = prefix.len();
        link.len() > len
            && link[..len].eq_ignore_ascii_case(prefix)
            && rinku_isalnum_byte(link[len])
    })
}

fn autolink_delim(data: &[u8], link: &mut LinkPos) -> bool {
    if let Some(relative) = data[link.start..link.end]
        .iter()
        .position(|&byte| byte == b'<')
    {
        link.end = link.start + relative;
    }

    while link.end > link.start {
        let last = data[link.end - 1];
        if matches!(last, b'?' | b'!' | b'.' | b',' | b':') {
            link.end -= 1;
        } else if last == b';' && link.end >= 2 {
            let mut new_end = link.end - 2;
            while new_end > 0 && rinku_isalnum_byte(data[new_end]) {
                new_end -= 1;
            }
            if new_end < link.end - 2 {
                if new_end > 0 && data[new_end] == b'#' {
                    new_end -= 1;
                }
                if data[new_end] == b'&' {
                    link.end = new_end;
                    continue;
                }
            }
            link.end -= 1;
        } else if last == b';' {
            link.end -= 1;
        } else {
            break;
        }
    }

    if link.end == link.start {
        return false;
    }

    let close = rewind_codepoint(data, link.end);
    let open = open_paren_character(close);
    if open != 0 {
        let mut closing = 0usize;
        let mut opening = 0usize;
        let mut i = link.start;
        while i < link.end {
            let (code, length) = decode_at(data, i);
            i += if length == 0 { 1 } else { length };
            if code == open {
                opening += 1;
            } else if code == close {
                closing += 1;
            }
        }
        if open == close {
            if opening > 0 {
                back_step(data, &mut link.end);
            }
        } else if closing > opening {
            back_step(data, &mut link.end);
        }
    }
    true
}

fn autolink_delim_iter(data: &[u8], link: &mut LinkPos) -> bool {
    let mut iterations = 0;
    while link.end != 0 {
        let previous_end = link.end;
        if !autolink_delim(data, link) {
            return false;
        }
        if previous_end == link.end || iterations > 5 {
            break;
        }
        iterations += 1;
    }
    true
}

fn autolink_www(data: &[u8], pos: usize, size: usize) -> Option<LinkPos> {
    if size - pos < 4
        || !matches!(data[pos + 1], b'w' | b'W')
        || !matches!(data[pos + 2], b'w' | b'W')
        || data[pos + 3] != b'.'
    {
        return None;
    }
    let boundary = rewind_codepoint(data, pos);
    if boundary != 0 && !unicode_is_space(boundary) && !unicode_is_punctuation(boundary) {
        return None;
    }
    let mut link = LinkPos { start: pos, end: 0 };
    if !check_domain(data, size, &mut link, false) {
        return None;
    }
    link.end = find_space(data, link.end, size);
    if !autolink_delim_iter(data, &mut link) {
        return None;
    }
    Some(link)
}

fn autolink_email(data: &[u8], pos: usize, size: usize) -> Option<LinkPos> {
    let mut at_count = 0usize;
    let mut dot_count = 0usize;
    let mut link = LinkPos {
        start: pos,
        end: pos,
    };

    while link.start > 0 {
        let byte = data[link.start - 1];
        if rinku_isalnum_byte(byte) || matches!(byte, b'.' | b'+' | b'-' | b'_' | b'%') {
            link.start -= 1;
        } else {
            break;
        }
    }
    if link.start == pos {
        return None;
    }

    while link.end < size {
        let byte = data[link.end];
        if rinku_isalnum_byte(byte) {
            link.end += 1;
            continue;
        }
        if byte == b'@' {
            at_count += 1;
        } else if byte == b'.' && link.end < size - 1 {
            dot_count += 1;
        } else if byte != b'-' && byte != b'_' {
            break;
        }
        link.end += 1;
    }

    if link.end - pos < 2
        || at_count != 1
        || dot_count == 0
        || (dot_count == 1 && data[link.end - 1] == b'.')
    {
        return None;
    }
    if !autolink_delim(data, &mut link) {
        return None;
    }
    Some(link)
}

fn autolink_url(data: &[u8], pos: usize, size: usize, flags: u32) -> Option<LinkPos> {
    if size - pos < 4 || data[pos + 1] != b'/' || data[pos + 2] != b'/' {
        return None;
    }
    let mut link = LinkPos {
        start: pos + 3,
        end: 0,
    };
    if !check_domain(data, size, &mut link, flags & AUTOLINK_SHORT_DOMAINS != 0) {
        return None;
    }
    link.start = pos;
    link.end = find_space(data, link.end, size);
    while link.start > 0 && rinku_isalpha_byte(data[link.start - 1]) {
        link.start -= 1;
    }
    if !autolink_issafe(&data[link.start..size]) {
        return None;
    }
    if !autolink_delim_iter(data, &mut link) {
        return None;
    }
    Some(link)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TagKind {
    Open,
    Close,
}

fn html_is_tag(data: &[u8], tag: &[u8]) -> Option<TagKind> {
    if data.len() < 3 || data[0] != b'<' {
        return None;
    }
    let mut i = 1;
    let mut closed = false;
    if data[i] == b'/' {
        closed = true;
        i += 1;
    }
    let mut tag_index = 0;
    while i < data.len() && tag_index < tag.len() {
        if data[i] != tag[tag_index] {
            return None;
        }
        i += 1;
        tag_index += 1;
    }
    if i == data.len() {
        return None;
    }
    if tag_index < tag.len() {
        return None;
    }
    let next = data[i];
    if rinku_isspace_byte(next) || next == b'>' {
        Some(if closed {
            TagKind::Close
        } else {
            TagKind::Open
        })
    } else {
        None
    }
}

fn autolink_skip_tag(data: &[u8], skip_tags: &[Vec<u8>]) -> usize {
    let size = data.len();
    let mut i = 0;
    while i < size && data[i] != b'>' {
        i += 1;
    }
    let open_tag = skip_tags
        .iter()
        .find(|tag| html_is_tag(data, tag) == Some(TagKind::Open));
    if let Some(tag) = open_tag {
        loop {
            while i < size && data[i] != b'<' {
                i += 1;
            }
            if i == size {
                break;
            }
            if html_is_tag(&data[i..], tag) == Some(TagKind::Close) {
                break;
            }
            i += 1;
        }
        while i < size && data[i] != b'>' {
            i += 1;
        }
    }
    i
}

fn trim_leading_link_attr(attr: &str) -> &str {
    let bytes = attr.as_bytes();
    let mut start = 0;
    while start < bytes.len() && rinku_isspace_byte(bytes[start]) {
        start += 1;
    }
    &attr[start..]
}

fn append_href(out: &mut String, link: &str) {
    for ch in link.chars() {
        if ch == '"' {
            out.push_str("&quot;");
        } else {
            out.push(ch);
        }
    }
}

fn autolink_impl<F>(input: &str, options: &AutoLinkOptions, mut callback: Option<F>) -> String
where
    F: FnMut(&str) -> String,
{
    let size = input.len();
    if size == 0 {
        return String::new();
    }
    let data = input.as_bytes();
    let skip_tags = resolved_skip_tags(options);
    let skip_bytes: Vec<Vec<u8>> = skip_tags
        .iter()
        .map(|tag| tag.as_bytes().to_vec())
        .collect();
    let link_attr = options.link_attr.as_deref().map(trim_leading_link_attr);

    let mut out = String::with_capacity(size + 32);
    let mut i = 0usize;
    let mut end = 0usize;
    let mut link_count = 0usize;

    while i < size {
        let mut action = Action::None;
        while end < size {
            action = active_action(data[end], options.mode);
            if action != Action::None {
                break;
            }
            end += 1;
        }
        if end == size {
            if link_count > 0 {
                out.push_str(&input[i..size]);
            }
            break;
        }

        if action == Action::SkipTag {
            end += autolink_skip_tag(&data[end..], &skip_bytes);
            continue;
        }

        let found = match action {
            Action::Www => autolink_www(data, end, size),
            Action::Email => autolink_email(data, end, size),
            Action::Url => autolink_url(data, end, size, options.flags),
            _ => None,
        };

        if let Some(link) = found.filter(|link| link.start >= i) {
            let link_text = &input[link.start..link.end];
            out.push_str(&input[i..link.start]);
            match action {
                Action::Www => out.push_str("<a href=\"http://"),
                Action::Email => out.push_str("<a href=\"mailto:"),
                Action::Url => out.push_str("<a href=\""),
                _ => {}
            }
            append_href(&mut out, link_text);
            if let Some(attr) = link_attr {
                out.push_str("\" ");
                out.push_str(attr);
                out.push('>');
            } else {
                out.push_str("\">");
            }
            if let Some(callback) = callback.as_mut() {
                out.push_str(&callback(link_text));
            } else {
                out.push_str(link_text);
            }
            out.push_str("</a>");
            link_count += 1;
            end = link.end;
            i = link.end;
        } else {
            end += 1;
        }
    }

    if link_count == 0 {
        input.to_string()
    } else {
        out
    }
}

/// Autolink URLs and email addresses in trusted HTML with default options.
pub fn auto_link(input: &str) -> String {
    auto_link_with_options(input, &AutoLinkOptions::default())
}

/// Autolink with explicit options.
pub fn auto_link_with_options(input: &str, options: &AutoLinkOptions) -> String {
    autolink_impl::<fn(&str) -> String>(input, options, None)
}

/// Autolink and replace each generated link's text with a callback result.
pub fn auto_link_with_callback<F>(input: &str, options: &AutoLinkOptions, callback: F) -> String
where
    F: FnMut(&str) -> String,
{
    autolink_impl(input, options, Some(callback))
}

/// Autolink URLs only in trusted HTML.
pub fn auto_link_urls(input: &str) -> String {
    auto_link_with_options(input, &AutoLinkOptions::new(AutoLinkMode::Urls))
}

/// Autolink email addresses only in trusted HTML.
pub fn auto_link_email_addresses(input: &str) -> String {
    auto_link_with_options(input, &AutoLinkOptions::new(AutoLinkMode::EmailAddresses))
}

/// Autolink URLs and email addresses in trusted HTML.
pub fn auto_link_all(input: &str) -> String {
    auto_link_with_options(input, &AutoLinkOptions::default())
}

// Safe plain-text helpers. These are extra APIs on top of the Rinku port.

fn starts_with_ignore_ascii_case(input: &str, prefix: &str) -> bool {
    input.len() >= prefix.len()
        && input.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
}

fn boundary_before(text: &str, index: usize) -> bool {
    match text[..index].chars().next_back() {
        None => true,
        Some(ch) => {
            !(ch.is_ascii_alphanumeric() || matches!(ch, '_' | '@' | '.' | '%' | '+' | '-'))
        }
    }
}

fn match_url(rest: &str) -> Option<(&str, String, usize)> {
    let scheme_len = if starts_with_ignore_ascii_case(rest, "https://") {
        8
    } else if starts_with_ignore_ascii_case(rest, "http://") {
        7
    } else if starts_with_ignore_ascii_case(rest, "ftp://") {
        6
    } else if starts_with_ignore_ascii_case(rest, "www.") {
        4
    } else {
        return None;
    };
    let mut end = 0;
    for (index, ch) in rest.char_indices() {
        if ch.is_whitespace() || matches!(ch, '<' | '>' | '"' | '\'' | '`') {
            break;
        }
        end = index + ch.len_utf8();
    }
    if end <= scheme_len {
        return None;
    }
    let mut candidate = &rest[..end];
    while let Some(last) = candidate.chars().next_back() {
        if matches!(last, '.' | ',' | ':' | ';' | '!' | '?') {
            candidate = &candidate[..candidate.len() - last.len_utf8()];
            continue;
        }
        if last == ')' && candidate.matches(')').count() > candidate.matches('(').count() {
            candidate = &candidate[..candidate.len() - 1];
            continue;
        }
        if last == ']' && candidate.matches(']').count() > candidate.matches('[').count() {
            candidate = &candidate[..candidate.len() - 1];
            continue;
        }
        if last == '}' && candidate.matches('}').count() > candidate.matches('{').count() {
            candidate = &candidate[..candidate.len() - 1];
            continue;
        }
        break;
    }
    if candidate.len() <= scheme_len {
        return None;
    }
    let href = if starts_with_ignore_ascii_case(candidate, "http://")
        || starts_with_ignore_ascii_case(candidate, "https://")
        || starts_with_ignore_ascii_case(candidate, "ftp://")
    {
        candidate.to_string()
    } else {
        format!("http://{candidate}")
    };
    Some((candidate, href, candidate.len()))
}

fn match_email(rest: &str) -> Option<(&str, usize)> {
    let bytes = rest.as_bytes();
    let mut local_end = 0;
    while local_end < bytes.len()
        && (bytes[local_end].is_ascii_alphanumeric()
            || matches!(bytes[local_end], b'.' | b'_' | b'%' | b'+' | b'-'))
    {
        local_end += 1;
    }
    if local_end == 0 || bytes.get(local_end) != Some(&b'@') {
        return None;
    }
    let local = &rest[..local_end];
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return None;
    }
    let domain_start = local_end + 1;
    let mut pos = domain_start;
    while pos < bytes.len()
        && (bytes[pos].is_ascii_alphanumeric() || bytes[pos] == b'-' || bytes[pos] == b'.')
    {
        pos += 1;
    }
    let mut domain_end = pos;
    while domain_end > domain_start && matches!(bytes[domain_end - 1], b'.' | b'-') {
        domain_end -= 1;
    }
    let domain = &rest[domain_start..domain_end];
    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2 {
        return None;
    }
    let last = labels.last()?;
    if last.len() < 2 || !last.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return None;
    }
    if labels
        .iter()
        .any(|label| label.is_empty() || label.starts_with('-') || label.ends_with('-'))
    {
        return None;
    }
    if let Some(next) = bytes.get(domain_end) {
        if next.is_ascii_alphanumeric() || matches!(next, b'@' | b'_') {
            return None;
        }
    }
    Some((&rest[..domain_end], domain_end))
}

fn link_text(text: &str, link_urls: bool, link_emails: bool, escape_plain: bool, out: &mut String) {
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        let ch = rest.chars().next().unwrap_or('\0');
        if link_urls && boundary_before(text, i) {
            if let Some((display, href, length)) = match_url(rest) {
                out.push_str("<a href=\"");
                out.push_str(&escape_attr(&href));
                out.push_str("\">");
                out.push_str(&escape_text(display));
                out.push_str("</a>");
                i += length;
                continue;
            }
        }
        if link_emails && boundary_before(text, i) {
            if let Some((email, length)) = match_email(rest) {
                out.push_str("<a href=\"mailto:");
                out.push_str(&escape_attr(email));
                out.push_str("\">");
                out.push_str(&escape_text(email));
                out.push_str("</a>");
                i += length;
                continue;
            }
        }
        if escape_plain {
            match ch {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                _ => out.push(ch),
            }
        } else {
            out.push(ch);
        }
        i += ch.len_utf8();
    }
}

/// Autolink URLs in plain text and escape all HTML.
pub fn auto_link_plain(input: &str) -> String {
    let mut out = String::new();
    link_text(input, true, false, true, &mut out);
    out
}

/// Autolink URLs and email addresses in plain text and escape all HTML.
pub fn auto_link_plain_all(input: &str) -> String {
    let mut out = String::new();
    link_text(input, true, true, true, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn escape_html(input: &str) -> String {
        input
            .replace('&', "&amp;")
            .replace('"', "&quot;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('\'', "&#39;")
    }

    fn generate_result(link_text: &str, href: Option<&str>) -> String {
        let href = href.unwrap_or(link_text);
        let href = if href.starts_with("http://")
            || href.starts_with("https://")
            || href.starts_with("ftp://")
            || href.starts_with("mailto:")
        {
            href.to_string()
        } else {
            format!("http://{href}")
        };
        format!(
            "<a href=\"{}\">{}</a>",
            escape_html(&href),
            escape_html(link_text)
        )
    }

    fn link(link_text: &str) -> String {
        generate_result(link_text, None)
    }

    #[test]
    fn autolinks_urls_and_trims_sentence_punctuation() {
        assert_eq!(
            auto_link("Visit http://example.com."),
            format!("Visit {}.", link("http://example.com"))
        );
        assert_eq!(
            auto_link("See (https://example.com/a_(b))!"),
            format!("See ({})!", link("https://example.com/a_(b)"))
        );
        let url = "http://www.youtube.com";
        let result = link(url);
        for punctuation in ["?", "!", ".", ",", ":"] {
            assert_eq!(
                auto_link(&format!("link: {url}{punctuation} foo?")),
                format!("link: {result}{punctuation} foo?")
            );
        }
    }

    #[test]
    fn keeps_trusted_html_and_adds_missing_scheme() {
        assert_eq!(
            auto_link("www.example.com and http://example.com/?a=1&b=2"),
            "<a href=\"http://www.example.com\">www.example.com</a> and \
             <a href=\"http://example.com/?a=1&b=2\">http://example.com/?a=1&b=2</a>"
        );
        assert_eq!(
            auto_link("email: user@example.com"),
            "email: <a href=\"mailto:user@example.com\">user@example.com</a>"
        );
        assert_eq!(
            auto_link_urls("email: user@example.com"),
            "email: user@example.com"
        );
        assert_eq!(
            auto_link("http://example.com/?a=1&amp;b=2"),
            "<a href=\"http://example.com/?a=1&amp;b=2\">http://example.com/?a=1&amp;b=2</a>"
        );
    }

    #[test]
    fn preserves_existing_anchors_tags_and_skipped_elements() {
        let html = "<p>Go to <a href=\"http://old.example\">http://old.example</a> now.</p>";
        assert_eq!(auto_link(html), html);
        let cited = "<code>http://example.com</code> and http://open.example";
        assert_eq!(
            auto_link(cited),
            format!(
                "<code>http://example.com</code> and {}",
                link("http://open.example")
            )
        );
        let image = "<img src=\"http://example.com/a.png\">";
        assert_eq!(auto_link(image), image);
    }

    #[test]
    fn email_linking_has_dedicated_and_combined_modes() {
        assert_eq!(
            auto_link_email_addresses("Mail user@example.com now"),
            "Mail <a href=\"mailto:user@example.com\">user@example.com</a> now"
        );
        assert_eq!(
            auto_link_all("Try http://example.com or a.b+tag@example.co.uk."),
            format!(
                "Try {} or {}.",
                link("http://example.com"),
                generate_result(
                    "a.b+tag@example.co.uk",
                    Some("mailto:a.b+tag@example.co.uk")
                )
            )
        );
        assert_eq!(auto_link_all("not-an-email@ local"), "not-an-email@ local");
        assert_eq!(
            auto_link_urls("Try http://example.com or a.b+tag@example.co.uk."),
            format!(
                "Try {} or a.b+tag@example.co.uk.",
                link("http://example.com")
            )
        );
        assert_eq!(
            auto_link_email_addresses("Try http://example.com or a.b+tag@example.co.uk."),
            format!(
                "Try http://example.com or {}.",
                generate_result(
                    "a.b+tag@example.co.uk",
                    Some("mailto:a.b+tag@example.co.uk")
                )
            )
        );
    }

    #[test]
    fn autolinking_is_idempotent() {
        let once = auto_link("Visit http://example.com and www.example.org");
        assert_eq!(auto_link(&once), once);
        let all = auto_link_all("Mail user@example.com at https://example.com");
        assert_eq!(auto_link_all(&all), all);
        let plain = auto_link_plain("<b>http://example.com</b>");
        assert_eq!(
            plain,
            "&lt;b&gt;<a href=\"http://example.com\">http://example.com</a>&lt;/b&gt;"
        );
    }

    #[test]
    fn plain_text_mode_escapes_html_and_links_angle_urls() {
        assert_eq!(
            auto_link_plain("<script>alert(1)</script> http://x.com?a=1&b=2"),
            "&lt;script&gt;alert(1)&lt;/script&gt; <a href=\"http://x.com?a=1&amp;b=2\">http://x.com?a=1&amp;b=2</a>"
        );
        assert_eq!(
            auto_link_plain_all("2 < 3 > 1 and user@example.com"),
            "2 &lt; 3 &gt; 1 and <a href=\"mailto:user@example.com\">user@example.com</a>"
        );
        assert_eq!(auto_link("<https://example.com>"), "<https://example.com>");
        assert_eq!(auto_link("2 < 3 > 1"), "2 < 3 > 1");
    }

    #[test]
    fn escapes_quotes_only_in_generated_href() {
        let input =
            "http://website.com/\"onmouseover=document.body.style.backgroundColor=\"pink\";//";
        let expected = "<a href=\"http://website.com/&quot;onmouseover=document.body.style.backgroundColor=&quot;pink&quot;;//\">http://website.com/\"onmouseover=document.body.style.backgroundColor=\"pink\";//</a>";
        assert_eq!(auto_link(input), expected);
    }

    #[test]
    fn global_skip_tags_override_defaults() {
        set_skip_tags(None);
        assert_eq!(skip_tags(), None);
        set_skip_tags(Some(vec!["pre".to_string()]));
        assert_eq!(skip_tags(), Some(vec!["pre".to_string()]));
        set_skip_tags(Some(vec!["pa".to_string()]));
        let input = "This is just a <pa>http://www.pokemon.com</pa> test";
        assert_eq!(auto_link(input), input);
        set_skip_tags(None);
        assert_ne!(auto_link(input), input);
    }

    #[test]
    fn terminates_on_html_entity_after_link() {
        let url = "http://example.com";
        assert_eq!(
            auto_link(&format!("hello &#39;{url}&#39; hello")),
            format!("hello &#39;{}&#39; hello", link(url))
        );
        assert_eq!(auto_link("< this is just a test"), "< this is just a test");
    }

    #[test]
    fn skips_explicit_tags_and_links_other_blocks() {
        let html = "This is just a test. http://www.pokemon.com\n<div>\n  More test\n  http://www.amd.com\n</div>\n<pre>\n  CODE www.less.es\n</pre>\n";
        let result = format!(
            "This is just a test. {}\n<div>\n  More test\n  http://www.amd.com\n</div>\n<pre>\n  CODE {}\n</pre>\n",
            link("http://www.pokemon.com"),
            link("www.less.es")
        );
        let options = AutoLinkOptions::default().with_skip_tags(["div", "a"]);
        assert_eq!(auto_link_with_options(html, &options), result);
    }

    #[test]
    fn trims_unmatched_brackets_of_all_kinds() {
        let url = "http://en.wikipedia.org/wiki/Sprite_(computer_graphics)";
        let result = link(url);
        assert_eq!(auto_link(url), result);
        assert_eq!(
            auto_link(&format!("(link: {url})")),
            format!("(link: {result})")
        );

        let url = "http://en.wikipedia.org/wiki/Sprite_[computer_graphics]";
        let result = link(url);
        assert_eq!(auto_link(url), result);
        assert_eq!(
            auto_link(&format!("[link: {url}]")),
            format!("[link: {result}]")
        );

        let url = "http://en.wikipedia.org/wiki/Sprite_{computer_graphics}";
        let result = link(url);
        assert_eq!(auto_link(url), result);
        assert_eq!(
            auto_link(&format!("{{link: {url}}}")),
            format!("{{link: {result}}}")
        );

        let url = "http://youtube.com";
        let result = link(url);
        assert_eq!(
            auto_link(&format!("(link: {url}).")),
            format!("(link: {result}).")
        );
        assert_eq!(
            auto_link("(http://example.com)"),
            format!("({})", link("http://example.com"))
        );
        assert_eq!(
            auto_link("((http://example.com/()))"),
            format!("(({}))", link("http://example.com/()"))
        );
        assert_eq!(
            auto_link("[http://example.com/()]"),
            format!("[{}]", link("http://example.com/()"))
        );
    }

    #[test]
    fn trims_unicode_brackets_and_quotes() {
        for (left, right) in [
            ('（', '）'),
            ('【', '】'),
            ('『', '』'),
            ('「', '」'),
            ('《', '》'),
            ('〈', '〉'),
        ] {
            let input = format!("{left}http://example.com/{right}");
            let expected = format!("{left}{}{right}", link("http://example.com/"));
            assert_eq!(auto_link(&input), expected, "brackets {left}{right}");
        }
        assert_eq!(
            auto_link("'http://example.com'"),
            format!("'{}'", link("http://example.com"))
        );
        assert_eq!(
            auto_link("\"http://example.com\"\""),
            format!("\"{}\"\"", link("http://example.com"))
        );
    }

    #[test]
    fn supports_link_attributes_and_callbacks() {
        let url = "http://api.rubyonrails.com/Foo.html";
        let email = "fantabulous@shiznadel.ic";
        let input = format!("<p>{url}<br />{email}<br /></p>");
        let expected = format!(
            "<p><a href=\"{url}\">http://...</a><br /><a href=\"mailto:{email}\">fantabu...</a><br /></p>"
        );
        assert_eq!(
            auto_link_with_callback(&input, &AutoLinkOptions::default(), |found| {
                format!("{}...", &found[..7])
            }),
            expected
        );

        let pic = "http://example.com/pic.png";
        let album = "http://example.com/album?a&b=c";
        let input = format!("My pic: {pic} -- full album here {}", escape_html(album));
        let expected = format!(
            "My pic: <a href=\"{pic}\"><img src=\"{pic}\" width=\"160px\"></a> -- full album here {}",
            link(album)
        );
        assert_eq!(
            auto_link_with_callback(&input, &AutoLinkOptions::default(), |found| {
                if found.ends_with(".png") {
                    format!("<img src=\"{found}\" width=\"160px\">")
                } else {
                    found.to_string()
                }
            }),
            expected
        );

        let found_arg = std::cell::RefCell::new(String::new());
        let input = "Find ur favorite pokeman @ http://www.pokemon.com";
        let output = auto_link_with_callback(input, &AutoLinkOptions::default(), |found| {
            *found_arg.borrow_mut() = found.to_string();
            "POKEMAN WEBSITE".to_string()
        });
        assert_eq!(found_arg.borrow().as_str(), "http://www.pokemon.com");
        assert_eq!(
            output,
            "Find ur favorite pokeman @ <a href=\"http://www.pokemon.com\">POKEMAN WEBSITE</a>"
        );

        let options = AutoLinkOptions::default().with_link_attr("  target=\"_blank\"");
        assert_eq!(
            auto_link_with_options("http://www.pokemon.com", &options),
            "<a href=\"http://www.pokemon.com\" target=\"_blank\">http://www.pokemon.com</a>"
        );
    }

    #[test]
    fn handles_already_linked_html_and_inline_tags() {
        let linked1 = generate_result("Ruby On Rails", Some("http://www.rubyonrails.com"));
        let linked2 = "<a href=\"http://www.example.com\">www.example.com</a>";
        let linked3 = "<a href=\"http://www.example.com\" rel=\"nofollow\">www.example.com</a>";
        let linked4 = "<a href=\"http://www.example.com\"><b>www.example.com</b></a>";
        let linked5 = "<a href=\"#close\">close</a> <a href=\"http://www.example.com\"><b>www.example.com</b></a>";
        let linked_email = "<a href=\"mailto:david@loudthinking.com\">Mail me</a>";
        for linked in [linked1.as_str(), linked4, linked5, linked_email] {
            assert_eq!(auto_link(linked), linked);
        }
        assert_eq!(auto_link(linked2), linked2);
        assert_eq!(auto_link(linked3), linked3);

        let url1 = "http://api.rubyonrails.com/Foo.html";
        let url2 = "http://www.ruby-doc.org/core/Bar.html";
        assert_eq!(
            auto_link(&format!("<p>{url1}<br />{url2}<br /></p>")),
            format!("<p>{}<br />{}<br /></p>", link(url1), link(url2))
        );
    }

    #[test]
    fn respects_short_domain_flag_and_boundaries() {
        let url = "http://google";
        assert_eq!(auto_link(url), url);
        assert_eq!(
            auto_link(&format!("{url} and http://example.com")),
            format!("{url} and {}", link("http://example.com"))
        );
        let options_short = AutoLinkOptions::default().with_flags(AUTOLINK_SHORT_DOMAINS);
        assert_eq!(auto_link_with_options(url, &options_short), link(url));
        assert_eq!(
            auto_link_with_options(url, &AutoLinkOptions::default().with_flags(0)),
            url
        );
        assert_eq!(auto_link("Awww... man"), "Awww... man");
        let dashed = "http://example.com/Notification_Center-GitHub-20101108-140050.jpg";
        assert_eq!(auto_link(dashed), link(dashed));
        assert_eq!(
            auto_link("&lt;http://example.com&gt;"),
            format!("&lt;{}&gt;", link("http://example.com"))
        );
        let anchor = "https://github.com/github/hubot/blob/master/scripts/cream.js#L20-20";
        assert_eq!(auto_link(anchor), link(anchor));
    }

    #[test]
    fn matches_rails_style_urls_and_emails() {
        let urls = [
            "http://www.rubyonrails.com",
            "http://www.rubyonrails.com:80",
            "http://www.rubyonrails.com/~minam",
            "https://www.rubyonrails.com/~minam",
            "http://www.rubyonrails.com/~minam/url%20with%20spaces",
            "http://www.rubyonrails.com/foo.cgi?something=here",
            "http://www.rubyonrails.com/foo.cgi?something=here&and=here",
            "http://www.rubyonrails.com/contact;new",
            "http://www.rubyonrails.com/contact;new%20with%20spaces",
            "http://www.rubyonrails.com/contact;new?with=query&string=params",
            "http://www.rubyonrails.com/~minam/contact;new?with=query&string=params",
            "http://en.wikipedia.org/wiki/Wikipedia:Today%27s_featured_picture_%28animation%29/January_20%2C_2007",
            "http://www.mail-archive.com/rails@lists.rubyonrails.org/",
            "http://www.amazon.com/Testing-Equal-Sign-In-Path/ref=pd_bbs_sr_1?ie=UTF8&s=books&qid=1198861734&sr=8-1",
            "http://en.wikipedia.org/wiki/Sprite_(computer_graphics)",
            "http://en.wikipedia.org/wiki/Texas_hold%27em",
            "https://www.google.com/doku.php?id=gps:resource:scs:start",
        ];
        for url in urls {
            let escaped = escape_html(url);
            assert_eq!(auto_link(&escaped), link(url), "url {url}");
        }

        let email_raw = "david@loudthinking.com";
        let email_result = generate_result(email_raw, Some(&format!("mailto:{email_raw}")));
        let email2_raw = "+david@loudthinking.com";
        let email2_result = generate_result(email2_raw, Some(&format!("mailto:{email2_raw}")));
        let link_raw = "http://www.rubyonrails.com";
        let link_result = link(link_raw);
        let link2_raw = "www.rubyonrails.com";
        let link2_result = link(link2_raw);
        let link3_raw = "http://manuals.ruby-on-rails.com/read/chapter.need_a-period/103#page281";
        let link3_result = link(link3_raw);

        assert_eq!(
            auto_link(&format!("Go to {link_raw} and say hello to {email_raw}")),
            format!("Go to {link_result} and say hello to {email_result}")
        );
        assert_eq!(
            auto_link(&format!("<p>Link {link_raw}</p>")),
            format!("<p>Link {link_result}</p>")
        );
        assert_eq!(
            auto_link(&format!("<p>{link_raw} Link</p>")),
            format!("<p>{link_result} Link</p>")
        );
        assert_eq!(
            auto_link(&format!("Go to {link_raw}.")),
            format!("Go to {link_result}.")
        );
        assert_eq!(
            auto_link(&format!(
                "<p>Go to {link_raw}, then say hello to {email_raw}.</p>"
            )),
            format!("<p>Go to {link_result}, then say hello to {email_result}.</p>")
        );
        assert_eq!(
            auto_link(&format!("<p>Link {link2_raw}</p>")),
            format!("<p>Link {link2_result}</p>")
        );
        assert_eq!(
            auto_link(&format!("<p>{link2_raw} Link</p>")),
            format!("<p>{link2_result} Link</p>")
        );
        assert_eq!(
            auto_link(&format!("Go to {link2_raw}.")),
            format!("Go to {link2_result}.")
        );
        assert_eq!(
            auto_link(&format!(
                "<p>Say hello to {email_raw}, then go to {link2_raw},</p>"
            )),
            format!("<p>Say hello to {email_result}, then go to {link2_result},</p>")
        );
        assert_eq!(
            auto_link(&format!("<p>Link {link3_raw}</p>")),
            format!("<p>Link {link3_result}</p>")
        );
        assert_eq!(
            auto_link(&format!("Go to {link3_raw}.")),
            format!("Go to {link3_result}.")
        );
        assert_eq!(
            auto_link(&format!(
                "<p>Go to {link3_raw}. seriously, {link3_raw}? i think I'll say hello to {email_raw}. instead.</p>"
            )),
            format!(
                "<p>Go to {link3_result}. seriously, {link3_result}? i think I'll say hello to {email_result}. instead.</p>"
            )
        );
        assert_eq!(auto_link(email2_raw), email2_result);
        assert_eq!(
            auto_link(&format!("{link_raw} {link_raw} {link_raw}")),
            format!("{link_result} {link_result} {link_result}")
        );
        assert_eq!(
            auto_link("<a href=\"http://www.rubyonrails.com\">Ruby On Rails</a>"),
            "<a href=\"http://www.rubyonrails.com\">Ruby On Rails</a>"
        );
    }

    #[test]
    fn handles_escaped_and_unicode_urls() {
        let url = "https://pl.wikipedia.org/wiki/Komisja_śledcza_do_zbadania_sprawy_zarzutu_nielegalnego_wywierania_wpływu_na_funkcjonariuszy_policji,_służb_specjalnych,_prokuratorów_i_osoby_pełniące_funkcje_w_organach_wymiaru_sprawiedliwości";
        let input = format!("A wikipedia link ({url})");
        let expected = format!("A wikipedia link ({})", link(url));
        assert_eq!(auto_link(&input), expected);

        let nbsp = '\u{a0}';
        assert_eq!(
            auto_link(&format!("at http://google.com/{nbsp};")),
            format!("at {}{nbsp};", link("http://google.com/"))
        );
        let url = "http://example.com/";
        assert_eq!(
            auto_link(&format!("{url}{nbsp}and")),
            format!("{}{nbsp}and", link(url))
        );
        assert_eq!(
            auto_link(&format!("{nbsp}{url} and")),
            format!("{nbsp}{} and", link(url))
        );
        for url in [
            "http://example.com/?foo=¥&bar=1",
            "http://example.com/?foo=&bar=1",
            "http://foo.com/💖a",
        ] {
            assert_eq!(
                auto_link(&format!("{url} and")),
                format!("<a href=\"{url}\">{url}</a> and")
            );
        }
        let email = "david@loudthinking.com";
        assert_eq!(
            auto_link(&format!("email{nbsp}{email}")),
            format!(
                "email{nbsp}{}",
                generate_result(email, Some(&format!("mailto:{email}")))
            )
        );
        assert_eq!(
            auto_link("This is just a test. http://www.pokemon.com\u{202f}\u{2028}\u{2001}"),
            format!(
                "This is just a test. {}\u{202f}\u{2028}\u{2001}",
                link("http://www.pokemon.com")
            )
        );
        let unicode_url = "https://www.keepright.atの情報をもとにエラー修正";
        assert_eq!(auto_link(unicode_url), link(unicode_url));
    }

    #[test]
    fn www_is_case_insensitive() {
        for url in [
            "www.reddit.com",
            "WWW.REDDIT.COM",
            "Www.reddit.Com",
            "WwW.reddit.CoM",
        ] {
            assert_eq!(auto_link(url), link(url));
        }
    }

    #[test]
    fn non_emails_with_trailing_period_are_not_linked() {
        assert_eq!(auto_link("abc/def@ghi."), "abc/def@ghi.");
        assert_eq!(auto_link("abc/def@ghi. "), "abc/def@ghi. ");
        assert_eq!(auto_link("abc/def@ghi. x"), "abc/def@ghi. x");
        assert_eq!(auto_link("abc/def@ghi.< x"), "abc/def@ghi.< x");
        assert_eq!(
            auto_link("abc/def@ghi.x"),
            format!(
                "abc/{}",
                generate_result("def@ghi.x", Some("mailto:def@ghi.x"))
            )
        );
        assert_eq!(
            auto_link("abc/def@ghi.x. a"),
            format!(
                "abc/{}. a",
                generate_result("def@ghi.x", Some("mailto:def@ghi.x"))
            )
        );
    }

    #[test]
    fn urls_with_entities_and_parens_follow_rinku_limits() {
        assert_eq!(
            auto_link("&lt;http://www.google.com&gt;"),
            format!("&lt;{}&gt;", link("http://www.google.com"))
        );
        assert_eq!(
            auto_link("&lt;http://www.google.com&gt;)"),
            format!("&lt;{}&gt;)", link("http://www.google.com"))
        );
        assert_eq!(
            auto_link("&lt;http://www.google.com&gt;)&lt;)&lt;)&lt;)&lt;)&lt;)&lt;)"),
            "&lt;<a href=\"http://www.google.com&gt;\">http://www.google.com&gt;</a>)&lt;)&lt;)&lt;)&lt;)&lt;)&lt;)"
        );
        let url = "http://pokemon.com/bulbasaur";
        assert_eq!(
            auto_link(&format!("URL is {url}.")),
            format!("URL is {}.", link(url))
        );
        assert_eq!(
            auto_link(&format!("(URL is {url}.)")),
            format!("(URL is {}.)", link(url))
        );
        let url = "www.pokemon.com/bulbasaur";
        assert_eq!(
            auto_link(&format!("URL is {url}.")),
            format!("URL is {}.", link(url))
        );
        let url = "abc@xyz.com";
        let linked = generate_result(url, Some(&format!("mailto:{url}")));
        assert_eq!(
            auto_link(&format!("URL is {url}.")),
            format!("URL is {linked}.")
        );
        assert_eq!(
            auto_link(&format!("(URL is {url}.)")),
            format!("(URL is {linked}.)")
        );
    }

    #[test]
    fn domain_underscore_rules_match_upstream() {
        assert_eq!(auto_link("http://foo_bar.com"), "http://foo_bar.com");
        let url = "http://foo_bar.xyz.com";
        assert_eq!(auto_link(url), link(url));
    }

    #[test]
    fn overlapping_emails_are_handled_without_panics() {
        let _ = auto_link("a+b@d.com+e@f.com");
    }
}
