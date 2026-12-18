//! Runtime MIME registry, lookups and custom type registration.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::{OnceLock, RwLock};

use super::data::{self, Offset, Pattern, Rule};
use super::rules;

/// Errors from invalid MIME type registration operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarcelError {
    /// An alias names a type that is already registered.
    AliasAlreadyRegistered(String),
    /// The `instead_of` argument of canonicalize names an alias.
    NotCanonical(String),
}

impl fmt::Display for MarcelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MarcelError::AliasAlreadyRegistered(alias) => {
                write!(f, "{alias} is a registered type; use canonicalize instead")
            }
            MarcelError::NotCanonical(name) => write!(f, "{name} is an alias, not canonical"),
        }
    }
}

impl std::error::Error for MarcelError {}

/// Offset of a magic rule in the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MagicOffset {
    /// Match at one exact byte offset. Negative offsets count from the end.
    At(i64),
    /// Search a window starting at `start` and ending at `end` (inclusive).
    Range(i64, i64),
}

/// A magic rule pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MagicValue {
    /// Exact bytes, or bytes contained in the range window.
    Bytes(Vec<u8>),
    /// Built-in HTML magic from Marcel's definitions.
    Html,
    /// Built-in strict XHTML magic.
    Xhtml,
    /// Built-in bzip2 header regex.
    Bzip2,
    /// Built-in Java hprof binary header regex.
    Hprof,
    /// Built-in Java hprof text header regex.
    HprofText,
}

/// One magic rule, optionally with nested AND rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MagicRule {
    pub offset: MagicOffset,
    pub value: MagicValue,
    pub children: Vec<MagicRule>,
}

impl MagicRule {
    /// Match bytes at an exact offset.
    pub fn bytes(offset: i64, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            offset: MagicOffset::At(offset),
            value: MagicValue::Bytes(bytes.into()),
            children: Vec::new(),
        }
    }

    /// Match bytes anywhere in an inclusive offset range.
    pub fn range_bytes(start: i64, end: i64, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            offset: MagicOffset::Range(start, end),
            value: MagicValue::Bytes(bytes.into()),
            children: Vec::new(),
        }
    }

    /// Add nested rules that must all match too.
    pub fn with_children(mut self, children: Vec<MagicRule>) -> Self {
        self.children = children;
        self
    }
}

/// Options for [`Magic::add`] and [`super::MimeType::extend`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MagicSpec {
    pub extensions: Vec<String>,
    pub aliases: Vec<String>,
    pub parents: Vec<String>,
    pub magic: Option<Vec<MagicRule>>,
}

impl MagicSpec {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn extension(mut self, extension: impl Into<String>) -> Self {
        self.extensions.push(extension.into());
        self
    }

    pub fn extensions<I, S>(mut self, extensions: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.extensions
            .extend(extensions.into_iter().map(Into::into));
        self
    }

    pub fn alias(mut self, alias: impl Into<String>) -> Self {
        self.aliases.push(alias.into());
        self
    }

    pub fn aliases<I, S>(mut self, aliases: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.aliases.extend(aliases.into_iter().map(Into::into));
        self
    }

    pub fn parent(mut self, parent: impl Into<String>) -> Self {
        self.parents.push(parent.into());
        self
    }

    pub fn parents<I, S>(mut self, parents: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.parents.extend(parents.into_iter().map(Into::into));
        self
    }

    pub fn magic(mut self, rules: Vec<MagicRule>) -> Self {
        self.magic = Some(rules);
        self
    }
}

/// A MIME type value mirroring `Marcel::Magic`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Magic {
    pub type_name: String,
    pub mediatype: String,
    pub subtype: String,
}

impl fmt::Display for Magic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.type_name)
    }
}

impl Magic {
    pub fn new(type_name: impl Into<String>) -> Self {
        let type_name = type_name.into();
        let (mediatype, subtype) = match type_name.split_once('/') {
            Some((media, sub)) => (media.to_string(), sub.to_string()),
            None => (type_name.clone(), String::new()),
        };
        Self {
            type_name,
            mediatype,
            subtype,
        }
    }

    /// Resolve aliases and return a Magic value.
    pub fn by_type(type_name: &str) -> Option<Self> {
        Some(Self::new(with_registry(|registry| {
            registry.canonical(type_name)
        })))
    }

