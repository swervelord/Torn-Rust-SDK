//! Request execution layer: key pool, sliding-window rate limits, data-driven retries,
//! failover and version rerouting.
//!
//! Every failure is classified by Torn error code (`spec/shared/error-codes.json`) and HTTP
//! status, never by message text:
//! - `rotate_key` codes retry immediately with the next healthy key; codes with
//!   `disable_key != none` disable the key (code 14 until the next UTC midnight). Rotations
//!   do not consume `max_attempts`.
//! - code 5 marks the key (group) rate-limited until its window frees and rotates to a key with
//!   budget, sleeping only when no key has budget.
//! - code 8 (IP blocked) fails without retry; all traffic shares one per-IP budget.
//! - `retry_backoff` codes, HTTP 429/5xx and network errors retry with exponential backoff and
//!   full jitter, honoring `Retry-After`.
//! - codes 22/23 re-plan the request on the other API version once; code 4 on a
//!   multi-selection request splits it once into per-selection requests.

use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use thiserror::Error;
use tokio::sync::Semaphore;
use tracing::info;

use crate::access::AccessLevel;
use crate::cache::{CacheConfig, ResponseCache};
use crate::cancel::CancellationToken;
use crate::clock::{Clock, SystemClock};
use crate::error::PlannerError;
use crate::errors::{self, ErrorAction, KeyDisable};
use crate::hooks::{Hooks, RequestEvent};
use crate::planner::{
    ApiVersion, HttpMethod, PlanRequest, PlannedRequest, RequestPlan, RequestPlanner,
    RequestStrategy, SplitRequest,
};
use crate::rate_limit::{AcquireResult, RateLimitConfig, RateLimiter};
use crate::redact::key_hint;
use crate::transport::{
    HttpTransport, ReqwestTransport, TransportError, TransportMethod, TransportRequest,
    TransportResponse, redacted_secret,
};
use crate::v1_catalog::V1Catalog;

/// Backoff jitter mode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum JitterMode {
    /// Full jitter: sleep a uniform random duration in `[0, delay]` (default).
    #[default]
    Full,
    /// No jitter: sleep exactly `delay` (deterministic; used by the conformance suite).
    None,
}

#[derive(Clone)]
/// Runtime configuration for request execution behavior.
///
/// `Debug` redacts keys. Build it with
/// `..ExecutorConfig::default()` so new fields are not breaking.
pub struct ExecutorConfig {
    /// Base URL for v2 requests.
    pub base_url_v2: String,
    /// Base URL for v1 fallback requests.
    pub base_url_v1: String,
    /// Default transport timeout.
    pub timeout: Duration,
    /// User-Agent value passed to the HTTP client.
    pub user_agent: String,
    /// Opt in to Torn's v2 HTTP status codes: sends `X-Http-Status-Codes: true` on v2 requests
    /// (never v1), so Torn answers errors with their real status instead of 200. The JSON error
    /// envelope is decoded into [`ExecutorError::Api`] either way. Torn announced this becomes the
    /// v2 default on June 1, 2027. Default `false`.
    pub http_status_codes: bool,
    /// Maximum sends of one request on the same key for backoff retries.
    /// Default from `error-codes.json` (4).
    pub max_attempts: u32,
    /// Base delay of the exponential backoff: `base * 2^(attempt-1)` (default 500 ms).
    pub network_retry_backoff: Duration,
    /// Maximum backoff delay (default 30 s).
    pub max_retry_delay: Duration,
    /// Cap applied to `Retry-After` (default 120 s).
    pub retry_after_cap: Duration,
    /// Backoff jitter (default full jitter).
    pub jitter: JitterMode,
    /// Per-key/per-IP rate-limit configuration (sliding window).
    pub rate_limits: RateLimitConfig,
    /// Groups of keys owned by the same Torn user; each group shares one budget.
    pub key_groups: Vec<Vec<String>>,
    /// Detect key owners and access levels via `key/info` before the first request.
    pub detect_key_owners: bool,
    /// Fail before sending when a key's known access level is too low.
    pub check_access: bool,
    /// Declared access level per key (used by [`Self::check_access`]).
    pub key_access: BTreeMap<String, AccessLevel>,
    /// Max concurrent in-flight requests.
    pub max_in_flight: usize,
    /// Typed decode mode for every typed call path (facades, exact operations, raw typed
    /// decodes, pagers). Default: tolerant; `TORN_VALIDATION=strict` sets it from env.
    pub decode_mode: crate::decode::DecodeMode,
    /// Optional response cache; off by default. See [`crate::cache`].
    pub cache: Option<CacheConfig>,
}

impl Default for ExecutorConfig {
    fn default() -> Self {
        Self {
            base_url_v2: "https://api.torn.com/v2".to_string(),
            base_url_v1: "https://api.torn.com".to_string(),
            timeout: Duration::from_secs(30),
            user_agent: format!("torn-sdk-rust/{}", env!("CARGO_PKG_VERSION")),
            http_status_codes: false,
            max_attempts: errors::DEFAULT_MAX_ATTEMPTS,
            network_retry_backoff: Duration::from_millis(errors::DEFAULT_BASE_DELAY_MS),
            max_retry_delay: Duration::from_millis(errors::DEFAULT_MAX_DELAY_MS),
            retry_after_cap: Duration::from_millis(errors::DEFAULT_RETRY_AFTER_CAP_MS),
            jitter: JitterMode::Full,
            rate_limits: RateLimitConfig::default(),
            key_groups: Vec::new(),
            detect_key_owners: false,
            check_access: false,
            key_access: BTreeMap::new(),
            max_in_flight: 8,
            decode_mode: crate::decode::DecodeMode::Tolerant,
            cache: None,
        }
    }
}

impl fmt::Debug for ExecutorConfig {
    // Manual impl: key groups and key access maps hold keys.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let groups = self
            .key_groups
            .iter()
            .map(|group| group.iter().map(|key| key_hint(key)).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let access = self
            .key_access
            .iter()
            .map(|(key, level)| (key_hint(key), *level))
            .collect::<Vec<_>>();
        f.debug_struct("ExecutorConfig")
            .field("base_url_v2", &self.base_url_v2)
            .field("base_url_v1", &self.base_url_v1)
            .field("timeout", &self.timeout)
            .field("user_agent", &self.user_agent)
            .field("http_status_codes", &self.http_status_codes)
            .field("max_attempts", &self.max_attempts)
            .field("network_retry_backoff", &self.network_retry_backoff)
            .field("max_retry_delay", &self.max_retry_delay)
            .field("retry_after_cap", &self.retry_after_cap)
            .field("jitter", &self.jitter)
            .field("rate_limits", &self.rate_limits)
            .field("key_groups", &groups)
            .field("detect_key_owners", &self.detect_key_owners)
            .field("check_access", &self.check_access)
            .field("key_access", &access)
            .field("max_in_flight", &self.max_in_flight)
            .field("decode_mode", &self.decode_mode)
            .field("cache", &self.cache)
            .finish()
    }
}

#[derive(Error)]
/// Execution-time error taxonomy.
///
/// `Debug` and `Display` never print the API key; see [`ExecutorError::key_hint`].
/// Classify errors with [`crate::errors::ErrorClass`] (`code()`, `is_retryable()`, ...).
pub enum ExecutorError {
    /// No API keys were configured for request execution.
    #[error("no API keys configured")]
    NoApiKeys,
    /// Executor configuration failed validation.
    #[error("invalid executor configuration for '{field}': {reason}")]
    InvalidConfig {
        /// Name of the invalid configuration field.
        field: &'static str,
        /// Validation reason.
        reason: String,
    },
    /// Planner returned an error while building request plans.
    #[error("planner error: {0}")]
    Planner(#[from] PlannerError),
    /// HTTP transport (network) failure after retries.
    #[error("HTTP transport error: {0}")]
    Transport(#[from] TransportError),
    /// Response body was not valid JSON (the raw body stays available).
    #[error("failed to parse JSON response for path '{path}' (status {status}): {source}")]
    InvalidJson {
        /// Request path for the failed response.
        path: String,
        /// HTTP status code.
        status: u16,
        /// JSON parse error.
        #[source]
        source: serde_json::Error,
        /// Redacted, truncated excerpt of the body.
        excerpt: String,
        /// The complete response body (see [`ExecutorError::raw_body`]).
        body: Arc<str>,
    },
    /// Torn API returned an application-level error envelope.
    #[error("Torn API error for {operation} (status {status}, code {code:?}): {message}")]
    Api {
        /// Request path for the failed response.
        path: String,
        /// Operation that failed: the operation id when the path maps to one, else the path
        /// plus selections (for example `/user?basic,bars`).
        operation: String,
        /// HTTP status code.
        status: u16,
        /// Torn API error code.
        code: Option<i64>,
        /// Torn API error message.
        message: String,
        /// API key used for the failed call.
        ///
        /// Kept so callers can identify the failing key in their own pool. It is redacted
        /// in every formatting path (`Debug` shows [`crate::redact::key_hint`]).
        key_used: Option<String>,
    },
    /// Non-success HTTP status without a Torn error envelope.
    #[error("HTTP {status} for path '{path}': {message}")]
    Http {
        /// Request path.
        path: String,
        /// HTTP status code.
        status: u16,
        /// Redacted body excerpt.
        message: String,
    },
    /// Every key is disabled or excluded; carries the last API error, which is also
    /// the [`std::error::Error::source`].
    #[error("no usable API keys remain{}", last.as_ref().map(|e| format!(" (last error: {e})")).unwrap_or_default())]
    NoUsableKeys {
        /// The error that made the last key unusable.
        #[source]
        last: Option<Box<ExecutorError>>,
    },
    /// The keys' access level is known to be too low for the request.
    #[error("request '{path}' requires a {required} access key; configured keys have {available}")]
    InsufficientAccess {
        /// Request path.
        path: String,
        /// Required access level.
        required: AccessLevel,
        /// Highest known level among the configured keys.
        available: AccessLevel,
    },
    /// The request deadline expired before a response arrived; kind `timeout`.
    #[error("request deadline of {deadline:?} exceeded")]
    Timeout {
        /// Configured deadline.
        deadline: Duration,
    },
    /// The request was cancelled through its [`CancellationToken`]; kind `cancelled`.
    #[error("request cancelled")]
    Cancelled,
    /// Client-side validation failure (for example a pagination link to a foreign host).
    #[error("validation error: {0}")]
    Validation(String),
}

impl ExecutorError {
    /// Redacted hint (`***` + last four characters) of the key used for a failed API call.
    pub fn key_hint(&self) -> Option<String> {
        match self {
            Self::Api {
                key_used: Some(key),
                ..
            } => Some(key_hint(key)),
            Self::NoUsableKeys { last: Some(last) } => last.key_hint(),
            _ => None,
        }
    }

    /// Stable error kind name shared across SDKs:
    /// `api|http|transport|decode|validation|no_usable_keys|timeout|cancelled`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Api { .. } => "api",
            Self::Http { .. } => "http",
            Self::Transport(_) => "transport",
            Self::InvalidJson { .. } => "decode",
            Self::NoUsableKeys { .. } => "no_usable_keys",
            Self::Timeout { .. } => "timeout",
            Self::Cancelled => "cancelled",
            Self::NoApiKeys
            | Self::InvalidConfig { .. }
            | Self::Planner(_)
            | Self::InsufficientAccess { .. }
            | Self::Validation(_) => "validation",
        }
    }

