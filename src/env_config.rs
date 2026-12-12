//! Environment-based runtime configuration loading.

use std::time::Duration;

use thiserror::Error;

use crate::executor::ExecutorConfig;

/// Environment variable containing comma-separated API keys.
pub const ENV_API_KEYS: &str = "TORN_API_KEYS";
/// Environment variable containing a single API key fallback.
pub const ENV_API_KEY: &str = "TORN_API_KEY";
/// Environment variable overriding v2 API base URL.
pub const ENV_BASE_URL_V2: &str = "TORN_API_BASE_URL_V2";
/// Environment variable overriding v1 API base URL.
pub const ENV_BASE_URL_V1: &str = "TORN_API_BASE_URL_V1";
/// Environment variable overriding HTTP timeout in seconds.
pub const ENV_HTTP_TIMEOUT_SECS: &str = "TORN_HTTP_TIMEOUT_SECS";
/// Environment variable overriding HTTP user agent.
pub const ENV_USER_AGENT: &str = "TORN_USER_AGENT";
/// Environment variable overriding max request attempts.
pub const ENV_MAX_ATTEMPTS: &str = "TORN_MAX_ATTEMPTS";
/// Environment variable overriding network retry backoff in milliseconds.
pub const ENV_NETWORK_RETRY_BACKOFF_MS: &str = "TORN_NETWORK_RETRY_BACKOFF_MS";
/// Environment variable overriding per-key requests/minute.
pub const ENV_RATE_LIMIT_PER_KEY: &str = "TORN_RATE_LIMIT_PER_KEY_PER_MIN";
/// Environment variable overriding per-IP requests/minute.
pub const ENV_RATE_LIMIT_PER_IP: &str = "TORN_RATE_LIMIT_PER_IP_PER_MIN";
/// Environment variable overriding max concurrent in-flight requests.
pub const ENV_MAX_IN_FLIGHT: &str = "TORN_MAX_IN_FLIGHT";
/// Environment variable selecting the client-wide decode mode: `tolerant` (default) or
/// `strict`.
pub const ENV_VALIDATION: &str = "TORN_VALIDATION";
/// `true` opts in to Torn's v2 HTTP status codes ([`crate::ExecutorConfig::http_status_codes`]).
pub const ENV_HTTP_STATUS_CODES: &str = "TORN_HTTP_STATUS_CODES";
/// Environment variable enabling the in-memory response cache with this fallback TTL in
/// seconds; upstream cache durations still apply where the spec documents them.
pub const ENV_CACHE_TTL_SECS: &str = "TORN_CACHE_TTL_SECS";

#[derive(Clone)]
/// Fully parsed runtime configuration used to initialize a client.
///
/// `Debug` prints only redacted key hints.
pub struct RuntimeEnvConfig {
    /// Parsed API keys.
    pub api_keys: Vec<String>,
    /// Executor runtime configuration built from env defaults and overrides.
    pub executor_config: ExecutorConfig,
}

impl std::fmt::Debug for RuntimeEnvConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuntimeEnvConfig")
            .field(
                "api_keys",
                &self
                    .api_keys
                    .iter()
                    .map(|key| crate::redact::key_hint(key))
                    .collect::<Vec<_>>(),
            )
            .field("executor_config", &self.executor_config)
            .finish()
    }
}

impl RuntimeEnvConfig {
    /// Loads runtime config from the process environment and an optional `./.env` file in the
    /// working directory: the process environment wins, blank values count as unset
    /// (so a blank process variable falls back to `.env`), and an invalid value fails with an
    /// error naming the variable. The process environment is not modified.
    pub fn from_env() -> Result<Self, EnvConfigError> {
        let dotenv = read_dotenv(std::path::Path::new(".env"));
        load_runtime_from_lookup(|name| {
            std::env::var(name)
                .ok()
                .filter(|value| !value.trim().is_empty())
                .or_else(|| dotenv.get(name).cloned())
        })
    }
}

/// Parses a `.env` file into a map; a missing or unreadable file is empty. Blank values are
/// dropped (treated as unset).
fn read_dotenv(path: &std::path::Path) -> std::collections::BTreeMap<String, String> {
    let Ok(iter) = dotenvy::from_path_iter(path) else {
        return Default::default();
    };
    iter.filter_map(Result::ok)
        .filter(|(_, value)| !value.trim().is_empty())
        .collect()
}

