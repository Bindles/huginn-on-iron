//! A pure-Rust port of the Marcel MIME type detection gem.
//!
//! The full Marcel MIME database is embedded as static data: extension,
//! alias, parent, magic-byte and XML-root tables. Detection checks content
//! magic first, including ZIP central-directory and XML-root refinement, then
//! validates a declared media type, then uses the filename or extension, and
//! finally falls back to `application/octet-stream`. Later candidates replace
//! an earlier one only when they are a more specific child type.

mod data;
mod declared;
mod registry;
mod rules;
mod xml;
mod zip;

#[cfg(test)]
mod tests;

use std::fs;
use std::io::{self, Read};
use std::path::Path;

pub use declared::{most_specific_type, parse_media_type, MimeType, MAX_DECLARED_TYPE_BYTES};
pub use registry::{
    reset_registry, Magic, MagicOffset, MagicRule, MagicSpec, MagicValue, MarcelError,
};

/// Fallback type when nothing else matches.
pub const DEFAULT_MIME: &str = "application/octet-stream";

/// Detect a MIME type from leading file bytes.
///
/// This legacy helper searches the static built-in magic table and returns a
/// static canonical type name. Use [`Magic::by_magic`] or [`mime_type_for`]
/// when runtime registrations or XML/ZIP refinement are needed.
pub fn mime_type_from_magic(bytes: &[u8]) -> Option<&'static str> {
    registry::static_magic_type(bytes)
}

/// Detect a MIME type from the filename extension.
///
/// This legacy helper uses the static extension table. Use
/// [`MimeType::from_name`] or [`mime_type_for`] to include runtime
/// registrations.
pub fn mime_type_from_filename(filename: &str) -> Option<&'static str> {
    registry::static_filename_type(filename)
}

/// Detect a MIME type from an extension string, with or without a leading dot.
pub fn mime_type_from_extension(extension: &str) -> Option<&'static str> {
    registry::static_extension_type(extension)
}

/// Parse and normalize a declared media type with Marcel's strict grammar.
/// Returns `None` when the value is invalid or longer than 8192 bytes.
pub fn normalize_declared(raw: &str) -> Option<String> {
    parse_media_type(raw)
}

/// Detect a MIME type from content, filename, declared type and fallback.
pub fn mime_type(filename: &str, content: Option<&[u8]>, declared: Option<&str>) -> String {
    MimeType::detect(content, Some(filename), None, declared)
}

/// Detect a MIME type using any combination of content, name, extension and
/// declared type, mirroring `Marcel::MimeType.for`.
pub fn mime_type_for(
    content: Option<&[u8]>,
    name: Option<&str>,
    extension: Option<&str>,
    declared_type: Option<&str>,
) -> String {
    MimeType::detect(content, name, extension, declared_type)
}

/// Read a file and detect its MIME type from content, like passing a Pathname
/// to `Marcel::MimeType.for`.
pub fn mime_type_from_path(path: impl AsRef<Path>) -> io::Result<String> {
    let content = fs::read(path)?;
    Ok(mime_type_for(Some(&content), None, None, None))
}

/// Read all bytes from a reader and detect a MIME type.
pub fn mime_type_from_reader<R: Read>(
    mut reader: R,
    name: Option<&str>,
    declared_type: Option<&str>,
) -> io::Result<String> {
    let mut content = Vec::new();
    reader.read_to_end(&mut content)?;
    Ok(mime_type_for(Some(&content), name, None, declared_type))
}

/// Resolve an alias to its canonical type name (lowercasing as needed).
pub fn canonical_type(type_name: &str) -> String {
    Magic::canonical_type(type_name)
}

/// Check whether `child` is `parent` or one of its descendants.
pub fn magic_child(child: &str, parent: &str) -> bool {
    Magic::child(child, parent)
}

/// Return the extensions registered for a type.
pub fn extensions_for(type_name: &str) -> Vec<String> {
    Magic::new(type_name).extensions()
}

/// Add a custom type to the runtime registry.
pub fn magic_add(type_name: &str, spec: MagicSpec) -> Result<(), MarcelError> {
    Magic::add(type_name, spec)
}

/// Rename a canonical type and move its metadata and magic rules.
pub fn magic_canonicalize(type_name: &str, instead_of: &str) -> Result<(), MarcelError> {
    Magic::canonicalize(type_name, instead_of)
}

/// Remove a type from the runtime registry.
pub fn magic_remove(type_name: &str) {
    Magic::remove(type_name);
}

/// Extend a type, merging metadata like `Marcel::MimeType.extend`.
pub fn mime_type_extend(type_name: &str, spec: MagicSpec) -> Result<(), MarcelError> {
    MimeType::extend(type_name, spec)
}