    /// Look up a MIME type by file extension (with or without a leading dot).
    pub fn by_extension(extension: &str) -> Option<Self> {
        with_registry(|registry| registry.lookup_extension(extension)).map(Self::new)
    }

    /// Look up a MIME type by file path or filename.
    pub fn by_path(path: &str) -> Option<Self> {
        let extension = path_extension(path)?;
        Self::by_extension(extension)
    }

    /// Detect the first matching type from content magic bytes.
    pub fn by_magic(content: &[u8]) -> Option<Self> {
        with_registry(|registry| registry.first_magic(content)).map(Self::new)
    }

    /// Return every matching type from content magic bytes, in rule order.
    pub fn all_by_magic(content: &[u8]) -> Vec<Self> {
        with_registry(|registry| registry.all_magic(content))
            .into_iter()
            .map(Self::new)
            .collect()
    }

    pub fn is_text(&self) -> bool {
        self.mediatype == "text" || self.child_of("text/plain")
    }

    pub fn is_image(&self) -> bool {
        self.mediatype == "image"
    }

    pub fn is_audio(&self) -> bool {
        self.mediatype == "audio"
    }

    pub fn is_video(&self) -> bool {
        self.mediatype == "video"
    }

    pub fn child_of(&self, parent: &str) -> bool {
        Self::child(&self.type_name, parent)
    }

    pub fn extensions(&self) -> Vec<String> {
        with_registry(|registry| registry.extensions_for(&self.type_name))
    }

    pub fn canonical(&self) -> Self {
        Self::by_type(&self.type_name).unwrap_or_else(|| self.clone())
    }

    pub fn comment(&self) -> Option<&str> {
        None
    }

    /// Resolve one alias step to the canonical type name.
    pub fn canonical_type(type_name: &str) -> String {
        with_registry(|registry| registry.canonical(type_name))
    }

    /// Check whether `child` is `parent` or a descendant of `parent`.
    pub fn child(child: &str, parent: &str) -> bool {
        with_registry(|registry| registry.child(child, parent))
    }

    /// Register or replace a MIME type.
    pub fn add(type_name: &str, spec: MagicSpec) -> Result<(), MarcelError> {
        with_registry_mut(|registry| registry.add(type_name, spec))
    }

    /// Rename a canonical type and move its metadata and magic rules.
    pub fn canonicalize(type_name: &str, instead_of: &str) -> Result<(), MarcelError> {
        with_registry_mut(|registry| registry.canonicalize(type_name, instead_of))
    }

    /// Remove a type, its extensions, magic rules, parents and aliases.
    pub fn remove(type_name: &str) {
        with_registry_mut(|registry| registry.remove(type_name));
    }

    /// Merge metadata into a type, resolving aliases like `MimeType.extend`.
    pub fn extend(type_name: &str, spec: MagicSpec) -> Result<(), MarcelError> {
        with_registry_mut(|registry| registry.extend(type_name, spec))
    }

    /// Look up the XML root table entry for a namespace and local name.
    pub(crate) fn root_xml(namespace: Option<&str>, local_name: &str) -> Option<&'static str> {
        data::ROOT_XML
            .binary_search_by(|&(namespace_entry, name_entry, _)| {
                compare_option_namespace(namespace_entry, namespace)
                    .then_with(|| name_entry.cmp(local_name))
            })
            .ok()
            .map(|index| data::ROOT_XML[index].2)
    }

    /// Canonical type name after applying runtime alias rules to a static value.
    pub(crate) fn canonicalize_static(type_name: &'static str) -> String {
        with_registry(|registry| registry.canonical(type_name))
    }
}

fn compare_option_namespace(left: Option<&str>, right: Option<&str>) -> Ordering {
    left.unwrap_or("").cmp(right.unwrap_or(""))
}

/// Legacy static magic lookup returning a static canonical type name.
pub(crate) fn static_magic_type(content: &[u8]) -> Option<&'static str> {
    let entry = rules::static_first_magic(content)?;
    Some(static_canonical(entry))
}

