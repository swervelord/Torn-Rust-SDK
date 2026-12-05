//! High-level client API for planned Torn resource requests.

use std::collections::BTreeMap;
use std::path::Path;

use serde::de::DeserializeOwned;
use thiserror::Error;

use crate::CapabilitiesDocument;
use crate::env_config::EnvConfigError;
use crate::error::PlannerError;
use crate::executor::{
    ExecutionOptions, ExecutionReport, ExecutorConfig, ExecutorError, RequestExecutor,
};
use crate::planner::{PlanRequest, RequestPlanner};
use crate::transport::{HttpTransport, ReqwestTransport};

#[derive(Clone, Default)]
/// Optional request controls applied by high-level client helpers.
///
/// `Debug` redacts a `key` filter.
pub struct DataRequestOptions {
    /// Resource identifier used by generic or direct endpoints.
    pub id: Option<String>,
    /// Query filter values merged into planner requests when supported.
    pub filters: BTreeMap<String, String>,
    /// Explicit path template arguments for direct endpoint routing.
    pub path_args: BTreeMap<String, String>,
    /// Legacy selections to request through `legacy` when supported.
    pub legacy_selections: Vec<String>,
    /// Execution overrides (attempts, timeout) for this request.
    pub execution_options: ExecutionOptions,
}

impl std::fmt::Debug for DataRequestOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataRequestOptions")
            .field("id", &self.id)
            .field("filters", &crate::redact::redacted_query(&self.filters))
            .field("path_args", &self.path_args)
            .field("legacy_selections", &self.legacy_selections)
            .field("execution_options", &self.execution_options)
            .finish()
    }
}

impl DataRequestOptions {
    /// Sets a resource `id` value.
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Adds a query filter (`name=value`) if the planner/endpoint permits it.
    pub fn with_filter(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.filters.insert(name.into(), value.into());
        self
    }

    /// Adds a direct endpoint path argument.
    pub fn with_path_arg(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.path_args.insert(name.into(), value.into());
        self
    }

    /// Adds a legacy selection to pass through the `legacy` parameter.
    pub fn with_legacy_selection(mut self, selection: impl Into<String>) -> Self {
        self.legacy_selections.push(selection.into());
        self
    }

    /// Replaces execution options for this request.
    pub fn with_execution_options(mut self, execution_options: ExecutionOptions) -> Self {
        self.execution_options = execution_options;
        self
    }

    /// Overrides maximum execution attempts for this request.
    pub fn with_max_attempts(mut self, max_attempts: u32) -> Self {
        self.execution_options.max_attempts = Some(max_attempts);
        self
    }

    /// Overrides per-request timeout for this request.
    pub fn with_request_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.execution_options.request_timeout = Some(timeout);
        self
    }
}