    /// Operation of an [`ExecutorError::Api`] failure (also through `NoUsableKeys`).
    pub fn operation(&self) -> Option<&str> {
        match self {
            Self::Api { operation, .. } => Some(operation),
            Self::NoUsableKeys { last: Some(last) } => last.operation(),
            _ => None,
        }
    }

    /// Complete response body of an [`ExecutorError::InvalidJson`] failure.
    pub fn raw_body(&self) -> Option<&str> {
        match self {
            Self::InvalidJson { body, .. } => Some(body),
            _ => None,
        }
    }

    /// Required access level for [`ExecutorError::InsufficientAccess`].
    pub fn required_access(&self) -> Option<AccessLevel> {
        match self {
            Self::InsufficientAccess { required, .. } => Some(*required),
            _ => None,
        }
    }
}

impl crate::errors::ErrorClass for ExecutorError {
    fn code(&self) -> Option<i64> {
        match self {
            Self::Api { code, .. } => *code,
            Self::NoUsableKeys { last: Some(last) } => last.code(),
            _ => None,
        }
    }

    fn http_status(&self) -> Option<u16> {
        match self {
            Self::Http { status, .. } => Some(*status),
            _ => None,
        }
    }

    fn is_transport(&self) -> bool {
        matches!(self, Self::Transport(_))
    }

    fn is_access_error(&self) -> bool {
        matches!(self, Self::InsufficientAccess { .. })
            || self
                .code()
                .and_then(errors::code_info)
                .is_some_and(|info| info.category == errors::ErrorCategory::Access)
    }

    fn is_key_error(&self) -> bool {
        matches!(self, Self::NoUsableKeys { .. })
            || self
                .code()
                .and_then(errors::code_info)
                .is_some_and(|info| info.category == errors::ErrorCategory::Key)
    }
}

impl fmt::Debug for ExecutorError {
    // Manual impl so the API key in `Api::key_used` never reaches logs.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoApiKeys => f.write_str("NoApiKeys"),
            Self::InvalidConfig { field, reason } => f
                .debug_struct("InvalidConfig")
                .field("field", field)
                .field("reason", reason)
                .finish(),
            Self::Planner(error) => f.debug_tuple("Planner").field(error).finish(),
            Self::Transport(error) => f.debug_tuple("Transport").field(error).finish(),
            Self::InvalidJson {
                path,
                status,
                source,
                excerpt,
                body: _,
            } => f
                .debug_struct("InvalidJson")
                .field("path", path)
                .field("status", status)
                .field("source", source)
                .field("excerpt", excerpt)
                .finish_non_exhaustive(),
            Self::Api {
                path,
                operation,
                status,
                code,
                message,
                key_used,
            } => f
                .debug_struct("Api")
                .field("path", path)
                .field("operation", operation)
                .field("status", status)
                .field("code", code)
                .field("message", message)
                .field("key_used", &key_used.as_deref().map(key_hint))
                .finish(),
            Self::Http {
                path,
                status,
                message,
            } => f
                .debug_struct("Http")
                .field("path", path)
                .field("status", status)
                .field("message", message)
                .finish(),
            Self::NoUsableKeys { last } => {
                f.debug_struct("NoUsableKeys").field("last", last).finish()
            }
            Self::InsufficientAccess {
                path,
                required,
                available,
            } => f
                .debug_struct("InsufficientAccess")
                .field("path", path)
                .field("required", required)
                .field("available", available)
                .finish(),
            Self::Timeout { deadline } => f
                .debug_struct("Timeout")
                .field("deadline", deadline)
                .finish(),
            Self::Cancelled => f.write_str("Cancelled"),
            Self::Validation(message) => f.debug_tuple("Validation").field(message).finish(),
        }
    }
}

#[derive(Debug, Clone, Default)]
/// Optional per-call execution overrides.
pub struct ExecutionOptions {
    /// Maximum attempts for this call.
    pub max_attempts: Option<u32>,
    /// Per-request (per-send) timeout override.
    pub request_timeout: Option<Duration>,
    /// Overall deadline across retries, rate-limit waits, backoff sleeps and the in-flight
    /// send.
    pub deadline: Option<Duration>,
    /// Cancellation handle aborting waits and the in-flight send.
    pub cancel: Option<CancellationToken>,
}

impl ExecutionOptions {
    /// Sets max attempts override.
    pub fn with_max_attempts(mut self, max_attempts: u32) -> Self {
        self.max_attempts = Some(max_attempts);
        self
    }

    /// Sets per-request timeout override.
    pub fn with_request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = Some(timeout);
        self
    }

    /// Sets an overall deadline for the logical request, including waits and retries.
    pub fn with_deadline(mut self, deadline: Duration) -> Self {
        self.deadline = Some(deadline);
        self
    }

    /// Attaches a cancellation token.
    pub fn with_cancel(mut self, cancel: CancellationToken) -> Self {
        self.cancel = Some(cancel);
        self
    }
}

#[derive(Clone)]
/// Single HTTP call record emitted by the executor.
pub struct ExecutedCall {
    /// API version used for this call.
    pub api_version: ApiVersion,
    /// Resource name.
    pub resource: String,
    /// Request path.
    pub path: String,
    /// HTTP method.
    pub method: HttpMethod,
    /// Query parameters used for the call.
    pub query: BTreeMap<String, String>,
    /// Selections represented by this call.
    pub selections: Vec<String>,
    /// Planning/execution strategy classification.
    pub strategy: RequestStrategy,
    /// API key used for the call (redacted in `Debug` output).
    pub key_used: String,
    /// HTTP status returned by the endpoint.
    pub status: u16,
    /// Whether the call was part of fallback behavior.
    pub fallback: bool,
}

impl fmt::Debug for ExecutedCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExecutedCall")
            .field("api_version", &self.api_version)
            .field("resource", &self.resource)
            .field("path", &self.path)
            .field("method", &self.method)
            .field("query", &crate::redact::redacted_query(&self.query))
            .field("selections", &self.selections)
            .field("strategy", &self.strategy)
            .field("key_used", &redacted_secret(&self.key_used))
            .field("status", &self.status)
            .field("fallback", &self.fallback)
            .finish()
    }
}

/// A selection group of a split batch that still failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionFailure {
    /// Selections of the failed request.
    pub selections: Vec<String>,
    /// Stable error kind of the failure.
    pub kind: &'static str,
    /// Torn error code, when the failure carried one.
    pub code: Option<i64>,
    /// Redacted error description.
    pub message: String,
}

#[derive(Debug, Clone, Default)]
/// Merged execution result containing combined JSON and call traces.
pub struct ExecutionReport {
    /// Merged response payload across all calls in a plan.
    pub merged_json: Value,
    /// Ordered call trace records.
    pub calls: Vec<ExecutedCall>,
    /// Selections that failed after a code-4 split while others succeeded.
    pub failures: Vec<SelectionFailure>,
}

impl ExecutionReport {
    /// Deserializes the merged JSON payload into a typed model (tolerant mode).
    pub fn deserialize<T: DeserializeOwned>(&self) -> Result<T, crate::decode::DecodeError> {
        crate::decode::decode(&self.merged_json)
    }

    /// Decodes one top-level field (for example one selection of a batch) into `T`.
    ///
    /// A decode failure of one selection never discards the others: decode each
    /// selection separately and handle each `Result` on its own.
    pub fn decode_field<T: DeserializeOwned>(
        &self,
        field: &str,
    ) -> Result<T, crate::decode::DecodeError> {
        let value = self.merged_json.get(field).ok_or_else(|| {
            crate::decode::DecodeError::custom(
                None,
                field,
                std::any::type_name::<T>(),
                format!("selection field `{field}` is missing from the response"),
                self.merged_json.clone(),
            )
        })?;
        crate::decode::decode(value).map_err(|mut error| {
            error.path = if error.path == "." {
                field.to_string()
            } else {
                format!("{field}.{}", error.path)
            };
            error
        })
    }

    /// Returns the raw JSON of one top-level field.
    pub fn field(&self, field: &str) -> Option<&Value> {
        self.merged_json.get(field)
    }

    /// The failure recorded for `selection`, if it failed after a split.
    pub fn failure(&self, selection: &str) -> Option<&SelectionFailure> {
        self.failures
            .iter()
            .find(|failure| failure.selections.iter().any(|s| s == selection))
    }
}

#[derive(Debug, Clone)]
/// Text execution result for endpoints that intentionally return non-JSON payloads.
pub struct TextExecutionReport {
    /// Response body from the single planned call.
    pub body: String,
    /// Ordered call trace records.
    pub calls: Vec<ExecutedCall>,
}

/// Health of one pool key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    /// Usable.
    Healthy,
    /// Torn answered code 5; usable again at `until_ms` (Unix ms).
    RateLimited {
        /// Unix ms when the key may send again.
        until_ms: u64,
    },
    /// Disabled by a key error.
    Disabled {
        /// Torn error code that disabled the key.
        code: i64,
        /// Unix ms when the key becomes usable again (`None` = client lifetime).
        until_ms: Option<u64>,
    },
}

impl KeyState {
    /// `healthy`, `rate_limited` or `disabled`.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Healthy => "healthy",
            Self::RateLimited { .. } => "rate_limited",
            Self::Disabled { .. } => "disabled",
        }
    }
}

/// Redacted introspection record for one pool key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyStatus {
    /// Position in the configured key list.
    pub index: usize,
    /// Redacted key hint.
    pub key_hint: String,
    /// Current state.
    pub state: KeyState,
    /// Remaining sends in the current rate-limit window.
    pub remaining: u32,
    /// Known access level (declared or detected).
    pub access: Option<AccessLevel>,
    /// Torn user id owning the key, when detected.
    pub owner_id: Option<i64>,
}

/// Owner/access detection state of one key.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Detection {
    /// Not attempted yet.
    #[default]
    Pending,
    /// Detection failed; retried once the window passes (Unix ms).
    RetryAt(u64),
    /// Owner and access level are known (or Torn returned no owner).
    Done,
}

