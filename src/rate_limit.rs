//! Sliding-window in-memory rate limiting for API keys and the client's IP.
//!
//! Every key (or key group) keeps a log of send times inside a rolling window (default
//! 60 s), and so does the client's single egress IP (Torn does not allow proxies, so there
//! is exactly one IP budget, default 5000 requests per window). A slot is free when fewer than
//! the limit of sends happened in the last window, so bursts can never exceed the limit in any
//! 60 s span (unlike calendar minutes, which allow 2x across a minute boundary).

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Mutex;
use std::time::Duration;

/// Torn's documented per-IP limit: 5,000 requests per minute.
pub const DEFAULT_PER_IP_PER_MINUTE: u32 = 5000;

#[derive(Debug, Clone, Eq, PartialEq)]
/// Rate-limit bounds applied by [`RateLimiter`].
pub struct RateLimitConfig {
    /// Maximum requests per key (or key group) per window. Torn allows 100 per minute.
    pub per_key_per_minute: u32,
    /// Maximum total requests from this client's IP per window, across every key.
    pub per_ip_per_minute: u32,
    /// Length of the rolling window (default 60 s).
    pub window: Duration,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            per_key_per_minute: 100,
            per_ip_per_minute: DEFAULT_PER_IP_PER_MINUTE,
            window: Duration::from_secs(60),
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
/// Result of a rate-limit acquisition attempt.
pub enum AcquireResult {
    /// Request slot acquired.
    Acquired,
    /// Request must wait until the provided duration elapses.
    Wait {
        /// Duration remaining until the next available slot.
        duration: Duration,
    },
}

/// In-memory sliding-window limiter shared by the executor (thread-safe).
pub struct RateLimiter {
    config: RateLimitConfig,
    state: Mutex<RateLimitState>,
}

impl std::fmt::Debug for RateLimiter {
    // Manual impl: the limiter state is keyed by raw API keys.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let keys = self
            .state
            .lock()
            .map(|state| {
                state
                    .key_logs
                    .iter()
                    .map(|(key, log)| (crate::redact::key_hint(key), log.len()))
                    .collect::<BTreeMap<_, _>>()
            })
            .unwrap_or_default();
        f.debug_struct("RateLimiter")
            .field("config", &self.config)
            .field("key_window_counts", &keys)
            .finish_non_exhaustive()
    }
}

#[derive(Default)]
struct RateLimitState {
    /// Send log per budget (a key, or the first key of its group).
    key_logs: HashMap<String, VecDeque<u64>>,
    ip_log: VecDeque<u64>,
    key_blocked_until: HashMap<String, u64>,
    /// key -> budget id for grouped keys.
    groups: HashMap<String, String>,
}

impl RateLimitState {
    fn budget(&self, key: &str) -> String {
        self.groups
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }
}

fn prune(log: &mut VecDeque<u64>, now_ms: u64, window_ms: u64) {
    while log
        .front()
        .is_some_and(|sent| sent.saturating_add(window_ms) <= now_ms)
    {
        log.pop_front();
    }
}

/// Milliseconds until `log` has a free slot under `limit`.
fn log_wait(log: Option<&VecDeque<u64>>, limit: u32, now_ms: u64, window_ms: u64) -> u64 {
    let Some(log) = log else { return 0 };
    let in_window = log
        .iter()
        .filter(|sent| sent.saturating_add(window_ms) > now_ms)
        .count();
    if in_window < limit as usize {
        return 0;
    }
    // The (in_window - limit + 1)-th oldest entry must expire.
    let index = in_window - limit as usize;
    let oldest_needed = log
        .iter()
        .filter(|sent| sent.saturating_add(window_ms) > now_ms)
        .nth(index)
        .copied()
        .unwrap_or(now_ms);
    oldest_needed
        .saturating_add(window_ms)
        .saturating_sub(now_ms)
}

impl RateLimiter {
    /// Creates a limiter with the provided configuration.
    pub fn new(config: RateLimitConfig) -> Self {
        Self {
            config,
            state: Mutex::new(RateLimitState::default()),
        }
    }

    /// Returns the limiter configuration.
    pub fn config(&self) -> &RateLimitConfig {
        &self.config
    }

