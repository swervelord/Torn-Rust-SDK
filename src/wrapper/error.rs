use thiserror::Error;

use crate::client::ClientError;

#[derive(Debug, Error)]
#[non_exhaustive]
/// Error type returned by high-level wrapper APIs.
pub enum SdkError {
    /// Wrapped low-level client failure.
    #[error("client error: {0}")]
    Client(#[from] ClientError),
    /// Typed decoding failure with JSON path, operation and raw body.
    #[error("decode error: {0}")]
    Decode(#[from] crate::decode::DecodeError),
    /// Client-side validation failure prior to network dispatch.
    #[error("validation error: {0}")]
    Validation(String),
}

impl SdkError {
    /// Stable error kind name:
    /// `api|http|transport|decode|validation|no_usable_keys|timeout|cancelled`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Client(error) => error.kind(),
            Self::Decode(_) => "decode",
            Self::Validation(_) => "validation",
        }
    }
}

impl crate::errors::ErrorClass for SdkError {
    fn code(&self) -> Option<i64> {
        match self {
            Self::Client(error) => error.code(),
            _ => None,
        }
    }

    fn http_status(&self) -> Option<u16> {
        match self {
            Self::Client(error) => error.http_status(),
            _ => None,
        }
    }

    fn is_transport(&self) -> bool {
        matches!(self, Self::Client(error) if error.is_transport())
    }

    fn is_access_error(&self) -> bool {
        matches!(self, Self::Client(error) if error.is_access_error())
    }

    fn is_key_error(&self) -> bool {
        matches!(self, Self::Client(error) if error.is_key_error())
    }
}
