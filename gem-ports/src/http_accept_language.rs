//! A port of the http_accept_language gem.
//!
//! The upstream API is built around a [`Parser`] that normalizes an
//! `Accept-Language` header, orders tags by quality, and matches them against
//! available locales. The [`Env`] type and [`call_middleware`] model the Rack
//! middleware hook, and [`set_locale`] / [`auto_locale`] model the AutoLocale
//! concern.
//!
//! The older free helpers ([`parse`], [`preferred_languages`], [`best_match`]
//! and [`best_match_or`]) are kept for backward compatibility with the first
//! focused port. They use a permissive parser instead of the upstream
//! all-or-nothing header parser.

use std::cmp::Ordering;
use std::collections::HashMap;

const ACCEPT_LANGUAGE_ENV_KEY: &str = "HTTP_ACCEPT_LANGUAGE";

/// One language tag from an `Accept-Language` header.
///
/// Used by the backward-compatible [`parse`] helper. The upstream-compatible
/// API returns only tags and is exposed through [`Parser`] and
/// [`user_preferred_languages`].
#[derive(Debug, Clone, PartialEq)]
pub struct Language {
    pub tag: String,
    pub quality: f64,
}

fn valid_tag(tag: &str) -> bool {
    tag == "*"
        || tag
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Parse an `Accept-Language` header into tags ordered by quality.
///
/// This is the backward-compatible focused parser. It trims whitespace around
/// parameters, skips malformed entries, keeps wildcards, clamps qualities to
/// `0.0..=1.0`, and keeps header order for equal qualities.
///
/// For the upstream gem's all-or-nothing parser, use [`Parser`].
pub fn parse(header: &str) -> Vec<Language> {
    let mut entries: Vec<(usize, Language)> = Vec::new();
    for (index, raw) in header.split(',').enumerate() {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        let mut parts = raw.split(';');
        let tag = parts.next().unwrap_or("").trim();
        if tag.is_empty() || !valid_tag(tag) {
            continue;
        }
        let mut quality = 1.0;
        for param in parts {
            let Some((key, value)) = param.split_once('=') else {
                continue;
            };
            if key.trim().eq_ignore_ascii_case("q") {
                quality = value
                    .trim()
                    .trim_matches('"')
                    .parse::<f64>()
                    .ok()
                    .filter(|value| value.is_finite())
                    .map(|value| value.clamp(0.0, 1.0))
                    .unwrap_or(0.0);
                break;
            }
        }
        entries.push((
            index,
            Language {
                tag: tag.to_string(),
                quality,
            },
        ));
    }
    entries.sort_by(|a, b| {
        b.1.quality
            .partial_cmp(&a.1.quality)
            .unwrap_or(Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    entries.into_iter().map(|(_, language)| language).collect()
}

/// Return tags with positive quality, in preference order.
///
/// Backward-compatible helper for the focused parser.
pub fn preferred_languages(header: &str) -> Vec<String> {
    parse(header)
        .into_iter()
        .filter(|language| language.quality > 0.0)
        .map(|language| language.tag)
        .collect()
}

/// Return the first available locale that matches the header.
///
/// Backward-compatible helper. Matching is case-insensitive and checks exact
/// tags first, then tags that share a prefix at a dash (`en` matches `en-US`,
/// and `en-US` matches `en`), then the same primary language (`en-US` matches
/// `en-GB`). A `*` preference picks the first available locale.
///
/// Upstream parity matching is in [`Parser::compatible_language_from`].
pub fn best_match<S: AsRef<str>>(header: &str, available: &[S]) -> Option<String> {
    if available.is_empty() {
        return None;
    }
    for language in parse(header) {
        if language.quality <= 0.0 {
            continue;
        }
        if language.tag == "*" {
            return Some(available[0].as_ref().to_string());
        }
        if let Some(exact) = available
            .iter()
            .find(|candidate| candidate.as_ref().eq_ignore_ascii_case(&language.tag))
        {
            return Some(exact.as_ref().to_string());
        }
        let wanted = language.tag.to_ascii_lowercase();
        if let Some(prefix) = available.iter().find(|candidate| {
            let candidate = candidate.as_ref().to_ascii_lowercase();
            candidate.starts_with(&format!("{wanted}-"))
                || wanted.starts_with(&format!("{candidate}-"))
        }) {
            return Some(prefix.as_ref().to_string());
        }
        let wanted_primary = wanted.split('-').next().unwrap_or(&wanted);
        if let Some(primary) = available.iter().find(|candidate| {
            candidate
                .as_ref()
                .to_ascii_lowercase()
                .split('-')
                .next()
                .map(|part| part == wanted_primary)
                .unwrap_or(false)
        }) {
            return Some(primary.as_ref().to_string());
        }
    }
    None
}

/// Return the best match, or `default` when nothing matches.
///
/// Backward-compatible helper for [`best_match`].
pub fn best_match_or<S: AsRef<str>>(header: &str, available: &[S], default: &str) -> String {
    best_match(header, available).unwrap_or_else(|| default.to_string())
}

/// Split a string like Ruby's `String#split(separator)` with the default
/// limit of zero: trailing empty fields are removed, while leading and inner
/// empty fields stay.
fn ruby_split<'a>(input: &'a str, separator: &str) -> Vec<&'a str> {
    if input.is_empty() {
        return Vec::new();
    }
    let mut parts: Vec<&str> = input.split(separator).collect();
    while parts.last().is_some_and(|part| part.is_empty()) {
        parts.pop();
    }
    parts
}

/// The upstream validation regex is `/^[a-z\-0-9]+|\*$/i`. Alternation binds
/// loosely, so a non-empty tag is valid when its first character is an ASCII
/// letter, digit or dash, or when it ends with `*`.
fn valid_upstream_locale(locale: &str) -> bool {
    if locale.ends_with('*') {
        return true;
    }
    match locale.as_bytes().first() {
        Some(byte) => byte.is_ascii_alphanumeric() || *byte == b'-',
        None => false,
    }
}

/// Reproduce `locale.downcase.gsub(/-[a-z0-9]+$/i, &:upcase)`.
fn normalize_locale(locale: &str) -> String {
    let lower = locale.to_lowercase();
    let Some(dash) = lower.rfind('-') else {
        return lower;
    };
    let suffix = &lower[dash + 1..];
    if suffix.is_empty() || !suffix.chars().all(|ch| ch.is_ascii_alphanumeric()) {
        return lower;
    }
    let mut out = String::with_capacity(lower.len());
    out.push_str(&lower[..=dash]);
    out.push_str(&suffix.to_ascii_uppercase());
    out
}

/// A close implementation of Ruby's `String#to_f` for quality values:
/// parse the longest valid decimal prefix, allow single underscores between
/// digits, ignore trailing junk, and return `0.0` when no number is present.
fn ruby_to_f(text: &str) -> f64 {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut token = String::new();

    if i < len && (bytes[i] == b'+' || bytes[i] == b'-') {
        if bytes[i] == b'-' {
            token.push('-');
        }
        i += 1;
    }

    let mut integer_digits = 0usize;
    while i < len && bytes[i].is_ascii_digit() {
        token.push(bytes[i] as char);
        integer_digits += 1;
        i += 1;
        if i + 1 < len && bytes[i] == b'_' && bytes[i + 1].is_ascii_digit() {
            i += 1;
        }
    }

    let mut fraction_digits = 0usize;
    if i + 1 < len && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
        token.push('.');
        i += 1;
        while i < len && bytes[i].is_ascii_digit() {
            token.push(bytes[i] as char);
            fraction_digits += 1;
            i += 1;
            if i + 1 < len && bytes[i] == b'_' && bytes[i + 1].is_ascii_digit() {
                i += 1;
            }
        }
    }

    if integer_digits == 0 && fraction_digits == 0 {
        return 0.0;
    }

    if i < len && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        let sign = if j < len && (bytes[j] == b'+' || bytes[j] == b'-') {
            let sign = Some(bytes[j]);
            j += 1;
            sign
        } else {
            None
        };
        let digits_start = j;
        while j < len && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j > digits_start {
            token.push('e');
            if let Some(sign) = sign {
                token.push(sign as char);
            }
            token.push_str(&text[digits_start..j]);
        }
    }

    if token.starts_with('.') {
        token.insert(0, '0');
    } else if token.starts_with("-.") {
        token.insert(1, '0');
    }
    token.parse::<f64>().unwrap_or(0.0)
}