fn static_canonical(type_name: &'static str) -> &'static str {
    data::TYPE_ALIASES
        .binary_search_by(|&(alias, _)| alias.cmp(type_name))
        .map(|index| data::TYPE_ALIASES[index].1)
        .unwrap_or(type_name)
}

/// Legacy static filename extension lookup returning a static type name.
pub(crate) fn static_filename_type(filename: &str) -> Option<&'static str> {
    let extension = path_extension(filename)?.to_lowercase();
    let type_name = lookup_extension_table(extension.strip_prefix('.').unwrap_or(&extension))?;
    Some(static_canonical(type_name))
}

/// Legacy static extension detection helper used by `mime_type_from_extension`.
pub(crate) fn static_extension_type(extension: &str) -> Option<&'static str> {
    let normalized = extension.to_lowercase();
    let extension = normalized.strip_prefix('.').unwrap_or(&normalized);
    let type_name = lookup_extension_table(extension)?;
    Some(static_canonical(type_name))
}

fn lookup_extension_table(extension: &str) -> Option<&'static str> {
    data::EXTENSIONS
        .binary_search_by(|&(key, _)| key.cmp(extension))
        .ok()
        .map(|index| data::EXTENSIONS[index].1)
}

/// Extract the Ruby `File.extname`-style extension without its leading dot.
///
/// Mirrors the Windows Ruby path scanner: `/` and `\\` separate directories,
/// `:` ends an NTFS alternate-data-stream suffix, trailing dots/spaces are
/// truncated, and trailing directory separators do not hide an earlier dot.
/// Returns `None` for hidden files with no extension, trailing-dot names and
/// paths with NUL bytes.
pub(crate) fn path_extension(path: &str) -> Option<&str> {
    if path.contains('\0') {
        return None;
    }
    fn is_dir_sep(byte: u8) -> bool {
        byte == b'/' || byte == b'\\'
    }
    let bytes = path.as_bytes();
    let mut trimmed_end = bytes.len();
    while trimmed_end > 0 && is_dir_sep(bytes[trimmed_end - 1]) {
        trimmed_end -= 1;
    }
    let basename_start = (0..trimmed_end)
        .rev()
        .find(|&index| is_dir_sep(bytes[index]))
        .map_or(0, |index| index + 1);
    let name = &bytes[basename_start..];
    let mut p = 0usize;
    while p < name.len() && name[p] == b'.' {
        p += 1;
    }
    let mut ext_start: Option<usize> = None;
    while p < name.len() {
        let byte = name[p];
        if byte == b'.' || byte == b' ' {
            let last = p;
            p += 1;
            let mut dot = last;
            while p < name.len() && (name[p] == b'.' || name[p] == b' ') {
                if name[p] == b'.' {
                    dot = p;
                }
                p += 1;
            }
            if p >= name.len() || name[p] == b':' {
                p = last;
                break;
            }
            if name[last] == b'.' || dot > last {
                ext_start = Some(dot);
            }
            continue;
        }
        if byte == b':' || is_dir_sep(byte) {
            break;
        }
        p += 1;
    }
    let dot = ext_start?;
    if dot == 0 || dot + 1 == p {
        return None;
    }
    Some(&path[basename_start + dot + 1..basename_start + p])
}

struct StoredMagic {
    type_name: String,
    rules: Vec<MagicRule>,
}

pub(crate) struct Registry {
    extensions: HashMap<String, String>,
    type_exts: HashMap<String, Vec<String>>,
    aliases: HashMap<String, String>,
    parents: HashMap<String, Vec<String>>,
    magic: Vec<StoredMagic>,
}

