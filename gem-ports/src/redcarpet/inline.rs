//! Inline Markdown parsing for the optioned Redcarpet engine.

use super::parity::{escape_href, escape_text, Document};

const MAX_INLINE_DEPTH: usize = 64;

fn next_char(input: &str, index: usize) -> Option<char> {
    input.get(index..)?.chars().next()
}

fn escalation_mask(input: &str, index: usize) -> bool {
    input
        .get(..index)
        .and_then(|s| s.chars().next_back())
        .map(|c| c.is_alphanumeric())
        .unwrap_or(false)
}

fn is_space(c: char) -> bool {
    c.is_whitespace()
}

fn is_escapable(c: char) -> bool {
    c.is_ascii_punctuation()
}

pub(super) fn find_ticks_end(after: &str, count: usize) -> Option<usize> {
    let bytes = after.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            let start = i;
            while i < bytes.len() && bytes[i] == b'`' {
                i += 1;
            }
            if i - start == count {
                return Some(start);
            }
        } else {
            i += 1;
        }
    }
    None
}

/// Find the closing `]` for a bracketed label. Code spans and escapes are
/// skipped so that code spans take precedence over link brackets.
pub(super) fn find_label_end(input: &str) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut i = 1usize;
    let mut depth = 1usize;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                i += 1;
                if i < bytes.len() {
                    let ch = input[i..].chars().next().unwrap();
                    i += ch.len_utf8();
                }
            }
            b'`' => {
                let start = i;
                while i < bytes.len() && bytes[i] == b'`' {
                    i += 1;
                }
                let count = i - start;
                if let Some(rel) = find_ticks_end(&input[i..], count) {
                    i += rel + count;
                }
            }
            b'[' => {
                depth += 1;
                i += 1;
            }
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
                i += 1;
            }
            _ => {
                i += input[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            }
        }
    }
    None
}

pub(super) struct Target {
    pub(super) url: String,
    pub(super) title: Option<String>,
    pub(super) consumed: usize,
}

fn unescape_backslashes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if let Some(next) = chars.next() {
                out.push(next);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn parse_title(rest: &str) -> Option<String> {
    let trimmed = rest.trim();
    if trimmed.is_empty() {
        return Some(String::new());
    }
    let first = trimmed.chars().next()?;
    let last = trimmed.chars().next_back()?;
    let valid = (first == '"' && last == '"')
        || (first == '\'' && last == '\'')
        || (first == '(' && last == ')');
    if valid && trimmed.len() >= 2 {
        let inner = &trimmed[first.len_utf8()..trimmed.len() - last.len_utf8()];
        Some(unescape_backslashes(inner))
    } else {
        None
    }
}

pub(super) fn parse_paren_target(after: &str) -> Option<Target> {
    let bytes = after.as_bytes();
    if bytes.first() != Some(&b'(') {
        return None;
    }
    let mut i = 1usize;
    let mut depth = 1usize;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                i += 1;
                if i < bytes.len() {
                    i += after[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                }
            }
            b'(' => {
                depth += 1;
                i += 1;
            }
            b')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                i += 1;
            }
            _ => {
                i += after[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            }
        }
    }
    if depth != 0 {
        return None;
    }
    let inner = &after[1..i];
    let consumed = i + 1;
    let trimmed = inner.trim();
    let (raw_url, rest) = if let Some(stripped) = trimmed.strip_prefix('<') {
        let close = stripped.find('>')?;
        (&stripped[..close], &stripped[close + 1..])
    } else {
        let mut end = trimmed.len();
        let mut escaped = false;
        for (pos, ch) in trimmed.char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            if ch == '\\' {
                escaped = true;
                continue;
            }
            if is_space(ch) {
                end = pos;
                break;
            }
        }
        (&trimmed[..end], &trimmed[end..])
    };
    let title = if rest.trim().is_empty() {
        None
    } else {
        Some(parse_title(rest)?)
    };
    let url = unescape_backslashes(raw_url);
    Some(Target {
        url,
        title,
        consumed,
    })
}

pub(super) fn normalize_ref(label: &str) -> String {
    let mut out = String::new();
    let mut last_space = true;
    for ch in label.trim().chars() {
        if ch.is_whitespace() {
            if !last_space {
                out.push(' ');
            }
            last_space = true;
        } else {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
            last_space = false;
        }
    }
    out
}

