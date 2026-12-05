//! High-level ergonomic resource wrappers built on top of [`crate::TornClient`].

use std::path::Path;

use crate::client::{ClientError, TornClient};
use crate::transport::{HttpTransport, ReqwestTransport};

mod internal;
mod openapi_runtime;

/// Generated typed operations and parameter structs for every pinned OpenAPI endpoint.
pub mod generated;

/// Company resource wrapper.
pub mod company;
/// Shared SDK wrapper error types.
pub mod error;
/// Faction resource wrapper.
pub mod faction;
/// Forum resource wrapper.
pub mod forum;
/// Key resource wrapper.
pub mod key;
/// Market resource wrapper.
pub mod market;
/// Shared wrapper option types.
pub mod options;
/// Property resource wrapper.
pub mod property;
/// Racing resource wrapper.
pub mod racing;
/// Torn resource wrapper.
pub mod torn;
/// User resource wrapper.
pub mod user;

pub use company::{CompanyApi, CompanyOptions};
pub use error::SdkError;
pub use faction::{FactionApi, FactionOptions};
pub use forum::{ForumApi, ForumOptions};
pub use key::{KeyApi, KeyOptions};
pub use market::{MarketApi, MarketOptions};
pub use options::{BaseOptions, SortOrder};
pub use property::{PropertyApi, PropertyOptions};
pub use racing::{RacingApi, RacingOptions};
pub use torn::{TornApi, TornOptions};
pub use user::{UserApi, UserOptions, UserTarget};

#[derive(Debug)]
/// Top-level ergonomic SDK wrapper entrypoint.
///
/// Cheap to clone: clones share the key pool, rate limiter, cache and hooks.
pub struct TornSdk<T: HttpTransport> {
    client: TornClient<T>,
}

impl<T: HttpTransport> Clone for TornSdk<T> {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
        }
    }
}

impl<T: HttpTransport> TornSdk<T> {
    /// Creates a wrapper facade from an initialized client.
    pub fn new(client: TornClient<T>) -> Self {
        Self { client }
    }

    /// Exposes the underlying low-level client.
    pub fn client(&self) -> &TornClient<T> {
        &self.client
    }

    /// Returns exact-path operations with generated request and response types.
    pub fn openapi(&self) -> generated::OpenApi<'_, T> {
        generated::OpenApi {
            client: &self.client,
        }
    }

    /// Returns the `user` resource API.
    pub fn user(&self) -> UserApi<'_, T> {
        UserApi {
            client: &self.client,
        }
    }

    /// Returns the `company` resource API.
    pub fn company(&self) -> CompanyApi<'_, T> {
        CompanyApi {
            client: &self.client,
        }
    }

    /// Returns the `faction` resource API.
    pub fn faction(&self) -> FactionApi<'_, T> {
        FactionApi {
            client: &self.client,
        }
    }

    /// Returns the `forum` resource API.
    pub fn forum(&self) -> ForumApi<'_, T> {
        ForumApi {
            client: &self.client,
        }
    }

    /// Returns the `key` resource API.
    pub fn key(&self) -> KeyApi<'_, T> {
        KeyApi {
            client: &self.client,
        }
    }

    /// Returns the `market` resource API.
    pub fn market(&self) -> MarketApi<'_, T> {
        MarketApi {
            client: &self.client,
        }
    }

    /// Returns the `property` resource API.
    pub fn property(&self) -> PropertyApi<'_, T> {
        PropertyApi {
            client: &self.client,
        }
    }

    /// Returns the `racing` resource API.
    pub fn racing(&self) -> RacingApi<'_, T> {
        RacingApi {
            client: &self.client,
        }
    }

    /// Returns the `torn` resource API.
    pub fn torn(&self) -> TornApi<'_, T> {
        TornApi {
            client: &self.client,
        }
    }
}

impl TornSdk<ReqwestTransport> {
    /// Builds a reqwest-backed SDK from environment configuration and the embedded
    /// capabilities; no filesystem path is needed.
    pub fn from_env() -> Result<Self, ClientError> {
        TornClient::from_env().map(Self::new)
    }

    /// Like [`Self::from_env`] but loads capabilities from a file.
    pub fn from_env_with_capabilities_file(
        capabilities_path: impl AsRef<Path>,
    ) -> Result<Self, ClientError> {
        TornClient::from_env_with_capabilities_file(capabilities_path).map(Self::new)
    }

    /// One-liner for a single key with default configuration.
    pub fn with_key(api_key: impl Into<String>) -> Result<Self, ClientError> {
        Self::with_keys(vec![api_key.into()], crate::ExecutorConfig::default())
    }

    /// Builds an SDK for a key pool with explicit configuration.
    pub fn with_keys(
        api_keys: Vec<String>,
        config: crate::ExecutorConfig,
    ) -> Result<Self, ClientError> {
        TornClient::from_keys(api_keys, config).map(Self::new)
    }
}
