//! Unit coverage for the runtime APIs: key states, hooks, cache, raw access,
//! pagination, access checks, deadlines and key detection.
#[allow(dead_code)]
mod support;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::StreamExt;
use support::MockTransport;
use torn_sdk::access::AccessLevel;
use torn_sdk::clock::VirtualClock;
use torn_sdk::errors::ErrorClass;
use torn_sdk::pagination::PageOptions;
use torn_sdk::wrapper::generated::GetMyAttacksParams;
use torn_sdk::{
    ExecutionOptions, ExecutorConfig, ExecutorError, Hooks, InMemoryCache, JitterMode, KeyState,
    RequestExecutor, RequestPlanner, TornClient, TornSdk, TransportResponse,
};

const KEY: &str = "SECRETKEY1234567";

fn client(
    responses: Vec<TransportResponse>,
    keys: &[&str],
    config: ExecutorConfig,
) -> (TornClient<MockTransport>, MockTransport) {
    let transport = MockTransport::with_responses(responses.into_iter().map(Ok).collect());
    let executor = RequestExecutor::new(
        transport.clone(),
        keys.iter().map(|k| k.to_string()).collect(),
        ExecutorConfig {
            jitter: JitterMode::None,
            ..config
        },
    )
    .expect("executor")
    .with_clock(Arc::new(VirtualClock::new(0)));
    (
        TornClient::new(RequestPlanner::embedded(), executor),
        transport,
    )
}

