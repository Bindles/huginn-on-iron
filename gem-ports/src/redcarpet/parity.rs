//! Optioned Markdown engine: block parsing, HTML rendering, TOC and strip mode.

use std::collections::HashMap;

use super::inline::{
    find_delimiter, find_label_end, find_ticks_end, normalize_ref, parse_paren_target,
    render_inline,
};
use super::options::{Extensions, RenderOptions};

const MAX_BLOCK_DEPTH: usize = 32;

#[derive(Debug, Clone)]
pub(super) struct RefDef {
    pub(super) url: String,
    pub(super) title: Option<String>,
}

pub(super) struct Document {
    pub(super) ext: Extensions,
    pub(super) opt: RenderOptions,
    pub(super) refs: HashMap<String, RefDef>,
    pub(super) foot_defs: HashMap<String, String>,
    pub(super) foot_numbers: HashMap<String, usize>,
    pub(super) foot_order: Vec<String>,
}

impl Document {
    fn new(ext: Extensions, opt: RenderOptions) -> Self {
        Self {
            ext,
            opt,
            refs: HashMap::new(),
            foot_defs: HashMap::new(),
            foot_numbers: HashMap::new(),
            foot_order: Vec::new(),
        }
    }

    pub(super) fn url_allowed(&self, url: &str) -> bool {
        url_allowed(url, self.opt.safe_links_only)
    }

    pub(super) fn raw_html(&self, tag: &str) -> String {
        if self.opt.escape_html {
            return escape_text(tag);
        }
        let name = html_tag_name(tag);
        if self.opt.no_styles && name == "style" {
            return String::new();
        }
        if self.opt.filter_html {
            return String::new();
        }
        if self.opt.no_links && (name == "a" || name == "/a") {
            return String::new();
        }
        if self.opt.no_images && (name == "img" || name == "image") {
            return String::new();
        }
        tag.to_string()
    }

    pub(super) fn anchor(
        &self,
        url: &str,
        title: Option<&str>,
        label_html: &str,
        _kind: Option<&str>,
    ) -> String {
        let mut out = String::from("<a href=\"");
        out.push_str(&escape_href(url));
        out.push('"');
        if let Some(title) = title.filter(|t| !t.is_empty()) {
            out.push_str(" title=\"");
            out.push_str(&escape_text(title));
            out.push('"');
        }
        for (name, value) in &self.opt.link_attributes {
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            out.push_str(&escape_text(value));
            out.push('"');
        }
        out.push('>');
        out.push_str(label_html);
        out.push_str("</a>");
        out
    }
}

/// Escape HTML text and attribute values the way Redcarpet does. Existing
/// entities are kept intact; quotes become entities too.
pub(super) fn escape_text(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len() + 8);
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'&' => {
                // Preserve an existing entity, otherwise escape the ampersand.
                let mut j = i + 1;
                let valid = if j < bytes.len() && bytes[j] == b'#' {
                    j += 1;
                    let hex = j < bytes.len() && (bytes[j] == b'x' || bytes[j] == b'X');
                    if hex {
                        j += 1;
                    }
                    let start = j;
                    while j < bytes.len()
                        && ((hex && bytes[j].is_ascii_hexdigit())
                            || (!hex && bytes[j].is_ascii_digit()))
                    {
                        j += 1;
                    }
                    j > start && j < bytes.len() && bytes[j] == b';'
                } else {
                    while j < bytes.len() && bytes[j].is_ascii_alphanumeric() {
                        j += 1;
                    }
                    j > i + 1 && j < bytes.len() && bytes[j] == b';'
                };
                if valid {
                    out.push_str(&input[i..=j]);
                    i = j + 1;
                } else {
                    out.push_str("&amp;");
                    i += 1;
                }
            }
            b'<' => {
                out.push_str("&lt;");
                i += 1;
            }
            b'>' => {
                out.push_str("&gt;");
                i += 1;
            }
            b'"' => {
                out.push_str("&quot;");
                i += 1;
            }
            b'\'' => {
                out.push_str("&#39;");
                i += 1;
            }
            _ => {
                let ch = input[i..].chars().next().unwrap();
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    out
}

fn href_safe(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
        || matches!(
            byte,
            b'-' | b'_'
                | b'.'
                | b'+'
                | b'!'
                | b'*'
                | b'('
                | b')'
                | b','
                | b'%'
                | b'#'
                | b'@'
                | b'?'
                | b'='
                | b';'
                | b':'
                | b'/'
                | b'&'
                | b'$'
        )
}

/// Escape a URL for an HTML attribute without encoding ampersands, matching
/// Redcarpet's href escaping.
pub(super) fn escape_href(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len() + 8);
    for &b in bytes {
        if href_safe(b) {
            out.push(b as char);
        } else if b == b'\'' {
            out.push_str("&#x27;");
        } else {
            out.push('%');
            const HEX: &[u8; 16] = b"0123456789ABCDEF";
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
    }
    out
}

fn url_allowed(raw: &str, safe_links_only: bool) -> bool {
    let url = raw.trim();
    if url.is_empty() {
        return true;
    }
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("javascript:")
        || lower.starts_with("data:")
        || lower.starts_with("vbscript:")
    {
        return false;
    }
    if !safe_links_only {
        return true;
    }
    if url.starts_with('#')
        || url.starts_with('/')
        || url.starts_with("./")
        || url.starts_with("../")
    {
        return true;
    }
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("ftp://")
        || lower.starts_with("mailto:")
    {
        return true;
    }
    !url.contains(':')
}

fn html_tag_name(tag: &str) -> String {
    let trimmed = tag.trim_start_matches('<').trim_start();
    let trimmed = trimmed.strip_prefix('/').unwrap_or(trimmed).trim_start();
    trimmed
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}

fn header_anchor(rendered: &str) -> String {
    const STRIPPED: &str = " -&+$,/:;=?@\"#{}|^~[]`\\*()%.!'";
    let bytes = rendered.as_bytes();
    let mut out = String::new();
    let mut stripped = false;
    let mut inserted = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            while i < bytes.len() && bytes[i] != b'>' {
                i += 1;
            }
            i += 1;
            continue;
        }
        if bytes[i] == b'&' {
            let mut j = i + 1;
            let mut found = false;
            while j < bytes.len() && bytes[j] != b' ' && bytes[j] != b'\n' {
                if bytes[j] == b';' {
                    found = true;
                    break;
                }
                j += 1;
            }
            if found {
                i = j + 1;
                continue;
            }
        }
        if bytes[i] >= 128 || STRIPPED.contains(bytes[i] as char) {
            if inserted > 0 && !stripped {
                out.push('-');
            }
            stripped = true;
            i += 1;
            continue;
        }
        out.push((bytes[i] as char).to_ascii_lowercase());
        stripped = false;
        inserted += 1;
        i += 1;
    }
    if stripped && inserted > 0 {
        out.pop();
    }
    if inserted == 0 && !bytes.is_empty() {
        let mut hash: usize = 5381;
        for &b in bytes {
            hash = hash.wrapping_mul(33).wrapping_add(b as usize);
        }
        return format!("part-{hash:x}");
    }
    out
}

