#[allow(dead_code)]
mod support;

use std::path::PathBuf;
use std::time::Duration;

use support::MockTransport;
use torn_sdk::{
    ExecutorConfig, FactionOptions, RateLimitConfig, RequestExecutor, RequestPlanner, TornClient,
    TornSdk, TransportError, TransportResponse,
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
        user_agent: "faction-typed-contract-test".to_string(),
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
    let client = TornClient::new(planner, executor);
    (TornSdk::new(client), transport)
}

#[tokio::test]
async fn faction_validation_reports_missing_required_query_fields() {
    let (sdk, _) = make_sdk_with_responses(Vec::new());

    let contributors_error = sdk
        .faction()
        .contributors(FactionOptions::default())
        .await
        .expect_err("contributors without stat should fail");
    assert!(matches!(
        contributors_error,
        torn_sdk::SdkError::Validation(message) if message.contains("stat")
    ));

    let search_error = sdk
        .faction()
        .search(FactionOptions::default())
        .await
        .expect_err("search without name should fail");
    assert!(matches!(
        search_error,
        torn_sdk::SdkError::Validation(message) if message.contains("name")
    ));

    let crime_error = sdk
        .faction()
        .crime(FactionOptions::default())
        .await
        .expect_err("crime without crimeId should fail");
    assert!(matches!(
        crime_error,
        torn_sdk::SdkError::Validation(message) if message.contains("crimeId")
    ));

    let warfare_error = sdk
        .faction()
        .warfare(FactionOptions::default())
        .await
        .expect_err("warfare without cat should fail");
    assert!(matches!(
        warfare_error,
        torn_sdk::SdkError::Validation(message) if message.contains("cat")
    ));
}

#[tokio::test]
async fn faction_generic_route_typed_helpers_allow_idless_owned_surfaces() {
    let (sdk, _) = make_sdk_with_responses(vec![
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"chain":{"id":0,"current":0,"max":10,"timeout":0,"modifier":1,"cooldown":0,"start":0,"end":1777422590}}"#.to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"chains":[{"id":62264214,"chain":19,"respect":53,"start":1777416675,"end":1777417656}],"_metadata":{"links":{"prev":null,"next":null}}}"#.to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"chainreport":{"id":62264214,"faction_id":16312,"start":1777416675,"end":1777417656,"details":{"chain":19,"respect":53,"members":2,"targets":19,"war":0,"best":10,"leave":17,"mug":2,"hospitalize":0,"assists":0,"retaliations":0,"overseas":0,"draws":0,"escapes":2,"losses":0},"bonuses":[],"attackers":[],"non_attackers":[]}}"#.to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"raids":[{"id":7382,"start":1757164550,"end":1757168483,"aggressor":{"id":16312,"name":"39th Street Killers X","score":0},"defender":{"id":54858,"name":"39th Street Creepers","score":0}}],"_metadata":{"links":{"prev":null,"next":null}}}"#.to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"territoryOwnership":[{"id":"RYD","irradiated":true,"owned_by":16312,"acquired_at":1773093363}],"_metadata":{"links":{"prev":null,"next":null}}}"#.to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"territory":[{"id":"RYD","acquired_at":1773093363,"sector":6,"size":4,"density":2,"slots":26,"respect":118,"coordinates":{"x":4158.11,"y":1581},"racket":null}]}"#.to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: r#"{"territorywars":[{"id":45231,"war_id":45231,"territory":"RYD","start":1777420000,"end":1777423000,"target":777,"result":"Won","factions":[{"id":16312,"name":"39th Street Killers X","score":100,"is_aggressor":true},{"id":777,"name":"Target Faction","score":55,"is_aggressor":false}]}],"_metadata":{"links":{"prev":null,"next":null}}}"#.to_string(),
        }),
    ]);

    sdk.faction()
        .chain(FactionOptions::default())
        .await
        .expect("chain should support owned-faction generic route");
    sdk.faction()
        .chains(FactionOptions::default())
        .await
        .expect("chains should support owned-faction generic route");
    sdk.faction()
        .chainreport(FactionOptions::default())
        .await
        .expect("chainreport should support owned-faction generic route");
    sdk.faction()
        .raids(FactionOptions::default())
        .await
        .expect("raids should support owned-faction generic route");
    sdk.faction()
        .territoryownership(FactionOptions::default())
        .await
        .expect("territoryownership should support owned-faction generic route");
    sdk.faction()
        .territory(FactionOptions::default())
        .await
        .expect("territory should support owned-faction generic route");
    sdk.faction()
        .territorywars(FactionOptions::default())
        .await
        .expect("territorywars should support owned-faction generic route");
}
