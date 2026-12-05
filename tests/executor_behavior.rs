//! Executor and client behavior: strict decoding on every call path, error data, verbatim
//! forwarding, key detection, cloning, Retry-After, reroutes, deadlines and cancellation, split
//! batches, cache identity and typed item streams.
#[allow(dead_code)]
mod support;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::StreamExt;
use support::MockTransport;
use torn_sdk::clock::{Clock, VirtualClock};
use torn_sdk::decode::DecodeMode;
use torn_sdk::pagination::PageOptions;
use torn_sdk::wrapper::generated::{GetMyAttacksParams, GetMyBazaarParams};
use torn_sdk::{
    ApiVersion, CacheConfig, CancellationToken, ClientError, DataRequestOptions, ExecutionOptions,
    ExecutorConfig, Hooks, HttpTransport, JitterMode, PlanRequest, PlannedRequest, RequestExecutor,
    RequestPlan, RequestPlanner, RequestStrategy, SdkError, TornClient, TornSdk, TransportError,
    TransportRequest, TransportResponse, UserOptions, UserTarget,
};

const KEY_A: &str = "KEYAAAAAAAAAAAAA";
const KEY_B: &str = "KEYBBBBBBBBBBBBB";

fn client_with(
    responses: Vec<TransportResponse>,
    keys: &[&str],
    config: ExecutorConfig,
) -> (TornClient<MockTransport>, MockTransport, Arc<VirtualClock>) {
    let transport = MockTransport::with_responses(responses.into_iter().map(Ok).collect());
    let clock = Arc::new(VirtualClock::new(1_000_000));
    let executor = RequestExecutor::new(
        transport.clone(),
        keys.iter().map(|k| k.to_string()).collect(),
        ExecutorConfig {
            jitter: JitterMode::None,
            ..config
        },
    )
    .expect("executor")
    .with_clock(clock.clone());
    (
        TornClient::new(RequestPlanner::embedded(), executor),
        transport,
        clock,
    )
}

fn ok(body: &str) -> TransportResponse {
    TransportResponse::new(200, body)
}

