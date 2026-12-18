//! A port of the Redcarpet Markdown renderer.
//!
//! The classic [`markdown`] helper keeps the original safe subset and tests.
//! The optioned [`Markdown`] engine supports Redcarpet extension flags
//! (`Extensions`) and HTML renderer options (`RenderOptions`): tables, fenced
//! code, autolinks, strikethrough, underline, highlight, quote, superscript,
//! footnotes, setext headings, reference links, nested lists, raw HTML
//! filtering/escaping, TOC anchors and link attributes. Raw HTML is safe by
//! default and dangerous URL schemes are always blocked.

mod inline;
mod options;
mod parity;
#[cfg(test)]
mod parity_tests;

pub use options::{Extensions, RenderOptions};
pub use parity::{markdown_with, strip_markdown, toc_markdown, Markdown};

use crate::html::{escape_attr, escape_text};

const MAX_NESTING: usize = 32;

fn fence_start(line: &str) -> Option<(char, usize, String)> {
    let trimmed = line.trim_start();
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let marker = trimmed.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let count = trimmed.chars().take_while(|ch| *ch == marker).count();
    if count < 3 {
        return None;
    }
    let info = trimmed[count..].trim();
    if marker == '`' && info.contains('`') {
        return None;
    }
    Some((marker, count, info.to_string()))
}