#[derive(Debug, Clone, Default)]
struct KeyRuntime {
    disabled: Option<(i64, Option<u64>)>,
    access: Option<AccessLevel>,
    owner_id: Option<i64>,
    detection: Detection,
}

/// Retry window for a key whose `key/info` detection failed.
const DETECTION_RETRY_MS: u64 = 60_000;

/// State shared by every clone of an executor: key pool, limiter, metrics.
struct SharedState {
    key_cursor: Mutex<usize>,
    keys: Mutex<Vec<KeyRuntime>>,
    rate_limiter: RateLimiter,
    in_flight: Semaphore,
    metrics: Mutex<ExecutionMetricsState>,
    rng: Mutex<u64>,
    detection: tokio::sync::Mutex<()>,
}

/// Executes planned requests through an [`HttpTransport`] implementation.
///
/// Cheap to clone: clones share the transport, key pool, key states, rate limiter,
/// cache and hooks. Configure the clock, hooks and cache before cloning.
pub struct RequestExecutor<T: HttpTransport> {
    transport: Arc<T>,
    config: Arc<ExecutorConfig>,
    api_keys: Arc<Vec<String>>,
    shared: Arc<SharedState>,
    clock: Arc<dyn Clock>,
    hooks: Hooks,
    cache: Option<(Arc<dyn ResponseCache>, Duration)>,
}

impl<T: HttpTransport> Clone for RequestExecutor<T> {
    fn clone(&self) -> Self {
        Self {
            transport: Arc::clone(&self.transport),
            config: Arc::clone(&self.config),
            api_keys: Arc::clone(&self.api_keys),
            shared: Arc::clone(&self.shared),
            clock: Arc::clone(&self.clock),
            hooks: self.hooks.clone(),
            cache: self.cache.clone(),
        }
    }
}

impl<T> fmt::Debug for RequestExecutor<T>
where
    T: HttpTransport + fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RequestExecutor")
            .field("transport", &self.transport)
            .field("config", &self.config)
            .field("api_key_count", &self.api_keys.len())
            .field("rate_limiter", &self.shared.rate_limiter)
            .field("hooks", &self.hooks)
            .field("cache", &self.cache.is_some())
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Default)]
struct ExecutionMetricsState {
    minute_index: Option<u64>,
    calls: u32,
    waits: u32,
}

/// Successful single send.
struct Sent {
    body: String,
    json: Option<Value>,
    status: u16,
    key: String,
}

enum KeyChoice {
    Acquired {
        index: Option<usize>,
        key: String,
    },
    Wait(u64),
    NoneUsable,
    AccessTooLow {
        required: AccessLevel,
        available: AccessLevel,
    },
}

enum Classified {
    Ok(Option<Value>),
    Api { code: i64, message: String },
    Http,
    InvalidJson(serde_json::Error),
}

impl<T: HttpTransport> RequestExecutor<T> {
    /// Creates a request executor with the provided transport, keys, and config.
    pub fn new(
        transport: T,
        api_keys: Vec<String>,
        config: ExecutorConfig,
    ) -> Result<Self, ExecutorError> {
        if api_keys.is_empty() {
            return Err(ExecutorError::NoApiKeys);
        }
        if config.max_in_flight == 0 {
            return Err(ExecutorError::InvalidConfig {
                field: "max_in_flight",
                reason: "must be greater than zero".to_string(),
            });
        }
        validate_rate_limit_config(&config)?;

        let rate_limiter = RateLimiter::new(config.rate_limits.clone());
        rate_limiter.set_key_groups(&config.key_groups);
        let keys = api_keys
            .iter()
            .map(|key| KeyRuntime {
                access: config.key_access.get(key).copied(),
                ..KeyRuntime::default()
            })
            .collect();
        let seed = SystemClock.now_ms() ^ 0x9E37_79B9_7F4A_7C15;
        let cache = config
            .cache
            .as_ref()
            .map(|cache| (Arc::clone(&cache.backend), cache.fallback_ttl));
        Ok(Self {
            transport: Arc::new(transport),
            shared: Arc::new(SharedState {
                key_cursor: Mutex::new(0),
                keys: Mutex::new(keys),
                rate_limiter,
                in_flight: Semaphore::new(config.max_in_flight),
                metrics: Mutex::new(ExecutionMetricsState::default()),
                rng: Mutex::new(seed | 1),
                detection: tokio::sync::Mutex::new(()),
            }),
            api_keys: Arc::new(api_keys),
            config: Arc::new(config),
            clock: Arc::new(SystemClock),
            hooks: Hooks::default(),
            cache,
        })
    }

    /// Replaces the time source (for example a [`crate::clock::VirtualClock`] in tests).
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// Installs request lifecycle hooks.
    pub fn with_hooks(mut self, hooks: Hooks) -> Self {
        self.hooks = hooks;
        self
    }

    /// Enables the response cache. `fallback_ttl` applies to operations without an
    /// upstream cache duration; `None` uses the spec's documented global
    /// [`crate::cache::DEFAULT_FALLBACK_TTL`] (29 s). Same as setting
    /// [`ExecutorConfig::cache`].
    pub fn with_cache(
        mut self,
        cache: Arc<dyn ResponseCache>,
        fallback_ttl: Option<Duration>,
    ) -> Self {
        self.cache = Some((
            cache,
            fallback_ttl.unwrap_or(crate::cache::DEFAULT_FALLBACK_TTL),
        ));
        self
    }

    /// Returns the transport (for example a test-kit mock to inspect recorded requests).
    pub fn transport(&self) -> &T {
        &self.transport
    }

    /// Returns the executor configuration.
    pub fn config(&self) -> &ExecutorConfig {
        &self.config
    }

    /// Returns the shared rate limiter.
    pub fn rate_limiter(&self) -> &RateLimiter {
        &self.shared.rate_limiter
    }

    /// Returns the executor clock.
    pub fn clock(&self) -> &Arc<dyn Clock> {
        &self.clock
    }

    /// Redacted per-key state, remaining budget and access level.
    pub fn key_states(&self) -> Vec<KeyStatus> {
        let now = self.clock.now_ms();
        let keys = self.shared.keys.lock().expect("key state mutex");
        self.api_keys
            .iter()
            .enumerate()
            .map(|(index, key)| {
                let runtime = &keys[index];
                let state = match runtime.disabled {
                    Some((code, until)) if until.is_none_or(|until| until > now) => {
                        KeyState::Disabled {
                            code,
                            until_ms: until,
                        }
                    }
                    _ => match self.shared.rate_limiter.key_blocked_until(key, now) {
                        Some(until_ms) => KeyState::RateLimited { until_ms },
                        None => KeyState::Healthy,
                    },
                };
                KeyStatus {
                    index,
                    key_hint: key_hint(key),
                    state,
                    remaining: self.shared.rate_limiter.remaining_for_key(key, now),
                    access: runtime.access,
                    owner_id: runtime.owner_id,
                }
            })
            .collect()
    }

    /// Plans and executes a request with default execution options.
    pub async fn plan_and_execute(
        &self,
        planner: &RequestPlanner,
        request: &PlanRequest,
    ) -> Result<ExecutionReport, ExecutorError> {
        self.plan_and_execute_with_options(planner, request, ExecutionOptions::default())
            .await
    }

    /// Plans and executes a request with explicit execution options.
    pub async fn plan_and_execute_with_options(
        &self,
        planner: &RequestPlanner,
        request: &PlanRequest,
        options: ExecutionOptions,
    ) -> Result<ExecutionReport, ExecutorError> {
        let plan = planner.plan(request)?;
        self.execute_plan_with_options(&plan, options).await
    }

    /// Plans and executes a single request that returns text instead of JSON.
    pub async fn plan_and_execute_text_with_options(
        &self,
        planner: &RequestPlanner,
        request: &PlanRequest,
        options: ExecutionOptions,
    ) -> Result<TextExecutionReport, ExecutorError> {
        let plan = planner.plan(request)?;
        self.execute_plan_text_with_options(&plan, options).await
    }

    /// Executes a pre-built request plan with default execution options.
    pub async fn execute_plan(&self, plan: &RequestPlan) -> Result<ExecutionReport, ExecutorError> {
        self.execute_plan_with_options(plan, ExecutionOptions::default())
            .await
    }

    /// Detects every key's owner and access level via `GET /v2/key/info`.
    ///
    /// Keys of the same owner are grouped into one rate-limit budget. A key whose detection
    /// fails stays ungrouped and is retried later (at most once per
    /// 60 s window); the first such failure is returned, but it never
    /// fails other requests when detection runs automatically (`detect_key_owners`).
    pub async fn detect_key_info(&self) -> Result<(), ExecutorError> {
        self.detect_keys(true).await
    }

    async fn detect_keys(&self, force: bool) -> Result<(), ExecutorError> {
        let _guard = self.shared.detection.lock().await;
        let now = self.clock.now_ms();
        let due: Vec<usize> = {
            let keys = self.shared.keys.lock().expect("key state mutex");
            keys.iter()
                .enumerate()
                .filter(|(_, runtime)| match runtime.detection {
                    Detection::Pending => true,
                    Detection::RetryAt(at) => force || now >= at,
                    Detection::Done => force,
                })
                .map(|(index, _)| index)
                .collect()
        };
        let mut first_error = None;
        let query = BTreeMap::new();
        for index in due {
            let key = &self.api_keys[index];
            let target = RequestExecutionSpec {
                api_version: ApiVersion::V2,
                resource: "key",
                path: "/key/info",
                method: HttpMethod::Get,
                query: &query,
                selections: &[],
                strategy: RequestStrategy::DirectEndpoint,
            };
            let result = self
                .send_with_policy(&target, &ExecutionOptions::default(), true, Some(key))
                .await;
            let mut keys = self.shared.keys.lock().expect("key state mutex");
            match result {
                Ok(sent) => {
                    let info = sent.json.unwrap_or_default();
                    if let Some(level) = info["info"]["access"]["type"]
                        .as_str()
                        .and_then(AccessLevel::parse)
                    {
                        keys[index].access.get_or_insert(level);
                    }
                    keys[index].owner_id = info["info"]["user"]["id"].as_i64();
                    keys[index].detection = Detection::Done;
                }
                Err(error) => {
                    // Leave the key ungrouped and retry its detection later.
                    keys[index].detection =
                        Detection::RetryAt(self.clock.now_ms().saturating_add(DETECTION_RETRY_MS));
                    first_error.get_or_insert(error);
                }
            }
        }
        let mut owners: BTreeMap<i64, Vec<String>> = BTreeMap::new();
        {
            let keys = self.shared.keys.lock().expect("key state mutex");
            for (index, runtime) in keys.iter().enumerate() {
                if let Some(owner) = runtime.owner_id {
                    owners
                        .entry(owner)
                        .or_default()
                        .push(self.api_keys[index].clone());
                }
            }
        }
        let groups = owners
            .into_values()
            .filter(|group| group.len() > 1)
            .collect::<Vec<_>>();
        self.shared.rate_limiter.set_key_groups(&groups);
        first_error.map_or(Ok(()), Err)
    }

