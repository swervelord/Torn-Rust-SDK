//! Torn API error codes and the data-driven failure policy.
//!
//! The code enum and policy table are generated from `spec/shared/error-codes.json` into
//! `src/generated/error_codes.rs`. The executor classifies failures only by error code and
//! HTTP status, never by message text.

pub use crate::generated::error_codes::{
    DEFAULT_BASE_DELAY_MS, DEFAULT_MAX_ATTEMPTS, DEFAULT_MAX_DELAY_MS, DEFAULT_RETRY_AFTER_CAP_MS,
    ERROR_CODES, HTTP_RETRY_STATUSES, TornErrorCode,
};

/// Error category from `error-codes.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCategory {
    /// The request itself is wrong (selection, id, category...).
    Request,
    /// The key is unusable.
    Key,
    /// Per-user rate limit.
    Rate,
    /// IP-level block.
    Ip,
    /// API-wide outage.
    Server,
    /// Temporary backend failure.
    Transient,
    /// Key access level too low.
    Access,
    /// Selection lives on the other API version.
    Routing,
}

/// What the executor does when it sees a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorAction {
    /// Return the error.
    Fail,
    /// Retry immediately with the next healthy key.
    RotateKey,
    /// Mark the key rate-limited; rotate if another key has budget, else wait.
    WaitRateWindow,
    /// Retry with exponential backoff and full jitter.
    RetryBackoff,
    /// Re-plan once on the other API version.
    RerouteVersion,
}

/// Whether and how long a code disables the key that triggered it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyDisable {
    /// Key stays usable.
    None,
    /// Key is disabled for the rest of the client lifetime.
    ClientLifetime,
    /// Key is disabled until the next UTC midnight.
    UntilUtcMidnight,
}

/// Policy row for one documented code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorCodeInfo {
    /// Numeric code.
    pub code: i64,
    /// PascalCase name.
    pub name: &'static str,
    /// snake_case name.
    pub snake: &'static str,
    /// Documented message.
    pub message: &'static str,
    /// Category.
    pub category: ErrorCategory,
    /// Executor action.
    pub action: ErrorAction,
    /// Key disabling policy.
    pub disable_key: KeyDisable,
    /// Whether the executor may retry (possibly with another key/route/version).
    pub retryable: bool,
}

impl TornErrorCode {
    /// Policy row for this code (`None` for undocumented codes).
    pub fn info(self) -> Option<&'static ErrorCodeInfo> {
        code_info(self.code())
    }
}

impl std::fmt::Display for TornErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.info() {
            Some(info) => write!(f, "{} ({})", info.name, info.code),
            None => write!(f, "unknown error code {}", self.code()),
        }
    }
}

/// Policy row for a numeric code.
pub fn code_info(code: i64) -> Option<&'static ErrorCodeInfo> {
    ERROR_CODES.iter().find(|info| info.code == code)
}

/// Classification helpers shared by every SDK error type.
pub trait ErrorClass {
    /// Torn API error code, when the failure carries one.
    fn code(&self) -> Option<i64>;

    /// HTTP status, when the failure is an HTTP-level error.
    fn http_status(&self) -> Option<u16> {
        None
    }

    /// Whether the failure is a network/transport error.
    fn is_transport(&self) -> bool {
        false
    }

    /// Typed Torn error code.
    fn error_code(&self) -> Option<TornErrorCode> {
        self.code().map(TornErrorCode::from_code)
    }

    /// Whether retrying (possibly with another key, route or version) can succeed.
    fn is_retryable(&self) -> bool {
        if let Some(code) = self.code() {
            return code_info(code).is_some_and(|info| info.retryable);
        }
        self.is_transport()
            || self
                .http_status()
                .is_some_and(|status| HTTP_RETRY_STATUSES.contains(&status))
    }

    /// Whether the key itself is unusable (codes 1, 2, 10, 13, 14, 18).
    fn is_key_error(&self) -> bool {
        self.code()
            .and_then(code_info)
            .is_some_and(|info| info.category == ErrorCategory::Key)
    }

    /// Whether the failure is a rate limit (code 5 or HTTP 429).
    fn is_rate_limit(&self) -> bool {
        self.code()
            .and_then(code_info)
            .is_some_and(|info| info.category == ErrorCategory::Rate)
            || self.http_status() == Some(429)
    }

    /// Whether the key's access level is too low (code 16, or a client-side access check).
    fn is_access_error(&self) -> bool {
        self.code()
            .and_then(code_info)
            .is_some_and(|info| info.category == ErrorCategory::Access)
    }

    /// Whether the failure is temporary (transient codes, retryable HTTP statuses, network).
    fn is_transient(&self) -> bool {
        self.code()
            .and_then(code_info)
            .is_some_and(|info| info.category == ErrorCategory::Transient)
            || self.is_transport()
            || self
                .http_status()
                .is_some_and(|status| HTTP_RETRY_STATUSES.contains(&status) && status != 429)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_covers_all_documented_codes() {
        assert_eq!(ERROR_CODES.len(), 34);
        for (index, info) in ERROR_CODES.iter().enumerate() {
            assert_eq!(info.code, index as i64);
            assert_eq!(TornErrorCode::from_code(info.code).code(), info.code);
        }
        assert_eq!(TornErrorCode::from_code(99), TornErrorCode::Other(99));
        assert!(TornErrorCode::Other(99).info().is_none());
    }

    #[test]
    fn policy_matches_error_codes_json() {
        let incorrect = TornErrorCode::IncorrectKey.info().expect("code 2");
        assert_eq!(incorrect.action, ErrorAction::RotateKey);
        assert_eq!(incorrect.disable_key, KeyDisable::ClientLifetime);
        let daily = code_info(14).expect("code 14");
        assert_eq!(daily.disable_key, KeyDisable::UntilUtcMidnight);
        let access = code_info(16).expect("code 16");
        assert_eq!(
            (access.action, access.disable_key),
            (ErrorAction::RotateKey, KeyDisable::None)
        );
        assert_eq!(code_info(17).expect("17").action, ErrorAction::RetryBackoff);
        assert_eq!(
            code_info(22).expect("22").action,
            ErrorAction::RerouteVersion
        );
        assert_eq!(DEFAULT_MAX_ATTEMPTS, 4);
        assert_eq!(DEFAULT_BASE_DELAY_MS, 500);
    }
}