fn expand_tabs(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut tab = 0usize;
    for ch in input.chars() {
        if ch == '\t' {
            loop {
                out.push(' ');
                tab += 1;
                if tab.is_multiple_of(4) {
                    break;
                }
            }
        } else {
            out.push(ch);
            if ch == '\n' {
                tab = 0;
            } else {
                tab += ch.len_utf8();
            }
        }
    }
    out
}

fn normalize_label(label: &str) -> String {
    let mut out = String::new();
    let mut was_space = true;
    for ch in label.trim().chars() {
        if ch.is_whitespace() {
            if !was_space {
                out.push(' ');
            }
            was_space = true;
        } else {
            out.extend(ch.to_lowercase());
            was_space = false;
        }
    }
    out
}

fn leading_columns(line: &str) -> usize {
    let mut cols = 0;
    for ch in line.chars() {
        match ch {
            ' ' => cols += 1,
            '\t' => cols += 4 - (cols % 4),
            _ => break,
        }
    }
    cols
}

fn strip_columns(line: &str, columns: usize) -> String {
    let mut cols = 0;
    let mut idx = 0;
    for (pos, ch) in line.char_indices() {
        if cols >= columns {
            idx = pos;
            return line[idx..].to_string();
        }
        match ch {
            ' ' => cols += 1,
            '\t' => cols += 4 - (cols % 4),
            _ => return line[pos..].to_string(),
        }
        idx = pos + ch.len_utf8();
    }
    line[idx..].to_string()
}

fn trim_indent(line: &str, max: usize) -> &str {
    let mut cols = 0;
    let mut idx = 0;
    for (pos, ch) in line.char_indices() {
        if cols >= max {
            break;
        }
        match ch {
            ' ' => {
                cols += 1;
                idx = pos + 1;
            }
            '\t' => {
                cols += 4 - (cols % 4);
                idx = pos + 1;
            }
            _ => break,
        }
    }
    &line[idx..]
}

fn find_closing_bracket(s: &str, start: usize) -> Option<(usize, usize)> {
    // Returns (label_end, definition_marker_end) for a definition at the start.
    if !s[start..].starts_with('[') {
        return None;
    }
    let rest = &s[start + 1..];
    let close = rest.find(']')?;
    if !rest[close + 1..].starts_with(':') {
        return None;
    }
    Some((start + 1 + close, start + 1 + close + 2))
}

fn parse_ref_def(line: &str) -> Option<(String, RefDef)> {
    let indent = leading_columns(line);
    if indent > 3 {
        return None;
    }
    let trimmed = trim_indent(line, 3);
    if trimmed.starts_with("[^") {
        return None;
    }
    let (label_end, after_colon) = find_closing_bracket(trimmed, 0)?;
    let label = &trimmed[1..label_end];
    if label.trim().is_empty() {
        return None;
    }
    let rest = trimmed[after_colon..].trim();
    if rest.is_empty() {
        return None;
    }
    let (raw_url, remaining) = if let Some(stripped) = rest.strip_prefix('<') {
        let close = stripped.find('>')?;
        (&stripped[..close], &stripped[close + 1..])
    } else {
        let end = rest.find(|c: char| c.is_whitespace()).unwrap_or(rest.len());
        (&rest[..end], &rest[end..])
    };
    let mut url = String::new();
    let mut chars = raw_url.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if let Some(next) = chars.next() {
                url.push(next);
            }
        } else {
            url.push(ch);
        }
    }
    let remaining = remaining.trim();
    let title = if remaining.is_empty() {
        None
    } else {
        let first = remaining.chars().next()?;
        let last = remaining.chars().next_back()?;
        if ((first == '"' && last == '"')
            || (first == '\'' && last == '\'')
            || (first == '(' && last == ')'))
            && remaining.len() >= 2
        {
            Some(
                remaining[first.len_utf8()..remaining.len() - last.len_utf8()]
                    .replace("\\\"", "\"")
                    .replace("\\'", "'"),
            )
        } else {
            None
        }
    };
    Some((normalize_label(label), RefDef { url, title }))
}

fn parse_footnote_def(
    line: &str,
    lines: &[String],
    index: usize,
) -> Option<(String, String, usize)> {
    let indent = leading_columns(line);
    if indent > 3 {
        return None;
    }
    let trimmed = trim_indent(line, 3);
    if !trimmed.starts_with("[^") {
        return None;
    }
    let close = trimmed[2..].find("]:")? + 2;
    let id = &trimmed[2..close];
    if id.is_empty() {
        return None;
    }
    let first = trimmed[close + 2..].trim_start().to_string();
    let mut content = vec![first];
    let mut j = index + 1;
    while j < lines.len() {
        let next = &lines[j];
        if next.trim().is_empty() {
            let mut k = j + 1;
            while k < lines.len() && lines[k].trim().is_empty() {
                k += 1;
            }
            if k < lines.len() && leading_columns(&lines[k]) >= 2 && !is_fence_line(&lines[k]) {
                content.push(String::new());
                j += 1;
                continue;
            }
            break;
        }
        if leading_columns(next) >= 2 {
            content.push(strip_columns(next, 4));
            j += 1;
        } else {
            break;
        }
    }
    Some((id.to_string(), content.join("\n"), j))
}

fn is_fence_line(line: &str) -> bool {
    let cols = leading_columns(line);
    if cols > 3 {
        return false;
    }
    let trimmed = trim_indent(line, 3);
    let Some(marker) = trimmed.chars().next() else {
        return false;
    };
    if marker != '`' && marker != '~' {
        return false;
    }
    trimmed.chars().take_while(|c| *c == marker).count() >= 3
}

fn extract_definitions(doc: &mut Document, raw_lines: Vec<String>) -> Vec<String> {
    let mut lines = raw_lines;
    let mut i = 0;
    let mut fence: Option<(char, usize)> = None;
    while i < lines.len() {
        let line = lines[i].clone();
        let trimmed = trim_indent(&line, 3);
        if leading_columns(&line) <= 3 && doc.ext.fenced_code_blocks {
            if let Some(marker) = trimmed.chars().next().filter(|c| *c == '`' || *c == '~') {
                let count = trimmed.chars().take_while(|c| *c == marker).count();
                if count >= 3 {
                    match fence {
                        None => {
                            fence = Some((marker, count));
                            i += 1;
                            continue;
                        }
                        Some((open_marker, open_count))
                            if marker == open_marker
                                && count >= open_count
                                && trimmed[count..].trim().is_empty() =>
                        {
                            fence = None;
                            i += 1;
                            continue;
                        }
                        _ => {}
                    }
                }
            }
        }
        if fence.is_some() || leading_columns(&line) >= 4 {
            i += 1;
            continue;
        }
        if doc.ext.footnotes && trimmed.starts_with("[^") {
            if let Some((id, content, next)) = parse_footnote_def(&line, &lines, i) {
                doc.foot_defs.insert(id, content);
                for slot in &mut lines[i..next] {
                    slot.clear();
                }
                i = next;
                continue;
            }
        }
        if let Some((label, def)) = parse_ref_def(&line) {
            doc.refs.entry(label).or_insert(def);
            lines[i].clear();
        }
        i += 1;
    }
    lines
}

