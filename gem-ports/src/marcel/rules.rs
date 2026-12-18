//! Byte matching for Marcel magic rules.
//!
//! Most rules compare exact bytes or search a bounded window for bytes. The
//! five regular expressions in Marcel's tables are implemented directly so the
//! crate stays dependency-free.

use super::data::{MagicEntry, Offset, Pattern, Rule};
use super::registry::{MagicOffset, MagicRule, MagicValue};

const HTML_NAMESPACE: &[u8] = b"http://www.w3.org/1999/xhtml";
const MAX_REGEX_BYTES: usize = 256;

pub(crate) fn entries_match_owned(data: &[u8], rules: &[MagicRule]) -> bool {
    !rules.is_empty() && rules.iter().any(|rule| rule_matches(data, rule))
}

fn rule_matches(data: &[u8], rule: &MagicRule) -> bool {
    value_matches(data, rule.offset, &rule.value)
        && (rule.children.is_empty() || entries_match_owned(data, &rule.children))
}

fn value_matches(data: &[u8], offset: MagicOffset, value: &MagicValue) -> bool {
    match value {
        MagicValue::Bytes(bytes) => bytes_match(data, offset, bytes),
        MagicValue::Html => regex_slice(data, offset).is_some_and(looks_like_html),
        MagicValue::Xhtml => regex_slice(data, offset).is_some_and(looks_like_xhtml),
        MagicValue::Bzip2 => regex_slice(data, offset).is_some_and(has_bzip2_magic),
        MagicValue::Hprof => regex_slice(data, offset).is_some_and(has_hprof_magic),
        MagicValue::HprofText => regex_slice(data, offset).is_some_and(has_hprof_text_magic),
    }
}

fn bytes_match(data: &[u8], offset: MagicOffset, value: &[u8]) -> bool {
    bytes_match_with_offsets(data, offset, value)
}

pub(crate) fn bytes_match_with_offsets(data: &[u8], offset: MagicOffset, value: &[u8]) -> bool {
    match offset {
        MagicOffset::At(start) => {
            let Some(start) = resolve_offset(start, data.len()) else {
                return false;
            };
            match start.checked_add(value.len()) {
                Some(end) if end <= data.len() => &data[start..end] == value,
                _ => false,
            }
        }
        MagicOffset::Range(raw_start, end) => {
            let Some(start) = resolve_offset(raw_start, data.len()) else {
                return false;
            };
            if end < raw_start {
                return false;
            }
            let Some(span) = (end - raw_start).checked_add(value.len() as i64) else {
                return false;
            };
            let span = usize::try_from(span).unwrap_or(usize::MAX);
            if start >= data.len() {
                return false;
            }
            let stop = start.saturating_add(span).min(data.len());
            let chunk = &data[start..stop];
            if value.is_empty() {
                return !chunk.is_empty();
            }
            chunk.len() >= value.len() && chunk.windows(value.len()).any(|window| window == value)
        }
    }
}

fn resolve_offset(offset: i64, len: usize) -> Option<usize> {
    let resolved = if offset < 0 {
        len as i64 + offset
    } else {
        offset
    };
    if resolved < 0 {
        None
    } else {
        usize::try_from(resolved).ok()
    }
}

fn regex_slice(data: &[u8], offset: MagicOffset) -> Option<&[u8]> {
    let (start, length) = match offset {
        MagicOffset::At(start) => (resolve_offset(start, data.len())?, MAX_REGEX_BYTES),
        MagicOffset::Range(start, end) => {
            let resolved = resolve_offset(start, data.len())?;
            if end < start {
                return None;
            }
            let span = usize::try_from(end - start + MAX_REGEX_BYTES as i64).ok()?;
            (resolved, span)
        }
    };
    if start >= data.len() {
        return None;
    }
    let stop = start.saturating_add(length).min(data.len());
    Some(&data[start..stop])
}

