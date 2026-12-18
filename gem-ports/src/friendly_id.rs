//! Clean-room Rust port of the FriendlyId slugging gem.
//!
//! The module keeps the pure behaviour of FriendlyId: transliteration and
//! parameterization, candidate selection, reserved words, numeric conflicts,
//! UUID and sequential conflict resolution, scoped slugs, slug history,
//! localized slugs and friendly finders. Active Record is replaced by an
//! in-memory [`FriendlyIdStore`] plus small, reusable value types.
//!
//! [`parameterize`] and [`unique_slug`] keep the earlier compact API. The
//! default FriendlyId behaviour uses [`parameterize_rails`] or
//! [`FriendlyIdConfig::normalize_friendly_id`].

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::hash::{BuildHasher, Hasher, RandomState};

/// Default separator between a slug and its suffix.
pub const DEFAULT_SEPARATOR: &str = "-";
/// Default slug column name.
pub const DEFAULT_SLUG_COLUMN: &str = "slug";

/// Active Support / I18n default Latin approximations, sorted by code point.
const TRANSLITERATIONS: &[(char, &str)] = &[
    ('À', "A"),
    ('Á', "A"),
    ('Â', "A"),
    ('Ã', "A"),
    ('Ä', "A"),
    ('Å', "A"),
    ('Æ', "AE"),
    ('Ç', "C"),
    ('È', "E"),
    ('É', "E"),
    ('Ê', "E"),
    ('Ë', "E"),
    ('Ì', "I"),
    ('Í', "I"),
    ('Î', "I"),
    ('Ï', "I"),
    ('Ð', "D"),
    ('Ñ', "N"),
    ('Ò', "O"),
    ('Ó', "O"),
    ('Ô', "O"),
    ('Õ', "O"),
    ('Ö', "O"),
    ('×', "x"),
    ('Ø', "O"),
    ('Ù', "U"),
    ('Ú', "U"),
    ('Û', "U"),
    ('Ü', "U"),
    ('Ý', "Y"),
    ('Þ', "Th"),
    ('ß', "ss"),
    ('à', "a"),
    ('á', "a"),
    ('â', "a"),
    ('ã', "a"),
    ('ä', "a"),
    ('å', "a"),
    ('æ', "ae"),
    ('ç', "c"),
    ('è', "e"),
    ('é', "e"),
    ('ê', "e"),
    ('ë', "e"),
    ('ì', "i"),
    ('í', "i"),
    ('î', "i"),
    ('ï', "i"),
    ('ð', "d"),
    ('ñ', "n"),
    ('ò', "o"),
    ('ó', "o"),
    ('ô', "o"),
    ('õ', "o"),
    ('ö', "o"),
    ('ø', "o"),
    ('ù', "u"),
    ('ú', "u"),
    ('û', "u"),
    ('ü', "u"),
    ('ý', "y"),
    ('þ', "th"),
    ('ÿ', "y"),
    ('Ā', "A"),
    ('ā', "a"),
    ('Ă', "A"),
    ('ă', "a"),
    ('Ą', "A"),
    ('ą', "a"),
    ('Ć', "C"),
    ('ć', "c"),
    ('Ĉ', "C"),
    ('ĉ', "c"),
    ('Ċ', "C"),
    ('ċ', "c"),
    ('Č', "C"),
    ('č', "c"),
    ('Ď', "D"),
    ('ď', "d"),
    ('Đ', "D"),
    ('đ', "d"),
    ('Ē', "E"),
    ('ē', "e"),
    ('Ĕ', "E"),
    ('ĕ', "e"),
    ('Ė', "E"),
    ('ė', "e"),
    ('Ę', "E"),
    ('ę', "e"),
    ('Ě', "E"),
    ('ě', "e"),
    ('Ĝ', "G"),
    ('ĝ', "g"),
    ('Ğ', "G"),
    ('ğ', "g"),
    ('Ġ', "G"),
    ('ġ', "g"),
    ('Ģ', "G"),
    ('ģ', "g"),
    ('Ĥ', "H"),
    ('ĥ', "h"),
    ('Ħ', "H"),
    ('ħ', "h"),
    ('Ĩ', "I"),
    ('ĩ', "i"),
    ('Ī', "I"),
    ('ī', "i"),
    ('Ĭ', "I"),
    ('ĭ', "i"),
    ('Į', "I"),
    ('į', "i"),
    ('İ', "I"),
    ('ı', "i"),
    ('Ĳ', "IJ"),
    ('ĳ', "ij"),
    ('Ĵ', "J"),
    ('ĵ', "j"),
    ('Ķ', "K"),
    ('ķ', "k"),
    ('ĸ', "k"),
    ('Ĺ', "L"),
    ('ĺ', "l"),
    ('Ļ', "L"),
    ('ļ', "l"),
    ('Ľ', "L"),
    ('ľ', "l"),
    ('Ŀ', "L"),
    ('ŀ', "l"),
    ('Ł', "L"),
    ('ł', "l"),
    ('Ń', "N"),
    ('ń', "n"),
    ('Ņ', "N"),
    ('ņ', "n"),
    ('Ň', "N"),
    ('ň', "n"),
    ('ŉ', "'n"),
    ('Ŋ', "NG"),
    ('ŋ', "ng"),
    ('Ō', "O"),
    ('ō', "o"),
    ('Ŏ', "O"),
    ('ŏ', "o"),
    ('Ő', "O"),
    ('ő', "o"),
    ('Œ', "OE"),
    ('œ', "oe"),
    ('Ŕ', "R"),
    ('ŕ', "r"),
    ('Ŗ', "R"),
    ('ŗ', "r"),
    ('Ř', "R"),
    ('ř', "r"),
    ('Ś', "S"),
    ('ś', "s"),
    ('Ŝ', "S"),
    ('ŝ', "s"),
    ('Ş', "S"),
    ('ş', "s"),
    ('Š', "S"),
    ('š', "s"),
    ('Ţ', "T"),
    ('ţ', "t"),
    ('Ť', "T"),
    ('ť', "t"),
    ('Ŧ', "T"),
    ('ŧ', "t"),
    ('Ũ', "U"),
    ('ũ', "u"),
    ('Ū', "U"),
    ('ū', "u"),
    ('Ŭ', "U"),
    ('ŭ', "u"),
    ('Ů', "U"),
    ('ů', "u"),
    ('Ű', "U"),
    ('ű', "u"),
    ('Ų', "U"),
    ('ų', "u"),
    ('Ŵ', "W"),
    ('ŵ', "w"),
    ('Ŷ', "Y"),
    ('ŷ', "y"),
    ('Ÿ', "Y"),
    ('Ź', "Z"),
    ('ź', "z"),
    ('Ż', "Z"),
    ('ż', "z"),
    ('Ž', "Z"),
    ('ž', "z"),
    ('Ǫ', "O"),
    ('ǫ', "o"),
    ('Ǭ', "O"),
    ('ǭ', "o"),
    ('ẞ', "SS"),
];

fn lookup_transliteration(ch: char) -> Option<&'static str> {
    TRANSLITERATIONS
        .binary_search_by_key(&ch, |&(from, _)| from)
        .ok()
        .map(|index| TRANSLITERATIONS[index].1)
}

/// Replace Latin approximations using the I18n default table.
///
/// Characters outside the table become `replacement`, as in Active Support's
/// `transliterate`. ASCII characters are copied unchanged.
pub fn transliterate(input: &str, replacement: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_was_letter = false;
    for ch in input.chars() {
        if ch.is_ascii() {
            out.push(ch);
            last_was_letter = ch.is_ascii_alphabetic();
        } else if matches!(ch, '\u{0300}'..='\u{036F}') && last_was_letter {
            // Combining diacritics attach to the preceding base letter.
            continue;
        } else if let Some(mapped) = lookup_transliteration(ch) {
            out.push_str(mapped);
            last_was_letter = mapped.chars().any(|c| c.is_alphabetic());
        } else {
            out.push_str(replacement);
            last_was_letter = false;
        }
    }
    out
}

/// Options for Active Support-compatible parameterization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParameterizeOptions<'a> {
    pub separator: &'a str,
    pub preserve_case: bool,
    pub max_length: Option<usize>,
}

impl Default for ParameterizeOptions<'_> {
    fn default() -> Self {
        Self {
            separator: DEFAULT_SEPARATOR,
            preserve_case: false,
            max_length: None,
        }
    }
}

fn trim_separator(out: String, separator: &str) -> String {
    let trimmed = out.strip_prefix(separator).unwrap_or(&out);
    let trimmed = trimmed.strip_suffix(separator).unwrap_or(trimmed);
    trimmed.to_string()
}

fn squeeze_separator(input: &str, separator: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(position) = rest.find(separator) {
        out.push_str(&rest[..position]);
        out.push_str(separator);
        rest = &rest[position + separator.len()..];
        while rest.starts_with(separator) {
            rest = &rest[separator.len()..];
        }
    }
    out.push_str(rest);
    trim_separator(out, separator)
}