fn fence_start(line: &str) -> Option<(char, usize, String)> {
    if leading_columns(line) > 3 {
        return None;
    }
    let trimmed = trim_indent(line, 3);
    let marker = trimmed.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let count = trimmed.chars().take_while(|c| *c == marker).count();
    if count < 3 {
        return None;
    }
    let info = trimmed[count..].trim();
    if marker == '`' && info.contains('`') {
        return None;
    }
    Some((marker, count, info.to_string()))
}

fn atx_heading(line: &str, ext: Extensions) -> Option<(usize, String)> {
    if leading_columns(line) > 3 {
        return None;
    }
    let trimmed = trim_indent(line, 3);
    let hashes = trimmed.chars().take_while(|c| *c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &trimmed[hashes..];
    if ext.space_after_headers
        && !(rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t'))
    {
        return None;
    }
    if !rest.is_empty()
        && !(rest.starts_with(' ') || rest.starts_with('\t'))
        && !rest.starts_with('#')
    {
        // Without the extension, Redcarpet accepts `#Body#`, but not arbitrary
        // words directly attached to hashes.
        if ext.space_after_headers {
            return None;
        }
    }
    let mut content = rest.trim_start_matches([' ', '\t']).to_string();
    while content.ends_with([' ', '\t']) {
        content.pop();
    }
    while content.ends_with('#') {
        content.pop();
    }
    while content.ends_with([' ', '\t']) {
        content.pop();
    }
    Some((hashes, content))
}

fn is_hrule(line: &str) -> bool {
    if leading_columns(line) > 3 {
        return false;
    }
    let trimmed = line.trim();
    if trimmed.len() < 3 {
        return false;
    }
    let mut marker = None;
    let mut count = 0;
    for ch in trimmed.chars() {
        if ch == ' ' || ch == '\t' {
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

fn is_setext_underline(line: &str) -> Option<usize> {
    if leading_columns(line) > 3 {
        return None;
    }
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.chars().all(|c| c == '=') {
        Some(1)
    } else if trimmed.chars().all(|c| c == '-') {
        Some(2)
    } else {
        None
    }
}

fn blockquote_content(line: &str) -> Option<String> {
    if leading_columns(line) > 3 {
        return None;
    }
    let trimmed = trim_indent(line, 3);
    let rest = trimmed.strip_prefix('>')?;
    Some(rest.strip_prefix(' ').unwrap_or(rest).to_string())
}

struct ListMarker {
    ordered: bool,
    content: String,
    marker_indent: usize,
}

fn list_marker(line: &str) -> Option<ListMarker> {
    let indent = leading_columns(line);
    if indent > 3 {
        return None;
    }
    let mut offset = 0;
    let mut cols = 0;
    for (pos, ch) in line.char_indices() {
        if cols >= indent {
            offset = pos;
            break;
        }
        match ch {
            ' ' => {
                cols += 1;
                offset = pos + 1;
            }
            '\t' => {
                cols += 4 - (cols % 4);
                offset = pos + 1;
            }
            _ => break,
        }
    }
    let rest = &line[offset..];
    let first = rest.chars().next()?;
    if matches!(first, '-' | '*' | '+') {
        let after = &rest[first.len_utf8()..];
        if let Some(content) = after.strip_prefix(' ') {
            if !is_hrule(line) {
                return Some(ListMarker {
                    ordered: false,
                    content: content.to_string(),
                    marker_indent: indent,
                });
            }
        }
        if let Some(content) = after.strip_prefix('\t') {
            if !is_hrule(line) {
                return Some(ListMarker {
                    ordered: false,
                    content: content.to_string(),
                    marker_indent: indent,
                });
            }
        }
        return None;
    }
    if first.is_ascii_digit() {
        let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 || digits > 9 {
            return None;
        }
        let after = &rest[digits..];
        let mut chars = after.chars();
        let delim = chars.next()?;
        if delim != '.' && delim != ')' {
            return None;
        }
        let after_delim = &after[delim.len_utf8()..];
        let content = after_delim
            .strip_prefix(' ')
            .or_else(|| after_delim.strip_prefix('\t'))?;
        return Some(ListMarker {
            ordered: true,
            content: content.to_string(),
            marker_indent: indent,
        });
    }
    None
}

fn html_block_start(line: &str) -> Option<String> {
    if leading_columns(line) > 3 {
        return None;
    }
    let trimmed = trim_indent(line, 3);
    if trimmed.starts_with("<!--") {
        return Some("!--".to_string());
    }
    let rest = trimmed.strip_prefix('<')?;
    let rest = rest.strip_prefix('/').unwrap_or(rest);
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    const BLOCKS: &[&str] = &[
        "address",
        "article",
        "aside",
        "base",
        "basefont",
        "blockquote",
        "body",
        "caption",
        "center",
        "col",
        "colgroup",
        "dd",
        "details",
        "dialog",
        "dir",
        "div",
        "dl",
        "dt",
        "fieldset",
        "figcaption",
        "figure",
        "footer",
        "form",
        "frame",
        "frameset",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "head",
        "header",
        "hr",
        "html",
        "iframe",
        "legend",
        "li",
        "link",
        "main",
        "menu",
        "menuitem",
        "nav",
        "noframes",
        "ol",
        "optgroup",
        "option",
        "p",
        "param",
        "pre",
        "script",
        "section",
        "style",
        "summary",
        "table",
        "tbody",
        "td",
        "tfoot",
        "th",
        "thead",
        "title",
        "tr",
        "track",
        "ul",
    ];
    if BLOCKS.contains(&name.as_str()) {
        let after = &rest[name.len()..];
        if after.is_empty()
            || after.starts_with(|c: char| c.is_whitespace())
            || after.starts_with('>')
            || after.starts_with('/')
        {
            return Some(name);
        }
    }
    None
}

fn is_table_separator(line: &str) -> Option<Vec<Option<&'static str>>> {
    let trimmed = line.trim();
    if !trimmed.contains('-') {
        return None;
    }
    let mut content = trimmed;
    if let Some(stripped) = content.strip_prefix('|') {
        content = stripped;
    }
    if let Some(stripped) = content.strip_suffix('|') {
        content = stripped;
    }
    let cells: Vec<&str> = if content.contains('|') {
        content.split('|').collect()
    } else if content.contains('+') {
        content.split('+').collect()
    } else {
        return None;
    };
    if cells.is_empty() {
        return None;
    }
    let mut aligns = Vec::new();
    for cell in cells {
        let cell = cell.trim();
        if cell.is_empty() || !cell.contains('-') {
            return None;
        }
        let left = cell.starts_with(':');
        let right = cell.ends_with(':');
        let middle = cell.trim_start_matches(':').trim_end_matches(':');
        if middle.is_empty() || !middle.chars().all(|c| c == '-') {
            return None;
        }
        aligns.push(match (left, right) {
            (true, true) => Some("center"),
            (true, false) => Some("left"),
            (false, true) => Some("right"),
            _ => None,
        });
    }
    Some(aligns)
}

fn split_table_row(line: &str) -> Vec<String> {
    let mut content = line.trim();
    if let Some(stripped) = content.strip_prefix('|') {
        content = stripped;
    }
    if content.ends_with('|') && !content.ends_with("\\|") {
        content = &content[..content.len() - 1];
    }
    let bytes = content.as_bytes();
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut i = 0usize;
    let mut code_ticks: Option<usize> = None;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() && bytes[i + 1] == b'|' {
            // Escaped pipes stay in the current cell and lose the backslash,
            // including inside code spans, matching Redcarpet's table scanner.
            cell.push('|');
            i += 2;
            continue;
        }
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            let next = content[i + 1..].chars().next().unwrap();
            cell.push('\\');
            cell.push(next);
            i += 1 + next.len_utf8();
            continue;
        }
        if bytes[i] == b'`' {
            let start = i;
            while i < bytes.len() && bytes[i] == b'`' {
                i += 1;
            }
            let count = i - start;
            match code_ticks {
                None => code_ticks = Some(count),
                Some(open) if open == count => code_ticks = None,
                _ => {}
            }
            cell.push_str(&content[start..i]);
            continue;
        }
        if bytes[i] == b'|' && code_ticks.is_none() {
            cells.push(cell.trim().to_string());
            cell.clear();
            i += 1;
            continue;
        }
        let ch = content[i..].chars().next().unwrap();
        cell.push(ch);
        i += ch.len_utf8();
    }
    cells.push(cell.trim().to_string());
    cells
}

fn backlink_footnote(content: &str, number: usize) -> String {
    let link = format!("&nbsp;<a href=\"#fnref{number}\">&#8617;</a>");
    if let Some(pos) = content.find("</p>") {
        let mut out = String::with_capacity(content.len() + link.len());
        out.push_str(&content[..pos]);
        out.push_str(&link);
        out.push_str(&content[pos..]);
        out
    } else {
        format!("{content}{link}")
    }
}

fn render_footnotes(doc: &mut Document) -> String {
    let mut out = String::from("<div class=\"footnotes\">\n");
    out.push_str(if doc.opt.xhtml { "<hr/>\n" } else { "<hr>\n" });
    out.push_str("<ol>\n");
    let order = doc.foot_order.clone();
    for id in order {
        let Some(number) = doc.foot_numbers.get(&id).copied() else {
            continue;
        };
        let Some(definition) = doc.foot_defs.get(&id).cloned() else {
            continue;
        };
        let inner_lines: Vec<String> = definition.split('\n').map(str::to_string).collect();
        let blocks = parse_blocks(doc, &inner_lines, 1);
        let content = blocks.join("\n");
        let content = backlink_footnote(&content, number);
        out.push_str(&format!("\n<li id=\"fn{number}\">\n{content}\n</li>\n"));
    }
    out.push_str("\n</ol>\n</div>");
    out
}

fn starts_interrupting_block(doc: &Document, line: &str, list_interrupts: bool) -> bool {
    if line.trim().is_empty() {
        return true;
    }
    if atx_heading(line, doc.ext).is_some() || is_hrule(line) || blockquote_content(line).is_some()
    {
        return true;
    }
    if (doc.ext.lax_spacing || list_interrupts) && list_marker(line).is_some() {
        return true;
    }
    if doc.ext.fenced_code_blocks && doc.ext.lax_spacing && fence_start(line).is_some() {
        return true;
    }
    if !doc.opt.escape_html && html_block_start(line).is_some() && doc.ext.lax_spacing {
        return true;
    }
    false
}

fn render_heading(doc: &mut Document, level: usize, raw_text: &str) -> String {
    let rendered = render_inline(doc, raw_text);
    if doc.opt.with_toc_data {
        let anchor = header_anchor(&rendered);
        format!("<h{level} id=\"{anchor}\">{rendered}</h{level}>")
    } else {
        format!("<h{level}>{rendered}</h{level}>")
    }
}

fn render_code_block(doc: &Document, code: &str, language: &str) -> String {
    let escaped = escape_text(code);
    let mut out = String::from("<pre><code");
    let mut classes = Vec::new();
    if doc.opt.prettify {
        classes.push("prettyprint".to_string());
    }
    if !language.is_empty() {
        let lang = language
            .trim()
            .trim_start_matches('{')
            .trim_end_matches('}');
        let token = lang
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_start_matches('.');
        if !token.is_empty() {
            if doc.opt.prettify {
                classes.push(format!("lang-{}", escape_text(token)));
            } else {
                classes.push(escape_text(token));
            }
        }
    }
    if !classes.is_empty() {
        out.push_str(" class=\"");
        out.push_str(&classes.join(" "));
        out.push('"');
    }
    out.push('>');
    out.push_str(&escaped);
    out.push_str("</code></pre>");
    out
}

fn render_html_block(doc: &Document, lines: &[String], tag: &str) -> Option<String> {
    let raw = lines.join("\n");
    if doc.opt.escape_html {
        return None;
    }
    if doc.opt.no_styles && tag == "style" {
        return None;
    }
    if doc.opt.filter_html {
        let mut stripped = String::new();
        let mut inside = false;
        for ch in raw.chars() {
            if ch == '<' {
                inside = true;
            } else if ch == '>' {
                inside = false;
            } else if !inside {
                stripped.push(ch);
            }
        }
        let trimmed = stripped.trim();
        if trimmed.is_empty() {
            return None;
        }
        return Some(escape_text(trimmed));
    }
    Some(raw)
}

fn render_list(
    doc: &mut Document,
    lines: &[String],
    start: usize,
    depth: usize,
) -> (String, usize) {
    let first = list_marker(&lines[start]).unwrap();
    let ordered = first.ordered;
    let base_indent = first.marker_indent;
    let mut items: Vec<Vec<String>> = Vec::new();
    let mut loose = false;
    let mut i = start;
    while i < lines.len() {
        let Some(marker) = list_marker(&lines[i]) else {
            break;
        };
        if marker.ordered != ordered || marker.marker_indent != base_indent {
            break;
        }
        let mut item_lines = vec![marker.content];
        i += 1;
        while i < lines.len() {
            let line = &lines[i];
            if line.trim().is_empty() {
                let mut next = i + 1;
                while next < lines.len() && lines[next].trim().is_empty() {
                    next += 1;
                }
                if next >= lines.len() {
                    i = next;
                    break;
                }
                if let Some(next_marker) = list_marker(&lines[next]) {
                    if next_marker.ordered == ordered && next_marker.marker_indent == base_indent {
                        loose = true;
                        i = next;
                        break;
                    }
                }
                if leading_columns(&lines[next]) > base_indent {
                    loose = true;
                    item_lines.push(String::new());
                    i += 1;
                    continue;
                }
                i = next;
                break;
            }
            if let Some(next_marker) = list_marker(line) {
                if next_marker.marker_indent == base_indent {
                    if next_marker.ordered == ordered {
                        i += 1;
                        items.push(item_lines);
                        item_lines = vec![next_marker.content];
                        continue;
                    } else {
                        break;
                    }
                }
            }
            let indent = leading_columns(line);
            if indent > base_indent {
                let remove = (base_indent + 2).min(indent);
                item_lines.push(strip_columns(line, remove));
                i += 1;
                continue;
            }
            if is_hrule(line) || atx_heading(line, doc.ext).is_some() {
                break;
            }
            // Lazy paragraph continuation.
            item_lines.push(line.trim_start().to_string());
            i += 1;
        }
        if item_lines.is_empty() {
            item_lines.push(String::new());
        }
        items.push(item_lines);
        if i < lines.len() {
            if let Some(next_marker) = list_marker(&lines[i]) {
                if next_marker.ordered != ordered || next_marker.marker_indent != base_indent {
                    break;
                }
                continue;
            }
            break;
        }
    }
    let mut out = String::new();
    out.push_str(if ordered { "<ol>\n" } else { "<ul>\n" });
    for item in items {
        let mut blocks = if depth >= MAX_BLOCK_DEPTH {
            vec![format!("<p>{}</p>", escape_text(&item.join("\n")))]
        } else {
            parse_blocks_ctx(doc, &item, depth + 1, true)
        };
        if !loose {
            if let Some(first) = blocks.first_mut() {
                if first.starts_with("<p>") && first.ends_with("</p>") {
                    let inner = first[3..first.len() - 4].to_string();
                    if !inner.contains("</p>") {
                        *first = inner;
                    }
                }
            }
        }
        let body = blocks.join("\n\n");
        out.push_str("<li>");
        out.push_str(&body);
        out.push_str("</li>\n");
    }
    out.push_str(if ordered { "</ol>" } else { "</ul>" });
    (out, i)
}

fn parse_blocks(doc: &mut Document, lines: &[String], depth: usize) -> Vec<String> {
    parse_blocks_ctx(doc, lines, depth, false)
}

fn parse_blocks_ctx(
    doc: &mut Document,
    lines: &[String],
    depth: usize,
    list_interrupts: bool,
) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let line = &lines[i];
        if line.trim().is_empty() {
            i += 1;
            continue;
        }
        if depth < MAX_BLOCK_DEPTH {
            // Indented code block.
            if !doc.ext.disable_indented_code_blocks && leading_columns(line) >= 4 {
                let mut code = Vec::new();
                while i < lines.len() {
                    if lines[i].trim().is_empty() {
                        code.push(String::new());
                        i += 1;
                    } else if leading_columns(&lines[i]) >= 4 {
                        code.push(strip_columns(&lines[i], 4));
                        i += 1;
                    } else {
                        break;
                    }
                }
                while code.last().map(|s| s.is_empty()).unwrap_or(false) {
                    code.pop();
                }
                if !code.is_empty() {
                    let mut text = code.join("\n");
                    text.push('\n');
                    blocks.push(render_code_block(doc, &text, ""));
                }
                continue;
            }
            // Fenced code block.
            if doc.ext.fenced_code_blocks {
                if let Some((marker, count, info)) = fence_start(line) {
                    i += 1;
                    let mut code = Vec::new();
                    while i < lines.len() {
                        let trimmed = trim_indent(&lines[i], 3);
                        if leading_columns(&lines[i]) <= 3 {
                            let close_count = trimmed.chars().take_while(|c| *c == marker).count();
                            if close_count >= count && trimmed[close_count..].trim().is_empty() {
                                i += 1;
                                break;
                            }
                        }
                        code.push(lines[i].clone());
                        i += 1;
                    }
                    let mut text = code.join("\n");
                    if !code.is_empty() {
                        text.push('\n');
                    }
                    blocks.push(render_code_block(doc, &text, &info));
                    continue;
                }
            }
            // ATX heading.
            if let Some((level, text)) = atx_heading(line, doc.ext) {
                i += 1;
                if !text.is_empty() {
                    blocks.push(render_heading(doc, level, &text));
                }
                continue;
            }
            // HTML block (only when raw HTML is allowed to pass).
            if !doc.opt.escape_html {
                if let Some(tag) = html_block_start(line) {
                    let mut block_lines = vec![line.clone()];
                    i += 1;
                    if tag == "!--" {
                        while i < lines.len() {
                            let finished = block_lines
                                .last()
                                .map(|l| l.contains("-->"))
                                .unwrap_or(false);
                            if finished {
                                break;
                            }
                            block_lines.push(lines[i].clone());
                            i += 1;
                        }
                    } else {
                        let close = format!("</{tag}");
                        let mut finished = line.to_ascii_lowercase().contains(&close);
                        if !finished {
                            if let Some(rel) = lines[i..]
                                .iter()
                                .position(|l| l.to_ascii_lowercase().contains(&close))
                            {
                                for _ in 0..=rel {
                                    block_lines.push(lines[i].clone());
                                    i += 1;
                                }
                                finished = true;
                            }
                        }
                        if !finished {
                            while i < lines.len() && !lines[i].trim().is_empty() {
                                block_lines.push(lines[i].clone());
                                i += 1;
                            }
                        }
                    }
                    if let Some(rendered) = render_html_block(doc, &block_lines, &tag) {
                        blocks.push(rendered);
                    }
                    continue;
                }
            }
            // Blockquote.
            if blockquote_content(line).is_some() {
                let mut inner = Vec::new();
                while i < lines.len() {
                    if let Some(content) = blockquote_content(&lines[i]) {
                        inner.push(content);
                        i += 1;
                    } else if lines[i].trim().is_empty() {
                        let mut next = i + 1;
                        while next < lines.len() && lines[next].trim().is_empty() {
                            next += 1;
                        }
                        if next < lines.len() && blockquote_content(&lines[next]).is_some() {
                            inner.push(String::new());
                            i = next;
                        } else {
                            break;
                        }
                    } else {
                        break;
                    }
                }
                let inner_blocks = parse_blocks(doc, &inner, depth + 1);
                blocks.push(format!(
                    "<blockquote>\n{}\n</blockquote>",
                    inner_blocks.join("\n\n")
                ));
                continue;
            }
            // List.
            if list_marker(line).is_some() {
                let (rendered, next) = render_list(doc, lines, i, depth);
                blocks.push(rendered);
                i = next;
                continue;
            }
            // Tables.
            if doc.ext.tables && line.contains('|') && i + 1 < lines.len() {
                if let Some(aligns) = is_table_separator(&lines[i + 1]) {
                    let header = split_table_row(line);
                    i += 2;
                    let mut rows = Vec::new();
                    while i < lines.len()
                        && !lines[i].trim().is_empty()
                        && lines[i].contains('|')
                        && html_block_start(&lines[i]).is_none()
                    {
                        rows.push(split_table_row(&lines[i]));
                        i += 1;
                    }
                    let mut table = String::from("<table><thead>\n<tr>\n");
                    for (col, cell) in header.iter().enumerate() {
                        let align = aligns.get(col).copied().flatten();
                        let style = match align {
                            Some("left") => " style=\"text-align: left\"",
                            Some("center") => " style=\"text-align: center\"",
                            Some("right") => " style=\"text-align: right\"",
                            _ => "",
                        };
                        table.push_str(&format!("<th{style}>{}</th>\n", render_inline(doc, cell)));
                    }
                    table.push_str("</tr>\n</thead><tbody>\n");
                    for row in rows {
                        table.push_str("<tr>\n");
                        for col in 0..header.len() {
                            let cell = row.get(col).map(String::as_str).unwrap_or("");
                            let align = aligns.get(col).copied().flatten();
                            let style = match align {
                                Some("left") => " style=\"text-align: left\"",
                                Some("center") => " style=\"text-align: center\"",
                                Some("right") => " style=\"text-align: right\"",
                                _ => "",
                            };
                            table.push_str(&format!(
                                "<td{style}>{}</td>\n",
                                render_inline(doc, cell)
                            ));
                        }
                        table.push_str("</tr>\n");
                    }
                    table.push_str("</tbody></table>");
                    blocks.push(table);
                    continue;
                }
            }
            // Horizontal rule (before setext dash underline, because a blank
            // line before `---` makes it a rule).
            if is_hrule(line) {
                blocks.push(if doc.opt.xhtml { "<hr/>" } else { "<hr>" }.to_string());
                i += 1;
                continue;
            }
            // Setext heading.
            if i + 1 < lines.len() {
                if let Some(level) = is_setext_underline(&lines[i + 1]) {
                    if !line.trim_start().starts_with(['>', '-', '*', '+'])
                        || list_marker(line).is_none()
                    {
                        let text = trim_indent(line, 3).to_string();
                        if !text.trim().is_empty() {
                            blocks.push(render_heading(doc, level, &text));
                            i += 2;
                            continue;
                        }
                    }
                }
            }
        }

        // Paragraph.
        let first_line = if doc.ext.disable_indented_code_blocks && leading_columns(line) >= 4 {
            line.trim_start().to_string()
        } else {
            trim_indent(line, 3).to_string()
        };
        let mut paragraph = vec![first_line];
        i += 1;
        while i < lines.len() {
            if lines[i].trim().is_empty() {
                break;
            }
            if starts_interrupting_block(doc, &lines[i], list_interrupts) {
                break;
            }
            paragraph.push(lines[i].clone());
            i += 1;
        }
        let text = paragraph.join("\n");
        if !text.trim().is_empty() {
            let rendered = render_inline(doc, &text);
            blocks.push(format!("<p>{rendered}</p>"));
        }
    }
    blocks
}

