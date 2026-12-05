//! Request lifecycle hooks.
//!
//! Hook payloads never contain an API key: URLs are built without the `key` parameter and
//! keys appear only as [`crate::redact::key_hint`] values.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use crate::planner::ApiVersion;

/// Payload passed to every hook.
#[derive(Debug, Clone)]
pub struct RequestEvent {
    /// Operation label: request path plus selections (for example `/user?basic,bars`).
    pub operation: String,
    /// API version of the send.
    pub api_version: ApiVersion,
    /// Full URL without any key.
    pub url: String,
    /// 1-based send number for this logical request.
    pub attempt: u32,
    /// Redacted key hint (`***` + last four characters).
    pub key_hint: String,
    /// HTTP status, once a response arrived.
    pub status: Option<u16>,
    /// Torn error code, when the response carried one.
    pub error_code: Option<i64>,
    /// Time from send to response.
    pub duration: Option<Duration>,
    /// Delay before the next attempt (`on_retry`).
    pub retry_delay: Option<Duration>,
    /// Redacted error description (`on_retry`, `on_error`).
    pub error: Option<String>,
}

/// Hook callback type.
pub type HookFn = Arc<dyn Fn(&RequestEvent) + Send + Sync>;

/// Optional callbacks invoked by the executor.
#[derive(Clone, Default)]
pub struct Hooks {
    /// Called before each HTTP send.
    pub on_request: Option<HookFn>,
    /// Called after each HTTP response (any status).
    pub on_response: Option<HookFn>,
    /// Called when the executor retries, rotates keys or waits for a rate limit.
    pub on_retry: Option<HookFn>,
    /// Called when a logical request fails.
    pub on_error: Option<HookFn>,
}

impl Hooks {
    /// Sets `on_request`.
    pub fn on_request(mut self, hook: impl Fn(&RequestEvent) + Send + Sync + 'static) -> Self {
        self.on_request = Some(Arc::new(hook));
        self
    }

    /// Sets `on_response`.
    pub fn on_response(mut self, hook: impl Fn(&RequestEvent) + Send + Sync + 'static) -> Self {
        self.on_response = Some(Arc::new(hook));
        self
    }

    /// Sets `on_retry`.
    pub fn on_retry(mut self, hook: impl Fn(&RequestEvent) + Send + Sync + 'static) -> Self {
        self.on_retry = Some(Arc::new(hook));
        self
    }

    /// Sets `on_error`.
    pub fn on_error(mut self, hook: impl Fn(&RequestEvent) + Send + Sync + 'static) -> Self {
        self.on_error = Some(Arc::new(hook));
        self
    }

    pub(crate) fn emit(hook: &Option<HookFn>, event: &RequestEvent) {
        if let Some(hook) = hook {
            hook(event);
        }
    }
}

impl fmt::Debug for Hooks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Hooks")
            .field("on_request", &self.on_request.is_some())
            .field("on_response", &self.on_response.is_some())
            .field("on_retry", &self.on_retry.is_some())
            .field("on_error", &self.on_error.is_some())
            .finish()
    }
}