type HeaderEntry = (usize, Option<String>, f64);

fn compare_quality(left: &HeaderEntry, right: &HeaderEntry) -> i32 {
    // Ruby's block is `|(_, left), (_, right)| right <=> left`, so a positive
    // result means the first argument belongs after the second.
    match right.2.partial_cmp(&left.2).unwrap_or(Ordering::Equal) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

/// Reproduce the UCRT `qsort` that Ruby's `Array#sort` uses on Windows.
///
/// `Array#sort` is unstable and Ruby does not specify tie order. This matches
/// the recorded Windows Ruby 4.0 oracle, including its selection sort for
/// small runs and median-of-three quicksort for larger ones.
fn sort_header_entries(entries: &mut [HeaderEntry]) {
    if entries.len() < 2 {
        return;
    }
    let mut stack: Vec<(isize, isize)> = Vec::new();
    let mut lo = 0isize;
    let mut hi = entries.len() as isize - 1;
    'recurse: loop {
        let size = (hi - lo + 1) as usize;
        if size <= 8 {
            let mut end = hi;
            while end > lo {
                let mut max = lo;
                let mut p = lo + 1;
                while p <= end {
                    if compare_quality(&entries[p as usize], &entries[max as usize]) > 0 {
                        max = p;
                    }
                    p += 1;
                }
                entries.swap(max as usize, end as usize);
                end -= 1;
            }
        } else {
            let mut mid = lo + (size / 2) as isize;
            if compare_quality(&entries[lo as usize], &entries[mid as usize]) > 0 {
                entries.swap(lo as usize, mid as usize);
            }
            if compare_quality(&entries[lo as usize], &entries[hi as usize]) > 0 {
                entries.swap(lo as usize, hi as usize);
            }
            if compare_quality(&entries[mid as usize], &entries[hi as usize]) > 0 {
                entries.swap(mid as usize, hi as usize);
            }

            let mut loguy = lo;
            let mut higuy = hi;
            loop {
                if mid > loguy {
                    loop {
                        loguy += 1;
                        if loguy >= mid
                            || compare_quality(&entries[loguy as usize], &entries[mid as usize]) > 0
                        {
                            break;
                        }
                    }
                }
                if mid <= loguy {
                    loop {
                        loguy += 1;
                        if loguy > hi
                            || compare_quality(&entries[loguy as usize], &entries[mid as usize]) > 0
                        {
                            break;
                        }
                    }
                }
                loop {
                    higuy -= 1;
                    if higuy <= mid
                        || compare_quality(&entries[higuy as usize], &entries[mid as usize]) <= 0
                    {
                        break;
                    }
                }
                if higuy < loguy {
                    break;
                }
                entries.swap(loguy as usize, higuy as usize);
                if mid == higuy {
                    mid = loguy;
                }
            }

            higuy += 1;
            if mid < higuy {
                loop {
                    higuy -= 1;
                    if higuy <= mid
                        || compare_quality(&entries[higuy as usize], &entries[mid as usize]) != 0
                    {
                        break;
                    }
                }
            }
            if mid >= higuy {
                loop {
                    higuy -= 1;
                    if higuy <= lo
                        || compare_quality(&entries[higuy as usize], &entries[mid as usize]) != 0
                    {
                        break;
                    }
                }
            }

            if higuy - lo >= hi - loguy {
                if lo < higuy {
                    stack.push((lo, higuy));
                }
                if loguy < hi {
                    lo = loguy;
                    continue 'recurse;
                }
            } else {
                if loguy < hi {
                    stack.push((loguy, hi));
                }
                if lo < higuy {
                    hi = higuy;
                    continue 'recurse;
                }
            }
        }

        if let Some((next_lo, next_hi)) = stack.pop() {
            lo = next_lo;
            hi = next_hi;
            continue 'recurse;
        }
        break;
    }
}

