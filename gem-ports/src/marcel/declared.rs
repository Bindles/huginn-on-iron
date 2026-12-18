//! MIME declared-type parsing and specificity selection.

use super::registry::{Magic, MagicSpec, MarcelError};
use super::{xml, zip, DEFAULT_MIME};

/// Maximum accepted length of a declared media type, matching Marcel.
pub const MAX_DECLARED_TYPE_BYTES: usize = 8 * 1024;

fn is_media_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}

fn trim_media(bytes: &[u8]) -> &[u8] {
    let mut start = 0;
    let mut end = bytes.len();
    while start < end && is_media_whitespace(bytes[start]) {
        start += 1;
    }
    while end > start && is_media_whitespace(bytes[end - 1]) {
        end -= 1;
    }
    &bytes[start..end]
}

fn is_token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
        || matches!(
            byte,
            b'!' | b'#'
                | b'$'
                | b'%'
                | b'&'
                | b'\''
                | b'*'
                | b'+'
                | b'-'
                | b'.'
                | b'^'
                | b'_'
                | b'`'
                | b'|'
                | b'~'
        )
}

fn parse_token(bytes: &[u8], pos: &mut usize) -> bool {
    let start = *pos;
    while *pos < bytes.len() && is_token_byte(bytes[*pos]) {
        *pos += 1;
    }
    *pos > start
}

fn parse_quoted_string(bytes: &[u8], pos: &mut usize) -> bool {
    if bytes.get(*pos) != Some(&b'"') {
        return false;
    }
    *pos += 1;
    while let Some(&byte) = bytes.get(*pos) {
        if byte == b'"' {
            *pos += 1;
            return true;
        }
        if byte == b'\\' {
            *pos += 1;
            match bytes.get(*pos) {
                Some(&escaped)
                    if escaped == b'\t' || (0x20..=0x7e).contains(&escaped) || escaped >= 0x80 =>
                {
                    *pos += 1;
                }
                _ => return false,
            }
        } else if byte == b'\t'
            || byte == 0x20
            || byte == 0x21
            || (0x23..=0x5b).contains(&byte)
            || (0x5d..=0x7e).contains(&byte)
            || byte >= 0x80
        {
            *pos += 1;
        } else {
            return false;
        }
    }
    false
}

fn skip_spaces(bytes: &[u8], pos: &mut usize) {
    while matches!(bytes.get(*pos), Some(b' ' | b'\t')) {
        *pos += 1;
    }
}

/// Parse a declared media type using Marcel's strict token/quoted-string
/// grammar. Parameters are validated and then dropped; only the lowercase
/// `type/subtype` is returned.
pub fn parse_media_type(declared: &str) -> Option<String> {
    let bytes = declared.as_bytes();
    if bytes.len() > MAX_DECLARED_TYPE_BYTES {
        return None;
    }
    let bytes = trim_media(bytes);
    let mut pos = 0;
    let type_start = pos;
    if !parse_token(bytes, &mut pos) {
        return None;
    }
    let type_end = pos;
    if bytes.get(pos) != Some(&b'/') {
        return None;
    }
    pos += 1;
    let subtype_start = pos;
    if !parse_token(bytes, &mut pos) {
        return None;
    }
    let subtype_end = pos;
    while pos < bytes.len() {
        skip_spaces(bytes, &mut pos);
        if pos == bytes.len() {
            break;
        }
        if bytes[pos] != b';' {
            return None;
        }
        pos += 1;
        skip_spaces(bytes, &mut pos);
        if pos == bytes.len() {
            break;
        }
        if !parse_token(bytes, &mut pos) {
            return None;
        }
        if bytes.get(pos) != Some(&b'=') {
            return None;
        }
        pos += 1;
        if parse_token(bytes, &mut pos) {
            continue;
        }
        if !parse_quoted_string(bytes, &mut pos) {
            return None;
        }
    }
    let subtype_bytes = &bytes[subtype_start..subtype_end];
    let mut result = String::with_capacity(type_end - type_start + 1 + subtype_bytes.len());
    result.push_str(
        std::str::from_utf8(&bytes[type_start..type_end])
            .ok()?
            .to_ascii_lowercase()
            .as_str(),
    );
    result.push('/');
    result.push_str(
        std::str::from_utf8(subtype_bytes)
            .ok()?
            .to_ascii_lowercase()
            .as_str(),
    );
    Some(result)
}