fn has_bzip2_magic(slice: &[u8]) -> bool {
    slice
        .windows(4)
        .any(|window| window.starts_with(b"BZh") && (b'1'..=b'9').contains(&window[3]))
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn has_hprof_magic(slice: &[u8]) -> bool {
    find_hprof(slice, 0)
}

fn has_hprof_text_magic(slice: &[u8]) -> bool {
    find_hprof(slice, b',')
}

fn find_hprof(slice: &[u8], tail: u8) -> bool {
    const PREFIX: &[u8] = b"JAVA PROFILE ";
    let mut search_from = 0;
    while let Some(found) = find_bytes(&slice[search_from..], PREFIX) {
        let index = search_from + found;
        let tail_at = index + PREFIX.len() + 5;
        if tail_at < slice.len() {
            let d = &slice[index + PREFIX.len()..tail_at];
            if d[0].is_ascii_digit()
                && d[1] == b'.'
                && d[2].is_ascii_digit()
                && d[3] == b'.'
                && d[4].is_ascii_digit()
                && slice[tail_at] == tail
            {
                return true;
            }
        }
        search_from = index + 1;
    }
    false
}

fn is_ws(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n' | 0x0c)
}

fn skip_ws(data: &[u8], mut pos: usize) -> usize {
    while pos < data.len() && is_ws(data[pos]) {
        pos += 1;
    }
    pos
}

fn skip_bom(data: &[u8], pos: usize) -> usize {
    if data[pos..].starts_with(b"\xEF\xBB\xBF") {
        pos + 3
    } else {
        pos
    }
}

/// Consumes an optional `<?xml ...?>` declaration or processing instruction.
/// Returns `Some(next)` when one starts at `pos`, `None` when it is malformed.
fn skip_xml_pi(data: &[u8], pos: usize) -> Option<Option<usize>> {
    if !data[pos..].starts_with(b"<?xml") {
        return Some(None);
    }
    let after = pos + 5;
    if data[after..].starts_with(b"?>") {
        return Some(Some(after + 2));
    }
    if after < data.len() && is_ws(data[after]) {
        let mut cursor = after;
        while cursor + 1 < data.len() {
            if &data[cursor..cursor + 2] == b"?>" {
                return Some(Some(cursor + 2));
            }
            cursor += 1;
        }
        return None;
    }
    Some(None)
}

fn skip_comments(data: &[u8], mut pos: usize) -> Option<usize> {
    loop {
        let after_ws = skip_ws(data, pos);
        if !data[after_ws..].starts_with(b"<!--") {
            return Some(after_ws);
        }
        let body = after_ws + 4;
        let close = find_bytes(&data[body..], b"-->")?;
        pos = body + close + 3;
    }
}

fn starts_with_ignore_case(data: &[u8], needle: &[u8]) -> bool {
    data.len() >= needle.len() && data[..needle.len()].eq_ignore_ascii_case(needle)
}

fn html_magic_gate(data: &[u8]) -> Option<usize> {
    let mut pos = skip_bom(data, 0);
    pos = skip_ws(data, pos);
    if let Some(next) = skip_xml_pi(data, pos)? {
        pos = skip_ws(data, next);
    }
    pos = skip_comments(data, pos)?;
    if starts_with_ignore_case(&data[pos..], b"<!DOCTYPE") {
        let mut p = pos + 9;
        let ws_start = p;
        p = skip_ws(data, p);
        if p == ws_start || !starts_with_ignore_case(&data[p..], b"html") {
            return None;
        }
        let after = p + 4;
        if after < data.len() && (is_ws(data[after]) || data[after] == b'>') {
            return Some(after);
        }
        return None;
    }
    if starts_with_ignore_case(&data[pos..], b"<html") {
        let after = pos + 5;
        if after < data.len() && (is_ws(data[after]) || data[after] == b'>') {
            return Some(after);
        }
    }
    None
}

/// Strict HTML magic rule from `lib/marcel/magic/definitions.rb`.
pub(crate) fn looks_like_html(data: &[u8]) -> bool {
    html_magic_gate(data).is_some()
}

fn parse_xhtml_attr_name(data: &[u8], pos: usize) -> Option<(usize, usize)> {
    let first = *data.get(pos)?;
    if !(first.is_ascii_alphabetic() || first == b'_' || first == b':') {
        return None;
    }
    let mut end = pos + 1;
    while let Some(&byte) = data.get(end) {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b':' | b'.' | b'-') {
            end += 1;
        } else {
            break;
        }
    }
    Some((pos, end))
}

