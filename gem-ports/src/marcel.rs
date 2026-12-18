//! A focused port of the Marcel MIME type detection gem.
//!
//! Detection checks magic bytes first, then the filename extension, then a
//! valid declared type, then falls back to `application/octet-stream`.
//! Marcel's full freedesktop shared-mime-info database is not copied; this
//! port covers common web, image, archive, audio, video and document types.

pub const DEFAULT_MIME: &str = "application/octet-stream";

fn ascii_starts_with(bytes: &[u8], prefix: &[u8]) -> bool {
    bytes.len() >= prefix.len() && bytes[..prefix.len()].eq_ignore_ascii_case(prefix)
}

fn looks_like_svg(bytes: &[u8]) -> bool {
    let window = &bytes[..bytes.len().min(512)];
    let Ok(text) = std::str::from_utf8(window) else {
        return false;
    };
    let head = text.trim_start().to_ascii_lowercase();
    head.starts_with("<svg")
        || head.starts_with("<!doctype svg")
        || ((head.starts_with("<?xml") || head.starts_with("<!--")) && head.contains("<svg"))
}

/// Detect a MIME type from leading file bytes.
pub fn mime_type_from_magic(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("image/jpeg");
    }
    if ascii_starts_with(bytes, b"GIF87a") || ascii_starts_with(bytes, b"GIF89a") {
        return Some("image/gif");
    }
    if bytes.starts_with(b"%PDF-") {
        return Some("application/pdf");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" {
        if &bytes[8..12] == b"WEBP" {
            return Some("image/webp");
        }
        if &bytes[8..12] == b"WAVE" {
            return Some("audio/wav");
        }
    }
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        let brand = &bytes[8..12];
        if brand == b"avif" || brand == b"avis" {
            return Some("image/avif");
        }
        if brand == b"heic" || brand == b"heix" || brand == b"mif1" {
            return Some("image/heic");
        }
        if brand == b"isom" || brand == b"mp42" || brand == b"M4V " {
            return Some("video/mp4");
        }
    }
    if bytes.starts_with(b"PK\x03\x04")
        || bytes.starts_with(b"PK\x05\x06")
        || bytes.starts_with(b"PK\x07\x08")
    {
        return Some("application/zip");
    }
    if bytes.starts_with(b"\x1f\x8b") {
        return Some("application/gzip");
    }
    if bytes.starts_with(b"ID3") {
        return Some("audio/mpeg");
    }
    if bytes.starts_with(b"OggS") {
        return Some("audio/ogg");
    }
    if bytes.starts_with(b"\0asm") {
        return Some("application/wasm");
    }
    if bytes.len() >= 4 && &bytes[0..4] == b"\x00\x00\x01\x00" {
        return Some("image/x-icon");
    }
    if looks_like_svg(bytes) {
        return Some("image/svg+xml");
    }
    None
}

/// Detect a MIME type from the filename extension.
pub fn mime_type_from_filename(filename: &str) -> Option<&'static str> {
    let base = filename.rsplit(['/', '\\']).next().unwrap_or(filename);
    let dot = base.rfind('.')?;
    if dot == 0 || dot + 1 >= base.len() {
        return None;
    }
    let extension = base[dot + 1..].to_ascii_lowercase();
    match extension.as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" | "jpe" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "avif" => Some("image/avif"),
        "heic" => Some("image/heic"),
        "ico" => Some("image/x-icon"),
        "svg" => Some("image/svg+xml"),
        "pdf" => Some("application/pdf"),
        "zip" => Some("application/zip"),
        "gz" | "gzip" => Some("application/gzip"),
        "txt" | "text" | "log" => Some("text/plain"),
        "csv" => Some("text/csv"),
        "md" | "markdown" => Some("text/markdown"),
        "html" | "htm" => Some("text/html"),
        "css" => Some("text/css"),
        "js" | "mjs" => Some("text/javascript"),
        "json" => Some("application/json"),
        "xml" => Some("application/xml"),
        "yml" | "yaml" => Some("application/yaml"),
        "wasm" => Some("application/wasm"),
        "mp3" => Some("audio/mpeg"),
        "wav" => Some("audio/wav"),
        "ogg" => Some("audio/ogg"),
        "mp4" | "m4v" => Some("video/mp4"),
        "webm" => Some("video/webm"),
        "mov" => Some("video/quicktime"),
        _ => None,
    }
}