    /// Runs automatic owner detection for keys that still need it. Failures never fail
    /// the caller's request.
    async fn ensure_detected(&self) {
        if !self.config.detect_key_owners {
            return;
        }
        let now = self.clock.now_ms();
        let needed = self
            .shared
            .keys
            .lock()
            .expect("key state mutex")
            .iter()
            .any(|runtime| match runtime.detection {
                Detection::Pending => true,
                Detection::RetryAt(at) => now >= at,
                Detection::Done => false,
            });
        if needed {
            let _ = self.detect_keys(false).await;
        }
    }

    /// Executes a pre-built request plan with explicit execution options.
    pub async fn execute_plan_with_options(
        &self,
        plan: &RequestPlan,
        options: ExecutionOptions,
    ) -> Result<ExecutionReport, ExecutorError> {
        self.ensure_detected().await;
        let mut report = ExecutionReport {
            merged_json: Value::Object(Map::new()),
            ..ExecutionReport::default()
        };

        for request in &plan.requests {
            let target = RequestExecutionSpec::from_planned(request);
            match self
                .execute_json_target(&target, &options, false, None)
                .await
            {
                Ok(single) => {
                    merge_json(&mut report.merged_json, single.response_json);
                    report.calls.push(single.executed_call);
                }
                Err(error) => {
                    let code = crate::errors::ErrorClass::code(&error);
                    let action = code.and_then(errors::code_info).map(|info| info.action);
                    // Re-plan once on the other API version.
                    if action == Some(ErrorAction::RerouteVersion) {
                        if let Some(rerouted) = build_reroute_request(request) {
                            let target = RequestExecutionSpec::from_planned(&rerouted);
                            let single = self
                                .execute_json_target(&target, &options, true, None)
                                .await?;
                            merge_json(&mut report.merged_json, single.response_json);
                            report.calls.push(single.executed_call);
                            continue;
                        }
                    }
                    // Code 4 on a combination splits once into per-selection requests.
                    if code == Some(4) && request.fallback_split.len() > 1 {
                        // The split requests use the key of the rejected combination.
                        let split_key = match &error {
                            ExecutorError::Api {
                                key_used: Some(key),
                                ..
                            } => Some(key.clone()),
                            _ => None,
                        };
                        let mut first_error = None;
                        let mut any_ok = false;
                        for split in &request.fallback_split {
                            let target = RequestExecutionSpec::from_split(split);
                            match self
                                .execute_json_target(&target, &options, true, split_key.as_ref())
                                .await
                            {
                                Ok(single) => {
                                    any_ok = true;
                                    merge_json(&mut report.merged_json, single.response_json);
                                    report.calls.push(single.executed_call);
                                }
                                Err(error) => {
                                    report.failures.push(SelectionFailure {
                                        selections: split.selections.clone(),
                                        kind: error.kind(),
                                        code: crate::errors::ErrorClass::code(&error),
                                        message: error.to_string(),
                                    });
                                    first_error.get_or_insert(error);
                                }
                            }
                        }
                        if !any_ok {
                            if let Some(error) = first_error {
                                return Err(error);
                            }
                        }
                        continue;
                    }
                    return Err(error);
                }
            }
        }

        Ok(report)
    }

    /// Executes a single-call request plan and returns the response body as text.
    pub async fn execute_plan_text_with_options(
        &self,
        plan: &RequestPlan,
        options: ExecutionOptions,
    ) -> Result<TextExecutionReport, ExecutorError> {
        if plan.requests.len() != 1 {
            return Err(ExecutorError::Validation(format!(
                "text execution requires exactly one planned request, got {}",
                plan.requests.len()
            )));
        }
        self.ensure_detected().await;
        let request = &plan.requests[0];
        let target = RequestExecutionSpec::from_planned(request);
        let sent = self
            .send_with_policy(&target, &options, false, None)
            .await?;
        let executed_call = target.executed_call(sent.key, sent.status, false);
        Ok(TextExecutionReport {
            body: sent.body,
            calls: vec![executed_call],
        })
    }

    async fn execute_json_target(
        &self,
        target: &RequestExecutionSpec<'_>,
        options: &ExecutionOptions,
        fallback: bool,
        forced_key: Option<&String>,
    ) -> Result<SingleExecutionResult, ExecutorError> {
        let sent = self
            .send_with_policy(target, options, true, forced_key)
            .await?;
        let executed_call = target.executed_call(sent.key, sent.status, fallback);
        Ok(SingleExecutionResult {
            response_json: sent.json.unwrap_or(Value::Object(Map::new())),
            executed_call,
        })
    }

    /// Sends one logical request with the full retry/failover/rate-limit policy.
    async fn send_with_policy(
        &self,
        target: &RequestExecutionSpec<'_>,
        options: &ExecutionOptions,
        expect_json: bool,
        forced_key: Option<&String>,
    ) -> Result<Sent, ExecutorError> {
        let started = self.clock.now_ms();
        let max_attempts = options
            .max_attempts
            .unwrap_or(self.config.max_attempts)
            .max(1);

        // A `key` query parameter is never sent in a v2 URL; it becomes the key.
        let mut query = target.query.clone();
        let query_key = query.remove("key");
        let forced_key = forced_key.cloned().or(query_key);
        let operation = target.operation_label();

        // The cache key carries the identity (owner, else fingerprint) of the key that
        // would send; a hit for any usable pool key is that key's response.
        let cache_base = self.cache_base(target, &query);
        if let (Some(base), Some((cache, _))) = (&cache_base, &self.cache) {
            let now = self.clock.now_ms();
            for identity in self.cache_identities(forced_key.as_deref(), now) {
                if let Some(json) = cache.get(&format!("{base}|{identity}"), now) {
                    return Ok(Sent {
                        body: json.to_string(),
                        json: Some(json),
                        status: 200,
                        key: String::new(),
                    });
                }
            }
        }

        let required_access = if self.config.check_access && target.api_version == ApiVersion::V2 {
            crate::access::required_access(target.path, target.selections)
        } else {
            None
        };

        let mut excluded_keys: HashSet<usize> = HashSet::new();
        let mut access_rotated = false;
        let mut backoff_retries: u32 = 0;
        let mut rate_limit_hits: u32 = 0;
        let mut sends: u32 = 0;
        let mut last_error: Option<ExecutorError> = None;

        loop {
            if let Some(abort) = self.abort_reason(options, started, Duration::ZERO) {
                return Err(self.fail(target, &operation, abort, sends));
            }

            let now = self.clock.now_ms();
            let choice = match &forced_key {
                Some(key) => self.choose_forced_key(key, now),
                None => self.choose_key(&excluded_keys, required_access, now),
            };
            let (key_index, key) = match choice {
                KeyChoice::Acquired { index, key } => (index, key),
                KeyChoice::Wait(wait_ms) => {
                    self.record_ip_metric(now, IpMetricKind::Wait);
                    let delay = Duration::from_millis(wait_ms.max(1));
                    // A wait past the deadline (or a cancellation) aborts.
                    if let Some(abort) = self.abort_reason(options, started, delay) {
                        return Err(self.fail(target, &operation, abort, sends));
                    }
                    if let Err(abort) = self.sleep_cancellable(delay, options).await {
                        return Err(self.fail(target, &operation, abort, sends));
                    }
                    continue;
                }
                KeyChoice::AccessTooLow {
                    required,
                    available,
                } => {
                    return Err(self.fail(
                        target,
                        &operation,
                        ExecutorError::InsufficientAccess {
                            path: target.path.to_string(),
                            required,
                            available,
                        },
                        sends,
                    ));
                }
                KeyChoice::NoneUsable => {
                    let error = match last_error {
                        // Code 16 rotations leave keys healthy: report Torn's error itself.
                        Some(error) if access_rotated => error,
                        last => ExecutorError::NoUsableKeys {
                            last: last.map(Box::new),
                        },
                    };
                    return Err(self.fail(target, &operation, error, sends));
                }
            };

            sends += 1;
            self.record_ip_metric(now, IpMetricKind::Call);
            let transport_request = TransportRequest {
                base_url: self.base_url_for(target.api_version).to_string(),
                path: target.path.to_string(),
                method: map_method(target.method),
                query: query.clone(),
                api_version: target.api_version,
                api_key: key.clone(),
                timeout: options.request_timeout,
                headers: if self.config.http_status_codes && target.api_version == ApiVersion::V2 {
                    BTreeMap::from([("X-Http-Status-Codes".to_string(), "true".to_string())])
                } else {
                    BTreeMap::new()
                },
            };
            let mut event = RequestEvent {
                operation: operation.clone(),
                api_version: target.api_version,
                url: self.redacted_url(target, &query),
                attempt: sends,
                key_hint: key_hint(&key),
                status: None,
                error_code: None,
                duration: None,
                retry_delay: None,
                error: None,
            };
            Hooks::emit(&self.hooks.on_request, &event);
            let permit = self
                .shared
                .in_flight
                .acquire()
                .await
                .expect("in-flight semaphore should not be closed");
            let bounded = self
                .send_bounded(&transport_request, options, started)
                .await;
            drop(permit);
            event.duration = Some(Duration::from_millis(
                self.clock.now_ms().saturating_sub(now),
            ));
            let result = match bounded {
                Ok(result) => result,
                Err(abort) => return Err(self.fail_event(event, abort)),
            };

            let response = match result {
                Ok(response) => response,
                Err(error) => {
                    event.error = Some(error.to_string());
                    // Configuration errors (invalid URL) fail fast.
                    if error.is_retryable() && backoff_retries + 1 < max_attempts {
                        backoff_retries += 1;
                        let delay = self.backoff_delay(backoff_retries, None);
                        self.retry(&mut event, delay, options, started).await?;
                        continue;
                    }
                    return Err(self.fail_event(event, ExecutorError::Transport(error)));
                }
            };
            event.status = Some(response.status);
            let retry_after = retry_after(&response, self.clock.now_ms());

            match classify(&response, expect_json) {
                Classified::Ok(json) => {
                    Hooks::emit(&self.hooks.on_response, &event);
                    if let (Some(base), Some(json)) = (&cache_base, &json) {
                        self.store_cached(base, &key, target, json);
                    }
                    return Ok(Sent {
                        body: response.body,
                        json,
                        status: response.status,
                        key,
                    });
                }
                Classified::InvalidJson(source) => {
                    Hooks::emit(&self.hooks.on_response, &event);
                    return Err(self.fail_event(
                        event,
                        ExecutorError::InvalidJson {
                            path: target.path.to_string(),
                            status: response.status,
                            source,
                            excerpt: body_excerpt(&response.body),
                            body: Arc::from(response.body.as_str()),
                        },
                    ));
                }
                Classified::Http => {
                    Hooks::emit(&self.hooks.on_response, &event);
                    let error = ExecutorError::Http {
                        path: target.path.to_string(),
                        status: response.status,
                        message: http_status_error_message(&response),
                    };
                    if errors::HTTP_RETRY_STATUSES.contains(&response.status)
                        && backoff_retries + 1 < max_attempts
                    {
                        backoff_retries += 1;
                        let delay = self.backoff_delay(backoff_retries, retry_after);
                        event.error = Some(error.to_string());
                        self.retry(&mut event, delay, options, started).await?;
                        continue;
                    }
                    return Err(self.fail_event(event, error));
                }
                Classified::Api { code, message } => {
                    event.error_code = Some(code);
                    Hooks::emit(&self.hooks.on_response, &event);
                    let error = ExecutorError::Api {
                        path: target.path.to_string(),
                        operation: target.operation_name(),
                        status: response.status,
                        code: Some(code),
                        message: crate::redact::redact_text(&message),
                        key_used: Some(key.clone()),
                    };
                    event.error = Some(error.to_string());
                    let Some(info) = errors::code_info(code) else {
                        return Err(self.fail_event(event, error));
                    };
                    match info.action {
                        ErrorAction::RotateKey if forced_key.is_none() => {
                            if let Some(index) = key_index {
                                excluded_keys.insert(index);
                                match info.disable_key {
                                    KeyDisable::None => access_rotated = true,
                                    KeyDisable::ClientLifetime => {
                                        self.disable_key(index, code, None)
                                    }
                                    KeyDisable::UntilUtcMidnight => {
                                        let until = (now / 86_400_000 + 1) * 86_400_000;
                                        self.disable_key(index, code, Some(until));
                                    }
                                }
                            }
                            last_error = Some(error);
                            self.retry(&mut event, Duration::ZERO, options, started)
                                .await?;
                            continue;
                        }
                        ErrorAction::WaitRateWindow => {
                            rate_limit_hits += 1;
                            if rate_limit_hits > max_attempts * self.api_keys.len() as u32 {
                                return Err(self.fail_event(event, error));
                            }
                            self.shared.rate_limiter.mark_key_rate_limited_ms(&key, now);
                            last_error = Some(error);
                            self.retry(&mut event, Duration::ZERO, options, started)
                                .await?;
                            continue;
                        }
                        ErrorAction::RetryBackoff if backoff_retries + 1 < max_attempts => {
                            backoff_retries += 1;
                            // Retry-After is honored whenever the response carries it.
                            let delay = self.backoff_delay(backoff_retries, retry_after);
                            self.retry(&mut event, delay, options, started).await?;
                            continue;
                        }
                        _ => return Err(self.fail_event(event, error)),
                    }
                }
            }
        }
    }