#[tokio::test]
async fn key_states_report_redacted_hints_and_disabled_keys() {
    let (client, _) = client(
        vec![
            TransportResponse::new(200, r#"{"error":{"code":2,"error":"Incorrect key"}}"#),
            TransportResponse::new(200, r#"{"timestamp":1}"#),
        ],
        &[KEY, "OTHERKEY98765432"],
        ExecutorConfig::default(),
    );
    client
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default(),
        )
        .await
        .expect("failover to second key");
    let states = client.key_states();
    assert_eq!(states[0].key_hint, "***4567");
    assert!(matches!(
        states[0].state,
        KeyState::Disabled { code: 2, .. }
    ));
    assert_eq!(states[1].state, KeyState::Healthy);
    assert_eq!(states[1].remaining, 99);
    assert!(!format!("{states:?}").contains(KEY));
}

#[tokio::test]
async fn hooks_receive_redacted_events() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let hooks = Hooks::default()
        .on_request({
            let sink = sink.clone();
            move |event| sink.lock().unwrap().push(format!("request {event:?}"))
        })
        .on_retry({
            let sink = sink.clone();
            move |event| sink.lock().unwrap().push(format!("retry {event:?}"))
        })
        .on_response(move |event| sink.lock().unwrap().push(format!("response {event:?}")));
    let transport = MockTransport::with_responses(vec![
        Ok(TransportResponse::new(503, "")),
        Ok(TransportResponse::new(200, r#"{"timestamp":1}"#)),
    ]);
    let executor = RequestExecutor::new(transport, vec![KEY.into()], ExecutorConfig::default())
        .expect("executor")
        .with_clock(Arc::new(VirtualClock::new(0)))
        .with_hooks(hooks);
    let client = TornClient::new(RequestPlanner::embedded(), executor);
    let mut query = BTreeMap::new();
    query.insert("key".to_string(), KEY.to_string());
    client
        .raw_get("/user/timestamp", query, ExecutionOptions::default())
        .await
        .expect("retry succeeds");
    let events = events.lock().unwrap();
    assert_eq!(
        events.iter().filter(|e| e.starts_with("request")).count(),
        2
    );
    assert_eq!(events.iter().filter(|e| e.starts_with("retry")).count(), 1);
    assert!(
        events.iter().all(|event| !event.contains(KEY)),
        "{events:?}"
    );
}

#[tokio::test]
async fn cache_serves_repeat_requests_and_never_caches_errors() {
    let transport = MockTransport::with_responses(vec![
        Ok(TransportResponse::new(
            200,
            r#"{"error":{"code":17,"error":"x"}}"#,
        )),
        Ok(TransportResponse::new(200, r#"{"timestamp":1}"#)),
    ]);
    let executor = RequestExecutor::new(
        transport.clone(),
        vec![KEY.into()],
        ExecutorConfig {
            jitter: JitterMode::None,
            ..ExecutorConfig::default()
        },
    )
    .expect("executor")
    .with_clock(Arc::new(VirtualClock::new(0)))
    .with_cache(
        Arc::new(InMemoryCache::default()),
        Some(Duration::from_secs(30)),
    );
    let client = TornClient::new(RequestPlanner::embedded(), executor);
    for _ in 0..3 {
        let json = client
            .raw_get(
                "/user/timestamp",
                BTreeMap::new(),
                ExecutionOptions::default(),
            )
            .await
            .expect("ok");
        assert_eq!(json["timestamp"], 1);
    }
    assert_eq!(transport.requests().len(), 2);
}

#[tokio::test]
async fn typed_pager_follows_links_and_streams_items() {
    let page = |next: &str| {
        TransportResponse::new(
            200,
            format!(r#"{{"attacks":[],"_metadata":{{"links":{{"next":{next},"prev":null}}}}}}"#),
        )
    };
    let transport = MockTransport::with_responses(vec![
        Ok(page(
            r#""https://api.torn.com/v2/user/attacks?limit=1&to=5""#,
        )),
        Ok(page("null")),
    ]);
    let executor = RequestExecutor::new(
        transport.clone(),
        vec![KEY.into()],
        ExecutorConfig::default(),
    )
    .expect("executor");
    let sdk = TornSdk::new(TornClient::new(RequestPlanner::embedded(), executor));
    let mut pager = sdk
        .openapi()
        .get_my_attacks_pages(GetMyAttacksParams::default(), PageOptions::default())
        .expect("pager");
    let mut pages = 0;
    while let Some(page) = pager.next_page().await {
        assert!(page.expect("typed page").attacks.is_empty());
        pages += 1;
    }
    assert_eq!(pages, 2);
    let requests = transport.requests();
    assert_eq!(requests[1].query.get("to"), Some(&"5".to_string()));

    let transport = MockTransport::with_responses(vec![Ok(TransportResponse::new(
        200,
        r#"{"attacks":[{"id":1},{"id":2}],"_metadata":{"links":{"next":null}}}"#,
    ))]);
    let executor = RequestExecutor::new(transport, vec![KEY.into()], ExecutorConfig::default())
        .expect("executor");
    let client = TornClient::new(RequestPlanner::embedded(), executor);
    let items: Vec<_> = client
        .paginate("/user/attacks", BTreeMap::new(), PageOptions::default())
        .items()
        .collect()
        .await;
    assert_eq!(items.len(), 2);
}

#[tokio::test]
async fn check_access_and_deadlines_fail_before_sending() {
    let mut key_access = BTreeMap::new();
    key_access.insert(KEY.to_string(), AccessLevel::Minimal);
    let (client, transport) = client(
        vec![],
        &[KEY],
        ExecutorConfig {
            check_access: true,
            key_access,
            ..ExecutorConfig::default()
        },
    );
    let error = client
        .raw_get(
            "/user/attacks",
            BTreeMap::new(),
            ExecutionOptions::default(),
        )
        .await
        .expect_err("limited access required");
    assert!(error.is_access_error());
    assert!(transport.requests().is_empty());

    let (client, _) = client_with_rate_limited_key();
    let error = client
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default().with_deadline(Duration::from_secs(5)),
        )
        .await
        .expect_err("deadline");
    assert!(matches!(
        error,
        torn_sdk::ClientError::Executor(ExecutorError::Timeout { .. })
    ));
}

fn client_with_rate_limited_key() -> (TornClient<MockTransport>, MockTransport) {
    let (client, transport) = client(
        vec![TransportResponse::new(
            200,
            r#"{"error":{"code":5,"error":"Too many requests"}}"#,
        )],
        &[KEY],
        ExecutorConfig::default(),
    );
    (client, transport)
}

#[tokio::test]
async fn detect_key_info_groups_keys_of_one_owner() {
    let info =
        r#"{"info":{"selections":{},"access":{"level":4,"type":"Full Access"},"user":{"id":7}}}"#;
    let (client, _) = client(
        vec![
            TransportResponse::new(200, info),
            TransportResponse::new(200, info),
        ],
        &[KEY, "OTHERKEY98765432"],
        ExecutorConfig::default(),
    );
    client.executor().detect_key_info().await.expect("detect");
    let states = client.key_states();
    assert_eq!(states[0].access, Some(AccessLevel::Full));
    assert_eq!(states[1].owner_id, Some(7));
}

#[test]
fn constants_and_embedded_capabilities_need_no_filesystem() {
    assert_eq!(torn_sdk::SPEC_VERSION, "6.22.0");
    assert_eq!(torn_sdk::SDK_VERSION, env!("CARGO_PKG_VERSION"));
    assert_eq!(torn_sdk::SPEC_SHA256.len(), 64);
    assert_eq!(
        torn_sdk::CapabilitiesDocument::embedded().spec.version,
        "6.22.0"
    );
}

#[tokio::test]
async fn facade_raw_selections_pass_unknown_selections_through() {
    use torn_sdk::UserOptions;
    use torn_sdk::testing::{MockTransport, mock_sdk};
    let mock = MockTransport::new().respond_json(serde_json::json!({"futureselection": {"x": 1}}));
    let sdk = mock_sdk(mock.clone(), KEY);
    let bundle = sdk
        .user()
        .raw_selections(["futureselection"], UserOptions::default())
        .await
        .expect("unknown selection is sent, not refused");
    assert!(format!("{bundle:?}").contains("futureselection"));
    mock.assert_request(0, "/user");
    mock.assert_query(0, "selections", "futureselection");
}

#[test]
fn helpers_build_torn_urls() {
    assert_eq!(
        torn_sdk::helpers::profile_url(1),
        "https://www.torn.com/profiles.php?XID=1"
    );
    assert_eq!(torn_sdk::helpers::format_tct(0), "00:00:00 - 01/01/70");
}