/// Active Support builds its multi-character separator regex by appending
/// `{2,}` to `Regexp.escape(separator)`. The quantifier therefore applies only
/// to the last separator character, so collapse `prefix + last{2,}` runs.
fn collapse_multi_separator(input: &str, separator: &str) -> String {
    let mut chars = separator.chars();
    let last = chars.next_back().expect("separator is not empty");
    let prefix: String = chars.collect();
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while !rest.is_empty() {
        if let Some(after_prefix) = rest.strip_prefix(prefix.as_str()) {
            let mut after = after_prefix;
            let mut count = 0usize;
            while let Some(next) = after.strip_prefix(last) {
                after = next;
                count += 1;
            }
            if count >= 2 {
                out.push_str(separator);
                rest = after;
                continue;
            }
        }
        let ch = rest.chars().next().expect("rest is not empty");
        out.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    trim_separator(out, separator)
}

fn truncate_chars(input: &str, limit: usize) -> String {
    input.chars().take(limit).collect()
}

/// Convert text to a slug with Active Support's `parameterize` rules.
///
/// Unlike the legacy [`parameterize`], this keeps underscores and dashes
/// unless they are the chosen separator. Separator runs collapse and leading
/// or trailing separators are removed. `max_length` counts characters.
pub fn parameterize_rails(input: &str, options: &ParameterizeOptions<'_>) -> String {
    let transliterated = transliterate(input, "?");
    let mut replaced = String::with_capacity(transliterated.len());
    let mut in_invalid_run = false;
    for ch in transliterated.chars() {
        let kept = ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_');
        if kept {
            replaced.push(ch);
            in_invalid_run = false;
        } else if !in_invalid_run {
            replaced.push_str(options.separator);
            in_invalid_run = true;
        }
    }
    let mut out = if options.separator.is_empty() {
        replaced
    } else if options.separator.chars().count() == 1 {
        squeeze_separator(&replaced, options.separator)
    } else {
        collapse_multi_separator(&replaced, options.separator)
    };
    if !options.preserve_case {
        out.make_ascii_lowercase();
    }
    if let Some(limit) = options.max_length {
        out = truncate_chars(&out, limit);
    }
    out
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

fn push_legacy_mapping(out: &mut String, pending_dash: &mut bool, mapped: &str) {
    for ch in mapped.chars() {
        push_alnum(out, pending_dash, ch);
    }
}

/// Convert a title into a lowercase ASCII URL slug.
///
/// Runs of non-alphanumeric characters become one dash. Dashes at the start
/// and end are removed, and an input with no usable characters returns an
/// empty string. This keeps the earlier compact FriendlyId API; use
/// [`parameterize_rails`] for Active Support's underscore and separator rules.
pub fn parameterize(input: &str) -> String {
    let mut out = String::new();
    let mut pending_dash = false;
    for ch in input.chars() {
        if ch.is_ascii() {
            if ch.is_ascii_alphanumeric() {
                push_alnum(&mut out, &mut pending_dash, ch);
            } else {
                pending_dash = !out.is_empty();
            }
            continue;
        }
        if let Some(mapped) = lookup_transliteration(ch) {
            push_legacy_mapping(&mut out, &mut pending_dash, mapped);
            continue;
        }
        let lower: String = ch.to_lowercase().collect();
        if let Some(mapped) = lower.chars().next().and_then(lookup_transliteration) {
            push_legacy_mapping(&mut out, &mut pending_dash, mapped);
        } else {
            pending_dash = !out.is_empty();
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

/// The optional FriendlyId add-on modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Module {
    Slugged,
    History,
    Scoped,
    Reserved,
    Finders,
    SimpleI18n,
    SequentiallySlugged,
}

/// Whether route helpers prefer the slug or the numeric id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Routes {
    Friendly,
    Default,
}

/// FriendlyId configuration for one model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendlyIdConfig {
    pub base: Option<String>,
    pub use_slugged: bool,
    pub use_history: bool,
    pub use_scoped: bool,
    pub use_reserved: bool,
    pub use_finders: bool,
    pub use_simple_i18n: bool,
    pub use_sequentially_slugged: bool,
    pub slug_column: String,
    pub slug_limit: Option<usize>,
    pub sequence_separator: String,
    pub reserved_words: Vec<String>,
    pub treat_reserved_as_conflict: bool,
    pub treat_numeric_as_conflict: bool,
    pub scope: Vec<String>,
    pub belongs_to: BTreeMap<String, String>,
    pub routes: Routes,
    pub history_destroy: bool,
    pub locale: String,
}

impl Default for FriendlyIdConfig {
    fn default() -> Self {
        Self {
            base: None,
            use_slugged: false,
            use_history: false,
            use_scoped: false,
            use_reserved: true,
            use_finders: false,
            use_simple_i18n: false,
            use_sequentially_slugged: false,
            slug_column: DEFAULT_SLUG_COLUMN.to_string(),
            slug_limit: None,
            sequence_separator: DEFAULT_SEPARATOR.to_string(),
            reserved_words: Vec::new(),
            treat_reserved_as_conflict: false,
            treat_numeric_as_conflict: false,
            scope: Vec::new(),
            belongs_to: BTreeMap::new(),
            routes: Routes::Friendly,
            history_destroy: true,
            locale: "en".to_string(),
        }
    }
}

impl FriendlyIdConfig {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start with slug generation and a base field enabled.
    pub fn slugged(base: impl Into<String>) -> Self {
        Self::new().base(base).use_module(Module::Slugged)
    }

    pub fn base(mut self, base: impl Into<String>) -> Self {
        self.base = Some(base.into());
        self
    }

    pub fn slug_column(mut self, column: impl Into<String>) -> Self {
        self.slug_column = column.into();
        self
    }

    pub fn slug_limit(mut self, limit: usize) -> Self {
        self.slug_limit = Some(limit);
        self
    }

    pub fn sequence_separator(mut self, separator: impl Into<String>) -> Self {
        self.sequence_separator = separator.into();
        self
    }

    pub fn reserved_words<I, S>(mut self, words: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.use_reserved = true;
        self.reserved_words = words.into_iter().map(Into::into).collect();
        self
    }

    pub fn treat_reserved_as_conflict(mut self, enabled: bool) -> Self {
        self.treat_reserved_as_conflict = enabled;
        self
    }

    pub fn treat_numeric_as_conflict(mut self, enabled: bool) -> Self {
        self.treat_numeric_as_conflict = enabled;
        self
    }

    pub fn scope<I, S>(mut self, columns: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.enable_module(Module::Scoped);
        self.scope = columns.into_iter().map(Into::into).collect();
        self
    }

    pub fn belongs_to(mut self, relation: impl Into<String>, column: impl Into<String>) -> Self {
        self.belongs_to.insert(relation.into(), column.into());
        self
    }

    pub fn routes(mut self, routes: Routes) -> Self {
        self.routes = routes;
        self
    }

    pub fn history_destroy(mut self, destroy: bool) -> Self {
        self.history_destroy = destroy;
        self
    }

    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = locale.into();
        self
    }

    pub fn use_module(mut self, module: Module) -> Self {
        self.enable_module(module);
        self
    }

    pub fn use_modules(mut self, modules: &[Module]) -> Self {
        for module in modules {
            self.enable_module(*module);
        }
        self
    }

    pub fn enable_module(&mut self, module: Module) {
        match module {
            Module::Slugged => self.use_slugged = true,
            Module::History => {
                self.use_history = true;
                self.use_slugged = true;
            }
            Module::Scoped => {
                self.use_scoped = true;
                self.use_slugged = true;
            }
            Module::Reserved => self.use_reserved = true,
            Module::Finders => self.use_finders = true,
            Module::SimpleI18n => {
                self.use_simple_i18n = true;
                self.use_slugged = true;
            }
            Module::SequentiallySlugged => {
                self.use_sequentially_slugged = true;
                self.use_slugged = true;
            }
        }
    }

    pub fn conflict_mode(&self) -> ConflictMode {
        if self.use_sequentially_slugged {
            ConflictMode::Sequential
        } else {
            ConflictMode::Uuid
        }
    }

    /// The scope columns, resolving configured `belongs_to` relations.
    pub fn scope_columns(&self) -> Vec<String> {
        self.scope
            .iter()
            .map(|name| {
                self.belongs_to
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| name.clone())
            })
            .collect()
    }

    /// The friendly id column for the configured locale.
    pub fn query_field(&self) -> String {
        self.query_field_for_locale(&self.locale)
    }

    /// The friendly id column for a locale (`slug_es`, `slug_fr_ca`, ...).
    pub fn query_field_for_locale(&self, locale: &str) -> String {
        if self.use_simple_i18n {
            format!("{}_{}", self.slug_column, locale_key(locale))
        } else {
            self.slug_column.clone()
        }
    }

    /// Normalize a value into the default slug text (with `slug_limit`).
    pub fn normalize_friendly_id(&self, value: &str) -> String {
        let mut slug = parameterize_rails(value, &ParameterizeOptions::default());
        if let Some(limit) = self.slug_limit {
            slug = truncate_chars(&slug, limit);
        }
        slug
    }

    /// Default `should_generate_new_friendly_id?`: a missing slug and a
    /// non-nil base value.
    pub fn should_generate_new_friendly_id(
        &self,
        current_slug: Option<&str>,
        base: Option<&str>,
    ) -> bool {
        current_slug.is_none() && base.is_some()
    }
}

/// Free-function form of [`FriendlyIdConfig::normalize_friendly_id`].
pub fn normalize_friendly_id(config: &FriendlyIdConfig, value: &str) -> String {
    config.normalize_friendly_id(value)
}

/// Free-function alias for [`candidate_slugs`].
pub fn slug_candidates<C: SlugContext + ?Sized>(
    context: &C,
    candidates: &[Candidate],
    config: &FriendlyIdConfig,
) -> Result<Vec<String>, FriendlyIdError> {
    candidate_slugs(context, candidates, config)
}

/// Conflict resolution mode used by [`FriendlyIdStore`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictMode {
    Uuid,
    Sequential,
}

/// Normalize a locale to the suffix used in slug columns.
pub fn locale_key(locale: &str) -> String {
    locale.to_lowercase().replace('-', "_")
}

/// Serialize scoped columns in FriendlyId's sorted `column:value,column:value`
/// form.
pub fn serialize_scope(scope: &Scope) -> String {
    scope
        .iter()
        .map(|(column, value)| format!("{column}:{value}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// Slug scope values, keyed by scope column.
pub type Scope = BTreeMap<String, String>;

/// Build a [`Scope`] from string pairs.
pub fn scope_from<const N: usize>(pairs: [(&str, &str); N]) -> Scope {
    pairs
        .into_iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

fn record_matches_scope(record: &SlugRecord, scope: Option<&Scope>) -> bool {
    scope.is_none_or(|wanted| {
        wanted
            .iter()
            .all(|(key, value)| record.scope.get(key) == Some(value))
    })
}

/// Errors from slug generation or a friendly finder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FriendlyIdError {
    RecordNotFound { id: String },
    ReservedSlug(String),
    MissingField(String),
    DuplicateSlug(String),
}

impl fmt::Display for FriendlyIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FriendlyIdError::RecordNotFound { id } => {
                write!(f, "can't find record with friendly id: {id:?}")
            }
            FriendlyIdError::ReservedSlug(slug) => {
                write!(f, "friendly id is reserved: {slug:?}")
            }
            FriendlyIdError::MissingField(name) => {
                write!(f, "undefined method or field: {name:?}")
            }
            FriendlyIdError::DuplicateSlug(slug) => {
                write!(f, "slug is already in use: {slug:?}")
            }
        }
    }
}

impl std::error::Error for FriendlyIdError {}

fn purely_numeric_slug(slug: &str) -> bool {
    !slug.is_empty() && slug.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_reserved(config: &FriendlyIdConfig, slug: &str) -> bool {
    config.use_reserved && config.reserved_words.iter().any(|word| word == slug)
}

fn filter_reserved_candidates(config: &FriendlyIdConfig, candidates: &mut Vec<String>) {
    if !config.use_reserved || config.reserved_words.is_empty() || candidates.is_empty() {
        return;
    }
    if candidates.iter().all(|slug| is_reserved(config, slug)) {
        return;
    }
    candidates.retain(|slug| !is_reserved(config, slug));
}

/// Checks whether a candidate slug is free.
pub struct SlugGenerator<'a> {
    config: &'a FriendlyIdConfig,
}

impl<'a> SlugGenerator<'a> {
    pub fn new(config: &'a FriendlyIdConfig) -> Self {
        Self { config }
    }

    /// A slug is available when it is not a configured conflict and is not in
    /// `taken`.
    pub fn available(&self, slug: &str, taken: &[String]) -> bool {
        if self.config.treat_reserved_as_conflict
            && self.config.use_reserved
            && is_reserved(self.config, slug)
        {
            return false;
        }
        if self.config.treat_numeric_as_conflict && purely_numeric_slug(slug) {
            return false;
        }
        !taken
            .iter()
            .any(|existing| existing.to_lowercase() == slug.to_lowercase())
    }

    /// Return the first available candidate.
    pub fn generate(&self, candidates: &[String], taken: &[String]) -> Option<String> {
        candidates
            .iter()
            .find(|candidate| self.available(candidate, taken))
            .cloned()
    }
}

/// Input to candidate evaluation.
pub trait SlugContext {
    fn friendly_field(&self, name: &str) -> Option<String>;
}