/// Render Markdown with Redcarpet-compatible extensions and renderer options.
pub fn markdown_with(input: &str, extensions: &Extensions, options: &RenderOptions) -> String {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    let normalized = normalized.strip_prefix('\u{feff}').unwrap_or(&normalized);
    let expanded = expand_tabs(normalized);
    let raw_lines: Vec<String> = expanded.split('\n').map(str::to_string).collect();
    let mut doc = Document::new(*extensions, options.clone());
    let lines = extract_definitions(&mut doc, raw_lines);
    let mut blocks = parse_blocks(&mut doc, &lines, 0);
    if doc.ext.footnotes && !doc.foot_order.is_empty() {
        let footnotes = render_footnotes(&mut doc);
        blocks.push(footnotes);
    }
    let mut output = blocks.join("\n\n");
    if !output.is_empty() {
        output.push('\n');
    }
    output
}

/// A reusable Markdown renderer with extension flags and HTML options.
#[derive(Debug, Clone)]
pub struct Markdown {
    pub extensions: Extensions,
    pub options: RenderOptions,
}

impl Markdown {
    /// Create a renderer with the safe HTML defaults.
    pub fn new(extensions: Extensions) -> Self {
        Self {
            extensions,
            options: RenderOptions::default(),
        }
    }

    pub fn with_options(extensions: Extensions, options: RenderOptions) -> Self {
        Self {
            extensions,
            options,
        }
    }