fn parse_header(header: Option<&str>) -> Vec<String> {
    let Some(header) = header else {
        return Vec::new();
    };
    // Ruby's `\s+` is ASCII whitespace; Unicode spaces are not removed.
    let compact: String = header
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .collect();
    let chunks = ruby_split(&compact, ",");
    let mut entries: Vec<(usize, Option<String>, f64)> = Vec::with_capacity(chunks.len());

    for (index, chunk) in chunks.into_iter().enumerate() {
        let parts = ruby_split(chunk, ";q=");
        let locale = parts.first().copied().unwrap_or("");
        if !valid_upstream_locale(locale) {
            // Upstream rescues the whole mapping block, so one malformed entry
            // makes the entire header parse to an empty list.
            return Vec::new();
        }
        let normalized = normalize_locale(locale);
        let tag = if normalized == "*" {
            None
        } else {
            Some(normalized)
        };
        let quality = match parts.get(1) {
            Some(raw) => ruby_to_f(raw),
            None => 1.0,
        };
        entries.push((index, tag, quality));
    }

    sort_header_entries(&mut entries);
    entries.into_iter().filter_map(|(_, tag, _)| tag).collect()
}

fn sanitize_locale(available: &str) -> String {
    let mut parts: Vec<&str> = available.split(['_', '-']).collect();
    while parts.last().is_some_and(|part| part.is_empty()) {
        parts.pop();
    }
    parts
        .into_iter()
        .filter(|part| !part.starts_with('x'))
        .collect::<Vec<_>>()
        .join("-")
}

/// Header parser mirroring `HttpAcceptLanguage::Parser`.
///
/// The header can be changed with [`Parser::set_header`]. As in upstream, the
/// parsed preference list is cached and changing the header does not clear
/// that cache; use [`Parser::clear_user_preferred_languages`] (or a new
/// parser) to parse the new header. Calling [`Parser::set_user_preferred_languages`]
/// sets an explicit override, also matching the gem.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Parser {
    header: Option<String>,
    preferred: Option<Vec<String>>,
}

impl Parser {
    /// Build a parser for a header string.
    pub fn new(header: impl Into<String>) -> Self {
        Self {
            header: Some(header.into()),
            preferred: None,
        }
    }

    /// Build a parser for an optional header (`None` matches Ruby `nil`).
    pub fn from_optional_header(header: Option<&str>) -> Self {
        Self {
            header: header.map(str::to_owned),
            preferred: None,
        }
    }