struct LinkResult {
    output: String,
    consumed: usize,
}

fn render_image(doc: &Document, url: &str, title: Option<&str>, label: &str) -> Option<String> {
    if doc.opt.no_images {
        return Some(escape_text(label));
    }
    if !doc.url_allowed(url) {
        return Some(escape_text(label));
    }
    let mut out = String::from("<img src=\"");
    out.push_str(&escape_href(url));
    out.push_str("\" alt=\"");
    out.push_str(&escape_text(label));
    if let Some(title) = title.filter(|t| !t.is_empty()) {
        out.push_str("\" title=\"");
        out.push_str(&escape_text(title));
    }
    out.push_str(if doc.opt.xhtml { "\"/>" } else { "\">" });
    Some(out)
}

fn try_link(doc: &mut Document, rest: &str, depth: usize, image: bool) -> Option<LinkResult> {
    let bracket = if image { &rest[1..] } else { rest };
    if !bracket.starts_with('[') {
        return None;
    }
    let end = find_label_end(bracket)?;
    let label = &bracket[1..end];
    let after = &bracket[end + 1..];

    let (target, total_prefix) = if let Some(rel) = parse_paren_target(after) {
        let consumed = end + 1 + rel.consumed;
        (
            Target {
                url: rel.url,
                title: rel.title,
                consumed,
            },
            if image { 1 } else { 0 },
        )
    } else if let Some(tail) = after.strip_prefix('[') {
        let close = tail.find(']')?;
        let raw_id = &tail[..close];
        let id = if raw_id.trim().is_empty() {
            normalize_ref(label)
        } else {
            normalize_ref(raw_id)
        };
        let def = doc.refs.get(&id)?.clone();
        (
            Target {
                url: def.url,
                title: def.title,
                consumed: end + close + 3,
            },
            if image { 1 } else { 0 },
        )
    } else {
        let def = doc.refs.get(&normalize_ref(label)).cloned()?;
        (
            Target {
                url: def.url,
                title: def.title,
                consumed: end + 1,
            },
            if image { 1 } else { 0 },
        )
    };
    let consumed = target.consumed + total_prefix;
    let original = &rest[..consumed];

    if image {
        if doc.opt.no_images {
            return Some(LinkResult {
                output: escape_text(original),
                consumed,
            });
        }
        let rendered = render_image(doc, &target.url, target.title.as_deref(), label);
        // An unsafe image target still consumes the image syntax; no image tag is emitted.
        if !doc.url_allowed(&target.url) {
            return Some(LinkResult {
                output: escape_text(original),
                consumed,
            });
        }
        return Some(LinkResult {
            output: rendered.unwrap_or_else(|| escape_text(label)),
            consumed,
        });
    }

    if !doc.url_allowed(&target.url) || doc.opt.no_links {
        return Some(LinkResult {
            output: escape_text(original),
            consumed,
        });
    }
    let label_html = render_inline_depth(doc, label, depth + 1);
    let output = doc.anchor(&target.url, target.title.as_deref(), &label_html, None);
    Some(LinkResult { output, consumed })
}