    pub fn render(&self, input: &str) -> String {
        markdown_with(input, &self.extensions, &self.options)
    }
}

impl Default for Markdown {
    fn default() -> Self {
        Self::new(Extensions::default())
    }
}

struct Heading {
    level: usize,
    html: String,
}

fn collect_headings(doc: &mut Document, lines: &[String], out: &mut Vec<Heading>) {
    let mut i = 0usize;
    let mut fence: Option<(char, usize)> = None;
    while i < lines.len() {
        let line = &lines[i];
        if doc.ext.fenced_code_blocks {
            if let Some((marker, count, _)) = fence_start(line) {
                match fence {
                    None => {
                        fence = Some((marker, count));
                        i += 1;
                        continue;
                    }
                    Some((open_marker, open_count))
                        if marker == open_marker && count >= open_count =>
                    {
                        fence = None;
                        i += 1;
                        continue;
                    }
                    _ => {}
                }
            }
        }
        if fence.is_some() || leading_columns(line) >= 4 {
            i += 1;
            continue;
        }
        if let Some((level, text)) = atx_heading(line, doc.ext) {
            if !text.is_empty() {
                let html = render_inline(doc, &text);
                out.push(Heading { level, html });
            }
            i += 1;
            continue;
        }
        if i + 1 < lines.len() {
            if let Some(level) = is_setext_underline(&lines[i + 1]) {
                if !line.trim().is_empty() && list_marker(line).is_none() {
                    let text = trim_indent(line, 3).to_string();
                    let html = render_inline(doc, &text);
                    out.push(Heading { level, html });
                    i += 2;
                    continue;
                }
            }
        }
        if let Some(mut inner) = blockquote_content(line) {
            let mut quoted = vec![inner];
            i += 1;
            while i < lines.len() {
                if let Some(content) = blockquote_content(&lines[i]) {
                    inner = content;
                    quoted.push(inner);
                    i += 1;
                } else {
                    break;
                }
            }
            collect_headings(doc, &quoted, out);
            continue;
        }
        i += 1;
    }
}

