//! A focused port of the Rinku autolinking gem.
//!
//! Finds `http://`, `https://` and `www.` URLs in HTML text and optionally
//! email addresses. The HTML-preserving functions keep existing tags as-is and
//! skip anchors, code, pre, script, style, textarea, kbd and tt content; they
//! assume trusted HTML. The `auto_link_plain` functions treat input as plain
//! text, escape all HTML and are safe for untrusted input. Generated links
//! escape their URL and visible text in every mode.

const SKIP_TAGS: &[&str] = &[
    "a", "code", "pre", "script", "style", "textarea", "kbd", "tt",
];

const VOID_TAGS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

use crate::html::{escape_attr, escape_text};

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
    {
        candidate.to_string()
    } else {
        format!("http://{candidate}")
    };
    Some((candidate, href, candidate.len()))
}

fn is_local_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'%' | b'+' | b'-')
}

fn is_domain_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'.'
}

fn match_email(rest: &str) -> Option<(&str, usize)> {
    let bytes = rest.as_bytes();
    let mut local_end = 0;
    while local_end < bytes.len() && is_local_byte(bytes[local_end]) {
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
    while pos < bytes.len() && is_domain_byte(bytes[pos]) {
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

fn tag_info(tag: &str) -> Option<(bool, bool, String)> {
    let inner = tag.strip_prefix('<')?.strip_suffix('>')?.trim();
    if inner.is_empty() {
        return None;
    }
    if inner.starts_with('!') || inner.starts_with('?') {
        return Some((false, true, "!".to_string()));
    }
    let closing = inner.starts_with('/');
    let body = if closing {
        inner[1..].trim_start()
    } else {
        inner
    };
    let name: String = body
        .chars()
        .take_while(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | ':'))
        .collect();
    if name.is_empty()
        || !name
            .chars()
            .next()
            .map(|ch| ch.is_ascii_alphabetic())
            .unwrap_or(false)
    {
        return None;
    }
    let lower = name.to_ascii_lowercase();
    let self_closing = inner.ends_with('/') || VOID_TAGS.contains(&lower.as_str());
    Some((closing, self_closing, lower))
}

fn process_html(input: &str, link_urls: bool, link_emails: bool) -> String {
    let mut out = String::new();
    let mut i = 0;
    let mut skip_tag: Option<String> = None;
    while i < input.len() {
        if input[i..].starts_with('<') {
            if skip_tag.is_none()
                && (starts_with_ignore_ascii_case(&input[i..], "<http://")
                    || starts_with_ignore_ascii_case(&input[i..], "<https://"))
            {
                if let Some(relative_end) = input[i..].find('>') {
                    let inner = &input[i + 1..i + relative_end];
                    if !inner.is_empty()
                        && !inner
                            .chars()
                            .any(|ch| ch.is_whitespace() || matches!(ch, '<' | '"' | '\''))
                    {
                        out.push_str("<a href=\"");
                        out.push_str(&escape_attr(inner));
                        out.push_str("\">");
                        out.push_str(&escape_text(inner));
                        out.push_str("</a>");
                        i += relative_end + 1;
                        continue;
                    }
                }
            }
            if let Some(relative_end) = input[i..].find('>') {
                let end = i + relative_end;
                let tag = &input[i..=end];
                if let Some((closing, self_closing, name)) = tag_info(tag) {
                    out.push_str(tag);
                    if closing {
                        if skip_tag.as_deref() == Some(name.as_str()) {
                            skip_tag = None;
                        }
                    } else if !self_closing
                        && SKIP_TAGS.contains(&name.as_str())
                        && skip_tag.is_none()
                    {
                        skip_tag = Some(name);
                    }
                    i = end + 1;
                    continue;
                }
            }
            if skip_tag.is_some() {
                out.push('<');
            } else {
                out.push_str("&lt;");
            }
            i += 1;
            continue;
        }
        let next_tag = input[i..]
            .find('<')
            .map(|offset| i + offset)
            .unwrap_or(input.len());
        let text = &input[i..next_tag];
        if skip_tag.is_some() {
            out.push_str(text);
        } else {
            link_text(text, link_urls, link_emails, false, &mut out);
        }
        i = next_tag;
    }
    out
}

/// Autolink URLs in trusted HTML text. Existing tags and anchors are preserved.
pub fn auto_link(input: &str) -> String {
    process_html(input, true, false)
}

/// Autolink email addresses in trusted HTML text. Existing tags and anchors are preserved.
pub fn auto_link_email_addresses(input: &str) -> String {
    process_html(input, false, true)
}

/// Autolink URLs and email addresses in trusted HTML text.
pub fn auto_link_all(input: &str) -> String {
    process_html(input, true, true)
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

    #[test]
    fn autolinks_urls_and_trims_sentence_punctuation() {
        assert_eq!(
            auto_link("Visit http://example.com."),
            "Visit <a href=\"http://example.com\">http://example.com</a>."
        );
        assert_eq!(
            auto_link("See (https://example.com/a_(b))!"),
            "See (<a href=\"https://example.com/a_(b)\">https://example.com/a_(b)</a>)!"
        );
    }

    #[test]
    fn autolinks_www_and_escapes_query_strings() {
        assert_eq!(
            auto_link("www.example.com and http://example.com/?a=1&b=2"),
            "<a href=\"http://www.example.com\">www.example.com</a> and <a href=\"http://example.com/?a=1&amp;b=2\">http://example.com/?a=1&amp;b=2</a>"
        );
        assert_eq!(
            auto_link("email: user@example.com"),
            "email: user@example.com"
        );
    }

    #[test]
    fn preserves_existing_anchors_tags_and_skipped_elements() {
        let html = "<p>Go to <a href=\"http://old.example\">http://old.example</a> now.</p>";
        assert_eq!(
            auto_link(html),
            "<p>Go to <a href=\"http://old.example\">http://old.example</a> now.</p>"
        );
        let cited = "<code>http://example.com</code> and http://open.example";
        assert_eq!(
            auto_link(cited),
            "<code>http://example.com</code> and <a href=\"http://open.example\">http://open.example</a>"
        );
        assert_eq!(
            auto_link("<img src=\"http://example.com/a.png\">"),
            "<img src=\"http://example.com/a.png\">"
        );
    }

    #[test]
    fn email_linking_has_dedicated_and_combined_modes() {
        assert_eq!(
            auto_link_email_addresses("Mail user@example.com now"),
            "Mail <a href=\"mailto:user@example.com\">user@example.com</a> now"
        );
        assert_eq!(
            auto_link_all("Try http://example.com or a.b+tag@example.co.uk."),
            "Try <a href=\"http://example.com\">http://example.com</a> or <a href=\"mailto:a.b+tag@example.co.uk\">a.b+tag@example.co.uk</a>."
        );
        assert_eq!(auto_link_all("not-an-email@ local"), "not-an-email@ local");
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
        assert_eq!(
            auto_link("<https://example.com>"),
            "<a href=\"https://example.com\">https://example.com</a>"
        );
        assert_eq!(auto_link("2 < 3 > 1"), "2 &lt; 3 > 1");
    }
}
