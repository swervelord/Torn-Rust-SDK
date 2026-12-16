//! Torn API 6.28.0: player lists, referrals, blood type, company income chart, item bonuses, the
//! faction news `nanostamp` cursor and crime payout amounts.

use std::sync::Arc;

use serde::de::DeserializeOwned;
use torn_sdk::decode::{DecodeError, decode, decode_strict};
use torn_sdk::models::generated::openapi::{
    CompanyIncomeChartResponse, FactionCrimeRewardPayout, KeyLogResponse,
    KeyLogResponseLogItemParametersItemValue, TornItemBonusesResponse, UserBloodTypeResponse,
    UserBloodTypeType, UserReferralsResponse,
};
use torn_sdk::testing::MockTransport;
use torn_sdk::{
    AccessLevel, BaseOptions, ExecutorConfig, FactionOptions, RequestExecutor, RequestPlanner,
    TornClient, TornOptions, TornSdk, TransportResponse, UserOptions, VirtualClock,
};

const BLOOD: &str = r#"{"bloodtype":{"type":"AB-","bag":{"id":739,"name":"Blood Bag : AB-"},"compatible_bags":[{"id":739,"name":"Blood Bag : AB-"}]}}"#;
const CHART: &str = r#"{"incomechart":{"chart":[{"timestamp":1765756800,"income":500,"stock":[{"id":1,"income":500,"amount":5}]}],"totals":{"income":500,"amount":5,"stock":[{"id":1,"income":500,"amount":5}]}}}"#;
const BONUSES: &str = r#"{"itembonuses":[{"id":1,"name":"Achilles","description":"Increased foot damage","type":"Weapon","items":[1,2]}]}"#;
const REFERRALS: &str = r#"{"referrals":[{"id":1,"name":"A","level":5,"status":{"description":"Okay","details":null,"state":"Okay","color":"green","until":null},"signed_up":1,"last_action":{"status":"Offline","timestamp":1,"relative":"1 hour ago"}}],"_metadata":{"links":{"next":null,"prev":null},"total":1}}"#;
const NEWS: &str = r#"{"news":[],"_metadata":{"links":{"next":null,"prev":null},"nanostamp":"1765756800000000001"}}"#;
const PLAYERS: &str = r#"{"playerlists":[{"id":1,"name":"A","level":5,"faction_id":null,"description":null,"status":{"description":"Okay","details":null,"state":"Okay","color":"green","until":null},"last_action":{"status":"Offline","timestamp":1,"relative":"1 hour ago"}}],"_metadata":{"links":{"next":null,"prev":null}}}"#;

fn strict<T: DeserializeOwned>(body: &str) -> Result<T, DecodeError> {
    decode_strict(&serde_json::from_str(body).expect("fixture is JSON"))
}

fn sdk(bodies: &[&str]) -> (TornSdk<MockTransport>, MockTransport) {
    let responses = bodies
        .iter()
        .map(|body| Ok(TransportResponse::new(200, body.to_string())))
        .collect();
    let transport = MockTransport::with_responses(responses);
    let executor = RequestExecutor::new(
        transport.clone(),
        vec!["test-key-0001".to_string()],
        ExecutorConfig::default(),
    )
    .expect("executor")
    .with_clock(Arc::new(VirtualClock::new(0)));
    let client = TornClient::new(RequestPlanner::embedded(), executor);
    (TornSdk::new(client), transport)
}

#[test]
fn new_selections_decode_strictly() {
    let blood: UserBloodTypeResponse = strict(BLOOD).expect("blood type");
    let blood = blood.bloodtype.expect("known blood type");
    assert_eq!(blood.r#type, UserBloodTypeType::ABMinus);
    let none: UserBloodTypeResponse = strict(r#"{"bloodtype":null}"#).expect("null");
    assert!(none.bloodtype.is_none());
    let chart: CompanyIncomeChartResponse = strict(CHART).expect("income chart");
    assert_eq!(chart.incomechart.totals.income, 500);
    let bonuses: TornItemBonusesResponse = strict(BONUSES).expect("bonuses");
    assert_eq!(bonuses.itembonuses[0].items.len(), 2);
    let referrals: UserReferralsResponse = strict(REFERRALS).expect("referrals");
    assert_eq!(referrals.referrals[0].signed_up, 1);
}

#[test]
fn access_levels_match_the_spec() {
    for (id, level) in [
        ("getMyBloodType", AccessLevel::Minimal),
        ("getMyReferrals", AccessLevel::Minimal),
        ("getMyPlayerLists", AccessLevel::Limited),
        ("getMyCompanyIncomeChart", AccessLevel::Limited),
        ("getTornItemBonuses", AccessLevel::Public),
    ] {
        let operation = torn_sdk::access::operation(id).expect(id);
        assert_eq!(operation.access, level, "{id}");
    }
}

#[tokio::test]
async fn category_ids_and_news_cursor_reach_the_wire() {
    let (sdk, transport) = sdk(&[PLAYERS, BONUSES, NEWS]);
    let friends = BaseOptions::default().with_cat("friends");
    let players = sdk
        .user()
        .playerlists(UserOptions::default().with_base(friends))
        .await
        .expect("player lists");
    assert_eq!(players.playerlists[0].description, None);
    sdk.torn()
        .itembonuses(TornOptions::default().with_ids("1,2"))
        .await
        .expect("bonuses");
    let cursor = BaseOptions::default()
        .with_cat("main")
        .with_nanostamp("1765756800000000001");
    let news = sdk
        .faction()
        .news(FactionOptions::default().with_base(cursor))
        .await
        .expect("news");
    assert_eq!(
        news._metadata.nanostamp.as_deref(),
        Some("1765756800000000001")
    );

    let requests = transport.requests();
    let query = |index: usize, name: &str| requests[index].query.get(name).map(String::as_str);
    assert_eq!(query(0, "cat"), Some("friends"));
    assert!(requests[1].path.contains("1,2") || query(1, "id") == Some("1,2"));
    assert_eq!(query(2, "nanostamp"), Some("1765756800000000001"));
}

#[test]
fn crime_payout_amount_and_stored_payloads() {
    let money: FactionCrimeRewardPayout =
        strict(r#"{"type":"balance","percentage":80,"amount":5000000000,"paid_by":1,"paid_at":2}"#)
            .expect("money");
    assert_eq!(money.amount, Some(5_000_000_000));
    let items: FactionCrimeRewardPayout =
        strict(r#"{"type":"balance","percentage":80,"amount":null,"paid_by":1,"paid_at":2}"#)
            .expect("items");
    assert_eq!(items.amount, None);
    let stored = r#"{"type":"balance","percentage":80,"paid_by":1,"paid_at":2}"#;
    let old: FactionCrimeRewardPayout =
        decode(&serde_json::from_str(stored).unwrap()).expect("stored payload");
    assert_eq!(old.amount, None);
    assert!(strict::<FactionCrimeRewardPayout>(stored).is_err());
}

#[test]
fn key_log_parameter_values_are_strings_or_integers() {
    use KeyLogResponseLogItemParametersItemValue as Value;
    let log: KeyLogResponse = strict(r#"{"log":[{"timestamp":1,"type":"user","selections":"log","id":null,"comment":null,"ip":"203.0.113.9","parameters":[{"name":"limit","value":2},{"name":"cat","value":"main"}],"is_cached":false}]}"#).expect("key log");
    let parameters = log.log[0].parameters.as_ref().expect("parameters");
    assert_eq!(parameters[0].value, Value::Variant2(2));
    assert_eq!(parameters[1].value, Value::Variant1("main".into()));
}