#[derive(Debug, Error)]
/// Errors produced while loading environment configuration.
pub enum EnvConfigError {
    /// No API keys were found in either the multi-key or single-key environment variable.
    #[error(
        "no Torn API keys found in environment; set '{api_keys_var}' (comma-separated) or '{api_key_var}'"
    )]
    MissingApiKeys {
        /// Name of the comma-separated API key environment variable.
        api_keys_var: &'static str,
        /// Name of the single API key fallback environment variable.
        api_key_var: &'static str,
    },
    /// An environment variable contained an invalid value.
    #[error("invalid value for env var '{var_name}': '{value}' ({reason})")]
    InvalidEnvValue {
        /// Name of the invalid environment variable.
        var_name: &'static str,
        /// Raw value read from the environment.
        value: String,
        /// Parse/validation error reason.
        reason: String,
    },
}

fn load_runtime_from_lookup<F>(lookup: F) -> Result<RuntimeEnvConfig, EnvConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    let api_keys = read_api_keys(&lookup)?;
    let mut config = ExecutorConfig::default();

    if let Some(value) = lookup(ENV_BASE_URL_V2).filter(|v| !v.trim().is_empty()) {
        config.base_url_v2 = value.trim().to_string();
    }
    if let Some(value) = lookup(ENV_BASE_URL_V1).filter(|v| !v.trim().is_empty()) {
        config.base_url_v1 = value.trim().to_string();
    }
    if let Some(value) = lookup(ENV_USER_AGENT).filter(|v| !v.trim().is_empty()) {
        config.user_agent = value.trim().to_string();
    }

    if let Some(timeout_secs) = parse_u64_env(&lookup, ENV_HTTP_TIMEOUT_SECS)? {
        config.timeout = Duration::from_secs(timeout_secs);
    }
    if let Some(max_attempts) = parse_u32_env(&lookup, ENV_MAX_ATTEMPTS)? {
        config.max_attempts = max_attempts;
    }
    if let Some(backoff_ms) = parse_u64_env(&lookup, ENV_NETWORK_RETRY_BACKOFF_MS)? {
        config.network_retry_backoff = Duration::from_millis(backoff_ms);
    }
    if let Some(per_key) = parse_u32_env(&lookup, ENV_RATE_LIMIT_PER_KEY)? {
        ensure_nonzero_u32(ENV_RATE_LIMIT_PER_KEY, per_key)?;
        config.rate_limits.per_key_per_minute = per_key;
    }
    if let Some(per_ip) = parse_u32_env(&lookup, ENV_RATE_LIMIT_PER_IP)? {
        ensure_nonzero_u32(ENV_RATE_LIMIT_PER_IP, per_ip)?;
        config.rate_limits.per_ip_per_minute = per_ip;
    }
    if let Some(max_in_flight) = parse_u32_env(&lookup, ENV_MAX_IN_FLIGHT)? {
        ensure_nonzero_u32(ENV_MAX_IN_FLIGHT, max_in_flight)?;
        config.max_in_flight = max_in_flight as usize;
    }
    if let Some(ttl) = parse_u64_env(&lookup, ENV_CACHE_TTL_SECS)? {
        ensure_nonzero_u32(ENV_CACHE_TTL_SECS, u32::try_from(ttl).unwrap_or(u32::MAX))?;
        config.cache = Some(
            crate::cache::CacheConfig::in_memory(1024).with_fallback_ttl(Duration::from_secs(ttl)),
        );
    }
    if let Some(value) = lookup(ENV_VALIDATION).filter(|v| !v.trim().is_empty()) {
        config.decode_mode = match value.trim().to_ascii_lowercase().as_str() {
            "tolerant" => crate::decode::DecodeMode::Tolerant,
            "strict" => crate::decode::DecodeMode::Strict,
            other => {
                return Err(EnvConfigError::InvalidEnvValue {
                    var_name: ENV_VALIDATION,
                    value: other.to_string(),
                    reason: "expected 'tolerant' or 'strict'".to_string(),
                });
            }
        };
    }

    if let Some(value) = lookup(ENV_HTTP_STATUS_CODES).filter(|v| !v.trim().is_empty()) {
        config.http_status_codes = match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => true,
            "0" | "false" | "no" | "off" => false,
            other => {
                return Err(EnvConfigError::InvalidEnvValue {
                    var_name: ENV_HTTP_STATUS_CODES,
                    value: other.to_string(),
                    reason: "expected 'true' or 'false'".to_string(),
                });
            }
        };
    }

    Ok(RuntimeEnvConfig {
        api_keys,
        executor_config: config,
    })
}