impl<F> SlugContext for F
where
    F: Fn(&str) -> Option<String>,
{
    fn friendly_field(&self, name: &str) -> Option<String> {
        self(name)
    }
}

impl SlugContext for BTreeMap<String, String> {
    fn friendly_field(&self, name: &str) -> Option<String> {
        self.get(name).cloned()
    }
}

impl SlugContext for HashMap<String, String> {
    fn friendly_field(&self, name: &str) -> Option<String> {
        self.get(name).cloned()
    }
}

/// A candidate for a slug, corresponding to a string/value, a model field, or
/// a group of candidates joined with spaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Candidate {
    Text(String),
    Field(String),
    Parts(Vec<Candidate>),
}

impl Candidate {
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    pub fn field(name: impl Into<String>) -> Self {
        Self::Field(name.into())
    }

    pub fn parts(parts: Vec<Candidate>) -> Self {
        Self::Parts(parts)
    }
}

impl From<&str> for Candidate {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

impl From<String> for Candidate {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

type FieldLookup<'a> = &'a dyn Fn(&str) -> Option<String>;
type Normalizer = Box<dyn Fn(&str) -> String>;

fn normalize_candidates_with<F>(
    raw_candidates: &[Candidate],
    config: &FriendlyIdConfig,
    context: Option<FieldLookup<'_>>,
    normalizer: F,
) -> Result<Vec<String>, FriendlyIdError>
where
    F: Fn(&str) -> String,
{
    let lookup = |name: &str| context.and_then(|lookup| lookup(name));
    let mut normalized = Vec::new();
    for candidate in raw_candidates {
        let raw = evaluate_candidate_with_lookup(candidate, &lookup)?;
        let slug = normalizer(&raw);
        if !slug.trim().is_empty() {
            normalized.push(slug);
        }
    }
    filter_reserved_candidates(config, &mut normalized);
    Ok(normalized)
}

fn evaluate_candidate_with_lookup(
    candidate: &Candidate,
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<String, FriendlyIdError> {
    match candidate {
        Candidate::Text(value) => Ok(value.clone()),
        Candidate::Field(name) => {
            lookup(name).ok_or_else(|| FriendlyIdError::MissingField(name.clone()))
        }
        Candidate::Parts(parts) => {
            let mut joined = String::new();
            for (index, part) in parts.iter().enumerate() {
                if index > 0 {
                    joined.push(' ');
                }
                joined.push_str(&evaluate_candidate_with_lookup(part, lookup)?);
            }
            Ok(joined)
        }
    }
}

/// Evaluate and normalize FriendlyId candidates.
///
/// Reserved candidates are removed when another candidate exists; when every
/// candidate is reserved, they are all kept so validation can reject them.
pub fn candidate_slugs<C: SlugContext + ?Sized>(
    context: &C,
    candidates: &[Candidate],
    config: &FriendlyIdConfig,
) -> Result<Vec<String>, FriendlyIdError> {
    let lookup = |name: &str| context.friendly_field(name);
    normalize_candidates_with(candidates, config, Some(&lookup), |value| {
        config.normalize_friendly_id(value)
    })
}

/// Turn one base value into normalized candidates (blank values are removed).
pub fn candidates_from_value(config: &FriendlyIdConfig, value: &str) -> Vec<String> {
    let slug = config.normalize_friendly_id(value);
    let mut candidates = if slug.trim().is_empty() {
        Vec::new()
    } else {
        vec![slug]
    };
    filter_reserved_candidates(config, &mut candidates);
    candidates
}

/// Apply `slug_limit` to the base candidate before appending a conflict UUID.
pub fn apply_slug_limit(candidate: &str, uuid: &str, config: &FriendlyIdConfig) -> String {
    let Some(limit) = config.slug_limit else {
        return candidate.to_string();
    };
    let reserve = uuid.chars().count() + config.sequence_separator.chars().count();
    let allowed = limit.saturating_sub(reserve);
    truncate_chars(candidate, allowed)
}

/// Resolve an exhausted candidate list by appending a UUID or the next
/// sequential number.
pub fn resolve_friendly_id_conflict(
    candidates: &[String],
    conflicts: &[String],
    config: &FriendlyIdConfig,
    uuid: &str,
) -> Option<String> {
    if config.conflict_mode() == ConflictMode::Sequential {
        let first = candidates.first()?;
        return Some(next_sequence_slug(
            first,
            conflicts,
            &config.sequence_separator,
        ));
    }
    match candidates.first() {
        Some(first) => {
            let limited = apply_slug_limit(first, uuid, config);
            Some(format!("{limited}{}{uuid}", config.sequence_separator))
        }
        None => Some(uuid.to_string()),
    }
}

/// Return the next sequential slug for `slug`.
///
/// Conflicts are matched literally from the start through `separator`, then
/// digits to the end. The highest existing number is incremented, starting at
/// 2 when no numbered conflict exists.
fn normalized_decimal(digits: &str) -> &str {
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() {
        "0"
    } else {
        trimmed
    }
}

fn compare_decimal(left: &str, right: &str) -> Ordering {
    let left = normalized_decimal(left);
    let right = normalized_decimal(right);
    left.len().cmp(&right.len()).then_with(|| left.cmp(right))
}

fn increment_decimal(digits: &str) -> String {
    let mut value: Vec<u8> = normalized_decimal(digits)
        .bytes()
        .map(|byte| byte - b'0')
        .collect();
    let mut index = value.len();
    loop {
        if index == 0 {
            value.insert(0, 1);
            break;
        }
        index -= 1;
        if value[index] < 9 {
            value[index] += 1;
            break;
        }
        value[index] = 0;
    }
    value
        .into_iter()
        .map(|digit| (digit + b'0') as char)
        .collect()
}

pub fn next_sequence_slug(slug: &str, conflicts: &[String], separator: &str) -> String {
    let prefix = format!("{slug}{separator}");
    let mut highest: Option<&str> = None;
    for conflict in conflicts {
        let Some(suffix) = conflict.strip_prefix(&prefix) else {
            continue;
        };
        if suffix.is_empty() || !suffix.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }
        if highest.is_none_or(|current| compare_decimal(suffix, current) == Ordering::Greater) {
            highest = Some(suffix);
        }
    }
    let next = highest.map_or_else(|| "2".to_string(), increment_decimal);
    format!("{slug}{separator}{next}")
}

/// Source of conflict UUIDs. Inject this to make slug generation deterministic.
pub trait UuidSource {
    fn next_uuid(&mut self) -> String;
}

/// Random-looking RFC 4122 version 4 shaped UUID source using standard-library
/// hashing and per-instance OS-seeded state.
#[derive(Debug)]
pub struct RandomUuidSource {
    state: RandomState,
    counter: u64,
}

impl Default for RandomUuidSource {
    fn default() -> Self {
        Self {
            state: RandomState::new(),
            counter: 0,
        }
    }
}

impl RandomUuidSource {
    pub fn new() -> Self {
        Self::default()
    }
}

fn format_uuid(mut bytes: [u8; 16]) -> String {
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let mut out = String::with_capacity(36);
    for (index, byte) in bytes.iter().enumerate() {
        if matches!(index, 4 | 6 | 8 | 10) {
            out.push('-');
        }
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

impl UuidSource for RandomUuidSource {
    fn next_uuid(&mut self) -> String {
        let mut first = self.state.build_hasher();
        first.write_u64(self.counter);
        first.write_u8(0xa5);
        let high = first.finish().to_be_bytes();
        let mut second = self.state.build_hasher();
        second.write_u64(self.counter);
        second.write_u8(0x5a);
        second.write_u8(0x3c);
        let low = second.finish().to_be_bytes();
        self.counter = self.counter.wrapping_add(1);
        let mut bytes = [0u8; 16];
        bytes[..8].copy_from_slice(&high);
        bytes[8..].copy_from_slice(&low);
        format_uuid(bytes)
    }
}

/// One record tracked by the in-memory store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlugRecord {
    pub id: u64,
    pub slug: Option<String>,
    pub base: Option<String>,
    pub scope: Scope,
    pub localized_slugs: BTreeMap<String, String>,
}

impl SlugRecord {
    pub fn friendly_id(&self) -> Option<&str> {
        self.slug.as_deref()
    }

    pub fn friendly_id_for_locale<'a>(
        &'a self,
        config: &FriendlyIdConfig,
        locale: &str,
    ) -> Option<&'a str> {
        if config.use_simple_i18n {
            self.localized_slugs
                .get(&locale_key(locale))
                .map(String::as_str)
        } else {
            self.slug.as_deref()
        }
    }

    pub fn scope_serialized(&self) -> String {
        serialize_scope(&self.scope)
    }

    pub fn to_param(&self, config: &FriendlyIdConfig) -> String {
        self.to_param_for_locale(config, &config.locale)
    }

    pub fn to_param_for_locale(&self, config: &FriendlyIdConfig, locale: &str) -> String {
        let numeric = self.id.to_string();
        to_param(
            self.friendly_id_for_locale(config, locale),
            Some(&numeric),
            config,
        )
        .unwrap_or_default()
    }
}

/// Ruby FriendlyId's `to_param`: the friendly id when routes are friendly and
/// the slug is not blank, otherwise the numeric id.
pub fn to_param(
    friendly_id: Option<&str>,
    numeric_id: Option<&str>,
    config: &FriendlyIdConfig,
) -> Option<String> {
    if config.routes == Routes::Friendly {
        if let Some(slug) = friendly_id {
            if !slug.trim().is_empty() {
                return Some(slug.to_string());
            }
        }
    }
    numeric_id.map(str::to_string)
}

/// One row of the slug history table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub id: u64,
    pub record_id: u64,
    pub slug: String,
    pub scope: String,
}

/// Changes accepted by [`FriendlyIdStore::update`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecordChanges {
    base: Option<Option<String>>,
    slug: Option<Option<String>>,
    scope: Option<Scope>,
    regenerate: bool,
}

impl RecordChanges {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn base(mut self, base: impl Into<String>) -> Self {
        self.base = Some(Some(base.into()));
        self
    }

    pub fn clear_base(mut self) -> Self {
        self.base = Some(None);
        self
    }

    pub fn slug(mut self, slug: impl Into<String>) -> Self {
        self.slug = Some(Some(slug.into()));
        self
    }

    pub fn clear_slug(mut self) -> Self {
        self.slug = Some(None);
        self
    }

    pub fn scope(mut self, scope: Scope) -> Self {
        self.scope = Some(scope);
        self
    }

    pub fn force_regenerate(mut self, enabled: bool) -> Self {
        self.regenerate = enabled;
        self
    }
}

fn parse_primary_key(value: &str) -> Option<u64> {
    let trimmed = value.trim_matches(|ch: char| ch.is_ascii_whitespace());
    if trimmed.is_empty() {
        return None;
    }
    let mut chars = trimmed.chars().peekable();
    let sign = match chars.peek().copied() {
        Some('+') => {
            chars.next();
            Some('+')
        }
        Some('-') => {
            chars.next();
            Some('-')
        }
        _ => None,
    };
    let body: String = chars.collect();
    if body.is_empty() {
        return None;
    }
    let mut digits = String::with_capacity(body.len());
    let mut previous_underscore = false;
    let bytes = body.as_bytes();
    for (index, byte) in bytes.iter().enumerate() {
        if byte.is_ascii_digit() {
            digits.push(*byte as char);
            previous_underscore = false;
        } else if *byte == b'_' {
            let valid_neighbor = index > 0
                && index + 1 < bytes.len()
                && bytes[index - 1].is_ascii_digit()
                && bytes[index + 1].is_ascii_digit();
            if !valid_neighbor || previous_underscore {
                return None;
            }
            previous_underscore = true;
        } else {
            return None;
        }
    }
    if sign == Some('-') {
        return None;
    }
    digits.parse::<u64>().ok()
}

