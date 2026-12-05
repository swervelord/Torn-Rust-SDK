mod support;

use std::path::PathBuf;
use std::time::Duration;

use support::MockTransport;
use torn_sdk::{
    CapabilitiesDocument, ExecutorConfig, PropertyOptions, RateLimitConfig, RequestExecutor,
    RequestPlanner, SdkError, TornClient, TornSdk, TransportError, TransportResponse,
};

fn capabilities_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("spec")
        .join("capabilities.json")
}

fn production_capabilities() -> CapabilitiesDocument {
    CapabilitiesDocument::from_path(capabilities_path()).expect("capabilities should load")
}

fn test_config() -> ExecutorConfig {
    ExecutorConfig {
        base_url_v2: "https://api.torn.com/v2".to_string(),
        base_url_v1: "https://api.torn.com".to_string(),
        timeout: Duration::from_secs(5),
        user_agent: "key-property-contract-test".to_string(),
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

fn make_sdk_with_responses(
    responses: Vec<Result<TransportResponse, TransportError>>,
) -> (TornSdk<MockTransport>, MockTransport) {
    let planner = RequestPlanner::from_capabilities(production_capabilities());
    let transport = MockTransport::with_responses(responses);
    let executor = RequestExecutor::new(transport.clone(), vec!["k1".to_string()], test_config())
        .expect("executor should initialize");
    let client = TornClient::new(planner, executor);
    (TornSdk::new(client), transport)
}

#[tokio::test]
async fn property_typed_helpers_preserve_existing_validation_rules() {
    let (sdk, transport) = make_sdk_with_responses(vec![Ok(TransportResponse {
        headers: Default::default(),
        status: 200,
        body: r#"{"timestamp":1710000500}"#.to_string(),
    })]);

    let error = sdk
        .property()
        .property(PropertyOptions::default())
        .await
        .expect_err("property.property should still require id");
    assert!(matches!(error, SdkError::Validation(_)));

    let timestamp = sdk
        .property()
        .timestamp(PropertyOptions::default())
        .await
        .expect("property.timestamp should not require id");
    assert_eq!(timestamp.timestamp, 1_710_000_500);

    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].path, "/property");
    assert_eq!(
        requests[0].query.get("selections"),
        Some(&"timestamp".to_string())
    );
    assert!(!requests[0].query.contains_key("id"));
}
