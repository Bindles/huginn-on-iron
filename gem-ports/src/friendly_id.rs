//! A focused port of the FriendlyId slugging gem.
//!
//! It normalises a title into a URL slug and adds a numeric suffix when the
//! slug is already taken. Unicode transliteration covers common Latin letters;
//! other scripts are treated as separators (a documented gap).

const TRANSLITERATIONS: &[(char, &str)] = &[
    ('à', "a"),
    ('á', "a"),
    ('â', "a"),
    ('ã', "a"),
    ('ä', "a"),
    ('å', "a"),
    ('ā', "a"),
    ('ă', "a"),
    ('ą', "a"),
    ('ç', "c"),
    ('ć', "c"),
    ('ĉ', "c"),
    ('ċ', "c"),
    ('č', "c"),
    ('ď', "d"),
    ('đ', "d"),
    ('ð', "d"),
    ('è', "e"),
    ('é', "e"),
    ('ê', "e"),
    ('ë', "e"),
    ('ē', "e"),
    ('ĕ', "e"),
    ('ė', "e"),
    ('ę', "e"),
    ('ě', "e"),
    ('ĝ', "g"),
    ('ğ', "g"),
    ('ġ', "g"),
    ('ģ', "g"),
    ('ĥ', "h"),
    ('ħ', "h"),
    ('ì', "i"),
    ('í', "i"),
    ('î', "i"),
    ('ï', "i"),
    ('ĩ', "i"),
    ('ī', "i"),
    ('ĭ', "i"),
    ('į', "i"),
    ('ı', "i"),
    ('ĵ', "j"),
    ('ķ', "k"),
    ('ĺ', "l"),
    ('ļ', "l"),
    ('ľ', "l"),
    ('ŀ', "l"),
    ('ł', "l"),
    ('ñ', "n"),
    ('ń', "n"),
    ('ņ', "n"),
    ('ň', "n"),
    ('ò', "o"),
    ('ó', "o"),
    ('ô', "o"),
    ('õ', "o"),
    ('ö', "o"),
    ('ø', "o"),
    ('ō', "o"),
    ('ŏ', "o"),
    ('ő', "o"),
    ('ŕ', "r"),
    ('ŗ', "r"),
    ('ř', "r"),
    ('ś', "s"),
    ('ŝ', "s"),
    ('ş', "s"),
    ('š', "s"),
    ('ß', "ss"),
    ('ţ', "t"),
    ('ť', "t"),
    ('ŧ', "t"),
    ('þ', "th"),
    ('ù', "u"),
    ('ú', "u"),
    ('û', "u"),
    ('ü', "u"),
    ('ũ', "u"),
    ('ū', "u"),
    ('ŭ', "u"),
    ('ů', "u"),
    ('ű', "u"),
    ('ų', "u"),
    ('ŵ', "w"),
    ('ý', "y"),
    ('ÿ', "y"),
    ('ŷ', "y"),
    ('ź', "z"),
    ('ż', "z"),
    ('ž', "z"),
    ('æ', "ae"),
    ('œ', "oe"),
];

fn transliteration(c: char) -> Option<&'static str> {
    TRANSLITERATIONS
        .iter()
        .find(|(from, _)| *from == c)
        .map(|(_, to)| *to)
}

fn push_alnum(out: &mut String, pending_dash: &mut bool, ch: char) {
    if ch.is_ascii_alphanumeric() {
        if *pending_dash && !out.is_empty() {
            out.push('-');
        }
        *pending_dash = false;
        out.push(ch.to_ascii_lowercase());
    } else {
        *pending_dash = !out.is_empty();
    }
}

/// Convert a title into a lowercase ASCII URL slug.
///
/// Runs of non-alphanumeric characters become one dash. Dashes at the start
/// and end are removed, and an input with no usable characters returns an
/// empty string.
pub fn parameterize(input: &str) -> String {
    let mut out = String::new();
    let mut pending_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            push_alnum(&mut out, &mut pending_dash, ch);
            continue;
        }
        if ch.is_ascii() {
            pending_dash = !out.is_empty();
            continue;
        }
        for lower in ch.to_lowercase() {
            if lower.is_ascii_alphanumeric() {
                push_alnum(&mut out, &mut pending_dash, lower);
            } else if let Some(replacement) = transliteration(lower) {
                for mapped in replacement.chars() {
                    push_alnum(&mut out, &mut pending_dash, mapped);
                }
            } else {
                pending_dash = !out.is_empty();
            }
        }
    }
    out
}

fn is_taken(candidate: &str, taken: &[String]) -> bool {
    taken
        .iter()
        .any(|slug| slug.eq_ignore_ascii_case(candidate))
}

/// Build a unique slug from a title and the slugs already in use.
///
/// The base slug gets `-2`, `-3`, and so on when it collides. Collisions are
/// case-insensitive. An empty base becomes `item`.
pub fn unique_slug(input: &str, taken: &[String]) -> String {
    let base = parameterize(input);
    let base = if base.is_empty() {
        "item".to_string()
    } else {
        base
    };
    if !is_taken(&base, taken) {
        return base;
    }
    let mut suffix = 2u64;
    loop {
        let candidate = format!("{base}-{suffix}");
        if !is_taken(&candidate, taken) {
            return candidate;
        }
        suffix += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parameterize_lowercases_and_transliterates() {
        assert_eq!(parameterize("Hello, World!"), "hello-world");
        assert_eq!(parameterize("Café déjà vu"), "cafe-deja-vu");
        assert_eq!(parameterize("  Straße & Œuvre  "), "strasse-oeuvre");
        assert_eq!(parameterize("One__Two---Three"), "one-two-three");
    }

    #[test]
    fn parameterize_drops_unmapped_scripts_and_punctuation() {
        assert_eq!(parameterize("你好 world"), "world");
        assert_eq!(parameterize("!!!"), "");
        assert_eq!(parameterize(""), "");
    }

    #[test]
    fn unique_slug_avoids_case_insensitive_collisions() {
        let taken = vec!["hello-world".to_string(), "Hello-World-2".to_string()];
        assert_eq!(unique_slug("Fresh Title", &taken), "fresh-title");
        assert_eq!(unique_slug("Hello, World!", &taken), "hello-world-3");
    }

    #[test]
    fn unique_slug_uses_item_fallback() {
        let taken = vec!["item".to_string()];
        assert_eq!(unique_slug("", &taken), "item-2");
        assert_eq!(unique_slug("!!!", &[]), "item");
    }
}