fn try_angle(doc: &mut Document, rest: &str) -> Option<(String, usize)> {
    let bytes = rest.as_bytes();
    let mut i = 1usize;
    while i < bytes.len() {
        if bytes[i] == b'>' {
            break;
        }
        if bytes[i] == b'\n' {
            return None;
        }
        i += rest[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
    }
    if i >= bytes.len() {
        return None;
    }
    let inside = &rest[1..i];
    let consumed = i + 1;
    let lower = inside.to_ascii_lowercase();
    let is_url = lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("ftp://")
        || lower.starts_with("mailto:");
    let is_email = !inside.contains(' ')
        && !inside.contains('<')
        && inside.contains('@')
        && inside
            .split('@')
            .nth(1)
            .map(|d| d.contains('.'))
            .unwrap_or(false);
    if is_url {
        if !doc.url_allowed(inside) {
            return Some((escape_text(&rest[..consumed]), consumed));
        }
        let (href, label) = if lower.starts_with("mailto:") {
            (inside.to_string(), &inside[7..])
        } else {
            (inside.to_string(), inside)
        };
        let label_html = escape_text(label);
        let output = doc.anchor(&href, None, &label_html, None);
        return Some((output, consumed));
    }
    if is_email {
        let href = format!("mailto:{inside}");
        let output = doc.anchor(&href, None, &escape_text(inside), None);
        return Some((output, consumed));
    }
    if inside.starts_with('!')
        || inside.starts_with('?')
        || inside.starts_with('/')
        || inside.starts_with(|c: char| c.is_ascii_alphabetic())
    {
        let output = doc.raw_html(&rest[..consumed]);
        return Some((output, consumed));
    }
    None
}

fn is_token_boundary(prev: Option<char>) -> bool {
    match prev {
        None => true,
        Some(c) => {
            c.is_whitespace()
                || matches!(
                    c,
                    '(' | '[' | '{' | '<' | '>' | '*' | '_' | '~' | '"' | '\'' | ':' | '=' | ','
                )
        }
    }
}

fn trim_autolink(token: &str) -> &str {
    let mut end = token.len();
    loop {
        let slice = &token[..end];
        let Some(last) = slice.chars().next_back() else {
            break;
        };
        if matches!(last, '.' | ',' | ':' | ';' | '!' | '?' | '\'' | '"') {
            end -= last.len_utf8();
            continue;
        }
        if last == ')' || last == ']' || last == '}' {
            let open = match last {
                ')' => '(',
                ']' => '[',
                _ => '{',
            };
            let opens = slice.chars().filter(|c| *c == open).count();
            let closes = slice.chars().filter(|c| *c == last).count();
            if closes > opens {
                end -= last.len_utf8();
                continue;
            }
        }
        break;
    }
    &token[..end]
}

fn scan_url_token(input: &str) -> usize {
    let mut i = 0;
    while i < input.len() {
        let ch = input[i..].chars().next().unwrap();
        if ch.is_whitespace() || matches!(ch, '<' | '>' | '"' | '\'' | '`') {
            break;
        }
        i += ch.len_utf8();
    }
    i
}

fn try_autolink(doc: &mut Document, rest: &str, prev: Option<char>) -> Option<(String, usize)> {
    let lower = rest.to_ascii_lowercase();
    let scheme_len = if lower.starts_with("https://") {
        Some(8)
    } else if lower.starts_with("http://") {
        Some(7)
    } else if lower.starts_with("ftp://") {
        Some(6)
    } else {
        None
    };
    if let Some(len) = scheme_len {
        if !is_token_boundary(prev) {
            return None;
        }
        let raw = scan_url_token(rest);
        let trimmed = trim_autolink(&rest[..raw]);
        if trimmed.len() <= len {
            return None;
        }
        if !doc.url_allowed(trimmed) {
            return None;
        }
        let output = doc.anchor(trimmed, None, &escape_text(trimmed), Some("url"));
        return Some((output, trimmed.len()));
    }
    if lower.starts_with("www.") {
        if !is_token_boundary(prev) {
            return None;
        }
        let raw = scan_url_token(rest);
        let trimmed = trim_autolink(&rest[..raw]);
        if trimmed.len() <= 4 {
            return None;
        }
        let href = format!("http://{trimmed}");
        let output = doc.anchor(&href, None, &escape_text(trimmed), Some("url"));
        return Some((output, trimmed.len()));
    }
    // Email address. It must start at a boundary and contain an @.
    if let Some(first) = rest.chars().next() {
        if first.is_ascii_alphanumeric() && is_token_boundary(prev) {
            let token_len = rest
                .find(|c: char| {
                    c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | '(' | ')' | '[' | ']')
                })
                .unwrap_or(rest.len());
            let token = &rest[..token_len];
            let trimmed = trim_autolink(token);
            if let Some((local, domain)) = trimmed.split_once('@') {
                let valid_local = !local.is_empty()
                    && !local.starts_with('.')
                    && !local.ends_with('.')
                    && local.matches('_').count() < 2
                    && local
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || ".!#$%&'*+/=?^_`{|}~-".contains(c));
                let valid_domain = domain.contains('.')
                    && domain
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.');
                if valid_local && valid_domain {
                    let href = format!("mailto:{trimmed}");
                    let output = doc.anchor(&href, None, &escape_text(trimmed), Some("email"));
                    return Some((output, trimmed.len()));
                }
            }
        }
    }
    None
}