fn canonical_ruby_to_i(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    let negative = if index < bytes.len() && matches!(bytes[index], b'+' | b'-') {
        let flag = bytes[index] == b'-';
        index += 1;
        flag
    } else {
        false
    };
    let mut digits = String::new();
    let mut last_was_digit = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte.is_ascii_digit() {
            digits.push(byte as char);
            last_was_digit = true;
            index += 1;
        } else if byte == b'_'
            && last_was_digit
            && index + 1 < bytes.len()
            && bytes[index + 1].is_ascii_digit()
        {
            index += 1;
        } else {
            break;
        }
    }
    let trimmed = digits.trim_start_matches('0');
    let canonical = if trimmed.is_empty() { "0" } else { trimmed };
    if negative && canonical != "0" {
        format!("-{canonical}")
    } else {
        canonical.to_string()
    }
}

/// Ruby `Object#friendly_id?` classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdKind {
    Friendly,
    Unfriendly,
    Ambiguous,
}

/// Classify a Ruby-like id value.
#[derive(Debug, Clone, PartialEq)]
pub enum IdValue<'a> {
    String(&'a str),
    Integer(i64),
    Float(f64),
    Bool(bool),
    Null,
    Symbol(&'a str),
    Sequence,
    Map,
    Other,
}

/// Classify a string like Ruby's `friendly_id?`: a leading integer conversion
/// that changes the text is friendly; an exact integer-looking string is
/// ambiguous.
pub fn classify_id(value: &str) -> IdKind {
    if canonical_ruby_to_i(value) == value {
        IdKind::Ambiguous
    } else {
        IdKind::Friendly
    }
}

/// Classify any supported id value. Non-string values are unfriendly.
pub fn classify_value(value: &IdValue<'_>) -> IdKind {
    match value {
        IdValue::String(text) => classify_id(text),
        _ => IdKind::Unfriendly,
    }
}

pub fn is_friendly_id(value: &str) -> bool {
    classify_id(value) == IdKind::Friendly
}

/// Ruby's boolean module-level `unfriendly_id?` is false for every string.
pub fn is_unfriendly_id(_value: &str) -> bool {
    false
}

pub fn classic_friendly_id(value: &str) -> Option<bool> {
    match classify_id(value) {
        IdKind::Friendly => Some(true),
        IdKind::Ambiguous => None,
        IdKind::Unfriendly => Some(false),
    }
}

pub fn is_friendly_id_value(value: &IdValue<'_>) -> bool {
    classify_value(value) == IdKind::Friendly
}

pub fn is_unfriendly_id_value(value: &IdValue<'_>) -> bool {
    classify_value(value) == IdKind::Unfriendly
}

/// In-memory FriendlyId model store with candidate generation, conflicts,
/// scopes, history, localized slugs and friendly finders.
pub struct FriendlyIdStore<U: UuidSource = RandomUuidSource> {
    config: FriendlyIdConfig,
    records: BTreeMap<u64, SlugRecord>,
    history: Vec<HistoryEntry>,
    next_id: u64,
    next_history_id: u64,
    uuid: U,
    normalizer: Option<Normalizer>,
}

impl FriendlyIdStore<RandomUuidSource> {
    pub fn new(config: FriendlyIdConfig) -> Self {
        Self::with_uuid_source(config, RandomUuidSource::default())
    }
}

impl<U: UuidSource> FriendlyIdStore<U> {
    pub fn with_uuid_source(config: FriendlyIdConfig, uuid: U) -> Self {
        Self {
            config,
            records: BTreeMap::new(),
            history: Vec::new(),
            next_id: 1,
            next_history_id: 1,
            uuid,
            normalizer: None,
        }
    }

    /// Replace the default normalizer with a custom one.
    pub fn with_normalizer(mut self, normalizer: impl Fn(&str) -> String + 'static) -> Self {
        self.normalizer = Some(Box::new(normalizer));
        self
    }

    pub fn config(&self) -> &FriendlyIdConfig {
        &self.config
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn records(&self) -> impl Iterator<Item = &SlugRecord> {
        self.records.values()
    }

    pub fn record(&self, id: u64) -> Option<&SlugRecord> {
        self.records.get(&id)
    }

    pub fn history(&self) -> &[HistoryEntry] {
        &self.history
    }

    pub fn history_for(&self, record_id: u64) -> Vec<&HistoryEntry> {
        self.history
            .iter()
            .filter(|entry| entry.record_id == record_id)
            .collect()
    }

    pub fn latest_history(&self, record_id: u64) -> Option<&HistoryEntry> {
        self.history
            .iter()
            .rev()
            .find(|entry| entry.record_id == record_id)
    }

    pub fn history_by_slug(&self, slug: &str) -> Vec<&HistoryEntry> {
        let mut matches: Vec<&HistoryEntry> = self
            .history
            .iter()
            .filter(|entry| entry.slug == slug)
            .collect();
        matches.sort_by_key(|entry| std::cmp::Reverse(entry.id));
        matches
    }

    pub fn history_is_up_to_date(&self, record_id: u64) -> bool {
        let Some(record) = self.records.get(&record_id) else {
            return false;
        };
        let Some(latest) = self.latest_history(record_id) else {
            return false;
        };
        let current = if self.config.use_simple_i18n {
            record
                .localized_slugs
                .get(&locale_key(&self.config.locale))
                .map(String::as_str)
        } else {
            record.slug.as_deref()
        };
        let Some(current) = current else {
            return false;
        };
        latest.slug == current
            && (!self.config.use_scoped || latest.scope == serialize_scope(&record.scope))
    }

    fn normalize_value(&self, value: &str) -> String {
        if let Some(normalizer) = &self.normalizer {
            normalizer(value)
        } else {
            self.config.normalize_friendly_id(value)
        }
    }

    fn base_candidates(&self, value: &str) -> Vec<String> {
        let slug = self.normalize_value(value);
        let mut candidates = if slug.trim().is_empty() {
            Vec::new()
        } else {
            vec![slug]
        };
        filter_reserved_candidates(&self.config, &mut candidates);
        candidates
    }

    fn evaluate_candidates<C: SlugContext + ?Sized>(
        &self,
        context: &C,
        candidates: &[Candidate],
    ) -> Result<Vec<String>, FriendlyIdError> {
        let lookup = |name: &str| context.friendly_field(name);
        normalize_candidates_with(candidates, &self.config, Some(&lookup), |value| {
            self.normalize_value(value)
        })
    }

    fn ensure_not_reserved(&self, slug: Option<&str>) -> Result<(), FriendlyIdError> {
        if let Some(slug) = slug {
            if is_reserved(&self.config, slug) {
                return Err(FriendlyIdError::ReservedSlug(slug.to_string()));
            }
        }
        Ok(())
    }

    fn taken_for(
        &self,
        exclude_id: Option<u64>,
        scope: Option<&Scope>,
        locale: Option<&str>,
    ) -> Vec<String> {
        let mut taken = Vec::new();
        let locale_name = if self.config.use_simple_i18n {
            Some(locale_key(locale.unwrap_or(&self.config.locale)))
        } else {
            None
        };
        for record in self.records.values() {
            if Some(record.id) == exclude_id {
                continue;
            }
            if self.config.use_scoped && !record_matches_scope(record, scope) {
                continue;
            }
            let slug = if let Some(key) = &locale_name {
                record.localized_slugs.get(key).cloned()
            } else {
                record.slug.clone()
            };
            if let Some(slug) = slug {
                taken.push(slug);
            }
        }
        if self.config.use_history && !self.config.use_simple_i18n {
            let wanted_scope = if self.config.use_scoped {
                scope.map(serialize_scope)
            } else {
                None
            };
            for entry in &self.history {
                if Some(entry.record_id) == exclude_id {
                    continue;
                }
                if let Some(scope_key) = &wanted_scope {
                    if entry.scope != *scope_key {
                        continue;
                    }
                }
                taken.push(entry.slug.clone());
            }
        }
        taken
    }

    fn generate_slug_for(
        &mut self,
        candidates: &[String],
        exclude_id: Option<u64>,
        scope: &Scope,
        locale: Option<&str>,
    ) -> Option<String> {
        let scope_filter = if self.config.use_scoped {
            Some(scope)
        } else {
            None
        };
        let taken = self.taken_for(exclude_id, scope_filter, locale);
        let generated = {
            let generator = SlugGenerator::new(&self.config);
            generator.generate(candidates, &taken)
        };
        if generated.is_some() {
            return generated;
        }
        if self.config.use_sequentially_slugged {
            let candidate = candidates.first()?;
            return Some(next_sequence_slug(
                candidate,
                &taken,
                &self.config.sequence_separator,
            ));
        }
        let uuid = self.uuid.next_uuid();
        resolve_friendly_id_conflict(candidates, &taken, &self.config, &uuid)
    }

    fn current_slug_taken(
        &self,
        slug: &str,
        exclude_id: Option<u64>,
        scope: &Scope,
        locale: Option<&str>,
    ) -> bool {
        let locale_name = if self.config.use_simple_i18n {
            Some(locale_key(locale.unwrap_or(&self.config.locale)))
        } else {
            None
        };
        self.records.values().any(|record| {
            if Some(record.id) == exclude_id {
                return false;
            }
            if self.config.use_scoped && !record_matches_scope(record, Some(scope)) {
                return false;
            }
            let current = if let Some(key) = &locale_name {
                record.localized_slugs.get(key).map(String::as_str)
            } else {
                record.slug.as_deref()
            };
            current == Some(slug)
        })
    }

    fn record_history(&mut self, record_id: u64, slug: String, scope: String) {
        if let Some(latest) = self.history.iter().rev().find(|e| e.record_id == record_id) {
            if latest.slug == slug && latest.scope == scope {
                return;
            }
        }
        self.history.retain(|entry| {
            !(entry.record_id == record_id && entry.slug == slug && entry.scope == scope)
        });
        let id = self.next_history_id;
        self.next_history_id = self.next_history_id.saturating_add(1);
        self.history.push(HistoryEntry {
            id,
            record_id,
            slug,
            scope,
        });
    }

    fn insert_record(
        &mut self,
        base: Option<String>,
        slug: Option<String>,
        scope: Scope,
        target_locale: Option<&str>,
    ) -> Result<u64, FriendlyIdError> {
        self.ensure_not_reserved(slug.as_deref())?;
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let mut localized_slugs = BTreeMap::new();
        if self.config.use_simple_i18n {
            if let Some(slug) = &slug {
                let key = locale_key(target_locale.unwrap_or(&self.config.locale));
                localized_slugs.insert(key, slug.clone());
            }
        }
        let record_slug = if self.config.use_simple_i18n {
            localized_slugs
                .get(&locale_key(&self.config.locale))
                .cloned()
        } else {
            slug.clone()
        };
        self.records.insert(
            id,
            SlugRecord {
                id,
                slug: record_slug,
                base,
                scope: scope.clone(),
                localized_slugs,
            },
        );
        if self.config.use_history && !self.config.use_simple_i18n {
            if let Some(slug) = slug {
                self.record_history(id, slug, serialize_scope(&scope));
            }
        }
        Ok(id)
    }

    fn create_base_record(
        &mut self,
        base: Option<&str>,
        scope: Scope,
        locale: Option<&str>,
    ) -> Result<u64, FriendlyIdError> {
        let base_owned = base.map(str::to_string);
        let candidates = match base {
            Some(value) if self.config.use_slugged => self.base_candidates(value),
            _ => Vec::new(),
        };
        let slug = if !self.config.use_slugged {
            base_owned.clone()
        } else if base.is_none() {
            None
        } else {
            self.generate_slug_for(&candidates, None, &scope, locale)
        };
        self.insert_record(base_owned, slug, scope, locale)
    }

    /// Create a slugged record from a base value.
    pub fn create(&mut self, base: &str) -> Result<u64, FriendlyIdError> {
        self.create_base_record(Some(base), Scope::new(), None)
    }

    pub fn create_in_scope(&mut self, base: &str, scope: Scope) -> Result<u64, FriendlyIdError> {
        self.create_base_record(Some(base), scope, None)
    }

    pub fn create_optional(&mut self, base: Option<&str>) -> Result<u64, FriendlyIdError> {
        self.create_optional_in_scope(base, Scope::new())
    }

    pub fn create_optional_in_scope(
        &mut self,
        base: Option<&str>,
        scope: Scope,
    ) -> Result<u64, FriendlyIdError> {
        self.create_base_record(base, scope, None)
    }

    /// Create a record in a named locale (used with `simple_i18n`).
    pub fn create_for_locale(
        &mut self,
        base: &str,
        locale: &str,
        scope: Scope,
    ) -> Result<u64, FriendlyIdError> {
        self.create_base_record(Some(base), scope, Some(locale))
    }

    /// Create a record from a base value that is an array of candidates.
    pub fn create_from_candidates<C: SlugContext + ?Sized>(
        &mut self,
        context: &C,
        candidates: &[Candidate],
        scope: Scope,
    ) -> Result<u64, FriendlyIdError> {
        let normalized = self.evaluate_candidates(context, candidates)?;
        let slug = if self.config.use_slugged {
            self.generate_slug_for(&normalized, None, &scope, None)
        } else {
            normalized.first().cloned()
        };
        self.insert_record(None, slug, scope, None)
    }

    /// Create a record from candidates the caller has already normalized.
    pub fn create_from_normalized_candidates(
        &mut self,
        candidates: &[String],
        scope: Scope,
    ) -> Result<u64, FriendlyIdError> {
        let mut normalized = candidates.to_vec();
        filter_reserved_candidates(&self.config, &mut normalized);
        let slug = if self.config.use_slugged {
            self.generate_slug_for(&normalized, None, &scope, None)
        } else {
            normalized.first().cloned()
        };
        self.insert_record(None, slug, scope, None)
    }

    fn find_opt_internal(
        &self,
        identifier: &str,
        scope: Option<&Scope>,
        locale: Option<&str>,
        allow_primary_key: bool,
    ) -> Option<&SlugRecord> {
        let locale_name = if self.config.use_simple_i18n {
            Some(locale_key(locale.unwrap_or(&self.config.locale)))
        } else {
            None
        };
        for record in self.records.values() {
            if !record_matches_scope(record, scope) {
                continue;
            }
            let current = if let Some(key) = &locale_name {
                record.localized_slugs.get(key).map(String::as_str)
            } else {
                record.slug.as_deref()
            };
            if current == Some(identifier) {
                return Some(record);
            }
        }
        if self.config.use_history && !self.config.use_simple_i18n {
            let mut best: Option<&HistoryEntry> = None;
            for entry in &self.history {
                if entry.slug != identifier {
                    continue;
                }
                let Some(record) = self.records.get(&entry.record_id) else {
                    continue;
                };
                if !record_matches_scope(record, scope) {
                    continue;
                }
                if best.is_none_or(|current| entry.id > current.id) {
                    best = Some(entry);
                }
            }
            if let Some(entry) = best {
                return self.records.get(&entry.record_id);
            }
        }
        if allow_primary_key {
            if let Some(id) = parse_primary_key(identifier) {
                if let Some(record) = self.records.get(&id) {
                    if record_matches_scope(record, scope) {
                        return Some(record);
                    }
                }
            }
        }
        None
    }

    fn not_found(identifier: &str) -> FriendlyIdError {
        FriendlyIdError::RecordNotFound {
            id: identifier.to_string(),
        }
    }

    /// Find by slug, historical slug, or numeric primary key.
    pub fn find_opt(&self, identifier: &str) -> Option<&SlugRecord> {
        self.find_opt_internal(identifier, None, None, true)
    }

    pub fn find(&self, identifier: &str) -> Result<&SlugRecord, FriendlyIdError> {
        self.find_opt(identifier)
            .ok_or_else(|| Self::not_found(identifier))
    }

    /// `allow_nil: true` equivalent of the friendly finder.
    pub fn find_allow_nil(&self, identifier: &str) -> Option<&SlugRecord> {
        self.find_opt(identifier)
    }

    pub fn find_scoped_opt(&self, identifier: &str, scope: &Scope) -> Option<&SlugRecord> {
        self.find_opt_internal(identifier, Some(scope), None, true)
    }

    pub fn find_scoped(
        &self,
        identifier: &str,
        scope: &Scope,
    ) -> Result<&SlugRecord, FriendlyIdError> {
        self.find_scoped_opt(identifier, scope)
            .ok_or_else(|| Self::not_found(identifier))
    }

    pub fn find_in_locale_opt(&self, identifier: &str, locale: &str) -> Option<&SlugRecord> {
        self.find_opt_internal(identifier, None, Some(locale), true)
    }

    pub fn find_in_locale(
        &self,
        identifier: &str,
        locale: &str,
    ) -> Result<&SlugRecord, FriendlyIdError> {
        self.find_in_locale_opt(identifier, locale)
            .ok_or_else(|| Self::not_found(identifier))
    }

    pub fn find_by_friendly_id_opt(&self, identifier: &str) -> Option<&SlugRecord> {
        self.find_opt_internal(identifier, None, None, false)
    }

    pub fn find_by_friendly_id(&self, identifier: &str) -> Result<&SlugRecord, FriendlyIdError> {
        self.find_by_friendly_id_opt(identifier)
            .ok_or_else(|| Self::not_found(identifier))
    }

    pub fn find_by_friendly_id_scoped_opt(
        &self,
        identifier: &str,
        scope: &Scope,
    ) -> Option<&SlugRecord> {
        self.find_opt_internal(identifier, Some(scope), None, false)
    }

    pub fn exists(&self, identifier: &str) -> bool {
        self.find_opt(identifier).is_some()
    }

    pub fn exists_by_friendly_id(&self, identifier: &str) -> bool {
        self.find_by_friendly_id_opt(identifier).is_some()
    }

    pub fn exists_scoped(&self, identifier: &str, scope: &Scope) -> bool {
        self.find_scoped_opt(identifier, scope).is_some()
    }

    pub fn exists_by_friendly_id_scoped(&self, identifier: &str, scope: &Scope) -> bool {
        self.find_by_friendly_id_scoped_opt(identifier, scope)
            .is_some()
    }

    pub fn friendly_id(&self, id: u64) -> Option<&str> {
        self.records.get(&id).and_then(SlugRecord::friendly_id)
    }

    pub fn to_param(&self, id: u64) -> Option<String> {
        self.records
            .get(&id)
            .map(|record| record.to_param(&self.config))
    }

    pub fn to_param_for_locale(&self, id: u64, locale: &str) -> Option<String> {
        self.records
            .get(&id)
            .map(|record| record.to_param_for_locale(&self.config, locale))
    }

    /// Set or translate a friendly id, preserving `set_friendly_id`'s
    /// behaviour of leaving an existing slug for the target locale unchanged.
    pub fn set_friendly_id(
        &mut self,
        id: u64,
        text: &str,
        locale: Option<&str>,
    ) -> Result<(), FriendlyIdError> {
        let old = self
            .records
            .get(&id)
            .cloned()
            .ok_or_else(|| Self::not_found(&id.to_string()))?;
        let target_locale = locale.unwrap_or(&self.config.locale).to_string();
        let target_key = locale_key(&target_locale);
        let default_key = locale_key(&self.config.locale);
        let existing = if self.config.use_simple_i18n {
            old.localized_slugs.get(&target_key).cloned()
        } else {
            old.slug.clone()
        };
        if existing.is_some() {
            return Ok(());
        }
        let candidates = self.base_candidates(text);
        let locale_arg = if self.config.use_simple_i18n {
            Some(target_locale.as_str())
        } else {
            None
        };
        let new_slug = self.generate_slug_for(&candidates, Some(id), &old.scope, locale_arg);
        self.ensure_not_reserved(new_slug.as_deref())?;
        let mut updated = old.clone();
        if self.config.use_simple_i18n {
            if let Some(slug) = &new_slug {
                updated
                    .localized_slugs
                    .insert(target_key.clone(), slug.clone());
                if target_key == default_key {
                    updated.slug = Some(slug.clone());
                }
            } else if target_key == default_key {
                updated.slug = None;
            }
        } else {
            updated.slug = new_slug.clone();
        }
        self.records.insert(id, updated);
        if self.config.use_history && !self.config.use_simple_i18n {
            if let Some(slug) = new_slug {
                self.record_history(id, slug, serialize_scope(&old.scope));
            }
        }
        Ok(())
    }

    /// Update a record. Slugs regenerate when the slug is cleared or missing
    /// and the base is present, when scopes change, or when regeneration is
    /// forced. Changing only the base keeps an existing slug.
    pub fn update(&mut self, id: u64, changes: RecordChanges) -> Result<(), FriendlyIdError> {
        let old = self
            .records
            .get(&id)
            .cloned()
            .ok_or_else(|| Self::not_found(&id.to_string()))?;
        let base_new = match changes.base {
            Some(value) => value,
            None => old.base.clone(),
        };
        let scope = changes.scope.clone().unwrap_or_else(|| old.scope.clone());
        let scope_changed = self.config.use_scoped && changes.scope.is_some() && scope != old.scope;
        let default_key = locale_key(&self.config.locale);
        let current_slug = if self.config.use_simple_i18n {
            old.localized_slugs.get(&default_key).cloned()
        } else {
            old.slug.clone()
        };
        let manual_assignment = matches!(changes.slug, Some(Some(_)));
        let cleared = matches!(changes.slug, Some(None));
        let selected_slug = match &changes.slug {
            Some(Some(slug)) => Some(slug.clone()),
            Some(None) => None,
            None => current_slug.clone(),
        };
        let should_generate = self.config.use_slugged
            && (changes.regenerate
                || scope_changed
                || (!manual_assignment
                    && base_new.is_some()
                    && (cleared || current_slug.is_none())));
        let new_slug = if !self.config.use_slugged {
            if manual_assignment {
                selected_slug
            } else {
                base_new.clone()
            }
        } else if should_generate {
            let candidates = match &base_new {
                Some(base) => self.base_candidates(base),
                None => Vec::new(),
            };
            self.generate_slug_for(&candidates, Some(id), &scope, None)
        } else {
            selected_slug
        };
        self.ensure_not_reserved(new_slug.as_deref())?;
        if self.config.use_slugged && manual_assignment && !should_generate {
            if let Some(slug) = &new_slug {
                if self.current_slug_taken(slug, Some(id), &scope, None) {
                    return Err(FriendlyIdError::DuplicateSlug(slug.clone()));
                }
            }
        }
        let mut updated = old;
        updated.base = base_new;
        updated.scope = scope.clone();
        if self.config.use_simple_i18n {
            match &new_slug {
                Some(slug) => {
                    updated.localized_slugs.insert(default_key, slug.clone());
                    updated.slug = Some(slug.clone());
                }
                None => {
                    updated.localized_slugs.remove(&default_key);
                    updated.slug = None;
                }
            }
        } else {
            updated.slug = new_slug.clone();
        }
        self.records.insert(id, updated);
        if self.config.use_history && !self.config.use_simple_i18n {
            if let Some(slug) = new_slug {
                self.record_history(id, slug, serialize_scope(&scope));
            }
        }
        Ok(())
    }

    /// Delete a record. History rows are removed when `history_destroy` is
    /// enabled (the default), matching FriendlyId's dependent option.
    pub fn delete(&mut self, id: u64) -> Result<(), FriendlyIdError> {
        self.delete_with_history(id, self.config.history_destroy)
    }

    pub fn delete_with_history(
        &mut self,
        id: u64,
        remove_history: bool,
    ) -> Result<(), FriendlyIdError> {
        if self.records.remove(&id).is_none() {
            return Err(Self::not_found(&id.to_string()));
        }
        if remove_history {
            self.history.retain(|entry| entry.record_id != id);
        }
        Ok(())
    }

    /// Copy a record with the slug cleared, as an unsaved `dup`.
    pub fn duplicate_draft(&self, id: u64) -> Result<SlugRecord, FriendlyIdError> {
        let old = self
            .records
            .get(&id)
            .cloned()
            .ok_or_else(|| Self::not_found(&id.to_string()))?;
        Ok(SlugRecord {
            id: 0,
            slug: None,
            base: old.base,
            scope: old.scope,
            localized_slugs: BTreeMap::new(),
        })
    }

    /// Persist a duplicate. Its slug is regenerated from the copied base.
    pub fn duplicate(&mut self, id: u64) -> Result<u64, FriendlyIdError> {
        let old = self
            .records
            .get(&id)
            .cloned()
            .ok_or_else(|| Self::not_found(&id.to_string()))?;
        match old.base {
            Some(base) => self.create_optional_in_scope(Some(&base), old.scope),
            None => self.create_optional_in_scope(None, old.scope),
        }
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

    #[test]
    fn transliterate_uses_the_i18n_latin_table_and_replacement() {
        assert_eq!(transliterate("Ærøskøbing", "?"), "AEroskobing");
        assert_eq!(transliterate("Œuvre", "?"), "OEuvre");
        assert_eq!(transliterate("ẞ", "?"), "SS");
        assert_eq!(transliterate("你好", "?"), "??");
        assert_eq!(transliterate("你好", ""), "");
        assert_eq!(transliterate("abc", "?"), "abc");
    }

    #[test]
    fn rails_parameterize_matches_active_support_options() {
        let defaults = ParameterizeOptions::default();
        assert_eq!(
            parameterize_rails("Donald E. Knuth", &defaults),
            "donald-e-knuth"
        );
        assert_eq!(
            parameterize_rails("^très|Jolie-- ", &defaults),
            "tres-jolie"
        );
        assert_eq!(parameterize_rails("foo_bar", &defaults), "foo_bar");
        assert_eq!(parameterize_rails("foo--bar", &defaults), "foo-bar");
        assert_eq!(
            parameterize_rails(
                "a_b-c__d---e",
                &ParameterizeOptions {
                    separator: "_",
                    ..defaults
                }
            ),
            "a_b-c_d---e"
        );
        assert_eq!(
            parameterize_rails("a_b-c__d---e", &ParameterizeOptions::default()),
            "a_b-c__d-e"
        );
        assert_eq!(
            parameterize_rails(
                "Donald E. Knuth",
                &ParameterizeOptions {
                    preserve_case: true,
                    ..defaults
                }
            ),
            "Donald-E-Knuth"
        );
        assert_eq!(
            parameterize_rails(
                "Donald E. Knuth",
                &ParameterizeOptions {
                    separator: "",
                    ..defaults
                }
            ),
            "donaldeknuth"
        );
        assert_eq!(
            parameterize_rails(
                "alpha beta gamma",
                &ParameterizeOptions {
                    max_length: Some(10),
                    ..defaults
                }
            ),
            "alpha-beta"
        );
        assert_eq!(
            parameterize_rails(
                "a:b:c",
                &ParameterizeOptions {
                    separator: "ab",
                    ..defaults
                }
            ),
            "aababc"
        );
        assert_eq!(
            parameterize_rails(
                "a::b",
                &ParameterizeOptions {
                    separator: "ab",
                    ..defaults
                }
            ),
            "a"
        );
        assert_eq!(
            parameterize_rails(
                "aa:bb",
                &ParameterizeOptions {
                    separator: "aa",
                    ..defaults
                }
            ),
            "bb"
        );
    }

    #[test]
    fn transliterate_drops_combining_marks() {
        assert_eq!(transliterate("e\u{301}", "?"), "e");
        assert_eq!(
            parameterize_rails("Cafe\u{301}", &ParameterizeOptions::default()),
            "cafe"
        );
    }

    #[test]
    fn candidates_evaluate_fields_parts_blanks_and_reserved_words() {
        let config = FriendlyIdConfig::slugged("slug_candidates").reserved_words(["new", "edit"]);
        let fields = BTreeMap::from([
            ("name".to_string(), "New York".to_string()),
            ("code".to_string(), "JFK".to_string()),
        ]);
        let candidates = vec![
            Candidate::field("name"),
            Candidate::text(""),
            Candidate::field("name").clone(),
        ];
        assert_eq!(
            candidate_slugs(&fields, &candidates, &config).unwrap(),
            vec!["new-york", "new-york"]
        );
        let mixed = vec![
            Candidate::field("name"),
            Candidate::parts(vec![Candidate::field("name"), Candidate::field("code")]),
        ];
        let mut config = config.clone();
        config.reserved_words = vec!["new-york".to_string()];
        assert_eq!(
            candidate_slugs(&fields, &mixed, &config).unwrap(),
            vec!["new-york-jfk"]
        );
        let all_reserved = vec![Candidate::text("new"), Candidate::text("edit")];
        assert_eq!(
            candidate_slugs(&fields, &all_reserved, &config).unwrap(),
            vec!["new", "edit"]
        );
        let missing = vec![Candidate::field("missing")];
        assert_eq!(
            candidate_slugs(&fields, &missing, &config),
            Err(FriendlyIdError::MissingField("missing".into()))
        );
    }

    #[test]
    fn configuration_helpers_match_friendly_id_modules() {
        let config = FriendlyIdConfig::new()
            .base("title")
            .use_modules(&[Module::Slugged, Module::History, Module::Scoped])
            .scope(["publisher", "novelist"])
            .belongs_to("publisher", "publisher_id")
            .belongs_to("novelist", "novelist_id");
        assert!(config.use_slugged);
        assert!(config.use_history);
        assert!(config.use_scoped);
        assert_eq!(config.scope_columns(), vec!["publisher_id", "novelist_id"]);
        assert_eq!(config.query_field(), "slug");

        let localized = FriendlyIdConfig::slugged("name")
            .use_module(Module::SimpleI18n)
            .slug_column("foo");
        assert_eq!(localized.query_field_for_locale("fr-CA"), "foo_fr_ca");
        assert_eq!(localized.locale, "en");
        assert_eq!(localized.query_field(), "foo_en");

        let limited = FriendlyIdConfig::slugged("name").slug_limit(4);
        assert_eq!(limited.normalize_friendly_id("Café déjà vu"), "cafe");
    }

    #[test]
    fn slug_generator_checks_reserved_numeric_and_taken_conflicts() {
        let config = FriendlyIdConfig::slugged("name")
            .reserved_words(["new"])
            .treat_reserved_as_conflict(true)
            .treat_numeric_as_conflict(true);
        let generator = SlugGenerator::new(&config);
        assert!(generator.available("hello", &[]));
        assert!(!generator.available("new", &[]));
        assert!(!generator.available("123", &[]));
        assert!(generator.available("abc123", &[]));
        assert!(!generator.available("hello", &["hello".to_string()]));
        assert!(!generator.available("Hello", &["hello".to_string()]));
        assert_eq!(
            generator.generate(
                &["foo".to_string(), "Foo".to_string()],
                &["foo".to_string()]
            ),
            None
        );
        assert_eq!(
            generator.generate(
                &["new".to_string(), "hello".to_string(), "other".to_string()],
                &["hello".to_string()]
            ),
            Some("other".to_string())
        );
    }

    #[test]
    fn sequence_calculator_handles_gaps_order_and_metacharacters() {
        assert_eq!(next_sequence_slug("foo", &["foo".into()], "-"), "foo-2");
        assert_eq!(
            next_sequence_slug("foo", &["foo".into(), "foo-2".into(), "foo-3".into()], "-"),
            "foo-4"
        );
        assert_eq!(
            next_sequence_slug("foo", &["foo-10".into(), "foo-2".into(), "foo".into()], "-"),
            "foo-11"
        );
        assert_eq!(
            next_sequence_slug(
                "foo",
                &["foo".into(), "foobar-9".into(), "other-3".into()],
                "-"
            ),
            "foo-2"
        );
        assert_eq!(
            next_sequence_slug("foo", &["foo".into(), "barfoo-7".into()], "-"),
            "foo-2"
        );
        assert_eq!(
            next_sequence_slug("foo", &["foo".into(), "foo+2".into()], "+"),
            "foo+3"
        );
        assert_eq!(
            next_sequence_slug("foo", &["foo".into(), "foo-7".into()], "."),
            "foo.2"
        );
        assert_eq!(
            next_sequence_slug("a+b", &["a+b".into(), "aab-9".into()], "-"),
            "a+b-2"
        );
        assert_eq!(next_sequence_slug("foo(", &["foo(".into()], "-"), "foo(-2");
        assert_eq!(next_sequence_slug("foo", &["foo-0".into()], "-"), "foo-1");
        assert_eq!(
            next_sequence_slug(
                "foo",
                &["foo-99999999999999999999999999999999999999".into()],
                "-"
            ),
            "foo-100000000000000000000000000000000000000"
        );
    }

    #[test]
    fn uuid_conflict_applies_slug_limit_and_format() {
        let config = FriendlyIdConfig::slugged("name")
            .slug_limit(40)
            .sequence_separator(":");
        let uuid = "12345678-1234-4234-8234-123456789abc";
        let slug = resolve_friendly_id_conflict(&["a".repeat(50)], &[], &config, uuid).unwrap();
        assert_eq!(slug, format!("aaa:{uuid}"));
        assert_eq!(slug.chars().count(), 3 + 1 + 36);
        assert_eq!(
            resolve_friendly_id_conflict(&[], &[], &config, uuid).as_deref(),
            Some(uuid)
        );
        let mut source = RandomUuidSource::new();
        let generated = source.next_uuid();
        assert_eq!(generated.len(), 36);
        assert_eq!(generated.as_bytes()[8], b'-');
        assert_eq!(generated.as_bytes()[14], b'4');
        assert!(matches!(
            generated.as_bytes()[19],
            b'8' | b'9' | b'a' | b'b'
        ));
    }

    #[test]
    fn duplicate_slugs_get_uuid_and_numeric_conflicts_are_configurable() {
        let mut store = FriendlyIdStore::new(FriendlyIdConfig::slugged("name"));
        let first = store.create("Peugeot 206").unwrap();
        let second = store.create("Peugeot 206").unwrap();
        assert_eq!(store.friendly_id(first), Some("peugeot-206"));
        let second_slug = store.friendly_id(second).unwrap();
        assert!(second_slug.starts_with("peugeot-206-"));
        assert_eq!(second_slug.len(), "peugeot-206-".len() + 36);

        let mut numeric =
            FriendlyIdStore::new(FriendlyIdConfig::slugged("sku").treat_numeric_as_conflict(true));
        let record = numeric.create("123").unwrap();
        let slug = numeric.friendly_id(record).unwrap();
        assert!(slug.starts_with("123-"));
        assert_eq!(slug.len(), 4 + 36);
        let other = numeric.create("abc123").unwrap();
        assert_eq!(numeric.friendly_id(other), Some("abc123"));
        let product = numeric.create("product-123").unwrap();
        assert_eq!(numeric.friendly_id(product), Some("product-123"));
        let zero = numeric.create("0").unwrap();
        assert_eq!(numeric.friendly_id(zero).unwrap().len(), 2 + 36);
        let leading = numeric.create("00123").unwrap();
        assert!(numeric.friendly_id(leading).unwrap().starts_with("00123-"));
    }

    #[test]
    fn reserved_words_filter_candidates_reject_or_add_uuid() {
        let mut store =
            FriendlyIdStore::new(FriendlyIdConfig::slugged("name").reserved_words(["new", "edit"]));
        let mixed = store
            .create_from_candidates(
                &BTreeMap::from([
                    ("name".to_string(), "new".to_string()),
                    ("other".to_string(), "foo".to_string()),
                ]),
                &[Candidate::field("name"), Candidate::field("other")],
                Scope::new(),
            )
            .unwrap();
        assert_eq!(store.friendly_id(mixed), Some("foo"));
        assert_eq!(
            store.create("new"),
            Err(FriendlyIdError::ReservedSlug("new".into()))
        );
        assert_eq!(store.len(), 1);

        let mut conflict = FriendlyIdStore::new(
            FriendlyIdConfig::slugged("name")
                .reserved_words(["new", "edit"])
                .treat_reserved_as_conflict(true),
        );
        let record = conflict.create("NEW").unwrap();
        let slug = conflict.friendly_id(record).unwrap();
        assert!(slug.starts_with("new-"));
        assert_eq!(slug.len(), 4 + 36);
    }

    #[test]
    fn sequential_store_handles_duplicates_gaps_and_blank_candidates() {
        let mut store = FriendlyIdStore::new(
            FriendlyIdConfig::slugged("name").use_module(Module::SequentiallySlugged),
        );
        let ids: Vec<u64> = (0..3).map(|_| store.create("A thing").unwrap()).collect();
        assert_eq!(store.friendly_id(ids[0]), Some("a-thing"));
        assert_eq!(store.friendly_id(ids[1]), Some("a-thing-2"));
        assert_eq!(store.friendly_id(ids[2]), Some("a-thing-3"));
        store.delete(ids[1]).unwrap();
        let fourth = store.create("A thing").unwrap();
        assert_eq!(store.friendly_id(fourth), Some("a-thing-4"));

        let blank = store.create("").unwrap();
        assert_eq!(store.friendly_id(blank), None);
        let p1 = store.create("Peugeot 206").unwrap();
        assert_eq!(store.friendly_id(p1), Some("peugeot-206"));
        let p2 = store.create("Peugeot 206").unwrap();
        assert_eq!(store.friendly_id(p2), Some("peugeot-206-2"));

        let mut plus = FriendlyIdStore::new(
            FriendlyIdConfig::slugged("name")
                .use_module(Module::SequentiallySlugged)
                .sequence_separator("+"),
        );
        let first = plus.create("Julian Barnes").unwrap();
        let second = plus.create("Julian Barnes").unwrap();
        let third = plus.create("Julian Barnes").unwrap();
        assert_eq!(plus.friendly_id(first), Some("julian-barnes"));
        assert_eq!(plus.friendly_id(second), Some("julian-barnes+2"));
        assert_eq!(plus.friendly_id(third), Some("julian-barnes+3"));
    }

    #[test]
    fn history_tracks_changes_resolves_old_slugs_and_reverts() {
        let mut store =
            FriendlyIdStore::new(FriendlyIdConfig::slugged("name").use_module(Module::History));
        let id = store.create("foo").unwrap();
        assert_eq!(store.history().len(), 1);
        assert_eq!(store.friendly_id(id), Some("foo"));
        assert!(store.history_is_up_to_date(id));

        // Unrelated update does not add another history row.
        store
            .update(id, RecordChanges::new().base("ignored until clear"))
            .unwrap();
        assert_eq!(store.history().len(), 1);
        assert_eq!(store.friendly_id(id), Some("foo"));

        // Clearing the slug regenerates from the latest base.
        store.update(id, RecordChanges::new().clear_slug()).unwrap();
        assert_eq!(store.friendly_id(id), Some("ignored-until-clear"));
        assert_eq!(store.history().len(), 2);
        assert_eq!(store.find("foo").unwrap().id, id);
        assert!(store.exists("foo"));
        assert!(store.exists_by_friendly_id("foo"));

        // Reverting to a previous slug moves it to the newest history row.
        store
            .update(id, RecordChanges::new().base("foo").clear_slug())
            .unwrap();
        assert_eq!(store.friendly_id(id), Some("foo"));
        assert_eq!(store.history_for(id).len(), 2);
        assert_eq!(store.history_for(id).last().unwrap().slug, "foo");
        let slugs: Vec<&str> = store
            .history_for(id)
            .iter()
            .map(|e| e.slug.as_str())
            .collect();
        assert_eq!(slugs.iter().filter(|slug| **slug == "foo").count(), 1);

        // A second record cannot reuse a historical slug.
        let second = store.create("bar").unwrap();
        assert_eq!(store.friendly_id(second), Some("bar"));
        store
            .update(second, RecordChanges::new().base("foo").clear_slug())
            .unwrap();
        assert!(store.friendly_id(second).unwrap().starts_with("foo-"));
    }

    #[test]
    fn most_recent_history_owner_wins_and_dependent_destroy_works() {
        let mut store =
            FriendlyIdStore::new(FriendlyIdConfig::slugged("name").use_module(Module::History));
        let first = store.create("foo").unwrap();
        let second = store.create("bar").unwrap();
        store
            .update(first, RecordChanges::new().slug("not_foo"))
            .unwrap();
        store
            .update(second, RecordChanges::new().slug("foo"))
            .unwrap();
        store
            .update(second, RecordChanges::new().slug("not_bar"))
            .unwrap();
        assert_eq!(store.find("foo").unwrap().id, second);

        let mut destroy =
            FriendlyIdStore::new(FriendlyIdConfig::slugged("name").use_module(Module::History));
        let id = destroy.create("baz").unwrap();
        assert!(!destroy.history_by_slug("baz").is_empty());
        destroy.delete(id).unwrap();
        assert!(destroy.history_by_slug("baz").is_empty());

        let mut keep = FriendlyIdStore::new(
            FriendlyIdConfig::slugged("name")
                .use_module(Module::History)
                .history_destroy(false),
        );
        let id = keep.create("baz").unwrap();
        keep.delete(id).unwrap();
        assert!(!keep.history_by_slug("baz").is_empty());
        assert!(keep.find("baz").is_err());
    }

    #[test]
    fn scoped_slugs_are_unique_only_inside_their_scope() {
        let mut store = FriendlyIdStore::new(
            FriendlyIdConfig::slugged("name")
                .scope(["city_id"])
                .use_module(Module::History),
        );
        let city1 = scope_from([("city_id", "1")]);
        let city2 = scope_from([("city_id", "2")]);
        let a = store.create_in_scope("x", city1.clone()).unwrap();
        let b = store.create_in_scope("x", city2.clone()).unwrap();
        assert_eq!(store.friendly_id(a), Some("x"));
        assert_eq!(store.friendly_id(b), Some("x"));
        let c = store.create_in_scope("x", city1.clone()).unwrap();
        assert!(store.friendly_id(c).unwrap().starts_with("x-"));

        // Scoped finders restrict records by their current scope.
        assert_eq!(store.find_scoped("x", &city1).unwrap().id, a);
        assert_eq!(store.find_scoped("x", &city2).unwrap().id, b);

        // A scope change regenerates the slug because city 2 already has `x`.
        store
            .update(a, RecordChanges::new().scope(city2.clone()))
            .unwrap();
        let moved_slug = store.friendly_id(a).unwrap();
        assert!(moved_slug.starts_with("x-"));
        assert_eq!(moved_slug.len(), 2 + 36);
        assert_eq!(store.record(a).unwrap().scope_serialized(), "city_id:2");
        assert_eq!(store.find_scoped("x", &city2).unwrap().id, b);
    }

    #[test]
    fn scoped_history_and_scope_changes_follow_friendly_id_rules() {
        let mut store = FriendlyIdStore::new(FriendlyIdConfig::slugged("name").scope(["city_id"]));
        let city1 = scope_from([("city_id", "1")]);
        let city2 = scope_from([("city_id", "2")]);
        let id = store.create_in_scope("x", city1.clone()).unwrap();
        store
            .update(id, RecordChanges::new().scope(city2.clone()))
            .unwrap();
        assert_eq!(store.friendly_id(id), Some("x"));
        assert_eq!(store.record(id).unwrap().scope_serialized(), "city_id:2");
        assert!(store.find_scoped("x", &city1).is_err());
        assert_eq!(store.find_scoped("x", &city2).unwrap().id, id);
    }

    #[test]
    fn history_and_scope_work_together() {
        let mut store = FriendlyIdStore::new(
            FriendlyIdConfig::slugged("name")
                .scope(["city_id"])
                .use_module(Module::History)
                .use_module(Module::SequentiallySlugged),
        );
        let city1 = scope_from([("city_id", "1")]);
        let city2 = scope_from([("city_id", "2")]);
        let first = store.create_in_scope("Test name", city1.clone()).unwrap();
        let second = store.create_in_scope("Test name", city1.clone()).unwrap();
        assert_eq!(store.friendly_id(first), Some("test-name"));
        assert_eq!(store.friendly_id(second), Some("test-name-2"));
        let third = store.create_in_scope("Test name", city2.clone()).unwrap();
        assert_eq!(store.friendly_id(third), Some("test-name"));
        store
            .update(
                second,
                RecordChanges::new().base("Another test name").clear_slug(),
            )
            .unwrap();
        let fourth = store.create_in_scope("Test name", city1.clone()).unwrap();
        assert_eq!(store.friendly_id(fourth), Some("test-name-3"));
    }

    #[test]
    fn finders_prefer_slugs_then_history_then_numeric_ids() {
        let mut store =
            FriendlyIdStore::new(FriendlyIdConfig::slugged("name").use_module(Module::History));
        let id = store.create("206").unwrap();
        assert_eq!(store.friendly_id(id), Some("206"));
        assert_eq!(store.find("206").unwrap().id, id);
        assert_eq!(store.find(&id.to_string()).unwrap().id, id);
        assert_eq!(store.find(" 1 ").unwrap().id, id);
        assert_eq!(store.find("0001").unwrap().id, id);
        assert!(store.find("1-foo").is_err());
        assert!(store.find(&format!("{id}-foo")).is_err());
        assert!(store.find("missing").is_err());
        assert!(store.find_allow_nil("missing").is_none());
        assert!(store.find_by_friendly_id("missing").is_err());
        assert!(!store.exists("missing"));
        assert!(store.find_by_friendly_id("206").is_ok());

        let old_id = store.create("hello").unwrap();
        store
            .update(
                old_id,
                RecordChanges::new().base("hello again").clear_slug(),
            )
            .unwrap();
        assert_eq!(store.find("hello").unwrap().id, old_id);
        assert!(store.find_by_friendly_id("hello").is_ok());
    }

    #[test]
    fn update_regenerates_only_when_expected() {
        let mut store = FriendlyIdStore::new(FriendlyIdConfig::slugged("name"));
        let id = store.create("a b c d").unwrap();
        let other = store.create("a b c d").unwrap();
        assert_eq!(store.friendly_id(id), Some("a-b-c-d"));
        assert!(store.friendly_id(other).unwrap().starts_with("a-b-c-d-"));

        // Changing only the base keeps the stored slug.
        store
            .update(id, RecordChanges::new().base("changed value"))
            .unwrap();
        assert_eq!(store.friendly_id(id), Some("a-b-c-d"));
        assert_eq!(store.find("a-b-c-d").unwrap().id, id);

        // Clearing the slug regenerates from the current base.
        store.update(id, RecordChanges::new().clear_slug()).unwrap();
        assert_eq!(store.friendly_id(id), Some("changed-value"));

        // Explicit regeneration works even without clearing.
        store
            .update(
                id,
                RecordChanges::new().base("forced").force_regenerate(true),
            )
            .unwrap();
        assert_eq!(store.friendly_id(id), Some("forced"));

        // Manual slug is accepted, checked for duplicates, and reserved checked.
        let manual = store.create("other").unwrap();
        store
            .update(manual, RecordChanges::new().slug("custom-slug"))
            .unwrap();
        assert_eq!(store.friendly_id(manual), Some("custom-slug"));
        assert_eq!(
            store.update(manual, RecordChanges::new().slug("forced")),
            Err(FriendlyIdError::DuplicateSlug("forced".into()))
        );
        let reserved =
            FriendlyIdStore::new(FriendlyIdConfig::slugged("name").reserved_words(["new"]));
        let mut reserved = reserved;
        let reserved_id = reserved.create("hello").unwrap();
        assert_eq!(
            reserved.update(reserved_id, RecordChanges::new().slug("new")),
            Err(FriendlyIdError::ReservedSlug("new".into()))
        );
    }

    #[test]
    fn direct_mode_and_duplicate_helpers() {
        let mut core = FriendlyIdStore::new(FriendlyIdConfig::new().base("name"));
        let id = core.create("a b c").unwrap();
        assert_eq!(core.friendly_id(id), Some("a b c"));
        assert_eq!(core.find("a b c").unwrap().id, id);
        core.update(id, RecordChanges::new().base("new value"))
            .unwrap();
        assert_eq!(core.friendly_id(id), Some("new value"));

        let mut slugged =
            FriendlyIdStore::new(FriendlyIdConfig::slugged("name").use_module(Module::History));
        let original = slugged.create("Some news").unwrap();
        let draft = slugged.duplicate_draft(original).unwrap();
        assert_eq!(draft.slug, None);
        let copy = slugged.duplicate(original).unwrap();
        let copy_slug = slugged.friendly_id(copy).unwrap();
        assert!(copy_slug.starts_with("some-news-"));
        assert_eq!(copy_slug.len(), "some-news-".len() + 36);
        assert_eq!(slugged.history().len(), 2);
    }

    #[test]
    fn simple_i18n_localizes_columns_and_preserves_other_locales() {
        let mut store = FriendlyIdStore::new(
            FriendlyIdConfig::slugged("name")
                .use_module(Module::SimpleI18n)
                .locale("en"),
        );
        let es = "es";
        let id = store.create("John Smith").unwrap();
        assert_eq!(store.to_param(id).as_deref(), Some("john-smith"));
        assert_eq!(store.to_param_for_locale(id, es).as_deref(), Some("1"));
        store.set_friendly_id(id, "Juan Fulano", Some(es)).unwrap();
        assert_eq!(store.friendly_id(id), Some("john-smith"));
        assert_eq!(
            store.to_param_for_locale(id, "es").as_deref(),
            Some("juan-fulano")
        );
        assert_eq!(store.find_in_locale("juan-fulano", "es").unwrap().id, id);
        // Re-running set_friendly_id on an occupied locale is a no-op.
        store.set_friendly_id(id, "Otro Nombre", Some(es)).unwrap();
        assert_eq!(
            store.to_param_for_locale(id, "es").as_deref(),
            Some("juan-fulano")
        );

        // Updating the default locale keeps the Spanish slug.
        store
            .update(id, RecordChanges::new().base("Johnny Smith").clear_slug())
            .unwrap();
        assert_eq!(store.to_param(id).as_deref(), Some("johnny-smith"));
        assert_eq!(store.to_param_for_locale(id, "fr-CA").as_deref(), Some("1"));
        assert_eq!(
            store.to_param_for_locale(id, "es").as_deref(),
            Some("juan-fulano")
        );

        // Another record in Spanish collides and gets a suffix.
        let second = store.create("John Smith").unwrap();
        store
            .set_friendly_id(second, "Juan Fulano", Some(es))
            .unwrap();
        let second_es = store.to_param_for_locale(second, "es").unwrap();
        assert!(second_es.starts_with("juan-fulano-"));
        assert_eq!(second_es.len(), "juan-fulano-".len() + 36);
        assert_eq!(store.friendly_id(second), Some("john-smith"));
    }

    #[test]
    fn simple_i18n_create_for_locale_and_region_suffix() {
        let mut store = FriendlyIdStore::new(
            FriendlyIdConfig::slugged("name")
                .use_module(Module::SimpleI18n)
                .slug_column("foo"),
        );
        let id = store
            .create_for_locale("Jean Dupont", "fr-CA", Scope::new())
            .unwrap();
        assert_eq!(store.friendly_id(id), None);
        assert_eq!(
            store.to_param_for_locale(id, "fr_ca").as_deref(),
            Some("jean-dupont")
        );
        assert_eq!(store.config().query_field_for_locale("fr-CA"), "foo_fr_ca");
    }

    #[test]
    fn object_utils_match_friendly_id_predicates() {
        assert!(is_friendly_id("abc123"));
        assert!(is_friendly_id("123abc"));
        assert!(is_friendly_id("1.5"));
        assert!(!is_friendly_id("-123"));
        assert!(is_friendly_id("00123"));
        assert_eq!(classic_friendly_id("-123"), None);
        assert_eq!(classic_friendly_id("1"), None);
        assert!(!is_friendly_id("1"));
        assert_eq!(classify_id("1"), IdKind::Ambiguous);
        assert_eq!(classify_id(""), IdKind::Friendly);
        assert!(!is_unfriendly_id("1"));
        assert!(!is_unfriendly_id("abc"));
        assert!(is_friendly_id_value(&IdValue::String("abc")));
        assert!(is_unfriendly_id_value(&IdValue::Integer(1)));
        assert!(is_unfriendly_id_value(&IdValue::Null));
        assert!(is_unfriendly_id_value(&IdValue::Sequence));
        assert!(!is_friendly_id_value(&IdValue::Integer(1)));
        assert!(!is_friendly_id_value(&IdValue::Map));
        assert_eq!(classify_value(&IdValue::Symbol("id")), IdKind::Unfriendly);
        assert_eq!(classify_value(&IdValue::String("123")), IdKind::Ambiguous);
    }

    #[test]
    fn custom_normalizer_hook_is_used_for_generation() {
        let store = FriendlyIdStore::new(FriendlyIdConfig::slugged("name"))
            .with_normalizer(|value| value.to_uppercase().replace(' ', "_"));
        let mut store = store;
        let id = store.create("Hello There").unwrap();
        assert_eq!(store.friendly_id(id), Some("HELLO_THERE"));
        let other = store.create("hello there").unwrap();
        let other_slug = store.friendly_id(other).unwrap();
        assert!(other_slug.starts_with("HELLO_THERE-"));
        assert_eq!(other_slug.len(), "HELLO_THERE-".len() + 36);
    }

    #[test]
    fn sequential_blank_candidates_stay_none_but_uuid_default_uses_uuid() {
        let mut uuid_store = FriendlyIdStore::new(FriendlyIdConfig::slugged("name"));
        let id = uuid_store.create("").unwrap();
        let slug = uuid_store.friendly_id(id).unwrap();
        assert_eq!(slug.len(), 36);
        let none_id = uuid_store.create_optional(None).unwrap();
        assert_eq!(uuid_store.friendly_id(none_id), None);

        let mut sequential = FriendlyIdStore::new(
            FriendlyIdConfig::slugged("slug_candidates").use_module(Module::SequentiallySlugged),
        );
        let empty = sequential
            .create_from_candidates(
                &BTreeMap::<String, String>::new(),
                &[Candidate::field("missing")],
                Scope::new(),
            )
            .unwrap_err();
        assert_eq!(empty, FriendlyIdError::MissingField("missing".into()));
        let id = sequential
            .create_from_normalized_candidates(&[], Scope::new())
            .unwrap();
        assert_eq!(sequential.friendly_id(id), None);
    }

    #[test]
    fn errors_have_readable_messages_and_to_param_routes() {
        let config = FriendlyIdConfig::slugged("name");
        assert_eq!(
            FriendlyIdError::RecordNotFound { id: "foo".into() }.to_string(),
            "can't find record with friendly id: \"foo\""
        );
        assert_eq!(
            to_param(Some("joe"), Some("12"), &config).as_deref(),
            Some("joe")
        );
        assert_eq!(
            to_param(Some("   "), Some("12"), &config).as_deref(),
            Some("12")
        );
        assert_eq!(to_param(None, None, &config), None);
        let default_routes = config.routes(Routes::Default);
        assert_eq!(
            to_param(Some("joe"), Some("12"), &default_routes).as_deref(),
            Some("12")
        );
    }
}
