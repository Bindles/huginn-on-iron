//! Cache store abstraction, fixed-window counting and Fail2Ban/Allow2Ban.

use std::collections::HashMap;

use super::core::AttackError;

/// A pluggable store for throttle and ban counters.
///
/// Keys passed to the store are already prefixed by [`Cache`] unless noted.
pub trait CacheStore {
    fn read(&self, key: &str, now: u64) -> Option<i64>;
    fn write(&mut self, key: &str, value: i64, expires_in: u64, now: u64);
    fn increment(&mut self, key: &str, amount: i64, expires_in: u64, now: u64) -> Option<i64>;
    fn delete(&mut self, key: &str);

    /// Delete all keys that start with `prefix`. Stores that cannot enumerate
    /// keys keep this default and let [`Cache::reset`] report the incompatibility.
    fn delete_matched(&mut self, prefix: &str) -> Result<(), AttackError> {
        let _ = prefix;
        Err(AttackError::IncompatibleStore(
            "configured store does not support delete_matched".to_string(),
        ))
    }
}

#[derive(Debug, Clone)]
struct StoredValue {
    value: i64,
    expires_at: u64,
}

impl StoredValue {
    fn live(&self, now: u64) -> bool {
        now < self.expires_at
    }
}

/// In-memory cache store with per-key expiry and caller-supplied time.
#[derive(Debug, Default, Clone)]
pub struct MemoryStore {
    entries: HashMap<String, StoredValue>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

impl CacheStore for MemoryStore {
    fn read(&self, key: &str, now: u64) -> Option<i64> {
        self.entries
            .get(key)
            .filter(|entry| entry.live(now))
            .map(|entry| entry.value)
    }

    fn write(&mut self, key: &str, value: i64, expires_in: u64, now: u64) {
        self.entries.insert(
            key.to_string(),
            StoredValue {
                value,
                expires_at: now.saturating_add(expires_in),
            },
        );
    }

    fn increment(&mut self, key: &str, amount: i64, expires_in: u64, now: u64) -> Option<i64> {
        if let Some(entry) = self.entries.get_mut(key).filter(|entry| entry.live(now)) {
            entry.value = entry.value.saturating_add(amount);
            return Some(entry.value);
        }
        self.write(key, amount, expires_in, now);
        Some(amount)
    }

    fn delete(&mut self, key: &str) {
        self.entries.remove(key);
    }

    fn delete_matched(&mut self, prefix: &str) -> Result<(), AttackError> {
        self.entries.retain(|key, _| !key.starts_with(prefix));
        Ok(())
    }
}

/// Rack::Attack-compatible cache wrapper with a key prefix and fixed windows.
pub struct Cache {
    store: Option<Box<dyn CacheStore>>,
    prefix: String,
    last_epoch_time: u64,
}

impl Default for Cache {
    fn default() -> Self {
        Self {
            store: Some(Box::new(MemoryStore::new())),
            prefix: "rack::attack".to_string(),
            last_epoch_time: 0,
        }
    }
}

impl Cache {
    /// A cache backed by [`MemoryStore`].
    pub fn new() -> Self {
        Self::default()
    }

    /// A cache without a store; operations return [`AttackError::MissingStore`].
    pub fn empty() -> Self {
        Self {
            store: None,
            prefix: "rack::attack".to_string(),
            last_epoch_time: 0,
        }
    }

    /// A cache backed by a custom store.
    pub fn with_store<S: CacheStore + 'static>(store: S) -> Self {
        Self {
            store: Some(Box::new(store)),
            prefix: "rack::attack".to_string(),
            last_epoch_time: 0,
        }
    }

    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    pub fn set_prefix(&mut self, prefix: &str) {
        self.prefix = prefix.to_string();
    }

    pub fn last_epoch_time(&self) -> u64 {
        self.last_epoch_time
    }

    pub fn store(&self) -> Option<&dyn CacheStore> {
        self.store.as_deref()
    }