#[derive(Debug, Error)]
/// High-level client error covering config, planner, executor, and decode failures.
pub enum ClientError {
    /// Environment loading failed while constructing a client from env.
    #[error("environment configuration failed: {0}")]
    Env(#[from] EnvConfigError),
    /// Planner construction or planning failed.
    #[error("planner initialization failed: {0}")]
    Planner(#[from] PlannerError),
    /// Request execution failed.
    #[error("execution failed: {0}")]
    Executor(#[from] ExecutorError),
    /// Response JSON could not be deserialized into the requested type.
    #[error("response deserialization failed: {0}")]
    Deserialize(#[from] crate::decode::DecodeError),
}

impl ClientError {
    /// Stable error kind name:
    /// `api|http|transport|decode|validation|no_usable_keys|timeout|cancelled`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Executor(error) => error.kind(),
            Self::Deserialize(_) => "decode",
            Self::Env(_) | Self::Planner(_) => "validation",
        }
    }
}

impl crate::errors::ErrorClass for ClientError {
    fn code(&self) -> Option<i64> {
        match self {
            Self::Executor(error) => error.code(),
            _ => None,
        }
    }

    fn http_status(&self) -> Option<u16> {
        match self {
            Self::Executor(error) => error.http_status(),
            _ => None,
        }
    }

    fn is_transport(&self) -> bool {
        matches!(self, Self::Executor(error) if error.is_transport())
    }

    fn is_access_error(&self) -> bool {
        matches!(self, Self::Executor(error) if error.is_access_error())
    }

    fn is_key_error(&self) -> bool {
        matches!(self, Self::Executor(error) if error.is_key_error())
    }
}

#[derive(Debug)]
/// Planner + executor client for direct resource/selection requests.
///
/// Cheap to clone: clones share the planner, transport, key pool, rate limiter, cache
/// and hooks.
pub struct TornClient<T: HttpTransport> {
    planner: std::sync::Arc<RequestPlanner>,
    executor: RequestExecutor<T>,
}

impl<T: HttpTransport> Clone for TornClient<T> {
    fn clone(&self) -> Self {
        Self {
            planner: std::sync::Arc::clone(&self.planner),
            executor: self.executor.clone(),
        }
    }
}

impl<T: HttpTransport> TornClient<T> {
    /// Creates a client from an initialized planner and executor.
    pub fn new(planner: RequestPlanner, executor: RequestExecutor<T>) -> Self {
        Self {
            planner: std::sync::Arc::new(planner),
            executor,
        }
    }

    /// Returns the underlying request planner.
    pub fn planner(&self) -> &RequestPlanner {
        &self.planner
    }

    /// Returns the underlying request executor.
    pub fn executor(&self) -> &RequestExecutor<T> {
        &self.executor
    }

    /// Executes a fully specified planning request with default execution options.
    pub async fn execute(&self, request: PlanRequest) -> Result<ExecutionReport, ClientError> {
        self.execute_with_options(request, ExecutionOptions::default())
            .await
    }

    /// Executes a planning request with explicit execution options.
    pub async fn execute_with_options(
        &self,
        request: PlanRequest,
        execution_options: ExecutionOptions,
    ) -> Result<ExecutionReport, ClientError> {
        self.executor
            .plan_and_execute_with_options(&self.planner, &request, execution_options)
            .await
            .map_err(ClientError::Executor)
    }

    /// Convenience helper for `user` resource data requests.
    pub async fn get_user_data<S, I>(
        &self,
        selections: I,
        options: DataRequestOptions,
    ) -> Result<ExecutionReport, ClientError>
    where
        S: Into<String>,
        I: IntoIterator<Item = S>,
    {
        self.get_resource_data("user", selections, options).await
    }

    /// Executes resource selections and returns an [`ExecutionReport`].
    pub async fn get_resource_data<S, I>(
        &self,
        resource: &str,
        selections: I,
        options: DataRequestOptions,
    ) -> Result<ExecutionReport, ClientError>
    where
        S: Into<String>,
        I: IntoIterator<Item = S>,
    {
        let selection_values = selections.into_iter().map(Into::into).collect::<Vec<_>>();
        let execution_options = options.execution_options.clone();
        let request = build_plan_request(resource, selection_values, options);
        self.execute_with_options(request, execution_options).await
    }

    /// Executes resource selections and returns a single non-JSON response body.
    pub async fn get_resource_text<S, I>(
        &self,
        resource: &str,
        selections: I,
        options: DataRequestOptions,
    ) -> Result<crate::executor::TextExecutionReport, ClientError>
    where
        S: Into<String>,
        I: IntoIterator<Item = S>,
    {
        let selection_values = selections.into_iter().map(Into::into).collect::<Vec<_>>();
        let execution_options = options.execution_options.clone();
        let request = build_plan_request(resource, selection_values, options);
        self.executor
            .plan_and_execute_text_with_options(&self.planner, &request, execution_options)
            .await
            .map_err(ClientError::Executor)
    }

    /// Executes resource selections and deserializes merged JSON into `R`.
    pub async fn get_resource_data_typed<R, S, I>(
        &self,
        resource: &str,
        selections: I,
        options: DataRequestOptions,
    ) -> Result<R, ClientError>
    where
        R: DeserializeOwned,
        S: Into<String>,
        I: IntoIterator<Item = S>,
    {
        let report = self
            .get_resource_data(resource, selections, options)
            .await?;
        let label = format!("{resource}:{}", selection_label(&report));
        crate::decode::decode_with_mode(&report.merged_json, self.executor.config().decode_mode)
            .map_err(|error| ClientError::Deserialize(error.with_operation(label)))
    }

    /// Raw escape hatch: `GET /v2{path}` with arbitrary query parameters, returning the
    /// response JSON. Goes through the key pool, rate limits and retries; never put the key in
    /// `query` (a `key` entry is moved to the `Authorization` header).
    pub async fn raw_get(
        &self,
        path: &str,
        query: BTreeMap<String, String>,
        options: ExecutionOptions,
    ) -> Result<serde_json::Value, ClientError> {
        let path = normalize_raw_path(path);
        let request = crate::pagination::planned_v2(&path, query);
        let plan = crate::planner::RequestPlan {
            resource: request.resource.clone(),
            requests: vec![request],
        };
        Ok(self
            .executor
            .execute_plan_with_options(&plan, options)
            .await?
            .merged_json)
    }

    /// Raw escape hatch with typed decoding into any model.
    pub async fn raw_get_typed<R: DeserializeOwned>(
        &self,
        path: &str,
        query: BTreeMap<String, String>,
        options: ExecutionOptions,
    ) -> Result<R, ClientError> {
        let json = self.raw_get(path, query, options).await?;
        crate::decode::decode_with_mode(&json, self.executor.config().decode_mode)
            .map_err(|error| ClientError::Deserialize(error.with_operation(path.to_string())))
    }

    /// Pages through a v2 path following `_metadata.links`.
    pub fn paginate(
        &self,
        path: &str,
        query: BTreeMap<String, String>,
        options: crate::pagination::PageOptions,
    ) -> crate::pagination::Paginator<'_, T> {
        let request = crate::pagination::planned_v2(&normalize_raw_path(path), query);
        crate::pagination::Paginator::new(self, request, options)
    }

    /// Pages through an already planned request (used by generated `*_pages` operations).
    pub fn paginate_request(
        &self,
        request: crate::planner::PlannedRequest,
        options: crate::pagination::PageOptions,
    ) -> crate::pagination::Paginator<'_, T> {
        crate::pagination::Paginator::new(self, request, options)
    }