fn atx_heading(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim_start();
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let hashes = trimmed.chars().take_while(|ch| *ch == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &trimmed[hashes..];
    if !(rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t')) {
        return None;
    }
    Some((hashes, rest.trim()))
}

fn is_hrule(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.len() < 3 {
        return false;
    }
    let mut marker = None;
    let mut count = 0;
    for ch in trimmed.chars() {
        if ch.is_whitespace() {
            continue;
        }
        if !matches!(ch, '-' | '*' | '_') {
            return false;
        }
        match marker {
            None => marker = Some(ch),
            Some(existing) if existing != ch => return false,
            _ => {}
        }
        count += 1;
    }
    count >= 3
}

fn blockquote_line(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let rest = trimmed.strip_prefix('>')?;
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

fn unordered_item(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let marker = trimmed.chars().next()?;
    if !matches!(marker, '-' | '*' | '+') {
        return None;
    }
    let rest = &trimmed[marker.len_utf8()..];
    if rest.starts_with(' ') || rest.starts_with('\t') {
        Some(rest.trim_start())
    } else {
        None
    }
}

fn ordered_item(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim_start();
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let digits = trimmed.chars().take_while(|ch| ch.is_ascii_digit()).count();
    if digits == 0 || digits > 9 {
        return None;
    }
    let number = trimmed[..digits].parse::<usize>().ok()?;
    let rest = &trimmed[digits..];
    let marker = rest.chars().next()?;
    if marker != '.' && marker != ')' {
        return None;
    }
    let after = &rest[marker.len_utf8()..];
    if after.starts_with(' ') || after.starts_with('\t') {
        Some((number, after.trim_start()))
    } else {
        None
    }
}

fn starts_block(line: &str) -> bool {
    fence_start(line).is_some()
        || atx_heading(line).is_some()
        || is_hrule(line)
        || blockquote_line(line).is_some()
        || unordered_item(line).is_some()
        || ordered_item(line).is_some()
}

fn render_blocks(input: &str) -> String {
    render_blocks_depth(input, 0)
}

fn render_blocks_depth(input: &str, depth: usize) -> String {
    let lines: Vec<&str> = input.split('\n').collect();
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() {
            i += 1;
            continue;
        }
        if let Some((marker, count, info)) = fence_start(line) {
            i += 1;
            let mut code = String::new();
            while i < lines.len() {
                let trimmed = lines[i].trim_start();
                let close_count = trimmed.chars().take_while(|ch| *ch == marker).count();
                let indent = lines[i].len() - trimmed.len();
                if indent <= 3 && close_count >= count && trimmed[close_count..].trim().is_empty() {
                    i += 1;
                    break;
                }
                code.push_str(&escape_text(lines[i]));
                code.push('\n');
                i += 1;
            }
            let language = info.split_whitespace().next().unwrap_or("");
            if language.is_empty() {
                out.push_str("<pre><code>");
            } else {
                out.push_str(&format!(
                    "<pre><code class=\"language-{}\">",
                    escape_attr(language)
                ));
            }
            out.push_str(&code);
            out.push_str("</code></pre>\n");
            continue;
        }
        if let Some((level, text)) = atx_heading(line) {
            out.push_str(&format!("<h{level}>{}</h{level}>\n", render_inline(text)));
            i += 1;
            continue;
        }
        if is_hrule(line) {
            out.push_str("<hr />\n");
            i += 1;
            continue;
        }
        if blockquote_line(line).is_some() {
            let mut quoted = Vec::new();
            while i < lines.len() {
                if let Some(content) = blockquote_line(lines[i]) {
                    quoted.push(content);
                    i += 1;
                } else {
                    break;
                }
            }
            let inner = if depth >= MAX_NESTING {
                format!("<p>{}</p>\n", escape_text(&quoted.join("\n")))
            } else {
                render_blocks_depth(&quoted.join("\n"), depth + 1)
            };
            out.push_str("<blockquote>\n");
            out.push_str(&inner);
            out.push_str("</blockquote>\n");
            continue;
        }
        if unordered_item(line).is_some() {
            out.push_str("<ul>\n");
            while i < lines.len() {
                let Some(item) = unordered_item(lines[i]) else {
                    break;
                };
                out.push_str(&format!("<li>{}</li>\n", render_inline(item)));
                i += 1;
            }
            out.push_str("</ul>\n");
            continue;
        }
        if let Some((start, _)) = ordered_item(line) {
            if start == 1 {
                out.push_str("<ol>\n");
            } else {
                out.push_str(&format!("<ol start=\"{start}\">\n"));
            }
            while i < lines.len() {
                let Some((_, item)) = ordered_item(lines[i]) else {
                    break;
                };
                out.push_str(&format!("<li>{}</li>\n", render_inline(item)));
                i += 1;
            }
            out.push_str("</ol>\n");
            continue;
        }

        let mut paragraph = vec![line.trim()];
        i += 1;
        while i < lines.len() && !lines[i].trim().is_empty() && !starts_block(lines[i]) {
            paragraph.push(lines[i].trim());
            i += 1;
        }
        out.push_str("<p>");
        out.push_str(&render_inline(&paragraph.join("\n")));
        out.push_str("</p>\n");
    }
    out
}

/// Render Markdown text to HTML.
pub fn markdown(input: &str) -> String {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    render_blocks(&normalized)
}

/// Render inline Markdown text to HTML without block wrappers.
pub fn inline(input: &str) -> String {
    render_inline(input)
}

fn is_escapable(ch: char) -> bool {
    matches!(
        ch,
        '\\' | '`'
            | '*'
            | '_'
            | '{'
            | '}'
            | '['
            | ']'
            | '('
            | ')'
            | '#'
            | '+'
            | '-'
            | '.'
            | '!'
            | '<'
            | '>'
    )
}

fn previous_char(input: &str, index: usize) -> Option<char> {
    input[..index].chars().next_back()
}

fn parse_link(input: &str) -> Option<(&str, &str, usize)> {
    let rest = input.strip_prefix('[')?;
    let close = rest.find(']')?;
    let label = &rest[..close];
    let after_close = &rest[close + 1..];
    let after_open = after_close.strip_prefix('(')?;
    let mut depth = 0usize;
    let mut url_end = None;
    for (offset, ch) in after_open.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' if depth == 0 => {
                url_end = Some(offset);
                break;
            }
            ')' => depth -= 1,
            _ => {}
        }
    }
    let url_end = url_end?;
    let url = &after_open[..url_end];
    let consumed = 1 + close + 1 + 1 + url_end + 1;
    Some((label, url, consumed))
}