    fn window_ms(&self) -> u64 {
        self.config.window.as_millis() as u64
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, RateLimitState> {
        self.state
            .lock()
            .expect("rate limiter state mutex should not be poisoned")
    }

    /// Declares groups of keys that belong to the same Torn user and share one budget.
    pub fn set_key_groups(&self, groups: &[Vec<String>]) {
        let mut state = self.lock();
        for group in groups {
            let Some(first) = group.first() else { continue };
            for key in group {
                state.groups.insert(key.clone(), first.clone());
            }
        }
    }

    /// Milliseconds until `key` may send (0 = now): the later of its key budget and the IP budget.
    pub fn wait_ms(&self, key: &str, now_ms: u64) -> u64 {
        let state = self.lock();
        self.wait_ms_locked(&state, key, now_ms)
    }

    fn wait_ms_locked(&self, state: &RateLimitState, key: &str, now_ms: u64) -> u64 {
        let window = self.window_ms();
        let budget = state.budget(key);
        let key_wait = log_wait(
            state.key_logs.get(&budget),
            self.config.per_key_per_minute,
            now_ms,
            window,
        );
        let ip_wait = log_wait(
            Some(&state.ip_log),
            self.config.per_ip_per_minute,
            now_ms,
            window,
        );
        let key_blocked = state
            .key_blocked_until
            .get(&budget)
            .map_or(0, |until| until.saturating_sub(now_ms));
        key_wait.max(ip_wait).max(key_blocked)
    }

    /// Attempts to take a slot for `key` at `now_ms` (Unix milliseconds).
    pub fn try_acquire_ms(&self, key: &str, now_ms: u64) -> AcquireResult {
        let mut state = self.lock();
        let wait = self.wait_ms_locked(&state, key, now_ms);
        if wait > 0 {
            return AcquireResult::Wait {
                duration: Duration::from_millis(wait),
            };
        }
        self.record_locked(&mut state, key, now_ms);
        AcquireResult::Acquired
    }

    fn record_locked(&self, state: &mut RateLimitState, key: &str, at_ms: u64) {
        let window = self.window_ms();
        let budget = state.budget(key);
        let log = state.key_logs.entry(budget).or_default();
        insert_sorted(log, at_ms);
        prune(log, at_ms, window);
        insert_sorted(&mut state.ip_log, at_ms);
        prune(&mut state.ip_log, at_ms, window);
    }

    /// Records a send that already happened (for example before a process restart).
    pub fn record_send_ms(&self, key: &str, at_ms: u64) {
        let mut state = self.lock();
        let budget = state.budget(key);
        insert_sorted(state.key_logs.entry(budget).or_default(), at_ms);
        insert_sorted(&mut state.ip_log, at_ms);
    }

    /// Marks a key (group) rate-limited after Torn code 5 until its window frees.
    ///
    /// Returns the time (Unix ms) at which the key may send again.
    pub fn mark_key_rate_limited_ms(&self, key: &str, now_ms: u64) -> u64 {
        let mut state = self.lock();
        let budget = state.budget(key);
        let window = self.window_ms();
        let until = state
            .key_logs
            .get(&budget)
            .and_then(|log| {
                log.iter()
                    .copied()
                    .find(|sent| sent.saturating_add(window) > now_ms)
            })
            .map_or(now_ms.saturating_add(window), |oldest| {
                oldest.saturating_add(window)
            });
        state.key_blocked_until.insert(budget, until);
        until
    }

    /// Time (Unix ms) until which the key is rate-limited by Torn, if in the future.
    pub fn key_blocked_until(&self, key: &str, now_ms: u64) -> Option<u64> {
        let state = self.lock();
        let budget = state.budget(key);
        state
            .key_blocked_until
            .get(&budget)
            .copied()
            .filter(|until| *until > now_ms)
    }

    /// Remaining sends for `key` (its group budget) in the current window.
    pub fn remaining_for_key(&self, key: &str, now_ms: u64) -> u32 {
        let state = self.lock();
        let budget = state.budget(key);
        let window = self.window_ms();
        let used = state.key_logs.get(&budget).map_or(0, |log| {
            log.iter()
                .filter(|sent| sent.saturating_add(window) > now_ms)
                .count()
        });
        self.config.per_key_per_minute.saturating_sub(used as u32)
    }

    /// Remaining sends for this client's IP in the current window.
    pub fn remaining_ip(&self, now_ms: u64) -> u32 {
        let state = self.lock();
        let window = self.window_ms();
        let used = state
            .ip_log
            .iter()
            .filter(|sent| sent.saturating_add(window) > now_ms)
            .count();
        self.config.per_ip_per_minute.saturating_sub(used as u32)
    }

    /// Attempts to acquire a slot for the given key at `unix_seconds`.
    pub fn try_acquire_at_unix_seconds(&self, key: &str, unix_seconds: u64) -> AcquireResult {
        self.try_acquire_ms(key, unix_seconds.saturating_mul(1000))
    }

    /// Marks a key as exhausted (Torn code 5) at `unix_seconds`.
    pub fn mark_key_exhausted_at_unix_seconds(&self, key: &str, unix_seconds: u64) {
        self.mark_key_rate_limited_ms(key, unix_seconds.saturating_mul(1000));
    }
}

fn insert_sorted(log: &mut VecDeque<u64>, at_ms: u64) {
    let index = log.partition_point(|sent| *sent <= at_ms);
    log.insert(index, at_ms);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limiter(per_key: u32, per_ip: u32) -> RateLimiter {
        RateLimiter::new(RateLimitConfig {
            per_key_per_minute: per_key,
            per_ip_per_minute: per_ip,
            ..RateLimitConfig::default()
        })
    }

    #[test]
    fn per_key_limit_is_a_sliding_window() {
        let limiter = limiter(2, 1000);
        assert_eq!(
            limiter.try_acquire_ms("key-a", 10_000),
            AcquireResult::Acquired
        );
        assert_eq!(
            limiter.try_acquire_ms("key-a", 30_000),
            AcquireResult::Acquired
        );
        // A calendar-minute limiter would allow this at 60 s; the window frees at 70 s.
        assert_eq!(
            limiter.try_acquire_ms("key-a", 60_000),
            AcquireResult::Wait {
                duration: Duration::from_secs(10)
            }
        );
        assert_eq!(
            limiter.try_acquire_ms("key-a", 70_000),
            AcquireResult::Acquired
        );
        assert_eq!(limiter.remaining_for_key("key-a", 70_000), 0);
    }

    #[test]
    fn enforces_per_ip_limit_across_keys() {
        let limiter = limiter(100, 2);
        assert_eq!(
            limiter.try_acquire_at_unix_seconds("key-a", 10),
            AcquireResult::Acquired
        );
        assert_eq!(
            limiter.try_acquire_at_unix_seconds("key-b", 10),
            AcquireResult::Acquired
        );
        assert_eq!(
            limiter.try_acquire_at_unix_seconds("key-c", 10),
            AcquireResult::Wait {
                duration: Duration::from_secs(60)
            }
        );
    }

    #[test]
    fn code_5_blocks_until_the_oldest_send_expires() {
        let limiter = limiter(100, 1000);
        limiter.record_send_ms("key-a", 0);
        assert_eq!(
            limiter.try_acquire_ms("key-a", 1_000),
            AcquireResult::Acquired
        );
        assert_eq!(limiter.mark_key_rate_limited_ms("key-a", 1_000), 60_000);
        assert_eq!(limiter.wait_ms("key-a", 1_000), 59_000);
        assert_eq!(limiter.key_blocked_until("key-a", 1_000), Some(60_000));
        assert_eq!(limiter.wait_ms("key-b", 1_000), 0);
    }

    #[test]
    fn key_groups_share_one_budget() {
        let limiter = limiter(2, 1000);
        limiter.set_key_groups(&[vec!["key-a".into(), "key-b".into()]]);
        limiter.record_send_ms("key-a", 10_000);
        limiter.record_send_ms("key-b", 30_000);
        assert_eq!(limiter.wait_ms("key-a", 45_000), 25_000);
        assert_eq!(limiter.wait_ms("key-b", 45_000), 25_000);
    }

    #[test]
    fn default_ip_budget_is_torns_5000_per_minute() {
        let config = RateLimitConfig::default();
        assert_eq!(config.per_ip_per_minute, 5000);
        assert_eq!(config.per_key_per_minute, 100);
        let limiter = RateLimiter::new(config);
        assert_eq!(limiter.remaining_ip(0), 5000);
        assert_eq!(limiter.try_acquire_ms("key-a", 0), AcquireResult::Acquired);
        assert_eq!(limiter.remaining_ip(0), 4999);
        assert_eq!(limiter.remaining_ip(60_000), 5000);
    }
}
