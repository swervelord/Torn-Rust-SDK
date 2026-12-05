mod support;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;
use support::MockTransport;
use torn_sdk::{
    BaseOptions, CapabilitiesDocument, CompanyApi, DataRequestOptions, ExecutionOptions,
    ExecutorConfig, FactionApi, FactionOptions, ForumApi, ForumOptions, KeyApi, MarketApi,
    MarketOptions, PropertyApi, RacingApi, RacingOptions, RateLimitConfig, RequestExecutor,
    RequestPlanner, SdkError, TornApi, TornClient, TornSdk, TransportError, TransportResponse,
    UserApi, UserOptions,
};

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
        {
          "name": "profile",
          "can_use_generic_endpoint": true,
          "endpoints": ["/user/profile"]
        }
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
        timeout: Duration::from_secs(5),
        user_agent: "core-contract-test".to_string(),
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

fn request_targets_resource(request: &torn_sdk::TransportRequest, resource: &str) -> bool {
    request.path.starts_with(&format!("/{resource}"))
}

fn request_targets_selection(
    request: &torn_sdk::TransportRequest,
    resource: &str,
    selection: &str,
) -> bool {
    request_targets_resource(request, resource)
        && (request.query.get("selections").map(String::as_str) == Some(selection)
            || request.path.split('/').any(|segment| segment == selection))
}

fn request_carries_id(request: &torn_sdk::TransportRequest, id: &str) -> bool {
    request.query.get("id").map(String::as_str) == Some(id)
        || request.path.split('/').any(|segment| segment == id)
}

#[derive(Debug, Deserialize)]
struct UserProfileBundle {
    profile: serde_json::Value,
}