fn safe_url(raw: &str) -> Option<String> {
    let url = raw.trim();
    if url.is_empty() {
        return None;
    }
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("javascript:")
        || lower.starts_with("data:")
        || lower.starts_with("vbscript:")
    {
        return None;
    }
    let allowed = lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || lower.starts_with('/')
        || lower.starts_with('#')
        || lower.starts_with("./")
        || lower.starts_with("../")
        || !url.contains(':');
    allowed.then(|| escape_attr(url))
}

fn find_underscore_close(after: &str) -> Option<usize> {
    let mut search = 0;
    while let Some(relative) = after[search..].find('_') {
        let position = search + relative;
        let valid = after[position + 1..]
            .chars()
            .next()
            .map(|next| !next.is_alphanumeric())
            .unwrap_or(true);
        if valid {
            return Some(position);
        }
        search = position + 1;
    }
    None
}

fn render_inline(input: &str) -> String {
    render_inline_depth(input, 0)
}

fn render_inline_depth(input: &str, depth: usize) -> String {
    if depth >= MAX_NESTING {
        return escape_text(input);
    }
    let mut out = String::new();
    let mut i = 0;
    while i < input.len() {
        let rest = &input[i..];
        let ch = rest.chars().next().unwrap_or('\0');
        match ch {
            '\\' => {
                let mut chars = rest.chars();
                chars.next();
                if let Some(next) = chars.next() {
                    if is_escapable(next) {
                        out.push_str(&escape_text(&next.to_string()));
                        i += 1 + next.len_utf8();
                        continue;
                    }
                }
                out.push('\\');
                i += 1;
            }
            '`' => {
                let ticks = rest.chars().take_while(|c| *c == '`').count();
                let delimiter = &rest[..ticks];
                let after = &rest[ticks..];
                if let Some(close) = after.find(delimiter) {
                    out.push_str("<code>");
                    out.push_str(&escape_text(&after[..close]));
                    out.push_str("</code>");
                    i += ticks + close + ticks;
                } else {
                    out.push_str(&escape_text(delimiter));
                    i += ticks;
                }
            }
            '!' if rest.starts_with("![") => {
                if let Some((alt, url, consumed)) = parse_link(&rest[1..]) {
                    match safe_url(url) {
                        Some(url) => {
                            out.push_str(&format!(
                                "<img src=\"{url}\" alt=\"{}\" />",
                                escape_attr(alt)
                            ));
                        }
                        None => out.push_str(&escape_text(alt)),
                    }
                    i += 1 + consumed;
                } else {
                    out.push('!');
                    i += 1;
                }
            }
            '[' => {
                if let Some((label, url, consumed)) = parse_link(rest) {
                    match safe_url(url) {
                        Some(url) => {
                            out.push_str(&format!(
                                "<a href=\"{url}\">{}</a>",
                                render_inline_depth(label, depth + 1)
                            ));
                        }
                        None => out.push_str(&render_inline_depth(label, depth + 1)),
                    }
                    i += consumed;
                } else {
                    out.push('[');
                    i += 1;
                }
            }
            '*' | '_' => {
                let double =
                    ch == '*' && rest.starts_with("**") || ch == '_' && rest.starts_with("__");
                if ch == '_' {
                    let previous_is_word = previous_char(input, i)
                        .map(|c| c.is_alphanumeric())
                        .unwrap_or(false);
                    if previous_is_word {
                        out.push(ch);
                        i += 1;
                        continue;
                    }
                }
                let delimiter = if double {
                    if ch == '*' {
                        "**"
                    } else {
                        "__"
                    }
                } else if ch == '*' {
                    "*"
                } else {
                    "_"
                };
                let after = &rest[delimiter.len()..];
                let close = if delimiter == "_" {
                    find_underscore_close(after)
                } else {
                    after.find(delimiter)
                };
                if let Some(close) = close {
                    if close > 0 {
                        if double {
                            out.push_str("<strong>");
                            out.push_str(&render_inline_depth(&after[..close], depth + 1));
                            out.push_str("</strong>");
                        } else {
                            out.push_str("<em>");
                            out.push_str(&render_inline_depth(&after[..close], depth + 1));
                            out.push_str("</em>");
                        }
                        i += delimiter.len() + close + delimiter.len();
                        continue;
                    }
                }
                out.push(ch);
                i += ch.len_utf8();
            }
            '&' => {
                out.push_str("&amp;");
                i += 1;
            }
            '<' => {
                out.push_str("&lt;");
                i += 1;
            }
            '>' => {
                out.push_str("&gt;");
                i += 1;
            }
            _ => {
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_paragraphs_emphasis_and_code_spans() {
        assert_eq!(
            markdown("Hello **world** and *friends* with `code & <tag>`.\n\nSecond _line_."),
            "<p>Hello <strong>world</strong> and <em>friends</em> with <code>code &amp; &lt;tag&gt;</code>.</p>\n<p>Second <em>line</em>.</p>\n"
        );
        assert_eq!(markdown("snake_case_name"), "<p>snake_case_name</p>\n");
        assert_eq!(markdown("_foo_bar_"), "<p><em>foo_bar</em></p>\n");
        assert_eq!(
            markdown("*a* and \\*literal\\*"),
            "<p><em>a</em> and *literal*</p>\n"
        );
    }

    #[test]
    fn renders_headings_rules_and_blockquotes() {
        assert_eq!(
            markdown("# Title\n\n---\n\n> quoted **text**"),
            "<h1>Title</h1>\n<hr />\n<blockquote>\n<p>quoted <strong>text</strong></p>\n</blockquote>\n"
        );
        assert_eq!(markdown("###### Six"), "<h6>Six</h6>\n");
        assert_eq!(markdown("#not-a-heading"), "<p>#not-a-heading</p>\n");
    }

    #[test]
    fn renders_ordered_and_unordered_lists() {
        assert_eq!(
            markdown("- one\n- two **bold**\n\n1. first\n2. second\n\n3. third"),
            "<ul>\n<li>one</li>\n<li>two <strong>bold</strong></li>\n</ul>\n<ol>\n<li>first</li>\n<li>second</li>\n</ol>\n<ol start=\"3\">\n<li>third</li>\n</ol>\n"
        );
    }

    #[test]
    fn renders_links_and_images_and_blocks_unsafe_urls() {
        assert_eq!(
            markdown("[site](https://example.com/?a=1&b=2) and ![alt](https://example.com/a.png)"),
            "<p><a href=\"https://example.com/?a=1&amp;b=2\">site</a> and <img src=\"https://example.com/a.png\" alt=\"alt\" /></p>\n"
        );
        assert_eq!(
            markdown("[bad](javascript:alert) [ok](/docs/page)"),
            "<p>bad <a href=\"/docs/page\">ok</a></p>\n"
        );
        assert_eq!(
            markdown("[wiki](https://en.wikipedia.org/wiki/Rust_(programming_language))"),
            "<p><a href=\"https://en.wikipedia.org/wiki/Rust_(programming_language)\">wiki</a></p>\n"
        );
    }

    #[test]
    fn fenced_code_and_raw_html_are_escaped() {
        assert_eq!(
            markdown("```rust\nfn main() { println!(\"<hi>\"); }\n```\n"),
            "<pre><code class=\"language-rust\">fn main() { println!(\"&lt;hi&gt;\"); }\n</code></pre>\n"
        );
        assert_eq!(
            markdown("<script>alert(1)</script>"),
            "<p>&lt;script&gt;alert(1)&lt;/script&gt;</p>\n"
        );
        assert_eq!(markdown(""), "");
        assert_eq!(
            inline("**bold** & <b>"),
            "<strong>bold</strong> &amp; &lt;b&gt;"
        );
        let deep = format!("{}deep", "> ".repeat(40));
        let rendered = markdown(&deep);
        assert!(rendered.contains("&gt;"), "{rendered}");
    }
}