    /// Return the current raw header, if any.
    pub fn header(&self) -> Option<&str> {
        self.header.as_deref()
    }

    /// Set the raw header. This does not invalidate the cached preference
    /// list, matching the upstream `attr_accessor :header`.
    pub fn set_header(&mut self, header: Option<&str>) {
        self.header = header.map(str::to_owned);
    }

    /// Override the parsed preferences, like `user_preferred_languages=`.
    pub fn set_user_preferred_languages<S: AsRef<str>>(&mut self, languages: &[S]) {
        self.preferred = Some(
            languages
                .iter()
                .map(|language| language.as_ref().to_string())
                .collect(),
        );
    }

    /// Drop the cached or overridden preference list so the next call parses
    /// the current header again.
    pub fn clear_user_preferred_languages(&mut self) {
        self.preferred = None;
    }

    fn ensure_preferred(&mut self) -> &[String] {
        if self.preferred.is_none() {
            self.preferred = Some(parse_header(self.header.as_deref()));
        }
        self.preferred.as_deref().unwrap_or(&[])
    }

    /// Return the normalized tags ordered by quality, highest first.
    ///
    /// Equal qualities follow Ruby's `Array#sort` tie order as observed on
    /// the recorded Windows Ruby 4.0 oracle; Ruby does not guarantee tie order.
    /// Wildcards are ignored. Zero-quality
    /// tags are retained (as in upstream). A single malformed entry makes the
    /// whole result empty.
    pub fn user_preferred_languages(&mut self) -> Vec<String> {
        self.ensure_preferred().to_vec()
    }

    /// Find the first normalized tag that appears verbatim in `available`.
    ///
    /// Comparison is case-sensitive after header normalization, matching
    /// `(user_preferred_languages & array.map(&:to_s)).first`. The returned
    /// string preserves the original spelling of the available entry.
    pub fn preferred_language_from<S: AsRef<str>>(&mut self, available: &[S]) -> Option<String> {
        let preferred = self.ensure_preferred();
        for tag in preferred {
            if let Some(found) = available
                .iter()
                .find(|candidate| candidate.as_ref() == tag.as_str())
            {
                return Some(found.as_ref().to_string());
            }
        }
        None
    }

    /// Find the first preferred language compatible with an available locale.
    ///
    /// Matching is exact first, then primary-language match before the first
    /// dash. Region differences are ignored; the original available value and
    /// case are preserved. This mirrors `compatible_language_from`.
    pub fn compatible_language_from<S: AsRef<str>>(&mut self, available: &[S]) -> Option<String> {
        let preferred = self.ensure_preferred();
        for tag in preferred {
            let wanted = tag.to_lowercase();
            let wanted_primary = wanted.split('-').next().unwrap_or("");
            if let Some(found) = available.iter().find(|candidate| {
                let candidate_lower = candidate.as_ref().to_lowercase();
                candidate_lower == wanted
                    || candidate_lower.split('-').next().unwrap_or("") == wanted_primary
            }) {
                return Some(found.as_ref().to_string());
            }
        }
        None
    }

    /// Strip storage extension tags and normalize separators to dashes.
    ///
    /// Each `_` or `-` becomes a separator, every part starting with a
    /// lowercase `x` is removed, and the kept parts are joined with dashes.
    pub fn sanitize_available_locales<S: AsRef<str>>(&self, available: &[S]) -> Vec<String> {
        sanitize_available_locales(available)
    }

    /// Find the preferred language that best fits both primary language and
    /// region.
    ///
    /// Available locales are sanitized first. For each preferred tag, the
    /// first same-primary locale with the same lowercased tag wins; otherwise
    /// the first same-primary locale wins. The returned value is sanitized.
    pub fn language_region_compatible_from<S: AsRef<str>>(
        &mut self,
        available: &[S],
    ) -> Option<String> {
        let sanitized = sanitize_available_locales(available);
        let preferred = self.ensure_preferred();
        for tag in preferred {
            let wanted = tag.to_lowercase();
            let wanted_primary = wanted.split('-').next().unwrap_or("");
            let group: Vec<&String> = sanitized
                .iter()
                .filter(|candidate| {
                    candidate
                        .to_lowercase()
                        .split('-')
                        .next()
                        .is_some_and(|part| part == wanted_primary)
                })
                .collect();
            if let Some(exact) = group
                .iter()
                .find(|candidate| candidate.to_lowercase() == wanted)
            {
                return Some((*exact).clone());
            }
            if let Some(first) = group.first() {
                return Some((*first).clone());
            }
        }
        None
    }
}

impl From<&str> for Parser {
    fn from(header: &str) -> Self {
        Self::new(header)
    }
}

impl From<Option<&str>> for Parser {
    fn from(header: Option<&str>) -> Self {
        Self::from_optional_header(header)
    }
}