impl Registry {
    fn load() -> Self {
        let mut extensions = HashMap::with_capacity(data::EXTENSIONS.len());
        for (key, value) in data::EXTENSIONS {
            extensions.insert((*key).to_string(), (*value).to_string());
        }
        let mut type_exts = HashMap::with_capacity(data::TYPE_EXTS.len());
        for (type_name, values) in data::TYPE_EXTS {
            type_exts.insert(
                (*type_name).to_string(),
                values.iter().map(|value| (*value).to_string()).collect(),
            );
        }
        let mut aliases = HashMap::with_capacity(data::TYPE_ALIASES.len());
        for (alias, canonical) in data::TYPE_ALIASES {
            aliases.insert((*alias).to_string(), (*canonical).to_string());
        }
        let mut parents = HashMap::with_capacity(data::TYPE_PARENTS.len());
        for (type_name, values) in data::TYPE_PARENTS {
            parents.insert(
                (*type_name).to_string(),
                values.iter().map(|value| (*value).to_string()).collect(),
            );
        }
        let magic = data::MAGIC
            .iter()
            .filter(|entry| !entry.rules.is_empty())
            .map(|entry| StoredMagic {
                type_name: entry.type_name.to_string(),
                rules: convert_static_rules(entry.rules),
            })
            .collect();
        Self {
            extensions,
            type_exts,
            aliases,
            parents,
            magic,
        }
    }

    fn canonical(&self, type_name: &str) -> String {
        // Upstream only calls String#downcase when ASCII A-Z is present.
        let lowered = if type_name.bytes().any(|byte| byte.is_ascii_uppercase()) {
            type_name.to_lowercase()
        } else {
            type_name.to_string()
        };
        self.aliases.get(&lowered).cloned().unwrap_or(lowered)
    }

    fn lookup_extension(&self, extension: &str) -> Option<String> {
        let lowered = lowercase(extension);
        let extension = lowered.strip_prefix('.').unwrap_or(&lowered);
        self.extensions.get(extension).cloned()
    }

    fn first_magic(&self, content: &[u8]) -> Option<String> {
        self.magic
            .iter()
            .find(|entry| rules::entries_match_owned(content, &entry.rules))
            .map(|entry| entry.type_name.clone())
    }

    fn all_magic(&self, content: &[u8]) -> Vec<String> {
        self.magic
            .iter()
            .filter(|entry| rules::entries_match_owned(content, &entry.rules))
            .map(|entry| entry.type_name.clone())
            .collect()
    }

    fn extensions_for(&self, type_name: &str) -> Vec<String> {
        self.type_exts.get(type_name).cloned().unwrap_or_default()
    }

    fn child(&self, child: &str, parent: &str) -> bool {
        let parent = self.canonical(parent);
        let mut pending = vec![child.to_string()];
        let mut visited = HashSet::new();
        while let Some(type_name) = pending.pop() {
            let type_name = self.canonical(&type_name);
            if type_name == parent {
                return true;
            }
            if !visited.insert(type_name.clone()) {
                continue;
            }
            if let Some(parents) = self.parents.get(&type_name) {
                pending.extend(parents.iter().cloned());
            }
        }
        false
    }

    fn is_registered(&self, type_name: &str) -> bool {
        self.type_exts.contains_key(type_name)
            || self.parents.contains_key(type_name)
            || self.magic.iter().any(|entry| entry.type_name == type_name)
    }

    fn add(&mut self, type_name: &str, spec: MagicSpec) -> Result<(), MarcelError> {
        let type_name = lowercase(type_name);
        let aliases: Vec<String> = spec
            .aliases
            .into_iter()
            .map(|alias| lowercase(&alias))
            .filter(|alias| alias != &type_name)
            .collect();
        for alias in &aliases {
            if self.is_registered(alias) {
                return Err(MarcelError::AliasAlreadyRegistered(alias.clone()));
            }
        }
        let extensions: Vec<String> = spec
            .extensions
            .into_iter()
            .map(|extension| extension.to_lowercase())
            .collect();
        self.type_exts.insert(type_name.clone(), extensions.clone());
        for extension in extensions {
            self.extensions.insert(extension, type_name.clone());
        }
        self.aliases.remove(&type_name);
        for alias in aliases {
            self.aliases.insert(alias, type_name.clone());
        }
        if !spec.parents.is_empty() {
            self.parents.insert(type_name.clone(), spec.parents.clone());
        }
        if let Some(rules) = spec.magic {
            self.magic.insert(0, StoredMagic { type_name, rules });
        }
        Ok(())
    }