    /// Redacted per-key state; see [`RequestExecutor::key_states`].
    pub fn key_states(&self) -> Vec<crate::executor::KeyStatus> {
        self.executor.key_states()
    }
}

fn normalize_raw_path(path: &str) -> String {
    let path = path.trim();
    let path = path.strip_prefix("/v2").unwrap_or(path);
    if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    }
}

impl TornClient<ReqwestTransport> {
    /// Loads keys and configuration from the environment (`TORN_API_KEYS` takes precedence
    /// over `TORN_API_KEY`) and uses the embedded capabilities.
    pub fn from_env() -> Result<Self, ClientError> {
        let runtime = crate::env_config::RuntimeEnvConfig::from_env()?;
        Self::from_keys(runtime.api_keys, runtime.executor_config)
    }

    /// Like [`Self::from_env`] but loads capabilities from a file instead of the embedded copy.
    pub fn from_env_with_capabilities_file(
        capabilities_path: impl AsRef<Path>,
    ) -> Result<Self, ClientError> {
        let runtime = crate::env_config::RuntimeEnvConfig::from_env()?;
        Self::from_capabilities_file(capabilities_path, runtime.api_keys, runtime.executor_config)
    }

    /// Creates a client for `api_keys` using the embedded capabilities.
    pub fn from_keys(api_keys: Vec<String>, config: ExecutorConfig) -> Result<Self, ClientError> {
        let executor = RequestExecutor::with_default_transport(api_keys, config)
            .map_err(ClientError::Executor)?;
        Ok(Self::new(RequestPlanner::embedded(), executor))
    }

    /// Creates a client from a capabilities JSON file and API key set.
    pub fn from_capabilities_file(
        capabilities_path: impl AsRef<Path>,
        api_keys: Vec<String>,
        config: ExecutorConfig,
    ) -> Result<Self, ClientError> {
        let planner = RequestPlanner::from_capabilities_file(capabilities_path)?;
        let executor = RequestExecutor::with_default_transport(api_keys, config)
            .map_err(ClientError::Executor)?;
        Ok(Self::new(planner, executor))
    }

    /// Creates a client from an in-memory capabilities document and API key set.
    pub fn from_capabilities(
        capabilities: CapabilitiesDocument,
        api_keys: Vec<String>,
        config: ExecutorConfig,
    ) -> Result<Self, ClientError> {
        let planner = RequestPlanner::from_capabilities(capabilities);
        let executor = RequestExecutor::with_default_transport(api_keys, config)
            .map_err(ClientError::Executor)?;
        Ok(Self::new(planner, executor))
    }
}

fn selection_label(report: &ExecutionReport) -> String {
    report
        .calls
        .iter()
        .flat_map(|call| call.selections.iter().cloned())
        .collect::<Vec<_>>()
        .join(",")
}

