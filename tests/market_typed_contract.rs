mod support;

use std::path::PathBuf;
use std::time::Duration;

use support::MockTransport;
use torn_sdk::{
    BaseOptions, ExecutorConfig, MarketOptions, RateLimitConfig, RequestExecutor, RequestPlanner,
    SdkError, TornClient, TornSdk, TransportError, TransportResponse,
};

fn production_capabilities_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("spec")
        .join("capabilities.json")
}

fn test_config() -> ExecutorConfig {
    ExecutorConfig {
        base_url_v2: "https://api.torn.com/v2".to_string(),
        base_url_v1: "https://api.torn.com".to_string(),
        timeout: Duration::from_secs(5),
        user_agent: "market-contract-test".to_string(),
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
    let planner = RequestPlanner::from_capabilities_file(production_capabilities_path())
        .expect("capabilities should load");
    let transport = MockTransport::with_responses(responses);
    let executor = RequestExecutor::new(transport.clone(), vec!["k1".to_string()], test_config())
        .expect("executor should initialize");
    (TornSdk::new(TornClient::new(planner, executor)), transport)
}

#[tokio::test]
async fn market_auctionhouse_supports_collection_requests_without_id() {
    let (sdk, transport) = make_sdk_with_responses(vec![Ok(TransportResponse {
        headers: Default::default(),
        status: 200,
        body: r#"{"auctionhouse":[],"_metadata":{"links":{"next":null,"prev":null}}}"#.to_string(),
    })]);

    sdk.market()
        .auctionhouse(MarketOptions::default().with_base(BaseOptions::default().with_limit(1)))
        .await
        .expect("auctionhouse should allow collection requests without an id");

    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].path, "/market");
    assert_eq!(
        requests[0].query.get("selections"),
        Some(&"auctionhouse".to_string())
    );
    assert_eq!(requests[0].query.get("limit"), Some(&"1".to_string()));
    assert!(!requests[0].query.contains_key("id"));
}

#[tokio::test]
async fn market_typed_helpers_preserve_validation_boundaries() {
    let (sdk, _) = make_sdk_with_responses(vec![]);

    let properties_error = sdk
        .market()
        .properties(MarketOptions::default())
        .await
        .expect_err("properties should require propertyTypeId");
    match properties_error {
        SdkError::Validation(message) => assert!(message.contains("propertyTypeId")),
        other => panic!("unexpected error: {other:?}"),
    }

    let listing_error = sdk
        .market()
        .auctionhouselisting(MarketOptions::default())
        .await
        .expect_err("auctionhouselisting should require id");
    match listing_error {
        SdkError::Validation(message) => assert!(message.contains("requires 'id'")),
        other => panic!("unexpected error: {other:?}"),
    }
}