/// Build a nested `<ul>` table of contents from headings in Markdown.
pub fn toc_markdown(
    input: &str,
    extensions: &Extensions,
    options: &RenderOptions,
    min_level: usize,
    max_level: usize,
) -> String {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    let normalized = normalized.strip_prefix('\u{feff}').unwrap_or(&normalized);
    let expanded = expand_tabs(normalized);
    let raw_lines: Vec<String> = expanded.split('\n').map(str::to_string).collect();
    let mut doc = Document::new(*extensions, options.clone());
    let lines = extract_definitions(&mut doc, raw_lines);
    let mut headings = Vec::new();
    collect_headings(&mut doc, &lines, &mut headings);
    let mut out = String::new();
    let mut current_level = 0usize;
    let mut level_offset = 0usize;
    for heading in headings {
        if heading.level < min_level || heading.level > max_level {
            continue;
        }
        if current_level == 0 {
            level_offset = heading.level.saturating_sub(1);
        }
        let level = heading.level - level_offset;
        if level > current_level {
            while level > current_level {
                out.push_str("<ul>\n<li>\n");
                current_level += 1;
            }
        } else if level < current_level {
            out.push_str("</li>\n");
            while level < current_level {
                out.push_str("</ul>\n</li>\n");
                current_level -= 1;
            }
            out.push_str("<li>\n");
        } else {
            out.push_str("</li>\n<li>\n");
        }
        let anchor = header_anchor(&heading.html);
        let display = if options.escape_html {
            escape_text(&heading.html)
        } else {
            heading.html.clone()
        };
        out.push_str(&format!("<a href=\"#{anchor}\">{display}</a>\n"));
    }
    while current_level > 0 {
        out.push_str("</li>\n</ul>\n");
        current_level -= 1;
    }
    out
}