/// Free upstream-parity helper for `Parser#user_preferred_languages`.
pub fn user_preferred_languages(header: &str) -> Vec<String> {
    let mut parser = Parser::new(header);
    parser.user_preferred_languages()
}

/// Free upstream-parity helper for `Parser#preferred_language_from`.
pub fn preferred_language_from<S: AsRef<str>>(header: &str, available: &[S]) -> Option<String> {
    let mut parser = Parser::new(header);
    parser.preferred_language_from(available)
}

/// Free upstream-parity helper for `Parser#compatible_language_from`.
pub fn compatible_language_from<S: AsRef<str>>(header: &str, available: &[S]) -> Option<String> {
    let mut parser = Parser::new(header);
    parser.compatible_language_from(available)
}

/// Free upstream-parity helper for `Parser#sanitize_available_locales`.
pub fn sanitize_available_locales<S: AsRef<str>>(available: &[S]) -> Vec<String> {
    available
        .iter()
        .map(|locale| sanitize_locale(locale.as_ref()))
        .collect()
}

/// Free upstream-parity helper for `Parser#language_region_compatible_from`.
pub fn language_region_compatible_from<S: AsRef<str>>(
    header: &str,
    available: &[S],
) -> Option<String> {
    let mut parser = Parser::new(header);
    parser.language_region_compatible_from(available)
}

/// A small request-environment model for the Rack middleware equivalent.
///
/// It stores the `HTTP_ACCEPT_LANGUAGE` header and the parser installed by
/// [`Env::install_parser`]. Calling [`call_middleware`] again on the same
/// environment replaces the parser, matching the gem's reuse behaviour.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Env {
    values: HashMap<String, String>,
    parser: Option<Parser>,
}

impl Env {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_header(header: Option<&str>) -> Self {
        let mut env = Self::new();
        env.set_accept_language(header);
        env
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.values.insert(key.into(), value.into());
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    pub fn set_accept_language(&mut self, header: Option<&str>) {
        match header {
            Some(header) => {
                self.values
                    .insert(ACCEPT_LANGUAGE_ENV_KEY.to_string(), header.to_string());
            }
            None => {
                self.values.remove(ACCEPT_LANGUAGE_ENV_KEY);
            }
        }
    }

    pub fn accept_language(&self) -> Option<&str> {
        self.get(ACCEPT_LANGUAGE_ENV_KEY)
    }

    /// Install a fresh parser from the current header and return it.
    pub fn install_parser(&mut self) -> &Parser {
        let header = self.accept_language().map(str::to_owned);
        let parser = Parser::from_optional_header(header.as_deref());
        &*self.parser.insert(parser)
    }

    /// Access the parser most recently installed by the middleware.
    pub fn http_accept_language(&self) -> Option<&Parser> {
        self.parser.as_ref()
    }