/// Normalise a declared media type by dropping parameters and lowercasing it.
///
/// Returns `None` when the value is not of the form `type/subtype`.
pub fn normalize_declared(raw: &str) -> Option<String> {
    let base = raw.split(';').next()?.trim().to_ascii_lowercase();
    let (top, sub) = base.split_once('/')?;
    if top.is_empty()
        || sub.is_empty()
        || base.chars().any(char::is_whitespace)
        || !base
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '+' | '-' | '_'))
    {
        return None;
    }
    Some(base)
}

/// Find a MIME type using content magic, filename, declared type and fallback.
pub fn mime_type(filename: &str, content: Option<&[u8]>, declared: Option<&str>) -> String {
    if let Some(bytes) = content {
        if !bytes.is_empty() {
            if let Some(detected) = mime_type_from_magic(bytes) {
                return detected.to_string();
            }
        }
    }
    if let Some(detected) = mime_type_from_filename(filename) {
        return detected.to_string();
    }
    if let Some(declared) = declared.and_then(normalize_declared) {
        return declared;
    }
    DEFAULT_MIME.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_wins_over_filename_and_declared_type() {
        let png = b"\x89PNG\r\n\x1a\nrest";
        assert_eq!(
            mime_type("photo.txt", Some(png), Some("text/plain")),
            "image/png"
        );
        let jpeg = b"\xff\xd8\xff\xe0rest";
        assert_eq!(mime_type("file.bin", Some(jpeg), None), "image/jpeg");
    }

    #[test]
    fn detects_common_magic_types() {
        assert_eq!(
            mime_type_from_magic(b"RIFF\x10\x00\x00\x00WEBPVP8"),
            Some("image/webp")
        );
        assert_eq!(
            mime_type_from_magic(b"\x00\x00\x00\x18ftypavif"),
            Some("image/avif")
        );
        assert_eq!(
            mime_type_from_magic(b"<?xml version=\"1.0\"?><svg></svg>"),
            Some("image/svg+xml")
        );
        assert_eq!(
            mime_type_from_magic(b"PK\x03\x04rest"),
            Some("application/zip")
        );
        assert_eq!(
            mime_type_from_magic(b"\x1f\x8brest"),
            Some("application/gzip")
        );
        assert_eq!(mime_type_from_magic(b"plain text"), None);
    }

    #[test]
    fn filename_extensions_are_case_insensitive() {
        assert_eq!(
            mime_type_from_filename("/tmp/PHOTO.JPG"),
            Some("image/jpeg")
        );
        assert_eq!(
            mime_type_from_filename("C:\\docs\\report.PDF"),
            Some("application/pdf")
        );
        assert_eq!(mime_type_from_filename("notes.md"), Some("text/markdown"));
        assert_eq!(mime_type_from_filename(".gitignore"), None);
        assert_eq!(mime_type_from_filename("README"), None);
    }

    #[test]
    fn declared_type_is_normalised_and_validated() {
        assert_eq!(
            normalize_declared(" Text/HTML ; charset=utf-8"),
            Some("text/html".into())
        );
        assert_eq!(normalize_declared("not-a-type"), None);
        assert_eq!(normalize_declared("text / plain"), None);
        assert_eq!(
            mime_type("download", None, Some("application/JSON; charset=utf-8")),
            "application/json"
        );
        assert_eq!(mime_type("download", None, Some("bogus")), DEFAULT_MIME);
    }

    #[test]
    fn unknown_files_fall_back_to_octet_stream() {
        assert_eq!(
            mime_type("archive.unknown", Some(b"not known"), None),
            DEFAULT_MIME
        );
        assert_eq!(mime_type("no-extension", None, None), DEFAULT_MIME);
    }
}