/// Strict XHTML magic rule: lowercase names, a valid quoted attribute list,
/// and a final `xmlns` attribute with the XHTML namespace.
pub(crate) fn looks_like_xhtml(data: &[u8]) -> bool {
    let mut pos = skip_bom(data, 0);
    pos = skip_ws(data, pos);
    if let Some(next) = skip_xml_pi(data, pos) {
        pos = skip_ws(data, next.unwrap_or(pos));
    } else {
        return false;
    }
    let Some(after_comments) = skip_comments(data, pos) else {
        return false;
    };
    pos = after_comments;
    if data[pos..].starts_with(b"<!DOCTYPE") {
        let mut p = pos + 9;
        let ws_start = p;
        p = skip_ws(data, p);
        if p == ws_start || !data[p..].starts_with(b"html") {
            return false;
        }
        p += 4;
        if p < data.len() && is_ws(data[p]) {
            p = skip_ws(data, p);
            while p < data.len() && data[p] != b'>' {
                p += 1;
            }
        }
        if p >= data.len() || data[p] != b'>' {
            return false;
        }
        p += 1;
        p = skip_ws(data, p);
        let Some(next) = skip_comments(data, p) else {
            return false;
        };
        pos = next;
    }
    if !data[pos..].starts_with(b"<html") {
        return false;
    }
    let after_tag = pos + 5;
    if after_tag >= data.len() || !(is_ws(data[after_tag]) || data[after_tag] == b'>') {
        return false;
    }
    let mut cursor = after_tag;
    loop {
        let ws_end = skip_ws(data, cursor);
        if ws_end == cursor {
            return false;
        }
        let Some((name_start, name_end)) = parse_xhtml_attr_name(data, ws_end) else {
            return false;
        };
        let mut p = skip_ws(data, name_end);
        if data.get(p) != Some(&b'=') {
            return false;
        }
        p = skip_ws(data, p + 1);
        let quote = match data.get(p) {
            Some(&b'"') => b'"',
            Some(&b'\'') => b'\'',
            _ => return false,
        };
        let value_start = p + 1;
        let Some(close) = data[value_start..].iter().position(|&b| b == quote) else {
            return false;
        };
        let value_end = value_start + close;
        let name = &data[name_start..name_end];
        if name == b"xmlns" {
            return &data[value_start..value_end] == HTML_NAMESPACE;
        }
        if value_end + 1 > data.len() {
            return false;
        }
        cursor = value_end + 1;
    }
}

// Static table matching, used by the legacy helpers that return `&'static str`.
pub(crate) fn static_entries_match(data: &[u8], rules: &[Rule]) -> bool {
    !rules.is_empty() && rules.iter().any(|rule| static_rule_matches(data, rule))
}

fn static_rule_matches(data: &[u8], rule: &Rule) -> bool {
    static_value_matches(data, rule.offset, &rule.pattern)
        && (rule.children.is_empty() || static_entries_match(data, rule.children))
}

fn static_value_matches(data: &[u8], offset: Offset, pattern: &Pattern) -> bool {
    match pattern {
        Pattern::Never => false,
        Pattern::Bytes(value) => {
            let converted = match offset {
                Offset::At(start) => MagicOffset::At(start as i64),
                Offset::Range(start, end) => MagicOffset::Range(start as i64, end as i64),
            };
            bytes_match_with_offsets(data, converted, value)
        }
        Pattern::Html => static_regex_slice(data, offset).is_some_and(looks_like_html),
        Pattern::Xhtml => static_regex_slice(data, offset).is_some_and(looks_like_xhtml),
        Pattern::Bzip2 => static_regex_slice(data, offset).is_some_and(has_bzip2_magic),
        Pattern::Hprof => static_regex_slice(data, offset).is_some_and(has_hprof_magic),
        Pattern::HprofText => static_regex_slice(data, offset).is_some_and(has_hprof_text_magic),
    }
}

fn static_regex_slice(data: &[u8], offset: Offset) -> Option<&[u8]> {
    let converted = match offset {
        Offset::At(start) => MagicOffset::At(start as i64),
        Offset::Range(start, end) => MagicOffset::Range(start as i64, end as i64),
    };
    regex_slice(data, converted)
}

pub(crate) fn static_first_magic(data: &[u8]) -> Option<&'static str> {
    super::data::MAGIC
        .iter()
        .find(|entry: &&MagicEntry| static_entries_match(data, entry.rules))
        .map(|entry| entry.type_name)
}