    pub fn http_accept_language_mut(&mut self) -> Option<&mut Parser> {
        self.parser.as_mut()
    }
}

/// Install the parser on `env` and then call `app`, matching
/// `HttpAcceptLanguage::Middleware#call`.
pub fn call_middleware<R>(env: &mut Env, app: impl FnOnce(&mut Env) -> R) -> R {
    env.install_parser();
    app(env)
}

/// AutoLocale equivalent: choose the compatible locale, or the default.
///
/// This calls [`Parser::compatible_language_from`] and falls back to
/// `default_locale`, matching the gem's `set_locale` concern.
pub fn set_locale<S: AsRef<str>>(
    parser: &mut Parser,
    available_locales: &[S],
    default_locale: &str,
) -> String {
    parser
        .compatible_language_from(available_locales)
        .unwrap_or_else(|| default_locale.to_string())
}

/// AutoLocale equivalent built directly from an optional header.
pub fn auto_locale<S: AsRef<str>>(
    header: Option<&str>,
    available_locales: &[S],
    default_locale: &str,
) -> String {
    let mut parser = Parser::from_optional_header(header);
    set_locale(&mut parser, available_locales, default_locale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_orders_by_quality_and_keeps_header_order_for_ties() {
        let parsed = parse("fr;q=0.5, en-US;q=0.9, de;q=0.9, *;q=0");
        let tags: Vec<&str> = parsed.iter().map(|item| item.tag.as_str()).collect();
        assert_eq!(tags, vec!["en-US", "de", "fr", "*"]);
        assert_eq!(parsed[0].quality, 0.9);
        assert_eq!(parsed[1].quality, 0.9);
        assert_eq!(parsed[3].quality, 0.0);
    }

    #[test]
    fn parse_handles_whitespace_bad_entries_and_bad_quality() {
        let parsed = parse(" , en ; q = 0.8 , bad tag, fr;q=nope, de;q=2");
        let tags: Vec<&str> = parsed.iter().map(|item| item.tag.as_str()).collect();
        assert_eq!(tags, vec!["de", "en", "fr"]);
        assert_eq!(parsed[0].quality, 1.0);
        assert_eq!(parsed[2].quality, 0.0);
        assert!(parse("").is_empty());
    }

    #[test]
    fn preferred_languages_drops_zero_quality() {
        assert_eq!(
            preferred_languages("en-US,en;q=0.9,*;q=0"),
            vec!["en-US", "en"]
        );
        assert!(preferred_languages("*;q=0").is_empty());
    }

    #[test]
    fn best_match_checks_exact_prefix_and_wildcard() {
        let available = ["fr", "en-GB", "de"];
        assert_eq!(best_match("de-DE,de;q=0.8", &available), Some("de".into()));
        assert_eq!(
            best_match("en-us;q=0.7,fr;q=0.5", &available),
            Some("en-GB".into())
        );
        assert_eq!(
            best_match("ja;q=0.5,*;q=0.1", &available),
            Some("fr".into())
        );
        assert_eq!(
            best_match("en-GB;q=0.9,en;q=0.8", &available),
            Some("en-GB".into())
        );
    }

    #[test]
    fn best_match_returns_none_and_default_when_nothing_matches() {
        let available = ["en", "fr"];
        assert_eq!(best_match("", &available), None);
        assert_eq!(best_match("ja,ko;q=0.5", &available), None);
        assert_eq!(best_match("en", &[] as &[&str]), None);
        assert_eq!(best_match_or("ja", &available, "en"), "en");
        assert_eq!(best_match_or("fr-CA", &available, "en"), "fr");
    }

    // --- Upstream parser parity tests ---

    #[test]
    fn upstream_parser_splits_and_orders_by_quality() {
        let mut parser = Parser::new("en-us,en-gb;q=0.8,en;q=0.6,es-419");
        assert_eq!(
            parser.user_preferred_languages(),
            vec!["es-419", "en-US", "en-GB", "en"]
        );
        let mut five = Parser::new("en;q=0.5,fr;q=0.5,de;q=0.5,it;q=0.5,es;q=0.5");
        assert_eq!(
            five.user_preferred_languages(),
            vec!["fr", "de", "it", "es", "en"]
        );
        let mut earlier_ties = Parser::new("ja;q=0.5,en;q=0.9,fr;q=0.9");
        assert_eq!(
            earlier_ties.user_preferred_languages(),
            vec!["en", "fr", "ja"]
        );
    }

    #[test]
    fn upstream_parser_respects_ascii_whitespace_everywhere() {
        let mut compact = Parser::new("en-us,en-gb;q=0.8,en;q=0.6,es-419");
        let mut spaced = Parser::new("en-us, en-gb; q=0.8,en;q = 0.6,es-419");
        assert_eq!(
            spaced.user_preferred_languages(),
            compact.user_preferred_languages()
        );
        assert_eq!(user_preferred_languages(" en\t,\nde "), vec!["de", "en"]);
    }

    #[test]
    fn upstream_parser_ignores_nil_and_malformed_headers() {
        let mut none = Parser::from_optional_header(None);
        assert!(none.user_preferred_languages().is_empty());
        assert!(user_preferred_languages("odkhjf89fioma098jq .,.,").is_empty());
        assert!(user_preferred_languages(",en").is_empty());
        assert!(user_preferred_languages("en,,fr").is_empty());
        assert!(user_preferred_languages("*en").is_empty());
        assert!(user_preferred_languages("é").is_empty());
    }

    #[test]
    fn upstream_parser_accepts_weird_but_valid_prefixes_and_ignores_wildcards() {
        assert_eq!(
            user_preferred_languages("en, bad tag"),
            vec!["badtag", "en"]
        );
        assert_eq!(user_preferred_languages("en;Q=0.8"), vec!["en;q=0.8"]);
        assert_eq!(user_preferred_languages("en; q=0.8"), vec!["en"]);
        assert_eq!(user_preferred_languages("zh-Hant-TW"), vec!["zh-hant-TW"]);
        assert_eq!(user_preferred_languages("EN_us"), vec!["en_us"]);
        assert_eq!(user_preferred_languages("en-"), vec!["en-"]);
        assert_eq!(user_preferred_languages("i-klingon"), vec!["i-KLINGON"]);
        assert_eq!(user_preferred_languages("de-1996"), vec!["de-1996"]);
        assert_eq!(user_preferred_languages("en--US"), vec!["en--US"]);
        assert_eq!(user_preferred_languages("x-private"), vec!["x-PRIVATE"]);
        assert!(user_preferred_languages("*").is_empty());
        assert!(user_preferred_languages("*, *;q=0").is_empty());
        assert_eq!(user_preferred_languages("**"), vec!["**"]);
        assert_eq!(user_preferred_languages("en*"), vec!["en*"]);
        assert_eq!(user_preferred_languages("*,en"), vec!["en"]);
        assert_eq!(user_preferred_languages("en,*"), vec!["en"]);
        assert_eq!(user_preferred_languages("en,en;q=0.5"), vec!["en", "en"]);
    }

    #[test]
    fn upstream_parser_keeps_zero_quality_tags_but_respects_order() {
        let mut parser = Parser::new("en;q=0,fr;q=0.5,de;q=0.1");
        assert_eq!(parser.user_preferred_languages(), vec!["fr", "de", "en"]);
        let mut zero = Parser::new("en;q=0");
        assert_eq!(zero.user_preferred_languages(), vec!["en"]);
    }

    #[test]
    fn upstream_parser_quality_uses_ruby_to_f_prefix_rules() {
        let mut parser =
            Parser::new("slow;q=0.8foo,empty;q=,invalid;q=abc,fast;q=2,huge;q=1e309,neg;q=-1");
        assert_eq!(
            parser.user_preferred_languages(),
            vec!["huge", "fast", "empty", "slow", "invalid", "neg"]
        );
        let mut underscore = Parser::new("under;q=1_0,one;q=0.5");
        assert_eq!(underscore.user_preferred_languages(), vec!["under", "one"]);
        let mut trailing_e = Parser::new("plain;q=1e,short;q=.5");
        assert_eq!(
            trailing_e.user_preferred_languages(),
            vec!["plain", "short"]
        );
        let mut empty_q = Parser::new("en;q=,fr");
        assert_eq!(empty_q.user_preferred_languages(), vec!["fr", "en"]);
        let mut repeated = Parser::new("en;q=0.1;q=0.9");
        assert_eq!(repeated.user_preferred_languages(), vec!["en"]);
        let mut leading_sep = Parser::new("en;q=;q=0.5");
        assert_eq!(leading_sep.user_preferred_languages(), vec!["en"]);
    }

    #[test]
    fn upstream_cache_and_override_match_attr_accessor_behaviour() {
        let mut parser = Parser::new("en");
        assert_eq!(parser.header(), Some("en"));
        assert_eq!(parser.user_preferred_languages(), vec!["en"]);

        // Upstream's `header=` does not clear the memoized preference array.
        parser.set_header(Some("de"));
        assert_eq!(parser.header(), Some("de"));
        assert_eq!(parser.user_preferred_languages(), vec!["en"]);

        parser.clear_user_preferred_languages();
        assert_eq!(parser.user_preferred_languages(), vec!["de"]);

        parser.set_user_preferred_languages(&["fr-CA", "fr"]);
        assert_eq!(parser.user_preferred_languages(), vec!["fr-CA", "fr"]);
        assert_eq!(
            parser.compatible_language_from(&["fr-FR", "fr-CA"]),
            Some("fr-FR".into())
        );

        parser.clear_user_preferred_languages();
        parser.set_header(None);
        assert_eq!(parser.user_preferred_languages(), Vec::<String>::new());
    }

    #[test]
    fn preferred_language_from_is_a_case_sensitive_intersection() {
        let mut parser = Parser::new("en-us,en-gb;q=0.8,en;q=0.6,es-419");
        assert_eq!(
            parser.preferred_language_from(&["en", "en-GB"]),
            Some("en-GB".into())
        );
        assert_eq!(
            parser.preferred_language_from(&["en-US", "en-GB"]),
            Some("en-US".into())
        );
        assert_eq!(parser.preferred_language_from(&["EN-US"]), None);

        let mut mixed = Parser::new("fr-ca");
        assert_eq!(
            mixed.preferred_language_from(&["fr-CA"]),
            Some("fr-CA".into())
        );
        assert_eq!(mixed.preferred_language_from(&["fr-ca"]), None);

        let mut overridden = Parser::new("ignored");
        overridden.set_user_preferred_languages(&["fr", "fr-CA"]);
        assert_eq!(
            overridden.preferred_language_from(&["fr-CA", "fr"]),
            Some("fr".into())
        );
    }

    #[test]
    fn compatible_language_from_matches_primary_language_and_keeps_case() {
        let mut parser = Parser::new("en-us,en-gb;q=0.8,en;q=0.6,es-419");
        assert_eq!(
            parser.compatible_language_from(&["en-hk"]),
            Some("en-hk".into())
        );
        assert_eq!(parser.compatible_language_from(&["en"]), Some("en".into()));
        assert_eq!(
            parser.compatible_language_from(&["fr", "EN-GB"]),
            Some("EN-GB".into())
        );

        let mut simp = Parser::new("en-us,de-de");
        assert_eq!(
            simp.compatible_language_from(&["de", "en"]),
            Some("de".into())
        );

        let mut wildcard = Parser::new("en-US,en,*");
        assert_eq!(
            wildcard.compatible_language_from(&["en-US"]),
            Some("en-US".into())
        );

        // compatible_language_from takes the first available in the primary
        // group, while language_region_compatible_from prefers exact region.
        let mut region = Parser::new("fr-CA");
        assert_eq!(
            region.compatible_language_from(&["fr-FR", "fr-CA"]),
            Some("fr-FR".into())
        );
        assert_eq!(
            region.language_region_compatible_from(&["fr-FR", "fr-CA"]),
            Some("fr-CA".into())
        );

        let mut none = Parser::new("ja,ko;q=0.5");
        assert_eq!(none.compatible_language_from(&["en", "fr"]), None);
        assert_eq!(none.compatible_language_from(&[] as &[&str]), None);
    }

    #[test]
    fn sanitize_available_locales_strips_extension_parts() {
        assert_eq!(
            Parser::new("en").sanitize_available_locales(&[
                "en_UK-x3",
                "en-US-x1",
                "ja_JP-x2",
                "pt-BR-x5",
                "es-419-x4",
            ]),
            vec!["en-UK", "en-US", "ja-JP", "pt-BR", "es-419"]
        );
        assert_eq!(
            sanitize_available_locales(&["x1", "en-x-y", "-en-", "en__US", "en_X1-x2", "x-en",]),
            vec!["", "en-y", "-en", "en--US", "en-X1", "en"]
        );
        assert_eq!(
            sanitize_available_locales(&[] as &[&str]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn language_region_compatible_prefers_exact_region_then_group_order() {
        let mut parser = Parser::new("ja,en-gb,en-us,fr-fr");
        assert_eq!(
            parser.language_region_compatible_from(&["en-UK", "en-US", "ja-JP"]),
            Some("en-UK".into())
        );

        let mut sanitized = Parser::new("fr-CA,de-DE");
        assert_eq!(
            sanitized.language_region_compatible_from(&["en_UK-x1", "fr-CA-x2", "fr-FR-x3"]),
            Some("fr-CA".into())
        );

        let mut group = Parser::new("en-AU");
        assert_eq!(
            group.language_region_compatible_from(&["en_UK-x1", "en-US-x2"]),
            Some("en-UK".into())
        );

        let mut none = Parser::new("ja");
        assert_eq!(none.language_region_compatible_from(&["en", "fr"]), None);
    }

    #[test]
    fn free_upstream_parity_helpers_match_parser_methods() {
        let available = ["en", "en-GB", "fr"];
        assert_eq!(
            user_preferred_languages("en-us,en-gb;q=0.8,en;q=0.6"),
            vec!["en-US", "en-GB", "en"]
        );
        assert_eq!(
            preferred_language_from("en-us,en-gb;q=0.8,en;q=0.6", &available),
            Some("en-GB".into())
        );
        assert_eq!(
            compatible_language_from("fr-ca", &available),
            Some("fr".into())
        );
        assert_eq!(sanitize_available_locales(&["fr_FR-x1"]), vec!["fr-FR"]);
        assert_eq!(
            language_region_compatible_from("fr-CA", &["fr-FR", "fr-CA"]),
            Some("fr-CA".into())
        );
    }

    #[test]
    fn middleware_replaces_parser_when_env_is_reused() {
        let mut env = Env::with_header(Some("en-us,en-gb;q=0.8,en;q=0.6,es-419"));
        let tags = call_middleware(&mut env, |env| {
            env.http_accept_language()
                .expect("parser installed")
                .clone()
                .user_preferred_languages()
        });
        assert_eq!(tags, vec!["es-419", "en-US", "en-GB", "en"]);

        env.set_accept_language(Some("de"));
        let tags = call_middleware(&mut env, |env| {
            env.http_accept_language()
                .expect("parser installed")
                .clone()
                .user_preferred_languages()
        });
        assert_eq!(tags, vec!["de"]);

        let chosen = call_middleware(&mut env, |env| {
            let parser = env.http_accept_language_mut().expect("parser installed");
            parser.preferred_language_from(&["de-DE", "de"])
        });
        assert_eq!(chosen, Some("de".into()));

        let mut empty = Env::with_header(None);
        let tags = call_middleware(&mut empty, |env| {
            env.http_accept_language()
                .expect("parser installed")
                .clone()
                .user_preferred_languages()
        });
        assert!(tags.is_empty());

        assert_eq!(
            Env::with_header(Some("en")).get("HTTP_ACCEPT_LANGUAGE"),
            Some("en")
        );
    }

    #[test]
    fn auto_locale_uses_compatible_language_with_default_fallback() {
        let mut parser = Parser::new("ja,en-us;q=0.7,en;q=0.3");
        assert_eq!(set_locale(&mut parser, &["en", "ja"], "en"), "ja");

        let mut fallback = Parser::from_optional_header(None);
        assert_eq!(set_locale(&mut fallback, &["es"], "es"), "es");

        assert_eq!(auto_locale(Some("fr-CA"), &["fr"], "en"), "fr");
        assert_eq!(auto_locale(Some("ja"), &["en", "fr"], "en"), "en");
        assert_eq!(auto_locale(None, &["en", "ja"], "ja"), "ja");
    }
}