    /// Why the request must stop now (cancellation, or a deadline that `upcoming` more waiting
    /// would pass), if any.
    fn abort_reason(
        &self,
        options: &ExecutionOptions,
        started: u64,
        upcoming: Duration,
    ) -> Option<ExecutorError> {
        if options
            .cancel
            .as_ref()
            .is_some_and(CancellationToken::is_cancelled)
        {
            return Some(ExecutorError::Cancelled);
        }
        let deadline = options.deadline?;
        let elapsed = self.clock.now_ms().saturating_sub(started);
        (elapsed.saturating_add(upcoming.as_millis() as u64) >= deadline.as_millis() as u64)
            .then_some(ExecutorError::Timeout { deadline })
    }

    /// Sleeps on the executor clock; a cancellation aborts the sleep.
    async fn sleep_cancellable(
        &self,
        delay: Duration,
        options: &ExecutionOptions,
    ) -> Result<(), ExecutorError> {
        match &options.cancel {
            Some(token) => {
                tokio::select! {
                    biased;
                    () = token.cancelled() => Err(ExecutorError::Cancelled),
                    () = self.clock.sleep(delay) => Ok(()),
                }
            }
            None => {
                self.clock.sleep(delay).await;
                Ok(())
            }
        }
    }

    /// Sends through the transport, bounded by the remaining deadline and the cancellation
    /// token. The outer error is the abort reason.
    async fn send_bounded(
        &self,
        request: &TransportRequest,
        options: &ExecutionOptions,
        started: u64,
    ) -> Result<Result<TransportResponse, TransportError>, ExecutorError> {
        let remaining = options.deadline.map(|deadline| {
            let elapsed = self.clock.now_ms().saturating_sub(started);
            (
                deadline,
                (deadline.as_millis() as u64).saturating_sub(elapsed),
            )
        });
        let send = async {
            match remaining {
                Some((deadline, remaining)) => tokio::time::timeout(
                    Duration::from_millis(remaining),
                    self.transport.execute(request),
                )
                .await
                .map_err(|_| ExecutorError::Timeout { deadline }),
                None => Ok(self.transport.execute(request).await),
            }
        };
        match &options.cancel {
            Some(token) => {
                tokio::select! {
                    biased;
                    () = token.cancelled() => Err(ExecutorError::Cancelled),
                    result = send => result,
                }
            }
            None => send.await,
        }
    }

    async fn retry(
        &self,
        event: &mut RequestEvent,
        delay: Duration,
        options: &ExecutionOptions,
        started: u64,
    ) -> Result<(), ExecutorError> {
        event.retry_delay = Some(delay);
        // A backoff sleep past the deadline (or a cancellation) aborts instead.
        if let Some(abort) = self.abort_reason(options, started, delay) {
            return Err(self.fail_event(event.clone(), abort));
        }
        Hooks::emit(&self.hooks.on_retry, event);
        if !delay.is_zero() {
            if let Err(abort) = self.sleep_cancellable(delay, options).await {
                return Err(self.fail_event(event.clone(), abort));
            }
        }
        Ok(())
    }

    fn fail_event(&self, mut event: RequestEvent, error: ExecutorError) -> ExecutorError {
        event.error = Some(error.to_string());
        if event.error_code.is_none() {
            event.error_code = crate::errors::ErrorClass::code(&error);
        }
        Hooks::emit(&self.hooks.on_error, &event);
        error
    }

    fn fail(
        &self,
        target: &RequestExecutionSpec<'_>,
        operation: &str,
        error: ExecutorError,
        sends: u32,
    ) -> ExecutorError {
        let event = RequestEvent {
            operation: operation.to_string(),
            api_version: target.api_version,
            url: self.redacted_url(target, target.query),
            // Attempts are 1-based on every event.
            attempt: sends.max(1),
            key_hint: error.key_hint().unwrap_or_default(),
            status: None,
            error_code: crate::errors::ErrorClass::code(&error),
            duration: None,
            retry_delay: None,
            error: None,
        };
        self.fail_event(event, error)
    }

    fn redacted_url(
        &self,
        target: &RequestExecutionSpec<'_>,
        query: &BTreeMap<String, String>,
    ) -> String {
        let mut url = format!(
            "{}{}",
            self.base_url_for(target.api_version).trim_end_matches('/'),
            target.path
        );
        let pairs = query
            .iter()
            .filter(|(name, _)| name.as_str() != "key")
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>();
        if !pairs.is_empty() {
            url.push('?');
            url.push_str(&pairs.join("&"));
        }
        url
    }

    /// Exponential backoff with optional full jitter; `Retry-After` wins when present.
    fn backoff_delay(&self, retry: u32, retry_after: Option<Duration>) -> Duration {
        if let Some(retry_after) = retry_after {
            return retry_after.min(self.config.retry_after_cap);
        }
        let base = self.config.network_retry_backoff.as_millis() as u64;
        let exponent = retry.saturating_sub(1).min(32);
        let delay = base
            .saturating_mul(1_u64 << exponent)
            .min(self.config.max_retry_delay.as_millis() as u64);
        let delay = match self.config.jitter {
            JitterMode::None => delay,
            JitterMode::Full => {
                let mut state = self.shared.rng.lock().expect("rng mutex");
                // xorshift64*
                *state ^= *state >> 12;
                *state ^= *state << 25;
                *state ^= *state >> 27;
                let random = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
                if delay == 0 { 0 } else { random % (delay + 1) }
            }
        };
        Duration::from_millis(delay)
    }

    fn disable_key(&self, index: usize, code: i64, until: Option<u64>) {
        let mut keys = self.shared.keys.lock().expect("key state mutex");
        keys[index].disabled = Some((code, until));
    }

    fn is_key_disabled(&self, index: usize, now: u64) -> bool {
        let keys = self.shared.keys.lock().expect("key state mutex");
        matches!(keys[index].disabled, Some((_, until)) if until.is_none_or(|until| until > now))
    }

    fn key_access(&self, index: usize) -> Option<AccessLevel> {
        self.shared.keys.lock().expect("key state mutex")[index].access
    }

    fn choose_forced_key(&self, key: &str, now: u64) -> KeyChoice {
        match self.shared.rate_limiter.try_acquire_ms(key, now) {
            AcquireResult::Acquired => KeyChoice::Acquired {
                index: None,
                key: key.to_string(),
            },
            AcquireResult::Wait { duration } => KeyChoice::Wait(duration.as_millis() as u64),
        }
    }

    fn choose_key(
        &self,
        excluded: &HashSet<usize>,
        required: Option<AccessLevel>,
        now: u64,
    ) -> KeyChoice {
        let mut cursor = self
            .shared
            .key_cursor
            .lock()
            .expect("key cursor mutex should not be poisoned");
        let start = *cursor;
        let key_count = self.api_keys.len();
        let mut candidates = Vec::new();
        let mut best_known: Option<AccessLevel> = None;
        let mut access_filtered = false;
        for offset in 0..key_count {
            let index = (start + offset) % key_count;
            if excluded.contains(&index) || self.is_key_disabled(index, now) {
                continue;
            }
            if let (Some(required), Some(level)) = (required, self.key_access(index)) {
                if !level.satisfies(required) {
                    access_filtered = true;
                    best_known = Some(best_known.map_or(level, |best| best.max(level)));
                    continue;
                }
            }
            candidates.push(index);
        }
        if candidates.is_empty() {
            if let (true, Some(required), Some(available)) = (access_filtered, required, best_known)
            {
                return KeyChoice::AccessTooLow {
                    required,
                    available,
                };
            }
            return KeyChoice::NoneUsable;
        }

        let mut min_wait: Option<u64> = None;
        for &index in &candidates {
            let key = &self.api_keys[index];
            match self.shared.rate_limiter.try_acquire_ms(key, now) {
                AcquireResult::Acquired => {
                    *cursor = (index + 1) % key_count;
                    return KeyChoice::Acquired {
                        index: Some(index),
                        key: key.clone(),
                    };
                }
                AcquireResult::Wait { duration } => {
                    let wait = duration.as_millis() as u64;
                    min_wait = Some(min_wait.map_or(wait, |current| current.min(wait)));
                }
            }
        }
        KeyChoice::Wait(min_wait.unwrap_or(1))
    }