#[tokio::test]
async fn core_contract_supports_typed_requests_with_execution_overrides() {
    let planner = RequestPlanner::from_capabilities(fixture_capabilities());
    let transport = MockTransport::with_responses(vec![Ok(TransportResponse {
        headers: Default::default(),
        status: 200,
        body: r#"{"profile":{"player_id":3637232}}"#.to_string(),
    })]);

    let executor = RequestExecutor::new(transport.clone(), vec!["k1".to_string()], test_config())
        .expect("executor should initialize");
    let client = TornClient::new(planner, executor);

    let data: UserProfileBundle = client
        .get_resource_data_typed(
            "user",
            vec!["profile"],
            DataRequestOptions::default()
                .with_id("3637232")
                .with_filter("striptags", "true")
                .with_execution_options(
                    ExecutionOptions::default()
                        .with_max_attempts(2)
                        .with_request_timeout(Duration::from_secs(2)),
                ),
        )
        .await
        .expect("typed request should succeed");

    assert_eq!(data.profile["player_id"], 3637232);

    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    assert!(request_targets_selection(&requests[0], "user", "profile"));
    assert_eq!(requests[0].timeout, Some(Duration::from_secs(2)));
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
async fn wrapper_options_propagate_to_transport_request() {
    let (sdk, transport) = make_sdk_with_responses(vec![Ok(TransportResponse {
        headers: Default::default(),
        status: 200,
        body: r#"{"profile":{"player_id":3637232}}"#.to_string(),
    })]);

    let options = UserOptions::default()
        .with_base(
            BaseOptions::default()
                .with_limit(25)
                .with_from(1_700_000_000)
                .with_to(1_700_000_300)
                .with_striptags(true)
                .with_comment("wrapper-options-test")
                .with_request_timeout(Duration::from_secs(2))
                .with_max_attempts(2),
        )
        .with_id("3637232");

    let bundle = sdk
        .user()
        .profile_raw(options)
        .await
        .expect("raw profile should succeed");

    assert_eq!(
        bundle.get("profile").expect("profile field")["player_id"],
        3637232
    );

    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    assert!(request_targets_selection(&requests[0], "user", "profile"));
    assert!(request_carries_id(&requests[0], "3637232"));
    assert_eq!(requests[0].query.get("limit"), Some(&"25".to_string()));
    assert_eq!(
        requests[0].query.get("striptags"),
        Some(&"true".to_string())
    );
    assert_eq!(
        requests[0].query.get("comment"),
        Some(&"wrapper-options-test".to_string())
    );
    assert_eq!(requests[0].timeout, Some(Duration::from_secs(2)));
}

#[tokio::test]
async fn wrapper_path_arguments_are_forwarded_to_direct_endpoints() {
    let (sdk, transport) = make_sdk_with_responses(vec![
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"thread":{"id":777,"title":"Topic","forum_id":1,"posts":1,"rating":1,"views":1,"author":{"id":1,"username":"example","karma":1},"last_poster":{"id":1,"username":"example","karma":1},"first_post_time":1,"last_post_time":1,"has_poll":true,"is_locked":true,"is_sticky":true,"content":"example","content_raw":"example","poll":{"question":"example","answers_count":1,"answers":[{"answer":"example","votes":1}]}}}"#.to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"race":{"id":9001,"title":"example","track_id":1,"creator_id":1,"status":"open","laps":1,"participants":{"minimum":1,"maximum":1,"current":1},"schedule":{"join_from":1,"join_until":1,"start":1,"end":1},"requirements":{"car_class":"A","driver_class":"A","car_item_id":1,"requires_stock_car":true,"requires_password":true,"join_fee":1},"is_official":true,"results":[{"driver_id":1,"position":1,"car_id":1,"car_item_id":1,"car_item_name":"example","car_class":"A","has_crashed":true,"best_lap_time":1.5,"race_time":1.5,"time_ended":1}]}}"#.to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"itemmarket":{"item":{"id":2,"name":"example","type":"example","average_price":1},"listings":[],"cache_timestamp":1,"cache_delay":1},"_metadata":{"links":{"next":"example","prev":"example"},"total":1}}"#.to_string(),
        }),
    ]);

    sdk.forum()
        .thread(
            ForumOptions::default()
                .with_thread_id("777")
                .with_base(BaseOptions::default().with_timestamp("1")),
        )
        .await
        .expect("forum thread should succeed");

    sdk.racing()
        .race(RacingOptions::default().with_race_id("9001"))
        .await
        .expect("racing race should succeed");

    sdk.market()
        .itemmarket(MarketOptions::default().with_id("2"))
        .await
        .expect("market itemmarket should succeed");

    let requests = transport.requests();
    assert_eq!(requests.len(), 3);
    assert!(request_targets_selection(&requests[0], "forum", "thread"));
    assert!(request_carries_id(&requests[0], "777"));
    assert_eq!(requests[0].query.get("timestamp"), Some(&"1".to_string()));
    assert!(request_targets_selection(&requests[1], "racing", "race"));
    assert!(request_carries_id(&requests[1], "9001"));
    assert!(request_targets_selection(
        &requests[2],
        "market",
        "itemmarket"
    ));
    assert!(request_carries_id(&requests[2], "2"));
}

#[tokio::test]
async fn wrapper_error_mapping_uses_sdk_error_variants() {
    let (validation_sdk, _) = make_sdk_with_responses(Vec::new());
    let validation_error = validation_sdk
        .user()
        .raw_selection("", UserOptions::default())
        .await
        .expect_err("an empty selection should return a validation error");
    assert!(matches!(validation_error, SdkError::Validation(_)));

    let (client_sdk, _) = make_sdk_with_responses(vec![Ok(TransportResponse {
        headers: Default::default(),
        status: 500,
        body: r#"{"error":{"code":5000,"error":"boom"}}"#.to_string(),
    })]);
    let client_error = client_sdk
        .user()
        .profile_raw(UserOptions::default().with_id("3637232"))
        .await
        .expect_err("api error should return client variant");
    assert!(matches!(client_error, SdkError::Client(_)));

    let (decode_sdk, _) = make_sdk_with_responses(vec![Ok(TransportResponse {
        headers: Default::default(),
        status: 200,
        body: "{}".to_string(),
    })]);
    let decode_error = decode_sdk
        .user()
        .profile("3637232")
        .await
        .expect_err("missing profile field should return decode variant");
    assert!(matches!(decode_error, SdkError::Decode(_)));
}

