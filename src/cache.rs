//! Optional response cache.
//!
//! Off by default. Enable it with [`crate::ExecutorConfig::cache`] or
//! [`crate::RequestExecutor::with_cache`]. Successful JSON responses are stored for the
//! operation's upstream cache duration (parsed from the spec, see
//! [`crate::access::OperationInfo::upstream_cache_ttl_secs`]) on every call path (facades,
//! exact operations, raw calls, pagers), else for the fallback TTL: the spec's documented
//! global response cache of [`DEFAULT_FALLBACK_TTL`](crate::cache::DEFAULT_FALLBACK_TTL) (29 s) unless configured otherwise.
//! Errors are never cached.
//!
//! Cache keys contain the request path and query (never the API key) plus the identity of the
//! key that sends the request: its owner id when known (`key/info` detection), else a
//! fingerprint of the key. A response fetched with one key is never served to a request sent
//! with a key of a different owner.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Fallback TTL for operations without documented upstream cache metadata: the spec's info
/// section documents that every response is cached for 29 seconds.
pub const DEFAULT_FALLBACK_TTL: Duration = Duration::from_secs(29);

/// Cache settings for [`crate::ExecutorConfig::cache`].
#[derive(Clone)]
pub struct CacheConfig {
    /// Cache backend.
    pub backend: Arc<dyn ResponseCache>,
    /// TTL for operations without upstream cache metadata (default [`DEFAULT_FALLBACK_TTL`]).
    pub fallback_ttl: Duration,
}

impl CacheConfig {
    /// In-memory cache with the default fallback TTL.
    pub fn in_memory(max_entries: usize) -> Self {
        Self::new(Arc::new(InMemoryCache::new(max_entries)))
    }

    /// Uses `backend` with the default fallback TTL.
    pub fn new(backend: Arc<dyn ResponseCache>) -> Self {
        Self {
            backend,
            fallback_ttl: DEFAULT_FALLBACK_TTL,
        }
    }

    /// Overrides the fallback TTL.
    pub fn with_fallback_ttl(mut self, ttl: Duration) -> Self {
        self.fallback_ttl = ttl;
        self
    }
}

impl fmt::Debug for CacheConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CacheConfig")
            .field("fallback_ttl", &self.fallback_ttl)
            .finish_non_exhaustive()
    }
}

use serde_json::Value;

/// Pluggable cache backend.
pub trait ResponseCache: Send + Sync {
    /// Returns a stored, unexpired value.
    fn get(&self, key: &str, now_ms: u64) -> Option<Value>;
    /// Stores `value` until `expires_at_ms` (Unix milliseconds).
    fn put(&self, key: &str, value: Value, expires_at_ms: u64);
}

/// In-memory TTL cache with a size bound (oldest-expiry entries are evicted first).
pub struct InMemoryCache {
    entries: Mutex<HashMap<String, (u64, Value)>>,
    max_entries: usize,
}

impl InMemoryCache {
    /// Creates a cache holding at most `max_entries` responses.
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
            max_entries: max_entries.max(1),
        }
    }

    /// Number of stored entries (including expired ones not yet evicted).
    pub fn len(&self) -> usize {
        self.entries.lock().map(|e| e.len()).unwrap_or_default()
    }

    /// Whether the cache is empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Default for InMemoryCache {
    fn default() -> Self {
        Self::new(1024)
    }
}

impl fmt::Debug for InMemoryCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InMemoryCache")
            .field("entries", &self.len())
            .field("max_entries", &self.max_entries)
            .finish()
    }
}

impl ResponseCache for InMemoryCache {
    fn get(&self, key: &str, now_ms: u64) -> Option<Value> {
        let mut entries = self.entries.lock().ok()?;
        match entries.get(key) {
            Some((expires, value)) if *expires > now_ms => Some(value.clone()),
            Some(_) => {
                entries.remove(key);
                None
            }
            None => None,
        }
    }

    fn put(&self, key: &str, value: Value, expires_at_ms: u64) {
        let Ok(mut entries) = self.entries.lock() else {
            return;
        };
        if entries.len() >= self.max_entries && !entries.contains_key(key) {
            if let Some(oldest) = entries
                .iter()
                .min_by_key(|(_, (expires, _))| *expires)
                .map(|(k, _)| k.clone())
            {
                entries.remove(&oldest);
            }
        }
        entries.insert(key.to_string(), (expires_at_ms, value));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_expire_and_are_bounded() {
        let cache = InMemoryCache::new(1);
        cache.put("a", Value::from(1), 100);
        assert_eq!(cache.get("a", 50), Some(Value::from(1)));
        assert_eq!(cache.get("a", 100), None);
        cache.put("a", Value::from(1), 100);
        cache.put("b", Value::from(2), 200);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get("b", 0), Some(Value::from(2)));
    }
}