    pub fn store_mut(&mut self) -> Option<&mut (dyn CacheStore + 'static)> {
        match self.store.as_deref_mut() {
            Some(store) => Some(store),
            None => None,
        }
    }

    pub fn set_store<S: CacheStore + 'static>(&mut self, store: S) {
        self.store = Some(Box::new(store));
    }

    pub fn clear_store(&mut self) {
        self.store = None;
    }

    /// Replace the store with another type-erased store.
    pub fn replace_store(&mut self, store: Option<Box<dyn CacheStore>>) {
        self.store = store;
    }

    fn require_store(&self) -> Result<&dyn CacheStore, AttackError> {
        self.store.as_deref().ok_or(AttackError::MissingStore)
    }

    fn require_store_mut(&mut self) -> Result<&mut (dyn CacheStore + 'static), AttackError> {
        self.store.as_deref_mut().ok_or(AttackError::MissingStore)
    }

    /// Read an unprefixed key.
    pub fn read(&self, unprefixed_key: &str, now: u64) -> Result<Option<i64>, AttackError> {
        let key = format!("{}:{}", self.prefix, unprefixed_key);
        Ok(self.require_store()?.read(&key, now))
    }

    /// Write an unprefixed key with an expiry in seconds.
    pub fn write(
        &mut self,
        unprefixed_key: &str,
        value: i64,
        expires_in: u64,
        now: u64,
    ) -> Result<(), AttackError> {
        let key = format!("{}:{}", self.prefix, unprefixed_key);
        self.require_store_mut()?
            .write(&key, value, expires_in, now);
        Ok(())
    }

    /// Increment a fixed-window counter and return its new value.
    pub fn count(
        &mut self,
        unprefixed_key: &str,
        period: u64,
        now: u64,
    ) -> Result<i64, AttackError> {
        self.last_epoch_time = now;
        let period = period.max(1);
        let window = now / period;
        let expires_in = period - (now % period) + 1;
        let key = format!("{}:{}:{}", self.prefix, window, unprefixed_key);
        let result = self
            .require_store_mut()?
            .increment(&key, 1, expires_in, now);
        if let Some(count) = result {
            return Ok(count);
        }
        self.require_store_mut()?.write(&key, 1, expires_in, now);
        Ok(1)
    }

    /// Reset the counter for the current fixed window.
    pub fn reset_count(
        &mut self,
        unprefixed_key: &str,
        period: u64,
        now: u64,
    ) -> Result<(), AttackError> {
        let period = period.max(1);
        let key = format!("{}:{}:{}", self.prefix, now / period, unprefixed_key);
        self.require_store_mut()?.delete(&key);
        Ok(())
    }

    /// Delete an unprefixed key.
    pub fn delete(&mut self, unprefixed_key: &str) -> Result<(), AttackError> {
        let key = format!("{}:{}", self.prefix, unprefixed_key);
        self.require_store_mut()?.delete(&key);
        Ok(())
    }

    /// Delete every cache entry under the configured prefix.
    pub fn reset(&mut self) -> Result<(), AttackError> {
        let prefix = self.prefix.clone();
        self.require_store_mut()?.delete_matched(&prefix)
    }
}

/// Which ban rule owns a counter and ban key prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BanKind {
    Fail2Ban,
    Allow2Ban,
}

impl BanKind {
    fn prefix(self) -> &'static str {
        match self {
            BanKind::Fail2Ban => "fail2ban",
            BanKind::Allow2Ban => "allow2ban",
        }
    }
}

/// Ban thresholds: `maxretry` failures within `findtime` seconds cause a ban
/// that lasts `bantime` seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BanOptions {
    pub bantime: u64,
    pub findtime: u64,
    pub maxretry: u64,
}

impl BanOptions {
    pub fn new(bantime: u64, findtime: u64, maxretry: u64) -> Self {
        Self {
            bantime,
            findtime,
            maxretry,
        }
    }
}

