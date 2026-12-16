//! Torn API 6.24.1: forum search, `sortby`, opt-in HTTP status codes, key-log fields, reward
//! `uids` and the January 1, 2027 compatibility shapes.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::json;
use torn_sdk::decode::{decode, decode_strict};
use torn_sdk::models::generated::openapi::{
    AttacksResponse, FactionCrimeRewardItem, GetMyAttacksSortbyParameter, KeyLogResponse,
    KeyLogResponseLogItemParametersItemValue, SearchForumPostsFiltersParameter,
    TornCityStatsResponse,
};
use torn_sdk::pagination::PageOptions;
use torn_sdk::testing::MockTransport;
use torn_sdk::wrapper::generated::{GetMyAttacksParams, SearchForumPostsParams};
use torn_sdk::{
    BaseOptions, ClientError, ErrorClass, ExecutionOptions, ExecutorConfig, ExecutorError,
    ForumOptions, JitterMode, PlanRequest, RequestExecutor, RequestPlanner, SdkError, TornClient,
    TornSdk, TransportResponse, VirtualClock,
};

const NEXT: &str = "https://api.torn.com/v2/forum/search?name=%2Bxanax%20-sell%20%22buy%20now%22&filters=titles&stripTags=false&cursor=abc%3D%3D&limit=20";

fn sdk(transport: MockTransport, config: ExecutorConfig) -> TornSdk<MockTransport> {
    let executor = RequestExecutor::new(
        transport,
        vec!["test-key-0001".to_string()],
        ExecutorConfig {
            jitter: JitterMode::None,
            ..config
        },
    )
    .expect("executor")
    .with_clock(Arc::new(VirtualClock::new(0)));
    TornSdk::new(TornClient::new(RequestPlanner::embedded(), executor))
}

fn status_codes() -> ExecutorConfig {
    ExecutorConfig {
        http_status_codes: true,
        max_attempts: 1,
        ..ExecutorConfig::default()
    }
}

fn post(id: i64) -> serde_json::Value {
    json!({"id": id, "thread_id": 7, "author": {"id": 1, "username": "Tester", "karma": 3}, "is_legacy": false, "is_topic": false, "is_edited": false, "is_pinned": false, "created_time": 1765000000, "edited_by": null, "has_quote": false, "quoted_post_id": null, "content": "hi", "likes": 0, "dislikes": 0, "thread_title": "Thread", "forum_id": 2})
}

fn page(ids: &[i64], next: Option<&str>) -> TransportResponse {
    let posts: Vec<_> = ids.iter().map(|id| post(*id)).collect();
    TransportResponse::new(
        200,
        json!({"search": posts, "_metadata": {"links": {"next": next, "prev": null}, "total": 23}})
            .to_string(),
    )
}

#[test]
fn forum_search_is_public_and_planned_alone() {
    let op = torn_sdk::access::operation("searchForumPosts").expect("operation");
    assert_eq!(op.path, "/forum/search");
    assert_eq!(op.access, torn_sdk::AccessLevel::Public);
    let plan = RequestPlanner::embedded()
        .plan(&PlanRequest::new(
            "forum",
            vec!["categories", "search", "lookup"],
        ))
        .expect("plan");
    let search: Vec<_> = plan
        .requests
        .iter()
        .filter(|r| r.selections.iter().any(|s| s == "search") || r.path == "/forum/search")
        .collect();
    assert_eq!(search.len(), 1);
    assert_eq!(search[0].path, "/forum/search");
}

#[tokio::test]
async fn forum_search_encodes_decodes_and_pages() {
    let transport =
        MockTransport::with_responses(vec![Ok(page(&[1, 2], Some(NEXT))), Ok(page(&[3], None))]);
    let sdk = sdk(transport.clone(), ExecutorConfig::default());
    let params = SearchForumPostsParams {
        name: Some("+xanax -sell \"buy now\"".into()),
        filters: Some(SearchForumPostsFiltersParameter::Titles),
        ..Default::default()
    };
    let mut pager = sdk
        .openapi()
        .search_forum_posts_pages(params, PageOptions::default())
        .expect("pager");
    let mut ids = Vec::new();
    let mut totals = Vec::new();
    while let Some(page) = pager.next_page().await {
        let page = page.expect("page");
        totals.push(page._metadata.total);
        for post in page.search {
            assert_eq!(post.thread_title, "Thread");
            assert_eq!(post.author.username, "Tester");
            ids.push(post.id);
        }
    }
    assert_eq!(ids.len(), 3);
    assert_eq!(totals.len(), 2);
    let requests = transport.requests();
    assert_eq!(requests[0].path, "/forum/search");
    assert_eq!(
        requests[0].query.get("name").map(String::as_str),
        Some("+xanax -sell \"buy now\"")
    );
    let second = &requests[1].query;
    assert_eq!(second.get("cursor").map(String::as_str), Some("abc=="));
    assert_eq!(second.get("stripTags").map(String::as_str), Some("false"));
    assert_eq!(second.get("filters").map(String::as_str), Some("titles"));
    assert!(!second.contains_key("key"));

    let transport = MockTransport::with_responses(vec![Ok(page(&[1], None))]);
    let sdk2 = sdk_with(transport.clone());
    let options = ForumOptions {
        base: BaseOptions::default()
            .with_name("+a")
            .with_target("4")
            .with_cat("2")
            .with_striptags(false),
        ..Default::default()
    };
    let result = sdk2.forum().search(options).await.expect("typed search");
    assert_eq!(result.search[0].forum_id, 2);
    let query = &transport.requests()[0].query;
    assert_eq!(query.get("target").map(String::as_str), Some("4"));
    assert_eq!(query.get("striptags").map(String::as_str), Some("false"));
}