pub(super) fn advance_escaped(input: &str, index: usize) -> usize {
    let mut next = index + 1;
    if next < input.len() {
        next += input[next..]
            .chars()
            .next()
            .map(|c| c.len_utf8())
            .unwrap_or(0);
    }
    next
}

pub(super) fn find_delimiter(after: &str, delim: &str, underscore_no_intra: bool) -> Option<usize> {
    let bytes = after.as_bytes();
    let mut i = 0usize;
    let needle = delim.as_bytes();
    while i + needle.len() <= bytes.len() {
        if bytes[i] == b'\\' {
            i = advance_escaped(after, i);
            continue;
        }
        if bytes[i] == b'`' {
            let start = i;
            while i < bytes.len() && bytes[i] == b'`' {
                i += 1;
            }
            let count = i - start;
            if let Some(rel) = find_ticks_end(&after[i..], count) {
                i += rel + count;
            }
            continue;
        }
        if &bytes[i..i + needle.len()] == needle {
            let end_ok = if underscore_no_intra {
                after
                    .get(i + needle.len()..)
                    .and_then(|s| s.chars().next())
                    .map(|c| !c.is_alphanumeric())
                    .unwrap_or(true)
            } else {
                true
            };
            // Do not close on the start of a longer delimiter run, and a
            // closing delimiter cannot follow whitespace.
            let longer_left = bytes.get(i.wrapping_sub(1)) == Some(&needle[0]);
            let prev_is_space = after[..i]
                .chars()
                .next_back()
                .map(|c| c.is_whitespace())
                .unwrap_or(true);
            if end_ok && !longer_left && !prev_is_space && i > 0 {
                return Some(i);
            }
        }
        i += after[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
    }
    None
}

fn find_simple_close(after: &str, delimiter: &str) -> Option<usize> {
    let mut i = 0;
    while i < after.len() {
        if after[i..].starts_with('\\') {
            i = advance_escaped(after, i);
            continue;
        }
        if after[i..].starts_with(delimiter) && i > 0 {
            return Some(i);
        }
        i += after[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
    }
    None
}

fn find_unescaped_quote(after: &str) -> Option<usize> {
    let mut i = 0;
    while i < after.len() {
        let ch = after[i..].chars().next().unwrap();
        if ch == '\\' {
            i += 1;
            if i < after.len() {
                i += after[i..].chars().next().unwrap().len_utf8();
            }
            continue;
        }
        if ch == '"' {
            return Some(i);
        }
        i += ch.len_utf8();
    }
    None
}

fn render_inline_impl(doc: &mut Document, input: &str, depth: usize) -> String {
    if depth >= MAX_INLINE_DEPTH {
        return escape_text(input);
    }
    let mut out = String::with_capacity(input.len() + 16);
    let mut i = 0usize;
    while i < input.len() {
        let rest = &input[i..];
        let ch = rest.chars().next().unwrap();
        let prev = input[..i].chars().next_back();
        match ch {
            '\\' => {
                let next = next_char(input, i + 1);
                if let Some(next) = next.filter(|c| is_escapable(*c)) {
                    out.push_str(&escape_text(&next.to_string()));
                    i += 1 + next.len_utf8();
                } else {
                    out.push('\\');
                    i += 1;
                }
            }
            '`' => {
                let ticks = rest.chars().take_while(|c| *c == '`').count();
                let after = &rest[ticks..];
                if let Some(close) = find_ticks_end(after, ticks) {
                    let content = after[..close].trim_matches(' ');
                    if doc.opt.prettify {
                        out.push_str("<code class=\"prettyprint\">");
                    } else {
                        out.push_str("<code>");
                    }
                    if doc.opt.hard_wrap {
                        let break_tag = if doc.opt.xhtml { "<br/>\n" } else { "<br>\n" };
                        let mut first = true;
                        for part in content.split('\n') {
                            if !first {
                                out.push_str(break_tag);
                            }
                            out.push_str(&escape_text(part));
                            first = false;
                        }
                    } else {
                        out.push_str(&escape_text(content));
                    }
                    out.push_str("</code>");
                    i += ticks + close + ticks;
                } else {
                    out.push_str(&escape_text(&rest[..ticks]));
                    i += ticks;
                }
            }
            '!' if rest.starts_with("![") => {
                if let Some(link) = try_link(doc, rest, depth, true) {
                    out.push_str(&link.output);
                    i += link.consumed;
                } else {
                    out.push('!');
                    i += 1;
                }
            }
            '[' => {
                if doc.ext.footnotes && rest.starts_with("[^") {
                    if let Some(close) = rest[2..].find(']') {
                        let id = &rest[2..2 + close];
                        if doc.foot_defs.contains_key(id) {
                            let number = if let Some(n) = doc.foot_numbers.get(id) {
                                *n
                            } else {
                                let n = doc.foot_order.len() + 1;
                                doc.foot_numbers.insert(id.to_string(), n);
                                doc.foot_order.push(id.to_string());
                                n
                            };
                            out.push_str(&format!(
                                "<sup id=\"fnref{number}\"><a href=\"#fn{number}\">{number}</a></sup>"
                            ));
                            i += 2 + close + 1;
                            continue;
                        }
                    }
                }
                if let Some(link) = try_link(doc, rest, depth, false) {
                    out.push_str(&link.output);
                    i += link.consumed;
                } else {
                    out.push('[');
                    i += 1;
                }
            }
            '<' => {
                if let Some((rendered, consumed)) = try_angle(doc, rest) {
                    out.push_str(&rendered);
                    i += consumed;
                } else {
                    out.push_str("&lt;");
                    i += 1;
                }
            }
            '\n' => {
                let break_tag = if doc.opt.xhtml { "<br/>" } else { "<br>" };
                if out.ends_with("  ") {
                    out.truncate(out.len() - 2);
                    out.push_str(break_tag);
                    if doc.opt.hard_wrap {
                        out.push_str(break_tag);
                    }
                    out.push('\n');
                } else if doc.opt.hard_wrap {
                    out.push_str(break_tag);
                    out.push('\n');
                } else {
                    out.push('\n');
                }
                i += 1;
            }
            '&' => {
                // Keep existing entities intact; escape a bare ampersand.
                let mut j = i + 1;
                let valid = if input[j..].starts_with('#') {
                    j += 1;
                    let hex = input[j..].starts_with(['x', 'X']);
                    if hex {
                        j += 1;
                    }
                    let start_digits = j;
                    while j < input.len() {
                        let c = input[j..].chars().next().unwrap();
                        if (hex && c.is_ascii_hexdigit()) || (!hex && c.is_ascii_digit()) {
                            j += c.len_utf8();
                        } else {
                            break;
                        }
                    }
                    j > start_digits && input[j..].starts_with(';')
                } else {
                    while j < input.len() {
                        let c = input[j..].chars().next().unwrap();
                        if c.is_ascii_alphanumeric() {
                            j += c.len_utf8();
                        } else {
                            break;
                        }
                    }
                    j > i + 1 && input[j..].starts_with(';')
                };
                if valid {
                    out.push_str(&input[i..=j]);
                    i = j + 1;
                } else {
                    out.push_str("&amp;");
                    i += 1;
                }
            }
            '"' if doc.ext.quote => {
                if let Some(close) = find_unescaped_quote(&rest[1..]) {
                    let inner = &rest[1..1 + close];
                    if !inner.is_empty() {
                        let content = render_inline_depth(doc, inner, depth + 1);
                        out.push_str("<q>");
                        out.push_str(&content);
                        out.push_str("</q>");
                        i += 1 + close + 1;
                        continue;
                    }
                }
                out.push_str("&quot;");
                i += 1;
            }
            '~' if doc.ext.strikethrough && rest.starts_with("~~") => {
                if let Some(close) = find_simple_close(&rest[2..], "~~") {
                    let inner = &rest[2..2 + close];
                    out.push_str("<del>");
                    out.push_str(&render_inline_depth(doc, inner, depth + 1));
                    out.push_str("</del>");
                    i += 2 + close + 2;
                } else {
                    out.push_str("~~");
                    i += 2;
                }
            }
            '~' if doc.ext.strikethrough => {
                out.push('~');
                i += 1;
            }
            '=' if doc.ext.highlight && rest.starts_with("==") => {
                if let Some(close) = find_simple_close(&rest[2..], "==") {
                    let inner = &rest[2..2 + close];
                    out.push_str("<mark>");
                    out.push_str(&render_inline_depth(doc, inner, depth + 1));
                    out.push_str("</mark>");
                    i += 2 + close + 2;
                } else {
                    out.push_str("==");
                    i += 2;
                }
            }
            '^' if doc.ext.superscript => {
                if let Some(tail) = rest.strip_prefix("^(") {
                    if let Some(close) = tail.find(')') {
                        let inner = &tail[..close];
                        out.push_str("<sup>");
                        out.push_str(&render_inline_depth(doc, inner, depth + 1));
                        out.push_str("</sup>");
                        i += 2 + close + 1;
                        continue;
                    }
                }
                let len = rest[1..]
                    .find(|c: char| {
                        c.is_whitespace() || matches!(c, '^' | '*' | '_' | '[' | ']' | '(' | ')')
                    })
                    .map(|p| p + 1)
                    .unwrap_or(rest.len());
                if len > 1 {
                    out.push_str("<sup>");
                    out.push_str(&escape_text(&rest[1..len]));
                    out.push_str("</sup>");
                    i += len;
                } else {
                    out.push('^');
                    i += 1;
                }
            }
            '*' | '_' => {
                let same = rest.chars().take_while(|c| *c == ch).count();
                let count = if same >= 3 {
                    3
                } else if same == 2 {
                    2
                } else {
                    1
                };
                let delimiter = &rest[..count];
                let intra_forbidden = ch == '_' && doc.ext.no_intra_emphasis;
                let previous_word = escalation_mask(input, i);
                let next_space = rest[count..].chars().next().map(is_space).unwrap_or(true);
                let can_open = !next_space && !(intra_forbidden && previous_word);
                if can_open {
                    // A single delimiter should not steal the first character of a double delimiter.
                    let search_delim = delimiter;
                    if let Some(close) =
                        find_delimiter(&rest[count..], search_delim, intra_forbidden)
                    {
                        let inner = &rest[count..count + close];
                        let rendered = render_inline_depth(doc, inner, depth + 1);
                        let (open, end) = if count == 3 {
                            ("<strong><em>", "</em></strong>")
                        } else if count == 2 {
                            ("<strong>", "</strong>")
                        } else if ch == '_' && doc.ext.underline {
                            ("<u>", "</u>")
                        } else {
                            ("<em>", "</em>")
                        };
                        out.push_str(open);
                        out.push_str(&rendered);
                        out.push_str(end);
                        i += count + close + count;
                        continue;
                    }
                }
                let take = if count == 3 && ch == '*' {
                    2.min(same)
                } else {
                    1
                };
                out.push_str(&escape_text(&rest[..take]));
                i += take;
            }
            _ => {
                if doc.ext.autolink {
                    if let Some((rendered, consumed)) = try_autolink(doc, rest, prev) {
                        out.push_str(&rendered);
                        i += consumed;
                        continue;
                    }
                }
                let autolink = doc.ext.autolink;
                if autolink && ch.is_whitespace() {
                    out.push_str(&escape_text(&ch.to_string()));
                    i += ch.len_utf8();
                    continue;
                }
                let special = |c: char| {
                    matches!(
                        c,
                        '\\' | '`'
                            | '!'
                            | '['
                            | '<'
                            | '&'
                            | '\n'
                            | '*'
                            | '_'
                            | '~'
                            | '='
                            | '"'
                            | '^'
                            | '>'
                    ) || (autolink && c.is_whitespace())
                };
                let mut end = i + ch.len_utf8();
                while end < input.len() {
                    let c = input[end..].chars().next().unwrap();
                    if special(c) || c == '\'' {
                        break;
                    }
                    end += c.len_utf8();
                }
                let run = &input[i..end];
                for c in run.chars() {
                    match c {
                        '\'' => out.push_str("&#39;"),
                        '>' => out.push_str("&gt;"),
                        _ => out.push_str(&escape_text(&c.to_string())),
                    }
                }
                i = end;
            }
        }
    }
    out
}

pub(super) fn render_inline_depth(doc: &mut Document, input: &str, depth: usize) -> String {
    render_inline_impl(doc, input, depth)
}

pub(super) fn render_inline(doc: &mut Document, input: &str) -> String {
    render_inline_impl(doc, input, 0)
}