    fn extend(&mut self, type_name: &str, spec: MagicSpec) -> Result<(), MarcelError> {
        let mut type_name = lowercase(type_name);
        if let Some(canonical) = self.aliases.get(&type_name) {
            type_name = canonical.clone();
        }
        let mut extensions: Vec<String> = spec
            .extensions
            .into_iter()
            .map(|extension| lowercase(&extension))
            .collect();
        if let Some(existing) = self.type_exts.get(&type_name) {
            for extension in existing {
                if !extensions.contains(extension) {
                    extensions.push(extension.clone());
                }
            }
        }
        let mut aliases: Vec<String> = spec
            .aliases
            .into_iter()
            .map(|alias| lowercase(&alias))
            .collect();
        for (alias, canonical) in &self.aliases {
            if canonical == &type_name && !aliases.contains(alias) {
                aliases.push(alias.clone());
            }
        }
        let mut parents = spec.parents;
        if let Some(existing) = self.parents.get(&type_name) {
            for parent in existing {
                if !parents.contains(parent) {
                    parents.push(parent.clone());
                }
            }
        }
        self.add(
            &type_name,
            MagicSpec {
                extensions,
                aliases,
                parents,
                magic: spec.magic,
            },
        )
    }

    fn canonicalize(&mut self, type_name: &str, instead_of: &str) -> Result<(), MarcelError> {
        let type_name = lowercase(type_name);
        let instead_of = lowercase(instead_of);
        if self.aliases.contains_key(&instead_of) {
            return Err(MarcelError::NotCanonical(instead_of));
        }
        self.remove(&type_name);
        for value in self.extensions.values_mut() {
            if *value == instead_of {
                *value = type_name.clone();
            }
        }
        if let Some(extensions) = self.type_exts.remove(&instead_of) {
            self.type_exts.insert(type_name.clone(), extensions);
        }
        for value in self.aliases.values_mut() {
            if *value == instead_of {
                *value = type_name.clone();
            }
        }
        if let Some(parents) = self.parents.remove(&instead_of) {
            self.parents.insert(type_name.clone(), parents);
        }
        for entry in &mut self.magic {
            if entry.type_name == instead_of {
                entry.type_name = type_name.clone();
            }
        }
        self.aliases.insert(instead_of, type_name);
        Ok(())
    }

    fn remove(&mut self, type_name: &str) {
        let type_name = lowercase(type_name);
        self.extensions.retain(|_, value| value != &type_name);
        self.magic.retain(|entry| entry.type_name != type_name);
        self.type_exts.remove(&type_name);
        self.parents.remove(&type_name);
        self.aliases
            .retain(|alias, canonical| alias != &type_name && canonical != &type_name);
    }
}

fn lowercase(value: &str) -> String {
    value.to_lowercase()
}

fn convert_static_rules(rules: &[Rule]) -> Vec<MagicRule> {
    rules
        .iter()
        .filter_map(|rule| {
            let value = match &rule.pattern {
                Pattern::Bytes(bytes) => MagicValue::Bytes(bytes.to_vec()),
                Pattern::Html => MagicValue::Html,
                Pattern::Xhtml => MagicValue::Xhtml,
                Pattern::Bzip2 => MagicValue::Bzip2,
                Pattern::Hprof => MagicValue::Hprof,
                Pattern::HprofText => MagicValue::HprofText,
                Pattern::Never => return None,
            };
            Some(MagicRule {
                offset: match rule.offset {
                    Offset::At(offset) => MagicOffset::At(offset as i64),
                    Offset::Range(start, end) => MagicOffset::Range(start as i64, end as i64),
                },
                value,
                children: convert_static_rules(rule.children),
            })
        })
        .collect()
}

fn registry() -> &'static RwLock<Registry> {
    static REGISTRY: OnceLock<RwLock<Registry>> = OnceLock::new();
    REGISTRY.get_or_init(|| RwLock::new(Registry::load()))
}

fn with_registry<T>(f: impl FnOnce(&Registry) -> T) -> T {
    let guard = registry().read().unwrap_or_else(|error| error.into_inner());
    f(&guard)
}

fn with_registry_mut<T>(f: impl FnOnce(&mut Registry) -> T) -> T {
    let mut guard = registry()
        .write()
        .unwrap_or_else(|error| error.into_inner());
    f(&mut guard)
}

/// Reset the registry to the generated tables. Intended for tests and hosts
/// that need deterministic state between runs.
pub fn reset_registry() {
    with_registry_mut(|registry| *registry = Registry::load());
}