fn read_api_keys<F>(lookup: &F) -> Result<Vec<String>, EnvConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    if let Some(keys_value) = lookup(ENV_API_KEYS).filter(|v| !v.trim().is_empty()) {
        let keys = keys_value
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
            .collect::<Vec<_>>();
        if !keys.is_empty() {
            return Ok(keys);
        }
    }

    if let Some(single_key) = lookup(ENV_API_KEY).filter(|v| !v.trim().is_empty()) {
        return Ok(vec![single_key.trim().to_string()]);
    }

    Err(EnvConfigError::MissingApiKeys {
        api_keys_var: ENV_API_KEYS,
        api_key_var: ENV_API_KEY,
    })
}

fn parse_u32_env<F>(lookup: &F, var_name: &'static str) -> Result<Option<u32>, EnvConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    let Some(value) = lookup(var_name).filter(|v| !v.trim().is_empty()) else {
        return Ok(None);
    };
    let trimmed = value.trim();
    trimmed
        .parse::<u32>()
        .map(Some)
        .map_err(|_| EnvConfigError::InvalidEnvValue {
            var_name,
            value: trimmed.to_string(),
            reason: "expected unsigned integer".to_string(),
        })
}

fn parse_u64_env<F>(lookup: &F, var_name: &'static str) -> Result<Option<u64>, EnvConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    let Some(value) = lookup(var_name).filter(|v| !v.trim().is_empty()) else {
        return Ok(None);
    };
    let trimmed = value.trim();
    trimmed
        .parse::<u64>()
        .map(Some)
        .map_err(|_| EnvConfigError::InvalidEnvValue {
            var_name,
            value: trimmed.to_string(),
            reason: "expected unsigned integer".to_string(),
        })
}