fn torn_error(code: i64) -> TransportResponse {
    TransportResponse::new(200, format!(r#"{{"error":{{"code":{code},"error":"x"}}}}"#))
}

const BASIC: &str = r#"{"profile":{"id":1,"name":"Test","level":10,"gender":"Male","status":{"description":"Okay","details":null,"state":"Okay","color":"green","until":null}}}"#;

#[tokio::test]
async fn strict_mode_reports_unknown_properties_on_every_call_path() {
    // Exact operations, facades, raw typed decodes and pagers.
    let unknown = BASIC.replace(r#""level":10"#, r#""level":10,"brand_new":1"#);
    let strict = ExecutorConfig {
        decode_mode: DecodeMode::Strict,
        ..ExecutorConfig::default()
    };
    let (client, _, _) = client_with(vec![ok(&unknown)], &[KEY_A], strict.clone());
    let sdk = TornSdk::new(client);
    let error = sdk
        .openapi()
        .get_my_basic_information(Default::default(), ExecutionOptions::default())
        .await
        .expect_err("strict exact operation");
    match error {
        SdkError::Decode(error) => {
            assert_eq!(error.path, "profile.brand_new");
            assert!(error.strict_issues[0].contains("unknown property"));
        }
        other => panic!("{other:?}"),
    }

    let (client, _, _) = client_with(vec![ok(&unknown)], &[KEY_A], strict.clone());
    let error = client
        .raw_get_typed::<torn_sdk::models::generated::openapi::UserBasicResponse>(
            "/user/basic",
            BTreeMap::new(),
            ExecutionOptions::default(),
        )
        .await
        .expect_err("strict raw typed decode");
    assert_eq!(error.kind(), "decode");

    let (client, _, _) = client_with(vec![ok(&unknown)], &[KEY_A], strict.clone());
    let sdk = TornSdk::new(client);
    let error = sdk
        .user()
        .typed_selection::<torn_sdk::models::generated::openapi::UserBasicResponse>(
            "basic",
            UserOptions::default().with_id("1"),
        )
        .await
        .expect_err("strict facade typed selection");
    assert_eq!(error.kind(), "decode", "{error:?}");

    let page =
        r#"{"attacks":[{"id":1,"surprise":true}],"_metadata":{"links":{"next":null,"prev":null}}}"#;
    let (client, _, _) = client_with(vec![ok(page)], &[KEY_A], strict);
    let sdk = TornSdk::new(client);
    let mut pager = sdk
        .openapi()
        .get_my_attacks_pages(GetMyAttacksParams::default(), PageOptions::default())
        .expect("pager");
    match pager.next_page().await.expect("one page") {
        Err(ClientError::Deserialize(error)) => {
            // Pager decode errors carry the operation id.
            assert_eq!(error.operation.as_deref(), Some("getMyAttacks"));
        }
        other => panic!("{other:?}"),
    }

    // Tolerant mode keeps the same payload.
    let (client, _, _) = client_with(vec![ok(&unknown)], &[KEY_A], ExecutorConfig::default());
    TornSdk::new(client)
        .openapi()
        .get_my_basic_information(Default::default(), ExecutionOptions::default())
        .await
        .expect("tolerant");
}

#[tokio::test]
async fn invalid_json_keeps_the_raw_body_and_api_errors_name_the_operation() {
    let (client, _, _) = client_with(
        vec![ok("<html>maintenance</html>"), torn_error(7)],
        &[KEY_A],
        ExecutorConfig {
            max_attempts: 1,
            ..ExecutorConfig::default()
        },
    );
    let error = client
        .raw_get("/user/basic", BTreeMap::new(), ExecutionOptions::default())
        .await
        .expect_err("invalid json");
    let ClientError::Executor(error) = error else {
        panic!("executor error")
    };
    assert_eq!(error.kind(), "decode");
    assert_eq!(error.raw_body(), Some("<html>maintenance</html>"));
    assert!(format!("{error:?}").contains("maintenance"));

    let error = client
        .get_resource_data("user", ["basic"], DataRequestOptions::default())
        .await
        .expect_err("api error");
    let ClientError::Executor(error) = error else {
        panic!("executor error")
    };
    assert_eq!(error.operation(), Some("getMyBasicInformation"));
    assert!(error.to_string().contains("getMyBasicInformation"));
}

#[derive(Debug)]
struct FailingTransport;

impl HttpTransport for FailingTransport {
    async fn execute(
        &self,
        _request: &TransportRequest,
    ) -> Result<TransportResponse, TransportError> {
        Err(TransportError::InvalidUrl {
            base_url: "https://api.torn.com/v2".into(),
            path: "/user/basic".into(),
            message: "test".into(),
        })
    }
}

#[tokio::test]
async fn configuration_errors_fail_fast_without_backoff() {
    // A configuration error is not retried.
    let clock = Arc::new(VirtualClock::new(0));
    let executor = RequestExecutor::new(
        FailingTransport,
        vec![KEY_A.into()],
        ExecutorConfig::default(),
    )
    .unwrap()
    .with_clock(clock.clone());
    let client = TornClient::new(RequestPlanner::embedded(), executor);
    let error = client
        .raw_get("/user/basic", BTreeMap::new(), ExecutionOptions::default())
        .await
        .expect_err("invalid url");
    assert_eq!(error.kind(), "transport");
    assert_eq!(clock.now_ms(), 0, "no backoff sleep happened");
}

#[tokio::test]
async fn transport_errors_keep_their_cause_in_the_source_chain() {
    // A real reqwest failure (connection refused on a closed local port).
    use std::error::Error;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let sdk = TornSdk::with_keys(
        vec![KEY_A.into()],
        ExecutorConfig {
            base_url_v2: format!("http://127.0.0.1:{port}/v2"),
            max_attempts: 1,
            ..ExecutorConfig::default()
        },
    )
    .unwrap();
    let error = sdk
        .client()
        .raw_get("/user/basic", BTreeMap::new(), ExecutionOptions::default())
        .await
        .expect_err("connection refused");
    let ClientError::Executor(error) = error else {
        panic!("executor error")
    };
    let transport = error.source().expect("transport error");
    assert!(
        transport.source().is_some(),
        "reqwest cause kept: {transport}"
    );
    assert!(!format!("{error:?}").contains(KEY_A));
}

#[tokio::test]
async fn retry_after_accepts_http_dates_and_applies_to_backoff_codes() {
    // The virtual clock starts at 1_000_000 ms (1970-01-01T00:16:40Z).
    let date = TransportResponse::new(503, "busy")
        .with_header("Retry-After", "Thu, 01 Jan 1970 00:16:50 GMT");
    let (client, _, clock) = client_with(
        vec![date, ok(r#"{"timestamp":1}"#)],
        &[KEY_A],
        ExecutorConfig::default(),
    );
    client
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default(),
        )
        .await
        .expect("retried");
    assert_eq!(
        clock.now_ms(),
        1_010_000,
        "slept exactly until the HTTP-date"
    );

    // A retry_backoff Torn code (17: backend error) carrying Retry-After seconds.
    let backoff = torn_error(17).with_header("retry-after", "7");
    let (client, _, clock) = client_with(
        vec![backoff, ok(r#"{"timestamp":1}"#)],
        &[KEY_A],
        ExecutorConfig::default(),
    );
    client
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default(),
        )
        .await
        .expect("retried");
    assert_eq!(clock.now_ms(), 1_007_000);
    assert_eq!(
        torn_sdk::executor::parse_retry_after("Sunday, 06-Nov-94 08:49:37 GMT", 0),
        Some(Duration::from_secs(784_111_777))
    );
    assert_eq!(
        torn_sdk::executor::parse_retry_after("Sun Nov  6 08:49:37 1994", 0),
        Some(Duration::from_secs(784_111_777))
    );
}

fn reroute_plan(path: &str, selections: Vec<String>) -> RequestPlan {
    RequestPlan {
        resource: "user".into(),
        requests: vec![PlannedRequest {
            resource: "user".into(),
            path: path.into(),
            method: torn_sdk::HttpMethod::Get,
            query: BTreeMap::new(),
            selections,
            strategy: RequestStrategy::DirectEndpoint,
            fallback_split: Vec::new(),
            api_version: ApiVersion::V2,
        }],
    }
}

#[tokio::test]
async fn reroutes_keep_path_ids_and_selections() {
    // Direct paths and exact operations (no planner selections).
    for (path, selections) in [
        ("/user/3637232/bazaar", vec!["bazaar".to_string()]),
        ("/user/3637232/bazaar", Vec::new()),
    ] {
        let (client, transport, _) = client_with(
            vec![torn_error(22), ok(r#"{"bazaar":[]}"#)],
            &[KEY_A],
            ExecutorConfig::default(),
        );
        client
            .executor()
            .execute_plan(&reroute_plan(path, selections))
            .await
            .expect("rerouted");
        let requests = transport.requests();
        assert_eq!(requests[1].api_version, ApiVersion::V1);
        assert_eq!(requests[1].path, "/user/3637232");
        assert_eq!(
            requests[1].query.get("selections").map(String::as_str),
            Some("bazaar")
        );
    }
    let (client, transport, _) = client_with(
        vec![torn_error(23), ok(r#"{"bazaar":[]}"#)],
        &[KEY_A],
        ExecutorConfig::default(),
    );
    client
        .executor()
        .execute_plan(&reroute_plan("/user/bazaar", Vec::new()))
        .await
        .expect("rerouted");
    let requests = transport.requests();
    assert_eq!(requests[1].path, "/user/");
    assert_eq!(
        requests[1].query.get("selections").map(String::as_str),
        Some("bazaar")
    );
}

#[tokio::test]
async fn deadlines_bound_backoff_and_cancellation_is_distinct() {
    // A backoff sleep past the deadline fails with `timeout` without sleeping.
    let (client, transport, clock) = client_with(
        vec![TransportResponse::new(503, "busy"), ok("{}")],
        &[KEY_A],
        ExecutorConfig::default(),
    );
    let error = client
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default().with_deadline(Duration::from_millis(100)),
        )
        .await
        .expect_err("deadline");
    assert_eq!(error.kind(), "timeout");
    assert_eq!(transport.requests().len(), 1);
    assert_eq!(clock.now_ms(), 1_000_000);

    let token = CancellationToken::new();
    token.cancel();
    let (client, transport, _) = client_with(vec![ok("{}")], &[KEY_A], ExecutorConfig::default());
    let error = client
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default().with_cancel(token),
        )
        .await
        .expect_err("cancelled");
    assert_eq!(error.kind(), "cancelled");
    assert!(transport.requests().is_empty());
}

#[derive(Debug, Clone)]
struct SlowTransport;

impl HttpTransport for SlowTransport {
    async fn execute(
        &self,
        _request: &TransportRequest,
    ) -> Result<TransportResponse, TransportError> {
        tokio::time::sleep(Duration::from_secs(30)).await;
        Ok(TransportResponse::new(200, "{}"))
    }
}

#[tokio::test]
async fn deadline_and_cancellation_abort_the_in_flight_send() {
    let executor =
        RequestExecutor::new(SlowTransport, vec![KEY_A.into()], ExecutorConfig::default()).unwrap();
    let client = TornClient::new(RequestPlanner::embedded(), executor);
    let error = client
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default().with_deadline(Duration::from_millis(50)),
        )
        .await
        .expect_err("deadline aborts the send");
    assert_eq!(error.kind(), "timeout");

    let token = CancellationToken::new();
    let canceller = token.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(10)).await;
        canceller.cancel();
    });
    let error = client
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default().with_cancel(token),
        )
        .await
        .expect_err("cancel aborts the send");
    assert_eq!(error.kind(), "cancelled");
}

#[tokio::test]
async fn split_requests_reuse_the_key_and_report_per_selection_failures() {
    let (client, transport, _) = client_with(
        vec![
            torn_error(4),
            torn_error(7),
            ok(r#"{"bars":{"energy":{"current":1}}}"#),
        ],
        &[KEY_A, KEY_B],
        ExecutorConfig::default(),
    );
    let report = client
        .get_resource_data("user", ["basic", "bars"], DataRequestOptions::default())
        .await
        .expect("partial success");
    let keys: Vec<String> = transport
        .requests()
        .iter()
        .map(|r| r.api_key.clone())
        .collect();
    assert_eq!(keys, [KEY_A, KEY_A, KEY_A]);
    let failure = report.failure("basic").expect("basic failed");
    assert_eq!((failure.kind, failure.code), ("api", Some(7)));
    assert!(report.failure("bars").is_none());
    assert_eq!(report.field("bars").unwrap()["energy"]["current"], 1);
}

#[tokio::test]
async fn failed_owner_detection_leaves_the_key_ungrouped_and_retries_later() {
    // Key/info for KEY_B fails; requests still succeed and detection is retried
    // once the window passes (not on every call).
    let info = |owner: i64| {
        ok(&format!(
            r#"{{"info":{{"user":{{"id":{owner}}},"access":{{"type":"Full Access"}}}}}}"#
        ))
    };
    let (client, transport, clock) = client_with(
        vec![
            info(7),
            TransportResponse::new(500, "down"),
            ok(r#"{"timestamp":1}"#),
            ok(r#"{"timestamp":2}"#),
            info(7),
            ok(r#"{"timestamp":3}"#),
        ],
        &[KEY_A, KEY_B],
        ExecutorConfig {
            detect_key_owners: true,
            max_attempts: 1,
            ..ExecutorConfig::default()
        },
    );
    client
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default(),
        )
        .await
        .expect("detection failure never fails the request");
    assert_eq!(client.key_states()[0].owner_id, Some(7));
    assert_eq!(client.key_states()[1].owner_id, None);
    client
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default(),
        )
        .await
        .expect("no re-detection inside the window");
    assert_eq!(transport.requests().len(), 4);
    clock.advance(Duration::from_secs(61));
    client
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default(),
        )
        .await
        .expect("re-detected");
    assert_eq!(transport.requests()[4].path, "/key/info");
    assert_eq!(client.key_states()[1].owner_id, Some(7));
}

#[tokio::test]
async fn clones_share_the_key_pool_limiter_and_hooks() {
    let seen = Arc::new(Mutex::new(0));
    let sink = seen.clone();
    let transport =
        MockTransport::with_responses(vec![Ok(torn_error(2)), Ok(ok(r#"{"timestamp":1}"#))]);
    let executor = RequestExecutor::new(
        transport.clone(),
        vec![KEY_A.into(), KEY_B.into()],
        ExecutorConfig::default(),
    )
    .unwrap()
    .with_hooks(Hooks::default().on_request(move |_| *sink.lock().unwrap() += 1));
    let sdk = TornSdk::new(TornClient::new(RequestPlanner::embedded(), executor));
    let clone = sdk.clone();
    sdk.client()
        .raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    let states = clone.client().key_states();
    assert_eq!(states[0].state.name(), "disabled");
    assert_eq!(states[1].remaining, 99);
    assert_eq!(*seen.lock().unwrap(), 2);
}

#[tokio::test]
async fn cache_is_scoped_by_the_sending_key_identity() {
    // Configured through ExecutorConfig, keyed by key identity, 29 s fallback.
    let config = ExecutorConfig {
        cache: Some(CacheConfig::in_memory(16)),
        ..ExecutorConfig::default()
    };
    let (client, transport, clock) = client_with(
        vec![
            ok(r#"{"timestamp":1}"#),
            ok(r#"{"timestamp":2}"#),
            ok(r#"{"timestamp":3}"#),
        ],
        &[KEY_A],
        config.clone(),
    );
    let get = || {
        client.raw_get(
            "/user/timestamp",
            BTreeMap::new(),
            ExecutionOptions::default(),
        )
    };
    assert_eq!(get().await.unwrap()["timestamp"], 1);
    assert_eq!(get().await.unwrap()["timestamp"], 1, "cached");
    clock.advance(Duration::from_secs(29));
    assert_eq!(
        get().await.unwrap()["timestamp"],
        2,
        "29 s fallback TTL expired"
    );
    assert_eq!(transport.requests().len(), 2);

    // A key of another identity never gets the first key's entry: a request forced onto
    // KEY_B (caller `key` parameter) misses the cache entry stored for KEY_A.
    let (client, transport, _) = client_with(
        vec![ok(r#"{"timestamp":1}"#), ok(r#"{"timestamp":2}"#)],
        &[KEY_A, KEY_B],
        ExecutorConfig {
            cache: Some(CacheConfig::in_memory(16)),
            ..ExecutorConfig::default()
        },
    );
    let mut forced = BTreeMap::new();
    forced.insert("key".to_string(), KEY_A.to_string());
    client
        .raw_get("/user/timestamp", forced, ExecutionOptions::default())
        .await
        .unwrap();
    let mut other = BTreeMap::new();
    other.insert("key".to_string(), KEY_B.to_string());
    let second = client
        .raw_get("/user/timestamp", other, ExecutionOptions::default())
        .await
        .unwrap();
    assert_eq!(second["timestamp"], 2, "{:?}", transport.requests());
    assert_eq!(transport.requests()[1].api_key, KEY_B);
}

#[test]
fn filters_and_legacy_selections_are_forwarded_verbatim() {
    let planner = RequestPlanner::embedded();
    let request = PlanRequest::new("user", vec!["basic"])
        .with_filter("StripTags", " True ")
        .with_legacy_selection("oldname");
    let plan = planner.plan(&request).unwrap();
    let query = &plan.requests[0].query;
    assert_eq!(query.get("StripTags").map(String::as_str), Some(" True "));
    assert_eq!(query.get("legacy").map(String::as_str), Some("oldname"));
    let direct = planner
        .plan(&PlanRequest::new("user", vec!["itemmod"]).with_legacy_selection("x"))
        .unwrap();
    assert_eq!(
        direct.requests[0].query.get("legacy").map(String::as_str),
        Some("x")
    );
}

#[tokio::test]
async fn facades_send_unknown_selections_and_self_scoped_ids() {
    let (client, transport, _) = client_with(
        vec![
            ok(r#"{"futureselection":{"a":1}}"#),
            ok(BASIC),
            ok(BASIC),
            ok(BASIC),
        ],
        &[KEY_A],
        ExecutorConfig::default(),
    );
    let sdk = TornSdk::new(client);
    let raw = sdk
        .user()
        .raw_selection("futureselection", UserOptions::default())
        .await
        .expect("unknown selection passes through");
    assert_eq!(raw.get("futureselection").unwrap()["a"], 1);
    assert_eq!(transport.requests()[0].path, "/user");
    sdk.user().basic(UserTarget::me()).await.unwrap();
    sdk.user().basic(None::<i64>).await.unwrap();
    sdk.user().basic(3637232).await.unwrap();
    let requests = transport.requests();
    assert!(!requests[1].query.contains_key("id"));
    assert!(!requests[2].query.contains_key("id"));
    assert_eq!(
        requests[3].query.get("id").map(String::as_str),
        Some("3637232")
    );
}

#[tokio::test]
async fn typed_item_streams_use_the_list_field_and_honor_limit() {
    // Nested list (`bazaar.items`) and total-item limit across pages.
    let page1 = r#"{"bazaar":{"exists":true,"is_open":true,"items":[{"id":1,"uids":[],"name":"A","type":"Drug","quantity":1,"price":5,"market_price":5,"item_details":null},{"id":2,"uids":[],"name":"A","type":"Drug","quantity":1,"price":5,"market_price":5,"item_details":null}]},"_metadata":{"links":{"next":"https://api.torn.com/v2/user/bazaar?offset=2","prev":null}}}"#;
    let (client, transport, _) = client_with(
        vec![ok(page1), ok(page1)],
        &[KEY_A],
        ExecutorConfig::default(),
    );
    let sdk = TornSdk::new(client);
    let items: Vec<_> = sdk
        .openapi()
        .get_my_bazaar_items(
            GetMyBazaarParams::default(),
            PageOptions::default().with_limit(3),
        )
        .expect("stream")
        .collect()
        .await;
    assert_eq!(items.len(), 3);
    assert_eq!(items[2].as_ref().expect("typed item").id, 1);
    assert_eq!(transport.requests().len(), 2);
    let raw_pager = sdk
        .client()
        .paginate("/user/bazaar", BTreeMap::new(), PageOptions::default());
    assert_eq!(raw_pager.list_field(), Some("bazaar.items"));
    assert_eq!(raw_pager.operation(), "getMyBazaar");
}

#[tokio::test]
async fn hook_attempts_are_one_based_on_every_event() {
    // Even errors raised before any send report attempt 1.
    let attempts = Arc::new(Mutex::new(Vec::new()));
    let sink = attempts.clone();
    let (client, _, _) = client_with(vec![], &[KEY_A], ExecutorConfig::default());
    let executor = client
        .executor()
        .clone()
        .with_hooks(Hooks::default().on_error(move |event| {
            sink.lock().unwrap().push(event.attempt);
        }));
    let token = CancellationToken::new();
    token.cancel();
    let _ = executor
        .execute_plan_with_options(
            &reroute_plan("/user/bazaar", Vec::new()),
            ExecutionOptions::default().with_cancel(token),
        )
        .await;
    assert_eq!(*attempts.lock().unwrap(), vec![1]);
}

#[test]
fn one_ip_budget_of_5000_per_minute_and_no_proxy_configuration() {
    // Torn forbids proxies; every key shares one IP budget (default 5000 / 60 s).
    let config = ExecutorConfig::default();
    assert_eq!(config.rate_limits.per_ip_per_minute, 5000);
    assert_eq!(torn_sdk::DEFAULT_PER_IP_PER_MINUTE, 5000);
    let rendered = format!("{config:?}");
    assert!(!rendered.contains("proxy"), "{rendered}");
    let executor = RequestExecutor::new(
        MockTransport::with_responses(vec![]),
        vec![KEY_A.into()],
        config,
    )
    .expect("valid");
    assert_eq!(executor.config().rate_limits.per_ip_per_minute, 5000)
}

#[test]
fn option_setters_take_generated_enums_and_every_spec_parameter() {
    // Typed values feed the options builder; `nanostamp` (user log) has a setter.
    use torn_sdk::models::generated::openapi::UserListEnum;
    use torn_sdk::wrapper::BaseOptions;
    let options = BaseOptions::default()
        .with_cat(UserListEnum::Friends)
        .with_limit(5)
        .with_nanostamp("1733270400000000000")
        .into_data_request_options();
    assert_eq!(
        options.filters.get("cat").map(String::as_str),
        Some("Friends")
    );
    assert_eq!(options.filters.get("limit").map(String::as_str), Some("5"));
    assert_eq!(
        options.filters.get("nanostamp").map(String::as_str),
        Some("1733270400000000000")
    );
}
