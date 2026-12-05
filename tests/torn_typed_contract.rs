#[allow(dead_code)]
mod support;

use std::path::PathBuf;
use std::time::Duration;

use support::MockTransport;
use torn_sdk::{
    CapabilitiesDocument, ExecutorConfig, RateLimitConfig, RequestExecutor, RequestPlanner,
    SdkError, TornClient, TornOptions, TornSdk, TransportError, TransportResponse,
};

fn test_config() -> ExecutorConfig {
    ExecutorConfig {
        base_url_v2: "https://api.torn.com/v2".to_string(),
        base_url_v1: "https://api.torn.com".to_string(),
        timeout: Duration::from_secs(5),
        user_agent: "torn-typed-contract-test".to_string(),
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

fn capabilities_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("spec")
        .join("capabilities.json")
}

fn production_capabilities() -> CapabilitiesDocument {
    CapabilitiesDocument::from_path(capabilities_path()).expect("capabilities should load")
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
async fn torn_wrapper_stock_helper_validation_is_explicit() {
    let (sdk, _) = make_sdk_with_responses(Vec::new());

    let list_error = sdk
        .torn()
        .stocks(TornOptions::default().with_stock_id("1"))
        .await
        .expect_err("list helper should reject stockId");
    assert!(matches!(list_error, SdkError::Validation(_)));

    let detail_error = sdk
        .torn()
        .stock(TornOptions::default())
        .await
        .expect_err("detail helper should require stockId");
    assert!(matches!(detail_error, SdkError::Validation(_)));

    let attacklog_error = sdk
        .torn()
        .attacklog(TornOptions::default())
        .await
        .expect_err("attacklog should require log");
    assert!(matches!(attacklog_error, SdkError::Validation(_)));

    let itemstats_error = sdk
        .torn()
        .typed_selection::<torn_sdk::models::manual::torn::TornItemStatsBundle>(
            "itemstats",
            TornOptions::default(),
        )
        .await
        .expect_err("itemstats should require id");
    assert!(matches!(itemstats_error, SdkError::Validation(_)));

    let itemdetails_error = sdk
        .torn()
        .typed_selection::<torn_sdk::models::manual::torn::TornItemDetailsBundle>(
            "itemdetails",
            TornOptions::default(),
        )
        .await
        .expect_err("itemdetails should require id");
    assert!(matches!(itemdetails_error, SdkError::Validation(_)));

    let eliminationteam_error = sdk
        .torn()
        .eliminationteam(TornOptions::default())
        .await
        .expect_err("eliminationteam should require id");
    assert!(matches!(eliminationteam_error, SdkError::Validation(_)));
}