fn ensure_nonzero_u32(var_name: &'static str, value: u32) -> Result<(), EnvConfigError> {
    if value == 0 {
        return Err(EnvConfigError::InvalidEnvValue {
            var_name,
            value: value.to_string(),
            reason: "must be greater than zero".to_string(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::rate_limit::RateLimitConfig;

    fn load_from_map(
        values: BTreeMap<&'static str, &'static str>,
    ) -> Result<RuntimeEnvConfig, EnvConfigError> {
        load_runtime_from_lookup(|name| values.get(name).map(|value| value.to_string()))
    }

    #[test]
    fn parses_env_with_multiple_keys_and_custom_limits() {
        let mut values = BTreeMap::new();
        values.insert(ENV_API_KEYS, "k1,k2 , k3");
        values.insert(ENV_BASE_URL_V2, "https://api.torn.com/v2");
        values.insert(ENV_BASE_URL_V1, "https://api.torn.com");
        values.insert(ENV_HTTP_TIMEOUT_SECS, "45");
        values.insert(ENV_USER_AGENT, "sdk-test/1.0");
        values.insert(ENV_MAX_ATTEMPTS, "5");
        values.insert(ENV_NETWORK_RETRY_BACKOFF_MS, "300");
        values.insert(ENV_RATE_LIMIT_PER_KEY, "90");
        values.insert(ENV_RATE_LIMIT_PER_IP, "900");
        values.insert(ENV_MAX_IN_FLIGHT, "12");

        let runtime = load_from_map(values).expect("env parse should succeed");
        assert_eq!(runtime.api_keys, vec!["k1", "k2", "k3"]);
        assert_eq!(runtime.executor_config.timeout, Duration::from_secs(45));
        assert_eq!(runtime.executor_config.user_agent, "sdk-test/1.0");
        assert_eq!(runtime.executor_config.max_attempts, 5);
        assert_eq!(
            runtime.executor_config.network_retry_backoff,
            Duration::from_millis(300)
        );
        assert_eq!(
            runtime.executor_config.rate_limits,
            RateLimitConfig {
                per_key_per_minute: 90,
                per_ip_per_minute: 900,
                ..RateLimitConfig::default()
            }
        );
        assert_eq!(runtime.executor_config.max_in_flight, 12);
    }

    #[test]
    fn validation_mode_and_blank_values() {
        // TORN_VALIDATION sets the client-wide decode mode.
        let mut values = BTreeMap::new();
        values.insert(ENV_API_KEY, "single-key");
        values.insert(ENV_VALIDATION, "Strict");
        let runtime = load_from_map(values).expect("strict parses");
        assert_eq!(
            runtime.executor_config.decode_mode,
            crate::decode::DecodeMode::Strict
        );
        let mut values = BTreeMap::new();
        values.insert(ENV_API_KEY, "single-key");
        values.insert(ENV_VALIDATION, "loose");
        match load_from_map(values).expect_err("invalid mode") {
            EnvConfigError::InvalidEnvValue { var_name, .. } => {
                assert_eq!(var_name, ENV_VALIDATION)
            }
            other => panic!("{other:?}"),
        }
        // Blank values are unset everywhere (blank TORN_API_KEYS falls back).
        let mut values = BTreeMap::new();
        values.insert(ENV_API_KEYS, " , ");
        values.insert(ENV_API_KEY, "single-key");
        values.insert(ENV_MAX_ATTEMPTS, "   ");
        values.insert(ENV_VALIDATION, "");
        let runtime = load_from_map(values).expect("blanks are unset");
        assert_eq!(runtime.api_keys, vec!["single-key"]);
        assert_eq!(
            runtime.executor_config.max_attempts,
            crate::errors::DEFAULT_MAX_ATTEMPTS
        );
    }

    #[test]
    fn cache_ttl_from_env_and_no_proxy_variable() {
        // TORN_CACHE_TTL_SECS. Proxies are not supported, so TORN_PROXY_URL is ignored.
        let mut values = BTreeMap::new();
        values.insert(ENV_API_KEY, "single-key");
        values.insert("TORN_PROXY_URL", "http://user:pw@proxy.example:8080");
        values.insert(ENV_CACHE_TTL_SECS, "45");
        let runtime = load_from_map(values).expect("valid");
        let cache = runtime
            .executor_config
            .cache
            .as_ref()
            .expect("cache enabled");
        assert_eq!(cache.fallback_ttl, Duration::from_secs(45));
        assert!(!format!("{runtime:?}").contains("proxy.example"));

        let mut values = BTreeMap::new();
        values.insert(ENV_API_KEY, "single-key");
        values.insert(ENV_CACHE_TTL_SECS, "  ");
        let runtime = load_from_map(values).expect("blanks are unset");
        assert!(runtime.executor_config.cache.is_none());

        for (name, value) in [(ENV_CACHE_TTL_SECS, "soon"), (ENV_CACHE_TTL_SECS, "0")] {
            let mut values = BTreeMap::new();
            values.insert(ENV_API_KEY, "single-key");
            values.insert(name, value);
            match load_from_map(values).expect_err("invalid") {
                EnvConfigError::InvalidEnvValue {
                    var_name, value, ..
                } => {
                    assert_eq!(var_name, name);
                    assert!(!value.contains("secretpw"));
                }
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn dotenv_file_is_parsed_with_blank_values_dropped() {
        let dir = std::env::temp_dir().join(format!("torn-dotenv-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(".env");
        std::fs::write(
            &path,
            "TORN_API_KEY=from-file
TORN_MAX_ATTEMPTS=
# comment
",
        )
        .unwrap();
        let parsed = read_dotenv(&path);
        assert_eq!(
            parsed.get(ENV_API_KEY).map(String::as_str),
            Some("from-file")
        );
        assert!(!parsed.contains_key(ENV_MAX_ATTEMPTS));
        assert!(read_dotenv(&dir.join("missing.env")).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn falls_back_to_single_api_key_var() {
        let mut values = BTreeMap::new();
        values.insert(ENV_API_KEY, "single-key");

        let runtime = load_from_map(values).expect("env parse should succeed");
        assert_eq!(runtime.api_keys, vec!["single-key"]);
    }

    #[test]
    fn errors_when_no_keys_are_present() {
        let err = load_from_map(BTreeMap::new()).expect_err("should fail");
        assert!(matches!(err, EnvConfigError::MissingApiKeys { .. }));
    }

    #[test]
    fn errors_on_invalid_numeric_values() {
        let mut values = BTreeMap::new();
        values.insert(ENV_API_KEY, "single-key");
        values.insert(ENV_MAX_ATTEMPTS, "abc");
        let err = load_from_map(values).expect_err("should fail");
        assert!(matches!(err, EnvConfigError::InvalidEnvValue { .. }));
    }

    #[test]
    fn errors_on_zero_limits_that_would_block_execution() {
        for var_name in [
            ENV_RATE_LIMIT_PER_KEY,
            ENV_RATE_LIMIT_PER_IP,
            ENV_MAX_IN_FLIGHT,
        ] {
            let mut values = BTreeMap::new();
            values.insert(ENV_API_KEY, "single-key");
            values.insert(var_name, "0");
            let err = load_from_map(values).expect_err("should fail");
            assert!(matches!(err, EnvConfigError::InvalidEnvValue { .. }));
        }
    }
}