fn exceeds(count: i64, limit: u64) -> bool {
    count >= i64::try_from(limit).unwrap_or(i64::MAX)
}

pub(crate) fn ban_filter<F>(
    cache: &mut Cache,
    kind: BanKind,
    discriminator: &str,
    options: BanOptions,
    now: u64,
    failure: F,
) -> Result<bool, AttackError>
where
    F: FnOnce() -> bool,
{
    let prefix = kind.prefix();
    let ban_key = format!("{prefix}:ban:{discriminator}");
    if cache.read(&ban_key, now)?.is_some() {
        return Ok(true);
    }
    if !failure() {
        return Ok(false);
    }
    let count_key = format!("{prefix}:count:{discriminator}");
    let count = cache.count(&count_key, options.findtime.max(1), now)?;
    if exceeds(count, options.maxretry) {
        cache.write(&ban_key, 1, options.bantime, now)?;
    }
    Ok(matches!(kind, BanKind::Fail2Ban))
}

pub(crate) fn ban_reset(
    cache: &mut Cache,
    kind: BanKind,
    discriminator: &str,
    options: BanOptions,
    now: u64,
) -> Result<(), AttackError> {
    let prefix = kind.prefix();
    cache.reset_count(
        &format!("{prefix}:count:{discriminator}"),
        options.findtime.max(1),
        now,
    )?;
    cache.delete(&format!("{prefix}:ban:{discriminator}"))
}

pub(crate) fn ban_banned(
    cache: &Cache,
    kind: BanKind,
    discriminator: &str,
    now: u64,
) -> Result<bool, AttackError> {
    Ok(cache
        .read(&format!("{}:ban:{discriminator}", kind.prefix()), now)?
        .is_some())
}

/// Fail2Ban: a failing request is blocked immediately; after `maxretry`
/// failures within `findtime`, all requests for the discriminator are blocked
/// for `bantime` seconds.
pub struct Fail2Ban;

impl Fail2Ban {
    pub fn filter<F>(
        cache: &mut Cache,
        discriminator: &str,
        options: BanOptions,
        now: u64,
        failure: F,
    ) -> Result<bool, AttackError>
    where
        F: FnOnce() -> bool,
    {
        ban_filter(
            cache,
            BanKind::Fail2Ban,
            discriminator,
            options,
            now,
            failure,
        )
    }

    pub fn reset(
        cache: &mut Cache,
        discriminator: &str,
        options: BanOptions,
        now: u64,
    ) -> Result<(), AttackError> {
        ban_reset(cache, BanKind::Fail2Ban, discriminator, options, now)
    }

    pub fn banned(cache: &Cache, discriminator: &str, now: u64) -> Result<bool, AttackError> {
        ban_banned(cache, BanKind::Fail2Ban, discriminator, now)
    }
}

/// Allow2Ban: qualifying requests are counted and allowed; once the limit is
/// reached the discriminator is banned for the following requests.
pub struct Allow2Ban;

impl Allow2Ban {
    pub fn filter<F>(
        cache: &mut Cache,
        discriminator: &str,
        options: BanOptions,
        now: u64,
        failure: F,
    ) -> Result<bool, AttackError>
    where
        F: FnOnce() -> bool,
    {
        ban_filter(
            cache,
            BanKind::Allow2Ban,
            discriminator,
            options,
            now,
            failure,
        )
    }

    pub fn reset(
        cache: &mut Cache,
        discriminator: &str,
        options: BanOptions,
        now: u64,
    ) -> Result<(), AttackError> {
        ban_reset(cache, BanKind::Allow2Ban, discriminator, options, now)
    }

    pub fn banned(cache: &Cache, discriminator: &str, now: u64) -> Result<bool, AttackError> {
        ban_banned(cache, BanKind::Allow2Ban, discriminator, now)
    }
}