fn build_plan_request(
    resource: &str,
    selections: Vec<String>,
    options: DataRequestOptions,
) -> PlanRequest {
    let mut request = PlanRequest::new(resource, selections);
    if let Some(id) = options.id {
        request = request.with_id(id);
    }
    for (name, value) in options.filters {
        request = request.with_filter(name, value);
    }
    for (name, value) in options.path_args {
        request = request.with_path_arg(name, value);
    }
    for selection in options.legacy_selections {
        request = request.with_legacy_selection(selection);
    }
    request
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::Mutex;
    use std::time::Duration;

    use super::*;
    use crate::executor::ExecutorConfig;
    use crate::planner::ApiVersion;
    use crate::rate_limit::RateLimitConfig;
    use crate::transport::{TransportError, TransportRequest, TransportResponse};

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
                .expect("missing mocked response")
        }
    }

    fn fixture_capabilities() -> CapabilitiesDocument {
        let json = r#"
{
  "spec": { "version": "5.7.1" },
  "resources": {
    "user": {
      "generic_path": "/user",
      "generic_parameters": [
        { "name": "selections" },
        { "name": "id" },
        { "name": "striptags" }
      ],
      "selections": [
        { "name": "profile", "can_use_generic_endpoint": true, "endpoints": ["/user/profile"] },
        { "name": "discord", "can_use_generic_endpoint": true, "endpoints": ["/user/discord"] },
        { "name": "hof", "can_use_generic_endpoint": true, "endpoints": ["/user/hof"] },
        { "name": "bazaar", "can_use_generic_endpoint": true, "fallback_to_v1": true, "endpoints": ["/user/bazaar"] }
      ]
    }
  }
}
"#;
        CapabilitiesDocument::from_json_str(json).expect("fixture should parse")
    }

    fn test_config() -> ExecutorConfig {
        ExecutorConfig {
            base_url_v2: "https://api.torn.com/v2".to_string(),
            base_url_v1: "https://api.torn.com".to_string(),
            timeout: Duration::from_secs(1),
            user_agent: "test-client".to_string(),
            max_attempts: 1,
            network_retry_backoff: Duration::from_millis(1),
            rate_limits: RateLimitConfig {
                per_key_per_minute: 1000,
                per_ip_per_minute: 1000,
                ..RateLimitConfig::default()
            },
            max_in_flight: 4,
            ..ExecutorConfig::default()
        }
    }

    #[tokio::test]
    async fn get_user_data_batches_selections_for_v2() {
        let planner = RequestPlanner::from_capabilities(fixture_capabilities());
        let transport = MockTransport::with_responses(vec![Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"profile":{"id":1},"discord":{"discordID":"x"},"hof":{"position":2}}"#
                .to_string(),
        })]);
        let executor =
            RequestExecutor::new(transport, vec!["k1".to_string()], test_config()).expect("init");
        let client = TornClient::new(planner, executor);

        let report = client
            .get_user_data(
                vec!["profile", "discord", "hof"],
                DataRequestOptions::default()
                    .with_id("3637232")
                    .with_filter("striptags", "true"),
            )
            .await
            .expect("request should succeed");

        assert_eq!(report.calls.len(), 1);
        assert_eq!(report.calls[0].api_version, ApiVersion::V2);
        assert_eq!(report.calls[0].path, "/user");
        assert_eq!(
            report.calls[0].query.get("selections"),
            Some(&"profile,discord,hof".to_string())
        );
        assert_eq!(report.merged_json["profile"]["id"], 1);
    }

    #[tokio::test]
    async fn get_resource_data_falls_back_to_v1_for_catalog_selection() {
        let planner = RequestPlanner::from_capabilities(fixture_capabilities());
        // `bazaar` is tried on v2 first and rerouted once on code 22.
        let transport = MockTransport::with_responses(vec![
            Ok(TransportResponse::new(
                200,
                r#"{"error":{"code":22,"error":"This selection is only available in API v1"}}"#,
            )),
            Ok(TransportResponse::new(200, r#"{"bazaar":{"listings":[]}}"#)),
        ]);
        let executor =
            RequestExecutor::new(transport, vec!["k1".to_string()], test_config()).expect("init");
        let client = TornClient::new(planner, executor);

        let report = client
            .get_resource_data(
                "user",
                vec!["bazaar"],
                DataRequestOptions::default().with_id("3637232"),
            )
            .await
            .expect("request should succeed");

        assert_eq!(report.calls.len(), 1);
        assert_eq!(report.calls[0].api_version, ApiVersion::V1);
        assert_eq!(report.calls[0].path, "/user/3637232");
        assert_eq!(
            report.calls[0].query.get("selections"),
            Some(&"bazaar".to_string())
        );
    }
}