    /// Cache key without the key identity: version, path and query (never the key).
    fn cache_base(
        &self,
        target: &RequestExecutionSpec<'_>,
        query: &BTreeMap<String, String>,
    ) -> Option<String> {
        self.cache.as_ref()?;
        Some(format!(
            "{:?}|{}|{}",
            target.api_version,
            target.path,
            query
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("&")
        ))
    }

    /// Identity of a key for cache scoping: owner id when known, else a
    /// fingerprint of the key (never the key itself).
    fn key_identity(&self, key: &str) -> String {
        let owner = self
            .api_keys
            .iter()
            .position(|candidate| candidate == key)
            .and_then(|index| self.shared.keys.lock().expect("key state mutex")[index].owner_id);
        match owner {
            Some(owner) => format!("owner:{owner}"),
            None => {
                use std::hash::{Hash, Hasher};
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                key.hash(&mut hasher);
                format!("key:{:016x}", hasher.finish())
            }
        }
    }

    /// Identities of the keys that may send the next request, in round-robin order.
    fn cache_identities(&self, forced_key: Option<&str>, now: u64) -> Vec<String> {
        if let Some(key) = forced_key {
            return vec![self.key_identity(key)];
        }
        let start = *self
            .shared
            .key_cursor
            .lock()
            .expect("key cursor mutex should not be poisoned");
        let mut identities: Vec<String> = Vec::new();
        for offset in 0..self.api_keys.len() {
            let index = (start + offset) % self.api_keys.len();
            if self.is_key_disabled(index, now) {
                continue;
            }
            let identity = self.key_identity(&self.api_keys[index]);
            if !identities.contains(&identity) {
                identities.push(identity);
            }
        }
        identities
    }

    /// TTL of a request: the shortest upstream cache duration of its operation or
    /// selections, each falling back to the configured fallback TTL (29 s by default).
    fn cache_ttl(&self, target: &RequestExecutionSpec<'_>) -> Option<Duration> {
        let (_, fallback) = self.cache.as_ref()?;
        let ttl_of = |path: &str| {
            crate::access::operation_for_path(path)
                .and_then(|op| op.upstream_cache_ttl_secs)
                .map_or(*fallback, Duration::from_secs)
        };
        if target.api_version != ApiVersion::V2 {
            return Some(*fallback);
        }
        let trimmed = target.path.trim_matches('/');
        if !trimmed.contains('/') && !target.selections.is_empty() {
            return target
                .selections
                .iter()
                .map(|selection| ttl_of(&format!("/{trimmed}/{selection}")))
                .min();
        }
        Some(ttl_of(target.path))
    }

    fn store_cached(&self, base: &str, key: &str, target: &RequestExecutionSpec<'_>, json: &Value) {
        if let (Some((cache, _)), Some(ttl)) = (&self.cache, self.cache_ttl(target)) {
            let expires = self.clock.now_ms().saturating_add(ttl.as_millis() as u64);
            cache.put(
                &format!("{base}|{}", self.key_identity(key)),
                json.clone(),
                expires,
            );
        }
    }

    fn base_url_for(&self, api_version: ApiVersion) -> &str {
        match api_version {
            ApiVersion::V2 => &self.config.base_url_v2,
            ApiVersion::V1 => &self.config.base_url_v1,
        }
    }

    #[cfg(test)]
    fn try_acquire_key_slot_at(&self, unix_seconds: u64) -> Option<String> {
        match self.choose_key(&HashSet::new(), None, unix_seconds * 1000) {
            KeyChoice::Acquired { key, .. } => Some(key),
            _ => None,
        }
    }

    fn record_ip_metric(&self, now_ms: u64, kind: IpMetricKind) {
        let mut metrics = self
            .shared
            .metrics
            .lock()
            .expect("executor metrics mutex should not be poisoned");
        let minute_index = now_ms / 60_000;
        if metrics.minute_index != Some(minute_index) {
            flush_ip_metrics(&self.config, &metrics);
            metrics.minute_index = Some(minute_index);
            metrics.calls = 0;
            metrics.waits = 0;
        }
        match kind {
            IpMetricKind::Call => metrics.calls = metrics.calls.saturating_add(1),
            IpMetricKind::Wait => metrics.waits = metrics.waits.saturating_add(1),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum IpMetricKind {
    Call,
    Wait,
}

fn flush_ip_metrics(config: &ExecutorConfig, metrics: &ExecutionMetricsState) {
    let Some(minute_index) = metrics.minute_index else {
        return;
    };
    info!(
        "torn_sdk_ip_usage minute={} calls={} waits={} limit={}",
        minute_index, metrics.calls, metrics.waits, config.rate_limits.per_ip_per_minute
    );
}

impl RequestExecutor<ReqwestTransport> {
    /// Builds a [`RequestExecutor`] using the default reqwest transport.
    pub fn with_default_transport(
        api_keys: Vec<String>,
        config: ExecutorConfig,
    ) -> Result<Self, ExecutorError> {
        let transport = ReqwestTransport::new(config.timeout, config.user_agent.clone())?;
        Self::new(transport, api_keys, config)
    }
}

#[derive(Debug, Clone, Copy)]
struct RequestExecutionSpec<'a> {
    api_version: ApiVersion,
    resource: &'a str,
    path: &'a str,
    method: HttpMethod,
    query: &'a BTreeMap<String, String>,
    selections: &'a [String],
    strategy: RequestStrategy,
}

impl<'a> RequestExecutionSpec<'a> {
    fn from_planned(request: &'a PlannedRequest) -> Self {
        Self {
            api_version: request.api_version,
            resource: &request.resource,
            path: &request.path,
            method: request.method,
            query: &request.query,
            selections: &request.selections,
            strategy: request.strategy,
        }
    }

    fn from_split(split: &'a SplitRequest) -> Self {
        Self {
            api_version: split.api_version,
            resource: &split.resource,
            path: &split.path,
            method: split.method,
            query: &split.query,
            selections: &split.selections,
            strategy: split.strategy,
        }
    }

    fn operation_label(&self) -> String {
        if self.selections.is_empty() {
            self.path.to_string()
        } else {
            format!("{}?{}", self.path, self.selections.join(","))
        }
    }

    /// Operation for errors: the spec operation id when the v2 path (or a single
    /// generic selection) maps to one, else [`Self::operation_label`].
    fn operation_name(&self) -> String {
        if self.api_version == ApiVersion::V2 {
            let trimmed = self.path.trim_matches('/');
            let path = match self.selections {
                [selection] if !trimmed.contains('/') => format!("/{trimmed}/{selection}"),
                [] => self.path.to_string(),
                _ => return self.operation_label(),
            };
            if let Some(op) = crate::access::operation_for_path(&path) {
                return op.operation_id.to_string();
            }
        }
        self.operation_label()
    }

    fn executed_call(&self, key: String, status: u16, fallback: bool) -> ExecutedCall {
        ExecutedCall {
            api_version: self.api_version,
            resource: self.resource.to_string(),
            path: self.path.to_string(),
            method: self.method,
            query: self.query.clone(),
            selections: self.selections.to_vec(),
            strategy: self.strategy,
            key_used: key,
            status,
            fallback,
        }
    }
}

#[derive(Debug)]
struct SingleExecutionResult {
    response_json: Value,
    executed_call: ExecutedCall,
}

fn classify(response: &TransportResponse, expect_json: bool) -> Classified {
    let parsed = serde_json::from_str::<Value>(&response.body);
    if let Ok(json) = &parsed {
        // Torn returns errors as `{ "error": { "code": n, "error": "..." } }`, usually with
        // HTTP 200. Only a pure error envelope counts (classified by code).
        if is_top_level_error_envelope(json) || response.status >= 400 {
            if let Some(code) = json["error"]["code"].as_i64() {
                let message = json["error"]["error"]
                    .as_str()
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                return Classified::Api { code, message };
            }
        }
    }
    if response.status >= 400 {
        return Classified::Http;
    }
    match parsed {
        Ok(json) => Classified::Ok(Some(json)),
        Err(_) if !expect_json => Classified::Ok(None),
        Err(source) => Classified::InvalidJson(source),
    }
}

/// `Retry-After` as delay-seconds or an HTTP-date, relative to `now_ms`.
fn retry_after(response: &TransportResponse, now_ms: u64) -> Option<Duration> {
    parse_retry_after(response.header("retry-after")?, now_ms)
}

/// Parses a `Retry-After` value: delay-seconds, or an HTTP-date (IMF-fixdate, RFC 850 or
/// asctime). A date in the past means "retry now".
pub fn parse_retry_after(value: &str, now_ms: u64) -> Option<Duration> {
    let value = value.trim();
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(Duration::from_secs(seconds));
    }
    let at_ms = parse_http_date(value)?.checked_mul(1000)?;
    Some(Duration::from_millis(at_ms.saturating_sub(now_ms)))
}

/// Unix seconds of an HTTP-date (RFC 9110 section 5.6.7).
fn parse_http_date(value: &str) -> Option<u64> {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let parts: Vec<&str> = value
        .split([' ', ',', '-'])
        .filter(|part| !part.is_empty())
        .collect();
    // IMF-fixdate: Sun, 06 Nov 1994 08:49:37 GMT | RFC 850: Sunday, 06-Nov-94 08:49:37 GMT
    // asctime: Sun Nov  6 08:49:37 1994
    let (day, month, year, time) = match parts.as_slice() {
        [_, day, month, year, time, "GMT"] => (*day, *month, *year, *time),
        [_, month, day, time, year] => (*day, *month, *year, *time),
        _ => return None,
    };
    let day: u64 = day.parse().ok()?;
    let month = MONTHS
        .iter()
        .position(|name| month.eq_ignore_ascii_case(name))? as u64
        + 1;
    let mut year: i64 = year.parse().ok()?;
    if year < 100 {
        year += if year < 70 { 2000 } else { 1900 };
    }
    let mut clock = time.split(':').map(|part| part.parse::<u64>().ok());
    let (hour, minute, second) = (clock.next()??, clock.next()??, clock.next()??);
    if !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    // Days from civil (Howard Hinnant).
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = month as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days * 86_400 + (hour * 3600 + minute * 60 + second) as i64).ok()
}

fn body_excerpt(body: &str) -> String {
    const MAX_BODY_CHARS: usize = 200;
    let snippet: String = body.chars().take(MAX_BODY_CHARS).collect();
    let mut snippet = crate::redact::redact_text(&snippet);
    if body.chars().count() > MAX_BODY_CHARS {
        snippet.push_str("...");
    }
    snippet
}

