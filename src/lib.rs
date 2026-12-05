//! Typed, async Rust client for the Torn API.
//!
//! Every Torn API v2 endpoint is available as a typed method, with key pooling, per-key rate
//! limiting, retries, batching and pagination handled by the client.
//!
//! - [`TornSdk`] is the main entry point: per-resource helpers (`sdk.user()`, `sdk.faction()`,
//!   ...) and every v2 operation through [`TornSdk::openapi`].
//! - [`TornClient`] is the lower-level layer: batched selection requests, raw JSON access and
//!   execution reports.
//!
//! ```no_run
//! use torn_sdk::{TornSdk, UserTarget};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let sdk = TornSdk::from_env()?; // reads TORN_API_KEY or TORN_API_KEYS
//!     let me = sdk.user().profile(UserTarget::me()).await?;
//!     println!("{} is level {}", me.profile.name, me.profile.level);
//!     Ok(())
//! }
//! ```
//!
//! Routing is driven by capabilities metadata generated from the pinned Torn OpenAPI spec and
//! embedded in the crate: combinable selections are batched into one v2 request, and the few
//! selections v2 does not serve fall back to v1. See the repository README for recipes.
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links, rustdoc::bare_urls)]

// Compile (and, where possible, run) the code blocks of the README and the guides as doc tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
#[cfg(doctest)]
#[doc = include_str!("../docs/guides/CLIENT_API.md")]
struct ClientApiGuideDoctests;
#[cfg(doctest)]
#[doc = include_str!("../docs/guides/SDK_EXAMPLES.md")]
struct SdkExamplesGuideDoctests;
#[cfg(doctest)]
#[doc = include_str!("../docs/guides/ERRORS.md")]
struct ErrorsGuideDoctests;

/// Generated runtime metadata (error codes, operation table).
mod generated;
/// Typed and raw response models.
#[macro_use]
pub mod models;
/// Key access levels per operation and selection.
pub mod access;
/// Optional response cache.
pub mod cache;
/// Cooperative request cancellation.
pub mod cancel;
/// Capabilities metadata model and loader for planner inputs.
pub mod capabilities;
/// High-level client API used by wrappers and direct SDK integrations.
pub mod client;
/// Time source abstraction (system and virtual clocks).
pub mod clock;
/// Typed decoding with JSON-path diagnostics and tolerant/strict modes.
pub mod decode;
/// Environment variable loading for runtime client/executor configuration.
pub mod env_config;
/// Planner-specific error types.
pub mod error;
/// Torn error codes, failure policy and classification helpers.
pub mod errors;
/// Request execution engine with retry, fallback, and rate-limit handling.
pub mod executor;
/// Torn URL builders and TCT time helpers.
pub mod helpers;
/// Request lifecycle hooks.
pub mod hooks;
/// Pagination over `_metadata.links`.
pub mod pagination;
/// Request planning logic for v2/v1 route selection and fallback plans.
pub mod planner;
/// In-memory per-key and per-IP rate limiting primitives.
pub mod rate_limit;
/// Secret redaction helpers used by every formatting path.
pub mod redact;
/// Consumer test kit: mock transport, fixtures, virtual-clock SDK.
pub mod testing;
/// HTTP transport abstraction and default reqwest implementation.
pub mod transport;
/// Static v1 resource/selection catalog used for fallback routing.
pub mod v1_catalog;
/// Ergonomic typed/raw resource wrappers built on top of [`TornClient`].
pub mod wrapper;

/// Crate version of this SDK.
pub const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Pinned Torn OpenAPI version.
pub const SPEC_VERSION: &str = generated::operations::SPEC_VERSION;
/// SHA-256 of the pinned canonical OpenAPI document.
pub const SPEC_SHA256: &str = generated::operations::SPEC_SHA256;

/// Access-level types.
pub use access::AccessLevel;
/// Cache, clock and hook types.
pub use cache::{CacheConfig, InMemoryCache, ResponseCache};
pub use cancel::CancellationToken;
/// Generated capabilities document root and related metadata models.
pub use capabilities::{CapabilitiesDocument, ResourceCapabilities, SelectionCapability};
/// High-level client and request option types.
pub use client::{ClientError, DataRequestOptions, TornClient};
pub use clock::{Clock, SystemClock, VirtualClock};
/// Decode error and mode types.
pub use decode::{DecodeError, DecodeMode};
/// Environment config loading types.
pub use env_config::{EnvConfigError, RuntimeEnvConfig};
/// Planner error type.
pub use error::PlannerError;
/// Error-code types and classification helpers.
pub use errors::{ErrorClass, TornErrorCode};
/// Execution configuration, results, and executor types.
pub use executor::{
    ExecutedCall, ExecutionOptions, ExecutionReport, ExecutorConfig, ExecutorError, JitterMode,
    KeyState, KeyStatus, RequestExecutor, SelectionFailure,
};
pub use hooks::{Hooks, RequestEvent};
/// Planning request/plan types and routing enums.
pub use planner::{
    ApiVersion, HttpMethod, PlanRequest, PlannedRequest, RequestPlan, RequestPlanner,
    RequestStrategy, SplitRequest,
};
/// Rate-limit configuration and acquisition result types.
pub use rate_limit::{AcquireResult, DEFAULT_PER_IP_PER_MINUTE, RateLimitConfig, RateLimiter};
/// Transport abstraction and concrete reqwest transport type.
pub use transport::{
    HttpTransport, ReqwestTransport, TransportError, TransportMethod, TransportRequest,
    TransportResponse,
};
/// Static v1 catalog types.
pub use v1_catalog::{V1Catalog, V1ResourceSpec};
/// Wrapper entrypoint, options, and per-resource APIs.
pub use wrapper::{
    BaseOptions, CompanyApi, CompanyOptions, FactionApi, FactionOptions, ForumApi, ForumOptions,
    KeyApi, KeyOptions, MarketApi, MarketOptions, PropertyApi, PropertyOptions, RacingApi,
    RacingOptions, SdkError, SortOrder, TornApi, TornOptions, TornSdk, UserApi, UserOptions,
    UserTarget,
};