fn find_strip_close(after: &str, delimiter: &str) -> Option<usize> {
    let mut i = 0usize;
    while i < after.len() {
        if after[i..].starts_with('\\') {
            i += 1;
            if i < after.len() {
                i += after[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(0);
            }
            continue;
        }
        if i > 0 && after[i..].starts_with(delimiter) {
            return Some(i);
        }
        i += after[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
    }
    None
}

fn strip_parse_link(
    rest: &str,
    image: bool,
    refs: &HashMap<String, RefDef>,
) -> Option<(String, String, usize)> {
    let prefix = usize::from(image);
    let bracket = if image { rest.get(1..)? } else { rest };
    if !bracket.starts_with('[') {
        return None;
    }
    let end = find_label_end(bracket)?;
    let label = &bracket[1..end];
    let after = &bracket[end + 1..];
    if let Some(target) = parse_paren_target(after) {
        return Some((
            target.url,
            label.to_string(),
            prefix + end + 1 + target.consumed,
        ));
    }
    if let Some(tail) = after.strip_prefix('[') {
        let close = tail.find(']')?;
        let raw_id = &tail[..close];
        let id = if raw_id.trim().is_empty() {
            normalize_ref(label)
        } else {
            normalize_ref(raw_id)
        };
        let def = refs.get(&id)?;
        return Some((def.url.clone(), label.to_string(), prefix + end + close + 3));
    }
    let def = refs.get(&normalize_ref(label))?;
    Some((def.url.clone(), label.to_string(), prefix + end + 1))
}

fn strip_inline(
    input: &str,
    ext: Extensions,
    refs: &HashMap<String, RefDef>,
    depth: usize,
) -> String {
    if depth >= MAX_BLOCK_DEPTH {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while i < input.len() {
        let rest = &input[i..];
        let ch = rest.chars().next().unwrap();
        match ch {
            '\\' => {
                if let Some(next) = rest[1..].chars().next() {
                    if next.is_ascii_punctuation() {
                        out.push(next);
                        i += 1 + next.len_utf8();
                    } else {
                        out.push('\\');
                        i += 1;
                    }
                } else {
                    out.push('\\');
                    i += 1;
                }
            }
            '`' => {
                let ticks = rest.chars().take_while(|c| *c == '`').count();
                let after = &rest[ticks..];
                if let Some(close) = find_ticks_end(after, ticks) {
                    out.push_str(after[..close].trim_matches(' '));
                    i += ticks + close + ticks;
                } else {
                    out.push_str(&rest[..ticks]);
                    i += ticks;
                }
            }
            '!' if rest.starts_with("![") => {
                if let Some((url, label, consumed)) = strip_parse_link(rest, true, refs) {
                    let alt = strip_inline(&label, ext, refs, depth + 1);
                    if !alt.is_empty() {
                        out.push_str(&alt);
                        out.push(' ');
                    }
                    out.push_str(&url);
                    i += consumed;
                } else {
                    out.push('!');
                    i += 1;
                }
            }
            '[' => {
                if let Some((url, label, consumed)) = strip_parse_link(rest, false, refs) {
                    let content = strip_inline(&label, ext, refs, depth + 1);
                    out.push_str(&content);
                    out.push_str(" (");
                    out.push_str(&url);
                    out.push(')');
                    i += consumed;
                } else {
                    out.push('[');
                    i += 1;
                }
            }
            '<' => {
                if let Some(close) = rest[1..].find('>') {
                    let inside = &rest[1..1 + close];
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
                            .map(|domain| domain.contains('.'))
                            .unwrap_or(false);
                    if is_url || is_email {
                        out.push_str(inside);
                        i += close + 2;
                        continue;
                    }
                    if inside.starts_with('!')
                        || inside.starts_with('?')
                        || inside.starts_with('/')
                        || inside
                            .chars()
                            .next()
                            .map(|c| c.is_ascii_alphabetic())
                            .unwrap_or(false)
                    {
                        out.push_str(&rest[..close + 2]);
                        i += close + 2;
                        continue;
                    }
                }
                out.push('<');
                i += 1;
            }
            '~' if ext.strikethrough && rest.starts_with("~~") => {
                if let Some(close) = find_strip_close(&rest[2..], "~~") {
                    out.push_str(&strip_inline(&rest[2..2 + close], ext, refs, depth + 1));
                    i += 2 + close + 2;
                } else {
                    out.push_str("~~");
                    i += 2;
                }
            }
            '=' if ext.highlight && rest.starts_with("==") => {
                if let Some(close) = find_strip_close(&rest[2..], "==") {
                    out.push_str(&strip_inline(&rest[2..2 + close], ext, refs, depth + 1));
                    i += 2 + close + 2;
                } else {
                    out.push_str("==");
                    i += 2;
                }
            }
            '"' if ext.quote => {
                let next_space = rest[1..]
                    .chars()
                    .next()
                    .map(|c| c.is_whitespace())
                    .unwrap_or(true);
                if !next_space {
                    if let Some(close) = find_strip_close(&rest[1..], "\"") {
                        out.push_str(&strip_inline(&rest[1..1 + close], ext, refs, depth + 1));
                        i += 1 + close + 1;
                        continue;
                    }
                }
                out.push('"');
                i += 1;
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
                let after = &rest[count..];
                let next_space = after
                    .chars()
                    .next()
                    .map(|c| c.is_whitespace())
                    .unwrap_or(true);
                let prev_word = input[..i]
                    .chars()
                    .next_back()
                    .map(|c| c.is_alphanumeric())
                    .unwrap_or(false);
                let intra_forbidden = ch == '_' && ext.no_intra_emphasis && prev_word;
                if !next_space && !intra_forbidden {
                    if let Some(close) = find_delimiter(after, delimiter, intra_forbidden) {
                        out.push_str(&strip_inline(&after[..close], ext, refs, depth + 1));
                        i += count + close + count;
                        continue;
                    }
                }
                out.push(ch);
                i += ch.len_utf8();
            }
            _ => {
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    out
}

fn is_strip_block_start(line: &str, ext: Extensions) -> bool {
    atx_heading(line, ext).is_some()
        || list_marker(line).is_some()
        || blockquote_content(line).is_some()
        || is_hrule(line)
        || (!ext.disable_indented_code_blocks && leading_columns(line) >= 4)
        || (ext.fenced_code_blocks && fence_start(line).is_some())
}

/// StripDown-style renderer: removes Markdown formatting while keeping text,
/// link/image targets in plain parentheses and table cells in tabs.
pub fn strip_markdown(input: &str, extensions: &Extensions) -> String {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    let normalized = normalized.strip_prefix('\u{feff}').unwrap_or(&normalized);
    let expanded = expand_tabs(normalized);
    let ext = *extensions;
    let raw_lines: Vec<&str> = expanded.split('\n').collect();
    let mut refs: HashMap<String, RefDef> = HashMap::new();
    let mut lines: Vec<&str> = Vec::with_capacity(raw_lines.len());
    for line in raw_lines {
        if let Some((label, def)) = parse_ref_def(line) {
            refs.insert(label, def);
            lines.push("");
        } else {
            lines.push(line);
        }
    }
    let mut out_lines: Vec<String> = Vec::new();
    let mut i = 0usize;
    let mut fence: Option<(char, usize)> = None;
    let mut list_indent: Option<usize> = None;
    while i < lines.len() {
        let line = lines[i];
        if ext.fenced_code_blocks {
            if let Some((marker, count, _)) = fence_start(line) {
                match fence {
                    None => {
                        fence = Some((marker, count));
                        i += 1;
                        continue;
                    }
                    Some((open_marker, open_count))
                        if marker == open_marker && count >= open_count =>
                    {
                        fence = None;
                        i += 1;
                        continue;
                    }
                    _ => {}
                }
            }
        }
        if fence.is_some() {
            out_lines.push(line.to_string());
            i += 1;
            continue;
        }
        if line.trim().is_empty() {
            list_indent = None;
            i += 1;
            continue;
        }
        if let Some(base) = list_indent {
            let indent = leading_columns(line);
            if indent > base {
                let remove = (base + 2).min(indent);
                let content = strip_columns(line, remove);
                let text = if let Some(marker) = list_marker(&content) {
                    strip_inline(marker.content.trim(), ext, &refs, 0)
                } else {
                    strip_inline(content.trim_start(), ext, &refs, 0)
                };
                if !text.is_empty() {
                    out_lines.push(text);
                }
                i += 1;
                continue;
            }
            list_indent = None;
        }
        if i + 1 < lines.len()
            && leading_columns(line) <= 3
            && !line.trim().is_empty()
            && list_marker(line).is_none()
            && blockquote_content(line).is_none()
            && !is_hrule(line)
            && atx_heading(line, ext).is_none()
            && is_setext_underline(lines[i + 1]).is_some()
        {
            out_lines.push(strip_inline(trim_indent(line, 3).trim(), ext, &refs, 0));
            i += 2;
            continue;
        }
        if let Some((_, text)) = atx_heading(line, ext) {
            out_lines.push(strip_inline(&text, ext, &refs, 0));
            i += 1;
            continue;
        }
        if is_hrule(line) {
            i += 1;
            continue;
        }
        if let Some(marker) = list_marker(line) {
            list_indent = Some(marker.marker_indent);
            let content = strip_inline(marker.content.trim(), ext, &refs, 0);
            if !content.is_empty() {
                out_lines.push(content);
            }
            i += 1;
            continue;
        }
        if let Some(inner) = blockquote_content(line) {
            let mut text = inner;
            i += 1;
            while i < lines.len() {
                if let Some(next) = blockquote_content(lines[i]) {
                    text.push('\n');
                    text.push_str(&next);
                    i += 1;
                } else {
                    break;
                }
            }
            let content = strip_inline(&text, ext, &refs, 0);
            if !content.is_empty() {
                out_lines.push(content);
            }
            continue;
        }
        if !ext.disable_indented_code_blocks && leading_columns(line) >= 4 {
            let mut block_lines: Vec<String> = Vec::new();
            while i < lines.len() {
                if lines[i].trim().is_empty() {
                    let mut next = i + 1;
                    while next < lines.len() && lines[next].trim().is_empty() {
                        next += 1;
                    }
                    if next < lines.len() && leading_columns(lines[next]) >= 4 {
                        block_lines.push(String::new());
                        i += 1;
                    } else {
                        break;
                    }
                } else if leading_columns(lines[i]) >= 4 {
                    block_lines.push(strip_columns(lines[i], 4));
                    i += 1;
                } else {
                    break;
                }
            }
            out_lines.extend(block_lines);
            continue;
        }
        if ext.tables
            && line.contains('|')
            && i + 1 < lines.len()
            && is_table_separator(lines[i + 1]).is_some()
        {
            let mut row_index = i;
            while row_index < lines.len() && !lines[row_index].trim().is_empty() {
                if is_table_separator(lines[row_index]).is_some() {
                    row_index += 1;
                    continue;
                }
                let cells = split_table_row(lines[row_index]);
                let mut row = String::new();
                for cell in cells {
                    row.push_str(&strip_inline(&cell, ext, &refs, 0));
                    row.push('\t');
                }
                out_lines.push(row);
                row_index += 1;
            }
            i = row_index;
            continue;
        }
        let mut paragraph = String::from(line);
        i += 1;
        while i < lines.len() && !lines[i].trim().is_empty() {
            let next = lines[i];
            if is_strip_block_start(next, ext) {
                break;
            }
            paragraph.push('\n');
            paragraph.push_str(next);
            i += 1;
        }
        out_lines.push(strip_inline(&paragraph, ext, &refs, 0));
    }
    let mut result = out_lines.join("\n");
    if !result.is_empty() {
        result.push('\n');
    }
    result
}