/// Pick the most specific type from a non-empty candidate list. A candidate
/// replaces the current type only when it is a child of it.
pub fn most_specific_type<'a>(candidates: &[&'a str]) -> Option<&'a str> {
    let mut current: Option<&'a str> = None;
    for candidate in candidates {
        if candidate.is_empty() && current.is_none() {
            current = Some(candidate);
        }
        match current {
            None => current = Some(candidate),
            Some(existing) => {
                if *candidate != existing && Magic::child(candidate, existing) {
                    current = Some(candidate);
                }
            }
        }
    }
    current
}

pub(crate) fn most_specific_strings(candidates: &[Option<String>]) -> String {
    let mut current: Option<&str> = None;
    for candidate in candidates.iter().flatten() {
        let candidate = candidate.as_str();
        match current {
            None => current = Some(candidate),
            Some(existing) => {
                if candidate != existing && Magic::child(candidate, existing) {
                    current = Some(candidate);
                }
            }
        }
    }
    current.unwrap_or(DEFAULT_MIME).to_string()
}

/// Namespace for Marcel's MIME type detection and registration functions.
pub struct MimeType;

impl MimeType {
    /// Detect a MIME type using content, filename, extension, declared type and
    /// the binary fallback. Returns `application/octet-stream` if nothing fits.
    pub fn detect(
        content: Option<&[u8]>,
        name: Option<&str>,
        extension: Option<&str>,
        declared_type: Option<&str>,
    ) -> String {
        let data_type = content.and_then(Self::from_content);
        let declared = declared_type.and_then(Self::from_declared_type);
        let filename = name
            .and_then(Self::from_name)
            .or_else(|| extension.and_then(Self::from_extension));
        most_specific_strings(&[
            data_type,
            declared,
            filename,
            Some(DEFAULT_MIME.to_string()),
        ])
    }

    /// Detect a type from content bytes only, including XML and ZIP refinement.
    pub fn from_content(content: &[u8]) -> Option<String> {
        let detected = Magic::by_magic(content)?.canonical().type_name;
        let detected = zip::refine_bytes(content, &detected);
        Some(xml::refine_bytes(content, &detected))
    }

    /// Detect a type from a filename or path.
    pub fn from_name(name: &str) -> Option<String> {
        Some(
            Magic::by_path(name)?
                .canonical()
                .type_name
                .to_ascii_lowercase(),
        )
    }

    /// Detect a type from a file extension.
    pub fn from_extension(extension: &str) -> Option<String> {
        Some(
            Magic::by_extension(extension)?
                .canonical()
                .type_name
                .to_ascii_lowercase(),
        )
    }

    /// Detect a type from a declared type, treating octet-stream as absent.
    pub fn from_declared_type(declared_type: &str) -> Option<String> {
        let canonical = Magic::by_type(&parse_media_type(declared_type)?)?.type_name;
        if canonical == DEFAULT_MIME {
            None
        } else {
            Some(canonical.to_ascii_lowercase())
        }
    }

    /// Parse a declared media type using the strict grammar.
    pub fn parse_declared_type(declared_type: &str) -> Option<String> {
        parse_media_type(declared_type)
    }

    /// Return the most specific type from a list of candidates.
    pub fn most_specific<'a>(candidates: &[&'a str]) -> Option<&'a str> {
        most_specific_type(candidates)
    }

    /// Extend a type with additional metadata or magic rules.
    pub fn extend(type_name: &str, spec: MagicSpec) -> Result<(), MarcelError> {
        Magic::extend(type_name, spec)
    }

    /// Rename a canonical type and move its metadata and magic rules.
    pub fn canonicalize(type_name: &str, instead_of: &str) -> Result<(), MarcelError> {
        Magic::canonicalize(type_name, instead_of)
    }

    /// Remove a registered type and its metadata.
    pub fn remove(type_name: &str) {
        Magic::remove(type_name);
    }

    /// Canonicalize an alias to its target type.
    pub fn canonical_type(type_name: &str) -> String {
        Magic::canonical_type(type_name)
    }
}
