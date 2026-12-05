mod support;

use std::path::PathBuf;
use std::time::Duration;

use support::MockTransport;
use torn_sdk::{
    BaseOptions, CompanyOptions, ExecutorConfig, RateLimitConfig, RequestExecutor, RequestPlanner,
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
        user_agent: "company-contract-test".to_string(),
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
async fn company_wrapper_supports_owner_and_id_scoped_routes() {
    let (sdk, transport) = make_sdk_with_responses(vec![
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"selections":["lookup"]}"#.to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"company":{"ID":76323,"name":"Novel Ideas"}}"#.to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"company_employees":null}"#.to_string(),
        }),
    ]);

    sdk.company()
        .lookup(CompanyOptions::default())
        .await
        .expect("lookup should work without a company id");

    sdk.company()
        .profile(CompanyOptions::default().with_id("76323"))
        .await
        .expect("profile should work with an explicit company id");

    let employees = sdk
        .company()
        .employees(
            CompanyOptions::default().with_base(BaseOptions::default().with_from(10).with_to(20)),
        )
        .await
        .expect("employees should allow owner-scoped requests without an id");
    assert!(employees.company_employees.is_none());

    let requests = transport.requests();
    assert_eq!(requests.len(), 3);

    assert_eq!(requests[0].path, "/company/lookup");
    assert!(!requests[0].query.contains_key("selections"));
    assert!(!requests[0].query.contains_key("id"));

    assert_eq!(requests[1].path, "/company/76323/profile");
    assert!(!requests[1].query.contains_key("selections"));
    assert!(!requests[1].query.contains_key("id"));

    assert_eq!(requests[2].path, "/company/employees");
    assert!(!requests[2].query.contains_key("selections"));
    // Filters are forwarded verbatim, never silently dropped.
    assert!(requests[2].query.contains_key("from"));
    assert!(requests[2].query.contains_key("to"));
}

#[tokio::test]
async fn company_wrapper_preserves_raw_escape_hatches_and_validation() {
    let (sdk, _) = make_sdk_with_responses(vec![Ok(TransportResponse {
        headers: Default::default(),
        status: 200,
        body: r#"{"news":[{"timestamp":1710000800,"news":"Director hired a new employee"}]}"#
            .to_string(),
    })]);

    let raw = sdk
        .company()
        .news_raw(CompanyOptions::default().with_base(BaseOptions::default().with_limit(1)))
        .await
        .expect("raw company news should remain available");
    assert!(raw.get("news").is_some());

    let invalid_selection = sdk
        .company()
        .raw_selection(" ", CompanyOptions::default())
        .await
        .expect_err("an empty selection name fails validation (unknown names pass through)");
    assert!(matches!(invalid_selection, SdkError::Validation(_)));

    let invalid_range = sdk
        .company()
        .raw_selection(
            "news",
            CompanyOptions::default().with_base(BaseOptions::default().with_from(20).with_to(10)),
        )
        .await
        .expect_err("invalid ranges should fail before request execution");
    match invalid_range {
        SdkError::Validation(message) => {
            assert!(message.contains("company"));
            assert!(message.contains("'from' <= 'to'"));
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[tokio::test]
async fn company_search_uses_v2_direct_route_with_new_filter_format() {
    let (sdk, transport) = make_sdk_with_responses(vec![Ok(TransportResponse {
        headers: Default::default(),
        status: 200,
        body: r#"{"search":[],"_metadata":{"links":{"prev":null,"next":null}}}"#.to_string(),
    })]);

    sdk.company()
        .search(
            CompanyOptions::default().with_base(
                BaseOptions::default()
                    .with_filters("weeklyIncome:>=:20000,id:<:1000,notRecruiting")
                    .with_limit(100)
                    .with_offset(100),
            ),
        )
        .await
        .expect("company search should use v2 route");

    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].base_url, "https://api.torn.com/v2");
    assert_eq!(requests[0].path, "/company/search");
    assert_eq!(
        requests[0].query.get("filters").map(String::as_str),
        Some("weeklyIncome:>=:20000,id:<:1000,notRecruiting")
    );
    assert_eq!(
        requests[0].query.get("limit").map(String::as_str),
        Some("100")
    );
    assert_eq!(
        requests[0].query.get("offset").map(String::as_str),
        Some("100")
    );
    assert!(!requests[0].query.contains_key("selections"));
}

#[tokio::test]
async fn company_snapshot_returns_csv_text_from_v2_direct_route() {
    let (sdk, transport) = make_sdk_with_responses(vec![Ok(TransportResponse {
        headers: Default::default(),
        status: 200,
        body: "id,name,type_id,rating\n76323,Novel Ideas,10,7\n".to_string(),
    })]);

    let csv = sdk
        .company()
        .snapshot(CompanyOptions::default().with_snapshot_timestamp("1780133713"))
        .await
        .expect("company snapshot should return CSV text");
    assert!(csv.starts_with("id,name,type_id,rating"));
    assert!(csv.contains("Novel Ideas"));

    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].base_url, "https://api.torn.com/v2");
    assert_eq!(requests[0].path, "/company/snapshot");
    assert_eq!(
        requests[0].query.get("timestamp").map(String::as_str),
        Some("1780133713")
    );
    assert!(!requests[0].query.contains_key("selections"));
}