fn sdk_with(transport: MockTransport) -> TornSdk<MockTransport> {
    sdk(transport, ExecutorConfig::default())
}

#[tokio::test]
async fn sortby_id_bounds_default_and_deprecated_filters() {
    let empty = || {
        Ok(TransportResponse::new(
            200,
            r#"{"attacks":[],"_metadata":{"links":{"next":null,"prev":null}}}"#,
        ))
    };
    let transport = MockTransport::with_responses(vec![empty(), empty()]);
    let sdk = sdk_with(transport.clone());
    let by_id = GetMyAttacksParams {
        sortby: Some(GetMyAttacksSortbyParameter::Id),
        r#from: Some(1000),
        to: Some(2000),
        ..Default::default()
    };
    sdk.openapi()
        .get_my_attacks(by_id, ExecutionOptions::default())
        .await
        .expect("id mode");
    sdk.openapi()
        .get_my_attacks(GetMyAttacksParams::default(), ExecutionOptions::default())
        .await
        .expect("default");
    let r = transport.requests();
    assert_eq!(r[0].query.get("sortby").map(String::as_str), Some("id"));
    assert_eq!(r[0].query.get("from").map(String::as_str), Some("1000"));
    assert!(!r[1].query.contains_key("sortby"));

    let transport = MockTransport::with_responses(vec![empty()]);
    let sdk = sdk_with(transport.clone());
    let options = torn_sdk::UserOptions {
        base: BaseOptions::default()
            .with_sort_by("id")
            .with_filters("incoming,idFilter"),
        ..Default::default()
    };
    let _ = sdk.user().raw_selection("attacks", options).await;
    let q = &transport.requests()[0].query;
    assert_eq!(q.get("sortby").map(String::as_str), Some("id"));
    assert_eq!(
        q.get("filters").map(String::as_str),
        Some("incoming,idFilter")
    );
}

#[tokio::test]
async fn http_status_header_is_opt_in_and_rides_on_retries() {
    let transport = MockTransport::with_responses(vec![Ok(TransportResponse::new(200, "{}"))]);
    sdk_with(transport.clone())
        .client()
        .raw_get("/user/basic", BTreeMap::new(), ExecutionOptions::default())
        .await
        .expect("ok");
    assert!(transport.requests()[0].headers.is_empty());

    let transport = MockTransport::with_responses(vec![
        Ok(TransportResponse::new(
            500,
            r#"{"error":{"code":17,"error":"backend"}}"#,
        )),
        Ok(TransportResponse::new(200, "{}")),
    ]);
    let sdk = sdk(
        transport.clone(),
        ExecutorConfig {
            http_status_codes: true,
            ..ExecutorConfig::default()
        },
    );
    sdk.client()
        .raw_get("/user/basic", BTreeMap::new(), ExecutionOptions::default())
        .await
        .expect("retried");
    for request in transport.requests() {
        assert_eq!(
            request
                .headers
                .get("X-Http-Status-Codes")
                .map(String::as_str),
            Some("true")
        );
    }
}

async fn failure(response: TransportResponse) -> ExecutorError {
    let transport = MockTransport::with_responses((0..6).map(|_| Ok(response.clone())).collect());
    let err = sdk(transport, status_codes())
        .client()
        .raw_get(
            "/faction/crimes",
            BTreeMap::new(),
            ExecutionOptions::default(),
        )
        .await
        .expect_err("error");
    match err {
        ClientError::Executor(ExecutorError::NoUsableKeys { last: Some(last) }) => *last,
        ClientError::Executor(e) => e,
        other => panic!("unexpected {other:?}"),
    }
}

