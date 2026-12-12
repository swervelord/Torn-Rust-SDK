//! Keys never appear in any formatting path.
#[allow(dead_code)]
mod support;

use std::collections::BTreeMap;
use std::time::Duration;

use support::MockTransport;
use torn_sdk::{
    ApiVersion, ClientError, DataRequestOptions, ExecutedCall, ExecutionReport, ExecutorConfig,
    ExecutorError, HttpMethod, PlanRequest, PlannedRequest, RateLimitConfig, RateLimiter,
    RequestExecutor, RequestPlanner, RequestStrategy, ReqwestTransport, RuntimeEnvConfig, SdkError,
    TornClient, TornSdk, TransportMethod, TransportRequest, TransportResponse,
};

const SECRET: &str = "SECRETKEY1234567";

/// Asserts that no public formatting path of `value` contains a secret.
fn assert_secret_free<T: std::fmt::Debug>(label: &str, value: &T) {
    for rendered in [format!("{value:?}"), format!("{value:#?}")] {
        assert!(!rendered.contains(SECRET), "{label} leaked key: {rendered}");
    }
}

fn assert_display_secret_free<T: std::fmt::Display>(label: &str, value: &T) {
    let rendered = value.to_string();
    assert!(!rendered.contains(SECRET), "{label} leaked key: {rendered}");
}

fn config_with_secrets() -> ExecutorConfig {
    ExecutorConfig {
        key_groups: vec![vec![SECRET.to_string()]],
        max_attempts: 1,
        ..ExecutorConfig::default()
    }
}

fn api_error() -> ExecutorError {
    ExecutorError::Api {
        path: "/user".to_string(),
        operation: "getUserGeneric".to_string(),
        status: 200,
        code: Some(2),
        message: "Incorrect key".to_string(),
        key_used: Some(SECRET.to_string()),
    }
}

#[test]
fn executor_error_never_formats_the_key() {
    let error = api_error();
    assert_secret_free("ExecutorError", &error);
    assert_display_secret_free("ExecutorError", &error);
    assert_eq!(error.key_hint().as_deref(), Some("***4567"));

    let client = ClientError::Executor(api_error());
    assert_secret_free("ClientError", &client);
    assert_display_secret_free("ClientError", &client);

    let sdk = SdkError::Client(ClientError::Executor(api_error()));
    assert_secret_free("SdkError", &sdk);
    assert_display_secret_free("SdkError", &sdk);

    // The README pattern `fn main() -> Result<(), Box<dyn Error>>` prints `Debug`.
    let boxed: Box<dyn std::error::Error> = Box::new(api_error());
    assert_secret_free("Box<dyn Error>", &boxed);
}

#[test]
fn configs_redact_keys() {
    let config = config_with_secrets();
    assert_secret_free("ExecutorConfig", &config);
    let runtime = RuntimeEnvConfig {
        api_keys: vec![SECRET.to_string()],
        executor_config: config,
    };
    assert_secret_free("RuntimeEnvConfig", &runtime);
}

#[test]
fn transport_records_and_reports_redact_keys() {
    let request = TransportRequest {
        base_url: "https://api.torn.com/v2".to_string(),
        path: "/user".to_string(),
        method: TransportMethod::Get,
        query: BTreeMap::new(),
        api_version: ApiVersion::V2,
        api_key: SECRET.to_string(),
        timeout: Some(Duration::from_secs(1)),
        headers: Default::default(),
    };
    assert_secret_free("TransportRequest", &request);

    let call = ExecutedCall {
        api_version: ApiVersion::V2,
        resource: "user".to_string(),
        path: "/user".to_string(),
        method: HttpMethod::Get,
        query: BTreeMap::new(),
        selections: vec!["basic".to_string()],
        strategy: RequestStrategy::GenericSingle,
        key_used: SECRET.to_string(),
        status: 200,
        fallback: false,
    };
    assert_secret_free("ExecutedCall", &call);
    let report = ExecutionReport {
        merged_json: serde_json::json!({}),
        calls: vec![call],
        ..ExecutionReport::default()
    };
    assert_secret_free("ExecutionReport", &report);
}

#[test]
fn rate_limiter_state_is_redacted() {
    let limiter = RateLimiter::new(RateLimitConfig::default());
    let _ = limiter.try_acquire_at_unix_seconds(SECRET, 10);
    assert_secret_free("RateLimiter", &limiter);
}

#[test]
fn clients_and_transports_redact_keys() {
    let transport = ReqwestTransport::new(Duration::from_secs(1), "ua").expect("transport");
    assert_secret_free("ReqwestTransport", &transport);

    let executor = RequestExecutor::new(
        MockTransport::with_responses(vec![Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: "{}".to_string(),
        })]),
        vec![SECRET.to_string()],
        config_with_secrets(),
    )
    .expect("executor");
    assert_secret_free("RequestExecutor", &executor);

    let planner = RequestPlanner::from_capabilities(
        torn_sdk::CapabilitiesDocument::from_json_str(r#"{"spec":{"version":"x"},"resources":{}}"#)
            .expect("caps"),
    );
    let client = TornClient::new(planner, executor);
    assert_secret_free("TornClient", &client);
    let sdk = TornSdk::new(client);
    assert_secret_free("TornSdk", &sdk);
}

#[test]
fn caller_query_maps_redact_a_key_entry() {
    // A caller-supplied `key` filter never reaches Debug output.
    let mut query = BTreeMap::new();
    query.insert("key".to_string(), SECRET.to_string());
    query.insert("selections".to_string(), "basic".to_string());
    let call = ExecutedCall {
        api_version: ApiVersion::V2,
        resource: "user".to_string(),
        path: "/user".to_string(),
        method: HttpMethod::Get,
        query: query.clone(),
        selections: vec!["basic".to_string()],
        strategy: RequestStrategy::GenericSingle,
        key_used: SECRET.to_string(),
        status: 200,
        fallback: false,
    };
    assert_secret_free("ExecutedCall.query", &call);
    let request = TransportRequest {
        base_url: "https://api.torn.com/v2".to_string(),
        path: "/user".to_string(),
        method: TransportMethod::Get,
        query: query.clone(),
        api_version: ApiVersion::V2,
        api_key: SECRET.to_string(),
        timeout: None,
        headers: Default::default(),
    };
    assert_secret_free("TransportRequest.query", &request);
    let plan = PlanRequest::new("user", vec!["basic"]).with_filter("key", SECRET);
    assert_secret_free("PlanRequest", &plan);
    let options = DataRequestOptions::default().with_filter("key", SECRET);
    assert_secret_free("DataRequestOptions", &options);
    let planned = RequestPlanner::embedded().plan(&plan).expect("plan");
    let first: &PlannedRequest = &planned.requests[0];
    assert_secret_free("PlannedRequest", first);
    assert_secret_free("RequestPlan", &planned);
}

#[test]
fn invalid_json_and_transport_errors_keep_causes_without_secrets() {
    use std::error::Error;
    let error = ExecutorError::NoUsableKeys {
        last: Some(Box::new(api_error())),
    };
    // The last API error is the source.
    assert!(error.source().is_some());
    assert_eq!(error.kind(), "no_usable_keys");
    assert_eq!(error.operation(), Some("getUserGeneric"));
    assert_secret_free("NoUsableKeys", &error);
}