fn http_status_error_message(response: &TransportResponse) -> String {
    let body = response.body.trim();
    if body.is_empty() {
        return "HTTP error response".to_string();
    }

    const MAX_BODY_CHARS: usize = 160;
    let snippet: String = body.chars().take(MAX_BODY_CHARS).collect();
    let snippet = crate::redact::redact_text(&snippet);
    if body.chars().count() > MAX_BODY_CHARS {
        format!("HTTP error response: {snippet}...")
    } else {
        format!("HTTP error response: {snippet}")
    }
}

fn is_top_level_error_envelope(json: &Value) -> bool {
    matches!(json, Value::Object(map) if map.len() == 1 && map.contains_key("error"))
}

/// Builds the reroute of a planned request onto the other API version, keeping its id and
/// selections. For v2 direct-path and exact-operation requests (`/user/{id}/bazaar`,
/// `/user/bazaar`) both come from the path when the plan does not carry them.
fn build_reroute_request(request: &PlannedRequest) -> Option<PlannedRequest> {
    let catalog = V1Catalog;
    let mut query = request.query.clone();
    query.remove("key");
    match request.api_version {
        ApiVersion::V2 => {
            catalog.resource(&request.resource)?;
            let segments: Vec<&str> = request
                .path
                .trim_matches('/')
                .split('/')
                .filter(|segment| !segment.is_empty())
                .collect();
            let looks_like_id =
                |segment: &str| segment.chars().all(|c| c.is_ascii_digit() || c == ',');
            let (path_id, path_selection) = match segments.as_slice() {
                [_, id, selection] => (Some(*id), Some(*selection)),
                [_, segment] if looks_like_id(segment) => (Some(*segment), None),
                [_, selection] => (None, Some(*selection)),
                _ => (None, None),
            };
            let id = query.remove("id").or_else(|| path_id.map(str::to_string));
            let mut selections = request.selections.clone();
            if selections.is_empty() {
                if let Some(selection) = query.get("selections") {
                    selections = selection.split(',').map(str::to_string).collect();
                } else if let Some(selection) = path_selection {
                    selections = vec![selection.to_string()];
                }
            }
            let path = catalog.build_generic_path(&request.resource, id.as_deref())?;
            if !query.contains_key("selections") && !selections.is_empty() {
                query.insert("selections".into(), selections.join(","));
            }
            Some(PlannedRequest {
                resource: request.resource.clone(),
                path,
                method: request.method,
                query,
                selections,
                strategy: RequestStrategy::VersionFallback,
                fallback_split: Vec::new(),
                api_version: ApiVersion::V1,
            })
        }
        ApiVersion::V1 => {
            let mut segments = request.path.trim_matches('/').split('/');
            let resource = segments.next()?.to_string();
            if let Some(id) = segments.next().filter(|id| !id.is_empty()) {
                query.insert("id".into(), id.to_string());
            }
            if !query.contains_key("selections") && !request.selections.is_empty() {
                query.insert("selections".into(), request.selections.join(","));
            }
            Some(PlannedRequest {
                resource: request.resource.clone(),
                path: format!("/{resource}"),
                method: request.method,
                query,
                selections: request.selections.clone(),
                strategy: RequestStrategy::VersionFallback,
                fallback_split: Vec::new(),
                api_version: ApiVersion::V2,
            })
        }
    }
}

fn merge_json(target: &mut Value, incoming: Value) {
    match (target, incoming) {
        (Value::Object(target_object), Value::Object(incoming_object)) => {
            for (key, value) in incoming_object {
                match target_object.get_mut(&key) {
                    Some(existing) => merge_json(existing, value),
                    None => {
                        target_object.insert(key, value);
                    }
                }
            }
        }
        (target_slot, incoming_value) => {
            *target_slot = incoming_value;
        }
    }
}

fn map_method(method: HttpMethod) -> TransportMethod {
    match method {
        HttpMethod::Get => TransportMethod::Get,
    }
}