#[tokio::test]
async fn wrapper_validation_reports_missing_path_args_and_invalid_ranges() {
    let (sdk, _) = make_sdk_with_responses(Vec::new());

    let market_error = sdk
        .market()
        .itemmarket(MarketOptions::default())
        .await
        .expect_err("itemmarket without id should fail");
    match market_error {
        SdkError::Validation(message) => {
            assert!(message.contains("itemmarket"));
            assert!(message.contains("id"));
        }
        other => panic!("unexpected error: {other:?}"),
    }

    let forum_error = sdk
        .forum()
        .thread(ForumOptions::default())
        .await
        .expect_err("thread without thread_id should fail");
    assert!(matches!(forum_error, SdkError::Validation(_)));

    let faction_error = sdk
        .faction()
        .search_raw(FactionOptions::default())
        .await
        .expect_err("search without name should fail");
    match faction_error {
        SdkError::Validation(message) => assert!(message.contains("name")),
        other => panic!("unexpected error: {other:?}"),
    }

    let trade_error = sdk
        .user()
        .trade_raw(UserOptions::default())
        .await
        .expect_err("trade without trade_id should fail");
    match trade_error {
        SdkError::Validation(message) => assert!(message.contains("tradeId")),
        other => panic!("unexpected error: {other:?}"),
    }

    let inventory_error = sdk
        .user()
        .inventory_raw(UserOptions::default())
        .await
        .expect_err("inventory without cat should fail");
    match inventory_error {
        SdkError::Validation(message) => assert!(message.contains("cat")),
        other => panic!("unexpected error: {other:?}"),
    }

    let range_error = sdk
        .user()
        .events_raw(
            UserOptions::default().with_base(BaseOptions::default().with_from(20).with_to(10)),
        )
        .await
        .expect_err("from > to should fail");
    match range_error {
        SdkError::Validation(message) => assert!(message.contains("from")),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn wrapper_selection_matrix_matches_capabilities() {
    let capabilities = production_capabilities();

    let actual_resources = capabilities
        .resources
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    let expected_resources = BTreeSet::from([
        "faction".to_string(),
        "forum".to_string(),
        "company".to_string(),
        "key".to_string(),
        "market".to_string(),
        "property".to_string(),
        "racing".to_string(),
        "torn".to_string(),
        "user".to_string(),
    ]);
    assert_eq!(actual_resources, expected_resources);

    assert_resource_selection_matrix(
        "user",
        &capabilities,
        UserApi::<MockTransport>::SUPPORTED_SELECTIONS,
    );
    assert_resource_selection_matrix(
        "company",
        &capabilities,
        CompanyApi::<MockTransport>::SUPPORTED_SELECTIONS,
    );
    assert_resource_selection_matrix(
        "faction",
        &capabilities,
        FactionApi::<MockTransport>::SUPPORTED_SELECTIONS,
    );
    assert_resource_selection_matrix(
        "forum",
        &capabilities,
        ForumApi::<MockTransport>::SUPPORTED_SELECTIONS,
    );
    assert_resource_selection_matrix(
        "key",
        &capabilities,
        KeyApi::<MockTransport>::SUPPORTED_SELECTIONS,
    );
    assert_resource_selection_matrix(
        "market",
        &capabilities,
        MarketApi::<MockTransport>::SUPPORTED_SELECTIONS,
    );
    assert_resource_selection_matrix(
        "property",
        &capabilities,
        PropertyApi::<MockTransport>::SUPPORTED_SELECTIONS,
    );
    assert_resource_selection_matrix(
        "racing",
        &capabilities,
        RacingApi::<MockTransport>::SUPPORTED_SELECTIONS,
    );
    assert_resource_selection_matrix(
        "torn",
        &capabilities,
        TornApi::<MockTransport>::SUPPORTED_SELECTIONS,
    );
}

fn assert_resource_selection_matrix(
    resource: &str,
    capabilities: &CapabilitiesDocument,
    wrapper_supported: &[&str],
) {
    let capability_resource = capabilities
        .resources
        .get(resource)
        .expect("resource should exist in capabilities");

    let capability_set = capability_resource
        .selections
        .iter()
        .map(|selection| selection.name.clone())
        .collect::<BTreeSet<_>>();
    // Planner selection names are normalized; published casing aliases are not extra capabilities.
    let wrapper_set = wrapper_supported
        .iter()
        .map(|selection| selection.to_ascii_lowercase())
        .collect::<BTreeSet<_>>();

    assert_eq!(
        capability_set, wrapper_set,
        "selection set mismatch for resource {resource}"
    );
}
