mod support;

use std::path::PathBuf;
use std::time::Duration;

use support::MockTransport;
use torn_sdk::{
    BaseOptions, ExecutorConfig, RacingOptions, RateLimitConfig, RequestExecutor, RequestPlanner,
    TornClient, TornSdk, TransportError, TransportResponse,
};

fn capabilities_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("spec")
        .join("capabilities.json")
}

fn test_config() -> ExecutorConfig {
    ExecutorConfig {
        base_url_v2: "https://api.torn.com/v2".to_string(),
        base_url_v1: "https://api.torn.com".to_string(),
        timeout: Duration::from_secs(5),
        user_agent: "racing-contract-test".to_string(),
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
    let planner =
        RequestPlanner::from_capabilities_file(capabilities_path()).expect("capabilities load");
    let transport = MockTransport::with_responses(responses);
    let executor = RequestExecutor::new(transport.clone(), vec!["k1".to_string()], test_config())
        .expect("executor should initialize");
    (TornSdk::new(TornClient::new(planner, executor)), transport)
}

#[tokio::test]
async fn racing_records_validation_and_path_forwarding_match_direct_endpoints() {
    let (sdk, transport) = make_sdk_with_responses(vec![
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"records":[{"driver_id":1,"driver_name":"Racer","car_item_id":77,"lap_time":123.45,"car_item_name":"Tabata RM2"}]}"#
                .to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"race":{"id":9001,"title":"Contract Race","track_id":6,"creator_id":12,"status":"finished","laps":10,"participants":{"minimum":2,"maximum":2,"current":2},"schedule":{"join_from":100,"join_until":200,"start":300,"end":400},"requirements":{"driver_class":"D","car_class":"D","car_item_id":77,"requires_stock_car":false,"requires_password":false,"join_fee":0},"is_official":false,"results":[]}}"#
                .to_string(),
        }),
    ]);

    let missing_cat_error = sdk
        .racing()
        .records(RacingOptions::default().with_track_id("6"))
        .await
        .expect_err("records without cat should fail");
    assert!(format!("{missing_cat_error}").contains("cat"));

    let missing_track_error = sdk
        .racing()
        .records(RacingOptions::default().with_base(BaseOptions::default().with_cat("D")))
        .await
        .expect_err("records without trackId should fail");
    assert!(format!("{missing_track_error}").contains("trackId"));

    sdk.racing()
        .records(
            RacingOptions::default()
                .with_track_id("6")
                .with_base(BaseOptions::default().with_cat("D").with_timestamp("1")),
        )
        .await
        .expect("records should succeed");

    sdk.racing()
        .race(RacingOptions::default().with_race_id("9001"))
        .await
        .expect("race should succeed");

    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].path, "/racing");
    assert_eq!(
        requests[0].query.get("selections"),
        Some(&"records".to_string())
    );
    assert_eq!(requests[0].query.get("id"), Some(&"6".to_string()));
    assert_eq!(requests[0].query.get("cat"), Some(&"D".to_string()));
    assert_eq!(requests[0].query.get("timestamp"), Some(&"1".to_string()));
    assert_eq!(requests[1].path, "/racing");
    assert_eq!(
        requests[1].query.get("selections"),
        Some(&"race".to_string())
    );
    assert_eq!(requests[1].query.get("id"), Some(&"9001".to_string()));
}