fn validate_rate_limit_config(config: &ExecutorConfig) -> Result<(), ExecutorError> {
    if config.rate_limits.per_key_per_minute == 0 {
        return Err(ExecutorError::InvalidConfig {
            field: "rate_limits.per_key_per_minute",
            reason: "must be greater than zero".to_string(),
        });
    }
    if config.rate_limits.per_ip_per_minute == 0 {
        return Err(ExecutorError::InvalidConfig {
            field: "rate_limits.per_ip_per_minute",
            reason: "must be greater than zero".to_string(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::Mutex;

    use super::*;
    use crate::planner::{PlannedRequest, RequestPlan, SplitRequest};
    use crate::transport::{HttpTransport, TransportError};

    #[derive(Debug)]
    struct MockTransport {
        responses: Mutex<VecDeque<Result<TransportResponse, TransportError>>>,
        requests: Mutex<Vec<TransportRequest>>,
    }

    impl MockTransport {
        fn with_responses(responses: Vec<Result<TransportResponse, TransportError>>) -> Self {
            Self {
                responses: Mutex::new(responses.into()),
                requests: Mutex::new(Vec::new()),
            }
        }

        fn requests(&self) -> Vec<TransportRequest> {
            self.requests
                .lock()
                .expect("requests lock should not be poisoned")
                .clone()
        }
    }

    impl HttpTransport for MockTransport {
        async fn execute(
            &self,
            request: &TransportRequest,
        ) -> Result<TransportResponse, TransportError> {
            self.requests
                .lock()
                .expect("requests lock should not be poisoned")
                .push(request.clone());
            self.responses
                .lock()
                .expect("responses lock should not be poisoned")
                .pop_front()
                .expect("response queue should have an entry")
        }
    }

    fn test_config() -> ExecutorConfig {
        ExecutorConfig {
            base_url_v2: "https://api.torn.com/v2".to_string(),
            base_url_v1: "https://api.torn.com".to_string(),
            timeout: Duration::from_secs(1),
            user_agent: "test-agent".to_string(),
            max_attempts: 1,
            network_retry_backoff: Duration::from_millis(1),
            rate_limits: RateLimitConfig {
                per_key_per_minute: 1000,
                per_ip_per_minute: 10000,
                ..RateLimitConfig::default()
            },
            max_in_flight: 4,
            ..ExecutorConfig::default()
        }
    }

    #[tokio::test]
    async fn executes_combined_request_without_fallback() {
        let transport = MockTransport::with_responses(vec![Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"profile":{"id":1},"discord":{"discordID":"x"},"hof":{"position":2}}"#
                .to_string(),
        })]);
        let executor =
            RequestExecutor::new(transport, vec!["k1".to_string()], test_config()).expect("init");

        let mut query = BTreeMap::new();
        query.insert("selections".to_string(), "profile,discord,hof".to_string());
        query.insert("id".to_string(), "123".to_string());

        let plan = RequestPlan {
            resource: "user".to_string(),
            requests: vec![PlannedRequest {
                resource: "user".to_string(),
                path: "/user".to_string(),
                method: HttpMethod::Get,
                query,
                selections: vec![
                    "profile".to_string(),
                    "discord".to_string(),
                    "hof".to_string(),
                ],
                strategy: RequestStrategy::GenericCombined,
                fallback_split: Vec::new(),
                api_version: ApiVersion::V2,
            }],
        };

        let report = executor
            .execute_plan(&plan)
            .await
            .expect("execution should work");
        assert_eq!(report.calls.len(), 1);
        assert_eq!(report.calls[0].path, "/user");
        assert_eq!(report.calls[0].status, 200);
        assert_eq!(report.merged_json["profile"]["id"], 1);
        assert_eq!(report.merged_json["discord"]["discordID"], "x");
        assert_eq!(report.merged_json["hof"]["position"], 2);
    }

    #[tokio::test]
    async fn falls_back_to_split_requests_on_selection_combination_error() {
        let transport = MockTransport::with_responses(vec![
            Ok(TransportResponse {
                headers: Default::default(),
                status: 400,
                body: r#"{"error":{"code":4,"error":"Wrong fields"}}"#.to_string(),
            }),
            Ok(TransportResponse {
                headers: Default::default(),
                status: 200,
                body: r#"{"profile":{"id":1}}"#.to_string(),
            }),
            Ok(TransportResponse {
                headers: Default::default(),
                status: 200,
                body: r#"{"discord":{"discordID":"abc"}}"#.to_string(),
            }),
        ]);
        let executor =
            RequestExecutor::new(transport, vec!["k1".to_string()], test_config()).expect("init");

        let mut combined_query = BTreeMap::new();
        combined_query.insert("selections".to_string(), "profile,discord".to_string());

        let mut split_profile_query = BTreeMap::new();
        split_profile_query.insert("selections".to_string(), "profile".to_string());
        let mut split_discord_query = BTreeMap::new();
        split_discord_query.insert("selections".to_string(), "discord".to_string());

        let plan = RequestPlan {
            resource: "user".to_string(),
            requests: vec![PlannedRequest {
                resource: "user".to_string(),
                path: "/user".to_string(),
                method: HttpMethod::Get,
                query: combined_query,
                selections: vec!["profile".to_string(), "discord".to_string()],
                strategy: RequestStrategy::GenericCombined,
                fallback_split: vec![
                    SplitRequest {
                        resource: "user".to_string(),
                        path: "/user".to_string(),
                        method: HttpMethod::Get,
                        query: split_profile_query,
                        selections: vec!["profile".to_string()],
                        strategy: RequestStrategy::GenericSingle,
                        api_version: ApiVersion::V2,
                    },
                    SplitRequest {
                        resource: "user".to_string(),
                        path: "/user".to_string(),
                        method: HttpMethod::Get,
                        query: split_discord_query,
                        selections: vec!["discord".to_string()],
                        strategy: RequestStrategy::GenericSingle,
                        api_version: ApiVersion::V2,
                    },
                ],
                api_version: ApiVersion::V2,
            }],
        };

        let report = executor
            .execute_plan(&plan)
            .await
            .expect("execution should work");
        assert_eq!(report.calls.len(), 2);
        assert!(report.calls.iter().all(|call| call.fallback));
        assert_eq!(report.merged_json["profile"]["id"], 1);
        assert_eq!(report.merged_json["discord"]["discordID"], "abc");
    }

    #[tokio::test]
    async fn rotate_keys_when_multiple_are_available() {
        let transport = MockTransport::with_responses(vec![
            Ok(TransportResponse {
                headers: Default::default(),
                status: 200,
                body: r#"{"profile":{"id":1}}"#.to_string(),
            }),
            Ok(TransportResponse {
                headers: Default::default(),
                status: 200,
                body: r#"{"discord":{"discordID":"x"}}"#.to_string(),
            }),
        ]);
        let executor = RequestExecutor::new(
            transport,
            vec!["key-1".to_string(), "key-2".to_string()],
            test_config(),
        )
        .expect("init");

        let mut q1 = BTreeMap::new();
        q1.insert("selections".to_string(), "profile".to_string());
        let mut q2 = BTreeMap::new();
        q2.insert("selections".to_string(), "discord".to_string());

        let plan = RequestPlan {
            resource: "user".to_string(),
            requests: vec![
                PlannedRequest {
                    resource: "user".to_string(),
                    path: "/user".to_string(),
                    method: HttpMethod::Get,
                    query: q1,
                    selections: vec!["profile".to_string()],
                    strategy: RequestStrategy::GenericSingle,
                    fallback_split: vec![],
                    api_version: ApiVersion::V2,
                },
                PlannedRequest {
                    resource: "user".to_string(),
                    path: "/user".to_string(),
                    method: HttpMethod::Get,
                    query: q2,
                    selections: vec!["discord".to_string()],
                    strategy: RequestStrategy::GenericSingle,
                    fallback_split: vec![],
                    api_version: ApiVersion::V2,
                },
            ],
        };

        let report = executor
            .execute_plan(&plan)
            .await
            .expect("execution should work");
        assert_eq!(report.calls.len(), 2);
        assert_eq!(report.calls[0].key_used, "key-1");
        assert_eq!(report.calls[1].key_used, "key-2");
    }

    fn single_user_plan(selection: &str) -> RequestPlan {
        let mut query = BTreeMap::new();
        query.insert("selections".to_string(), selection.to_string());

        RequestPlan {
            resource: "user".to_string(),
            requests: vec![PlannedRequest {
                resource: "user".to_string(),
                path: "/user".to_string(),
                method: HttpMethod::Get,
                query,
                selections: vec![selection.to_string()],
                strategy: RequestStrategy::GenericSingle,
                fallback_split: vec![],
                api_version: ApiVersion::V2,
            }],
        }
    }

    #[test]
    fn ip_budget_is_shared_by_every_key() {
        let config = ExecutorConfig {
            rate_limits: RateLimitConfig {
                per_key_per_minute: 100,
                per_ip_per_minute: 2,
                ..RateLimitConfig::default()
            },
            ..test_config()
        };
        let executor = RequestExecutor::new(
            MockTransport::with_responses(Vec::new()),
            vec!["key-1".to_string(), "key-2".to_string()],
            config,
        )
        .expect("init");
        assert!(executor.try_acquire_key_slot_at(10).is_some());
        assert!(executor.try_acquire_key_slot_at(10).is_some());
        // Both keys still have key budget; the shared IP budget is spent.
        assert!(executor.try_acquire_key_slot_at(10).is_none());
        assert!(executor.try_acquire_key_slot_at(70).is_some());
    }

    #[tokio::test]
    async fn ignores_noncanonical_error_fields_in_success_payloads() {
        let transport = MockTransport::with_responses(vec![Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"profile":{"id":1},"error":{"hint":"non-fatal metadata"}}"#.to_string(),
        })]);
        let executor = RequestExecutor::new(
            transport,
            vec!["key-1".to_string()],
            ExecutorConfig {
                max_attempts: 1,
                ..test_config()
            },
        )
        .expect("init");

        let mut query = BTreeMap::new();
        query.insert("selections".to_string(), "profile".to_string());

        let plan = RequestPlan {
            resource: "user".to_string(),
            requests: vec![PlannedRequest {
                resource: "user".to_string(),
                path: "/user".to_string(),
                method: HttpMethod::Get,
                query,
                selections: vec!["profile".to_string()],
                strategy: RequestStrategy::GenericSingle,
                fallback_split: vec![],
                api_version: ApiVersion::V2,
            }],
        };

        let report = executor
            .execute_plan(&plan)
            .await
            .expect("execution should work");
        assert_eq!(report.calls.len(), 1);
        assert_eq!(report.merged_json["profile"]["id"], 1);
    }

    #[tokio::test]
    async fn treats_top_level_error_envelope_as_error_on_200_status() {
        let transport = MockTransport::with_responses(vec![Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"error":{"code":101,"error":"Key is invalid"}}"#.to_string(),
        })]);
        let executor = RequestExecutor::new(
            transport,
            vec!["key-1".to_string()],
            ExecutorConfig {
                max_attempts: 1,
                ..test_config()
            },
        )
        .expect("init");

        let mut query = BTreeMap::new();
        query.insert("selections".to_string(), "profile".to_string());

        let plan = RequestPlan {
            resource: "user".to_string(),
            requests: vec![PlannedRequest {
                resource: "user".to_string(),
                path: "/user".to_string(),
                method: HttpMethod::Get,
                query,
                selections: vec!["profile".to_string()],
                strategy: RequestStrategy::GenericSingle,
                fallback_split: vec![],
                api_version: ApiVersion::V2,
            }],
        };

        let err = executor
            .execute_plan(&plan)
            .await
            .expect_err("execution should fail");
        match err {
            ExecutorError::Api {
                status,
                code,
                message,
                ..
            } => {
                assert_eq!(status, 200);
                assert_eq!(code, Some(101));
                assert_eq!(message, "Key is invalid");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[tokio::test]
    async fn retries_transient_http_status_before_success() {
        let transport = MockTransport::with_responses(vec![
            Ok(TransportResponse {
                headers: Default::default(),
                status: 503,
                body: r#"{"error":{"error":"temporarily unavailable"}}"#.to_string(),
            }),
            Ok(TransportResponse {
                headers: Default::default(),
                status: 200,
                body: r#"{"profile":{"id":1}}"#.to_string(),
            }),
        ]);
        let executor = RequestExecutor::new(
            transport,
            vec!["key-1".to_string()],
            ExecutorConfig {
                max_attempts: 2,
                network_retry_backoff: Duration::from_millis(1),
                ..test_config()
            },
        )
        .expect("init");

        let report = executor
            .execute_plan(&single_user_plan("profile"))
            .await
            .expect("execution should retry and succeed");

        assert_eq!(report.calls.len(), 1);
        assert_eq!(report.calls[0].status, 200);
        assert_eq!(executor.transport.requests().len(), 2);
    }

    #[tokio::test]
    async fn non_json_http_error_returns_http_error() {
        let transport = MockTransport::with_responses(vec![Ok(TransportResponse {
            headers: Default::default(),
            status: 503,
            body: "service temporarily unavailable".to_string(),
        })]);
        let executor = RequestExecutor::new(
            transport,
            vec!["key-1".to_string()],
            ExecutorConfig {
                max_attempts: 1,
                ..test_config()
            },
        )
        .expect("init");

        let err = executor
            .execute_plan(&single_user_plan("profile"))
            .await
            .expect_err("execution should fail");
        match err {
            ExecutorError::Http {
                status, message, ..
            } => {
                assert_eq!(status, 503);
                assert!(message.contains("service temporarily unavailable"));
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn rejects_zero_rate_limit_configuration() {
        let mut config = test_config();
        config.rate_limits.per_key_per_minute = 0;
        let err = RequestExecutor::new(
            MockTransport::with_responses(Vec::new()),
            vec!["k1".into()],
            config,
        )
        .expect_err("init should fail");
        assert!(matches!(
            err,
            ExecutorError::InvalidConfig {
                field: "rate_limits.per_key_per_minute",
                ..
            }
        ));

        let mut config = test_config();
        config.rate_limits.per_ip_per_minute = 0;
        let err = RequestExecutor::new(
            MockTransport::with_responses(Vec::new()),
            vec!["k1".into()],
            config,
        )
        .expect_err("init should fail");
        assert!(matches!(
            err,
            ExecutorError::InvalidConfig {
                field: "rate_limits.per_ip_per_minute",
                ..
            }
        ));
    }

    #[tokio::test]
    async fn reroutes_to_v1_on_code_22() {
        let transport = MockTransport::with_responses(vec![
            Ok(TransportResponse {
                headers: Default::default(),
                status: 400,
                body:
                    r#"{"error":{"code":22,"error":"This selection is only available in API v1"}}"#
                        .to_string(),
            }),
            Ok(TransportResponse {
                headers: Default::default(),
                status: 200,
                body: r#"{"networth":{"total":999}}"#.to_string(),
            }),
        ]);
        let executor = RequestExecutor::new(
            transport,
            vec!["key-1".to_string()],
            ExecutorConfig {
                max_attempts: 1,
                ..test_config()
            },
        )
        .expect("init");

        let mut query = BTreeMap::new();
        query.insert("selections".to_string(), "networth".to_string());
        query.insert("id".to_string(), "3637232".to_string());
        query.insert("limit".to_string(), "10".to_string());
        query.insert("foo".to_string(), "bar".to_string());

        let plan = RequestPlan {
            resource: "user".to_string(),
            requests: vec![PlannedRequest {
                resource: "user".to_string(),
                path: "/user".to_string(),
                method: HttpMethod::Get,
                query,
                selections: vec!["networth".to_string()],
                strategy: RequestStrategy::GenericSingle,
                fallback_split: vec![],
                api_version: ApiVersion::V2,
            }],
        };

        let report = executor
            .execute_plan(&plan)
            .await
            .expect("execution should work");
        assert_eq!(report.calls.len(), 1);
        assert_eq!(report.calls[0].api_version, ApiVersion::V1);
        assert_eq!(report.calls[0].path, "/user/3637232");
        assert!(report.calls[0].fallback);
        assert_eq!(report.merged_json["networth"]["total"], 999);

        let requests = executor.transport.requests();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].base_url, "https://api.torn.com/v2");
        assert_eq!(requests[1].base_url, "https://api.torn.com");
        assert_eq!(requests[1].path, "/user/3637232");
        assert_eq!(
            requests[1].query.get("selections"),
            Some(&"networth".to_string())
        );
        assert_eq!(requests[1].query.get("limit"), Some(&"10".to_string()));
        assert!(!requests[1].query.contains_key("id"));
        // Unknown query parameters are forwarded verbatim on the reroute.
        assert_eq!(requests[1].query.get("foo"), Some(&"bar".to_string()));
    }

    #[test]
    fn executed_call_debug_redacts_key_used() {
        let call = ExecutedCall {
            api_version: ApiVersion::V2,
            resource: "user".to_string(),
            path: "/user".to_string(),
            method: HttpMethod::Get,
            query: BTreeMap::new(),
            selections: vec!["profile".to_string()],
            strategy: RequestStrategy::GenericSingle,
            key_used: "raw-secret-api-key".to_string(),
            status: 200,
            fallback: false,
        };

        let debug = format!("{call:?}");
        assert!(!debug.contains("raw-secret-api-key"));
        assert!(debug.contains("***-key"));
    }
}
