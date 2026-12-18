//! A focused port of the http_accept_language gem.
//!
//! Parses the `Accept-Language` header, orders tags by quality, and matches
//! them against a server-side list of available locales.

use std::cmp::Ordering;

/// One language tag from an `Accept-Language` header.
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
/// Equal qualities keep the original header order. Entries with an invalid
/// tag are skipped. A missing quality is 1.0; an invalid or out-of-range
/// quality is clamped, and an invalid value becomes 0.0.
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
pub fn preferred_languages(header: &str) -> Vec<String> {
    parse(header)
        .into_iter()
        .filter(|language| language.quality > 0.0)
        .map(|language| language.tag)
        .collect()
}

/// Return the first available locale that matches the header.
///
/// Matching is case-insensitive and checks exact tags first, then tags that
/// share a prefix at a dash (`en` matches `en-US`, and `en-US` matches `en`),
/// then the same primary language (`en-US` matches `en-GB`). A `*` preference
/// picks the first available locale.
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
pub fn best_match_or<S: AsRef<str>>(header: &str, available: &[S], default: &str) -> String {
    best_match(header, available).unwrap_or_else(|| default.to_string())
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
}