fn envelope(status: u16, code: i64) -> TransportResponse {
    TransportResponse::new(
        status,
        format!(r#"{{"error":{{"code":{code},"error":"x"}}}}"#),
    )
}

#[tokio::test]
async fn error_envelope_decodes_on_any_status() {
    for status in [200, 403] {
        match failure(envelope(status, 7)).await {
            ExecutorError::Api {
                code, status: got, ..
            } => assert_eq!((code, got), (Some(7), status)),
            other => panic!("{other:?}"),
        }
    }
    assert!(failure(envelope(403, 2)).await.is_key_error());
    let wrong = failure(envelope(400, 4)).await;
    assert!(!wrong.is_key_error() && wrong.code() == Some(4));
    for response in [
        envelope(429, 5).with_header("Retry-After", "3"),
        envelope(429, 5),
    ] {
        let e = failure(response).await;
        assert!(e.is_rate_limit() && e.code() == Some(5));
    }
    let bare = failure(TransportResponse::new(429, "")).await;
    assert!(matches!(bare, ExecutorError::Http { status: 429, .. }) && bare.is_rate_limit());
    let blocked = failure(envelope(403, 8)).await;
    assert!(blocked.code() == Some(8) && !blocked.is_retryable());
    let generic = failure(TransportResponse::new(403, "<html>Forbidden</html>")).await;
    assert!(matches!(generic, ExecutorError::Http { status: 403, .. }) && generic.code().is_none());
    let json_5xx = failure(envelope(503, 17)).await;
    assert!(
        matches!(
            json_5xx,
            ExecutorError::Api {
                status: 503,
                code: Some(17),
                ..
            }
        ) && json_5xx.is_retryable()
    );
    let gateway = failure(TransportResponse::new(502, "Bad gateway")).await;
    assert!(matches!(gateway, ExecutorError::Http { status: 502, .. }) && gateway.is_retryable());
}

#[test]
fn key_log_reward_uids_and_january_shapes() {
    let modern = json!({"log": [{"timestamp": 1765400000, "type": "user", "selections": "basic", "id": null, "comment": null, "ip": "203.0.113.9", "parameters": [{"name": "stripTags", "value": "false"}], "is_cached": true}]});
    let old = json!({"log": [{"timestamp": 1700000000, "type": "user", "selections": "basic", "id": 3, "ip": "203.0.113.9"}]});
    let row = &decode_strict::<KeyLogResponse>(&modern)
        .expect("modern")
        .log[0];
    assert_eq!(row.is_cached, Some(true));
    assert_eq!(
        row.parameters.as_ref().expect("parameters")[0].value,
        KeyLogResponseLogItemParametersItemValue::Variant1("false".into())
    );
    assert_eq!(
        decode::<KeyLogResponse>(&old).expect("stored row").log[0].is_cached,
        None
    );
    assert!(decode_strict::<KeyLogResponse>(&old).is_err());

    let uids =
        decode_strict::<FactionCrimeRewardItem>(&json!({"id": 206, "quantity": 2, "uids": [1, 2]}))
            .expect("uids");
    assert_eq!(uids.uids.map(|u| u.len()), Some(2));
    assert!(
        decode_strict::<FactionCrimeRewardItem>(&json!({"id": 206, "quantity": 0, "uids": []}))
            .is_ok()
    );
    assert!(
        decode::<FactionCrimeRewardItem>(&json!({"id": 206, "quantity": 1}))
            .expect("old")
            .uids
            .is_none()
    );

    for chain in [json!(0), json!(null)] {
        let attacks = json!({"attacks": [{"id": 1, "code": "x", "started": 1, "ended": 2, "attacker": null, "defender": {"id": 2, "name": "B", "level": 1, "faction": null}, "result": "Lost", "respect_gain": 0, "respect_loss": 0, "chain": chain, "is_interrupted": false, "is_stealthed": false, "is_raid": false, "is_ranked_war": false, "is_territory_war": false, "modifiers": {"fair_fight": 1, "war": 1, "retaliation": 1, "group": 1, "overseas": 1, "chain": 1, "warlord": 1}, "finishing_hit_effects": [], "territory_war_id": null}], "_metadata": {"links": {"next": null, "prev": null}}});
        decode::<AttacksResponse>(&attacks).expect("chain 0 or null");
    }
    let mut communication = serde_json::Map::new();
    for field in [
        "messages",
        "mails_friends",
        "mails_coworkers",
        "mails_spouses",
        "mails_faction",
        "mails_total",
        "chats",
        "articles",
        "article_views",
        "article_reads",
        "events",
        "total_events",
        "forum_posts",
        "forum_threads",
        "forum_likes",
        "forum_dislikes",
        "total_messages",
        "classified_ads_placed",
        "personals_placed",
    ] {
        communication.insert(field.into(), json!(1));
    }
    let mut scheduled = communication.clone();
    for field in ["mails_friends", "mails_coworkers", "mails_spouses"] {
        scheduled.remove(field);
    }
    for shape in [communication, scheduled] {
        if let Err(error) =
            decode::<TornCityStatsResponse>(&json!({"stats": {"communication": shape}}))
        {
            assert!(!error.to_string().contains("communication."), "{error}");
        }
    }
}

#[allow(dead_code)]
fn _sdk_error_is_reachable(e: SdkError) -> &'static str {
    e.kind()
}
