#[allow(dead_code)]
mod support;

use std::path::PathBuf;
use support::MockTransport;
use torn_sdk::models::generated::openapi::{UserDiscordPathId, UserSelectionName};
use torn_sdk::wrapper::generated::{
    GetCompaniesSnapshotParams, GetTornItemDetailsParams, GetUserGenericParams,
    GetUserProfileParams,
};
use torn_sdk::{
    ExecutionOptions, ExecutorConfig, RequestExecutor, RequestPlanner, TornClient, TornSdk,
    TransportResponse,
};

fn sdk(body: &str) -> (TornSdk<MockTransport>, MockTransport) {
    let transport = MockTransport::with_responses(vec![Ok(TransportResponse {
        headers: Default::default(),
        status: 200,
        body: body.to_owned(),
    })]);
    let planner = RequestPlanner::from_capabilities_file(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("spec/capabilities.json"),
    )
    .unwrap();
    let executor = RequestExecutor::new(
        transport.clone(),
        vec!["test-key".into()],
        ExecutorConfig::default(),
    )
    .unwrap();
    (TornSdk::new(TornClient::new(planner, executor)), transport)
}

#[tokio::test]
async fn exact_path_operations_preserve_csv_and_execution_options() {
    let (sdk, transport) = sdk("id,name\n1,Example\n");
    let csv = sdk
        .openapi()
        .get_companies_snapshot(
            GetCompaniesSnapshotParams::default(),
            ExecutionOptions::default().with_max_attempts(1),
        )
        .await
        .unwrap();
    assert_eq!(csv, "id,name\n1,Example\n");
    let requests = transport.requests();
    assert_eq!(requests[0].path, "/company/snapshot");
    assert!(!requests[0].query.contains_key("key"));
}

#[tokio::test]
async fn array_path_arguments_use_comma_delimited_ids() {
    let (sdk, transport) = sdk(r#"{"itemdetails":[]}"#);
    let response = sdk
        .openapi()
        .get_torn_item_details(
            GetTornItemDetailsParams::new(vec![123, 456]),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert!(
        matches!(response.itemdetails, torn_sdk::models::generated::openapi::TornItemDetailsResponseItemdetails::Variant1(items) if items.is_empty())
    );
    assert_eq!(transport.requests()[0].path, "/torn/123,456/itemdetails");
}

#[tokio::test]
async fn generic_operations_keep_multiple_typed_selection_envelopes() {
    let (sdk, transport) =
        sdk(r#"{"timestamp":123,"discord":{"user_id":42,"discord_id":"1234567890"}}"#);
    let response = sdk
        .openapi()
        .get_user_generic(
            GetUserGenericParams {
                selections: Some(vec![
                    UserSelectionName::Variant1(
                        serde_json::from_value(serde_json::json!("timestamp")).unwrap(),
                    ),
                    UserSelectionName::Variant1(
                        serde_json::from_value(serde_json::json!("discord")).unwrap(),
                    ),
                ]),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(response.timestamp, Some(123));
    assert!(response.discord.is_some());
    assert_eq!(
        transport.requests()[0]
            .query
            .get("selections")
            .map(String::as_str),
        Some("timestamp,discord")
    );
}

#[tokio::test]
async fn missing_required_path_is_rejected_before_transport() {
    let (sdk, transport) = sdk("{}");
    let result = sdk
        .openapi()
        .get_torn_item_details(
            GetTornItemDetailsParams::new(vec![]),
            ExecutionOptions::default(),
        )
        .await;
    assert!(result.is_err());
    assert!(transport.requests().is_empty());
}

#[test]
fn required_parameter_constructors_keep_strong_id_types() {
    let params = GetUserProfileParams::new(UserDiscordPathId::Variant1(42));
    assert_eq!(
        serde_json::to_value(params).unwrap(),
        serde_json::json!({"id":42})
    );
}

#[tokio::test]
async fn halloween_endpoints_and_facades_preserve_basket_state() {
    use torn_sdk::wrapper::generated::{GetMyHalloweenParams, GetTornHalloweenParams};
    use torn_sdk::wrapper::{torn::TornOptions, user::UserOptions};
    let user = r#"{"halloween":{"treats":{"total":100,"current":25},"basket_upgrades":[{"id":1,"timestamp":123}]}}"#;
    let (sdk, transport) = sdk(user);
    let state = sdk
        .openapi()
        .get_my_halloween(GetMyHalloweenParams::default(), ExecutionOptions::default())
        .await
        .unwrap();
    assert_eq!(state.halloween.treats.current, 25);
    assert_eq!(state.halloween.basket_upgrades[0].timestamp, 123);
    assert_eq!(transport.requests()[0].path, "/user/halloween");
    let (sdk, _) = self::sdk(user);
    assert_eq!(
        sdk.user()
            .halloween(UserOptions::default())
            .await
            .unwrap()
            .halloween
            .treats
            .total,
        100
    );
    let torn = r#"{"halloween":{"basket_upgrades":[{"id":1,"name":"Basket","description":"Benefit","flavor":"Flavor","cost":50,"requirement":0,"type":{"future":"retained"}}]}}"#;
    let (sdk, transport) = self::sdk(torn);
    let upgrades = sdk
        .openapi()
        .get_torn_halloween(
            GetTornHalloweenParams::default(),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(upgrades.halloween.basket_upgrades[0].cost, 50);
    assert_eq!(transport.requests()[0].path, "/torn/halloween");
    let (sdk, _) = self::sdk(torn);
    assert_eq!(
        sdk.torn()
            .halloween(TornOptions::default())
            .await
            .unwrap()
            .halloween
            .basket_upgrades[0]
            .requirement,
        0
    );
}

#[test]
fn halloween_upgrades_no_longer_carry_type() {
    // Spec 6.22.0 dropped TornHalloweenUpgrade.type (the old `optional` override is gone);
    // a payload that still sends it keeps decoding tolerantly.
    use torn_sdk::models::generated::openapi::TornHalloweenUpgrade;
    let payload = serde_json::json!({"id":1,"name":"Test","description":"Benefit","flavor":"Flavor","cost":50,"requirement":0});
    let upgrade: TornHalloweenUpgrade = serde_json::from_value(payload.clone()).unwrap();
    assert_eq!(serde_json::to_value(upgrade).unwrap(), payload);
    let mut extra = payload.clone();
    extra["type"] = serde_json::json!({"kind": "x"});
    assert!(torn_sdk::decode::decode::<TornHalloweenUpgrade>(&extra).is_ok());
}

#[test]
fn upstream_cache_descriptions_and_stability_remain_inspectable() {
    let capabilities: serde_json::Value =
        serde_json::from_str(include_str!("../spec/capabilities.json")).unwrap();
    for (resource, path, description) in [
        ("user", "/user/inventory", "15 minutes per category"),
        (
            "faction",
            "/faction/inventory",
            "5 minutes, all items cached at once",
        ),
    ] {
        let endpoints = capabilities["resources"][resource]["endpoints"]
            .as_array()
            .unwrap();
        let endpoint = endpoints.iter().find(|e| e["path"] == path).unwrap();
        assert!(
            endpoint["description"]
                .as_str()
                .unwrap()
                .contains(description)
        );
        assert_eq!(endpoint["stability"], "Stable");
    }
    let endpoints = capabilities["resources"]["user"]["endpoints"]
        .as_array()
        .unwrap();
    let halloween = endpoints
        .iter()
        .find(|e| e["path"] == "/user/halloween")
        .unwrap();
    assert_eq!(halloween["stability"], "Untable");
}

#[tokio::test]
async fn travelinventory_endpoint_and_facades_decode_recorded_payload() {
    use torn_sdk::wrapper::generated::GetMyTravelInventoryParams;
    use torn_sdk::wrapper::user::UserOptions;
    let body = include_str!("fixtures/user_travelinventory_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_my_travel_inventory(
            GetMyTravelInventoryParams::default(),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/user/travelinventory");
    let travel = &response.travelinventory;
    assert_eq!((travel.capacity.base, travel.capacity.special), (28, 0));
    assert_eq!(travel.inventory.len(), 2);
    assert_eq!(travel.inventory[0].id, 732_365_689);
    let weapon = travel.inventory[0].item.as_ref().unwrap();
    assert_eq!(weapon.id, 177);
    assert_eq!(weapon.uid, Some(18_545_986_362));
    assert_eq!(weapon.name, "Cobra Derringer");
    assert_eq!(weapon.r#type, "Secondary");
    assert!(weapon.is_equipped && weapon.is_permanent && !weapon.is_faction_owned);
    let medical = travel.inventory[1].item.as_ref().unwrap();
    assert_eq!(medical.uid, None);
    assert_eq!(medical.name, "Blood Bag : O+");
    assert!(!medical.is_equipped);
    assert_eq!(
        serde_json::to_value(&response).unwrap(),
        serde_json::from_str::<serde_json::Value>(body).unwrap()
    );

    let (sdk, transport) = self::sdk(body);
    let facade = sdk
        .user()
        .travelinventory(UserOptions::default())
        .await
        .unwrap();
    assert_eq!(facade, response);
    assert_eq!(
        transport.requests()[0]
            .query
            .get("selections")
            .map(String::as_str),
        Some("travelinventory")
    );

    let (sdk, _) = self::sdk(body);
    let raw = sdk
        .user()
        .travelinventory_raw(UserOptions::default())
        .await
        .unwrap();
    assert_eq!(raw.get("travelinventory").unwrap()["capacity"]["base"], 28);
}

#[tokio::test]
async fn travelinventory_batches_with_other_user_selections() {
    use torn_sdk::wrapper::user::UserOptions;
    let body = r#"{"timestamp":123,"travelinventory":{"capacity":{"base":28,"special":0},"inventory":[{"id":1,"item":null}]}}"#;
    let (sdk, transport) = sdk(body);
    let raw = sdk
        .user()
        .raw_selections(["travelinventory", "timestamp"], UserOptions::default())
        .await
        .unwrap();
    assert_eq!(raw.get("timestamp").unwrap(), 123);
    assert!(raw.get("travelinventory").unwrap()["inventory"][0]["item"].is_null());
    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].path, "/user");
    assert_eq!(
        requests[0].query.get("selections").map(String::as_str),
        Some("travelinventory,timestamp")
    );

    let (sdk, transport) = self::sdk(body);
    let response = sdk
        .openapi()
        .get_user_generic(
            GetUserGenericParams {
                selections: Some(vec![
                    UserSelectionName::Variant1(
                        serde_json::from_value(serde_json::json!("travelinventory")).unwrap(),
                    ),
                    UserSelectionName::Variant1(
                        serde_json::from_value(serde_json::json!("timestamp")).unwrap(),
                    ),
                ]),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    let travel = response.travelinventory.unwrap();
    assert_eq!(travel.capacity.base, 28);
    assert!(travel.inventory[0].item.is_none());
    assert_eq!(response.timestamp, Some(123));
    assert_eq!(
        transport.requests()[0]
            .query
            .get("selections")
            .map(String::as_str),
        Some("travelinventory,timestamp")
    );
}

#[test]
fn travelinventory_capability_requires_limited_key_and_is_combinable() {
    let capabilities: serde_json::Value =
        serde_json::from_str(include_str!("../spec/capabilities.json")).unwrap();
    let user = &capabilities["resources"]["user"];
    let endpoint = user["endpoints"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["path"] == "/user/travelinventory")
        .unwrap();
    assert_eq!(endpoint["operation_id"], "getMyTravelInventory");
    assert!(
        endpoint["description"]
            .as_str()
            .unwrap()
            .contains("Requires limited access key")
    );
    assert_eq!(endpoint["stability"], "Unstable");
    let selection = user["selections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == "travelinventory")
        .unwrap();
    assert_eq!(selection["in_selection_enum"], true);
    assert_eq!(selection["can_use_generic_endpoint"], true);
    assert_eq!(selection["standalone_only"], false);
    assert_eq!(
        selection["endpoints"],
        serde_json::json!(["/user/travelinventory"])
    );
}

fn sdk_with_bodies(bodies: &[&str]) -> (TornSdk<MockTransport>, MockTransport) {
    let transport = MockTransport::with_responses(
        bodies
            .iter()
            .map(|body| {
                Ok(TransportResponse {
                    headers: Default::default(),
                    status: 200,
                    body: (*body).to_owned(),
                })
            })
            .collect(),
    );
    let executor = RequestExecutor::new(
        transport.clone(),
        vec!["test-key".into()],
        ExecutorConfig::default(),
    )
    .unwrap();
    (
        TornSdk::new(TornClient::new(RequestPlanner::embedded(), executor)),
        transport,
    )
}

fn without_null_attacker_items(mut value: serde_json::Value) -> serde_json::Value {
    for entry in value["attacklog"]["log"].as_array_mut().unwrap() {
        let entry = entry.as_object_mut().unwrap();
        if entry.get("attacker_item") == Some(&serde_json::Value::Null) {
            entry.remove("attacker_item");
        }
    }
    value
}

#[tokio::test]
async fn gym_unlocked_gyms_decode_from_recorded_payload_and_batch() {
    use torn_sdk::wrapper::generated::GetMyGymParams;
    use torn_sdk::wrapper::user::UserOptions;
    let body = include_str!("fixtures/user_gym_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_my_gym(GetMyGymParams::default(), ExecutionOptions::default())
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/user/gym");
    assert_eq!(response.gym.id, 26);
    let unlocked = &response.gym.unlocked_gyms;
    assert_eq!(unlocked.len(), 4);
    assert_eq!(
        (
            unlocked[0].id,
            unlocked[0].name.as_str(),
            unlocked[0].available
        ),
        (1, "Premier Fitness", true)
    );
    assert!(!unlocked[3].available);
    assert_eq!(
        serde_json::to_value(&response).unwrap(),
        serde_json::from_str::<serde_json::Value>(body).unwrap()
    );

    let (sdk, transport) = self::sdk(body);
    let facade = sdk.user().gym(UserOptions::default()).await.unwrap();
    assert_eq!(facade, response);
    assert_eq!(
        transport.requests()[0]
            .query
            .get("selections")
            .map(String::as_str),
        Some("gym")
    );

    let (sdk, _) = self::sdk(body);
    let raw = sdk.user().gym_raw(UserOptions::default()).await.unwrap();
    assert_eq!(
        raw.get("gym").unwrap()["unlocked_gyms"][3]["available"],
        false
    );

    let batched = r#"{"timestamp":123,"gym":{"id":3,"name":"Woody's Workout Club","unlocked_gyms":[{"id":1,"name":"Premier Fitness","available":true},{"id":2,"name":"Average Joes","available":false}]}}"#;
    let (sdk, transport) = self::sdk(batched);
    let response = sdk
        .openapi()
        .get_user_generic(
            GetUserGenericParams {
                selections: Some(vec![
                    UserSelectionName::Variant1(
                        serde_json::from_value(serde_json::json!("gym")).unwrap(),
                    ),
                    UserSelectionName::Variant1(
                        serde_json::from_value(serde_json::json!("timestamp")).unwrap(),
                    ),
                ]),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    let gym = response.gym.unwrap();
    assert_eq!(gym.unlocked_gyms.len(), 2);
    assert!(!gym.unlocked_gyms[1].available);
    assert_eq!(transport.requests()[0].path, "/user");
    assert_eq!(
        transport.requests()[0]
            .query
            .get("selections")
            .map(String::as_str),
        Some("gym,timestamp")
    );
}

#[tokio::test]
async fn calendar_activities_decode_personal_time_windows() {
    use torn_sdk::wrapper::generated::GetTornCalendarParams;
    use torn_sdk::wrapper::torn::TornOptions;
    let body = include_str!("fixtures/torn_calendar_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_torn_calendar(
            GetTornCalendarParams::default(),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/torn/calendar");
    let competition = &response.calendar.competitions[0];
    assert_eq!(competition.title, "Elimination");
    assert!(competition.fixed_start_time);
    assert_eq!(
        (competition.earliest_start, competition.latest_end),
        (competition.start, competition.end)
    );
    let valentines = response
        .calendar
        .events
        .iter()
        .find(|event| event.title == "Valentine's Day")
        .unwrap();
    assert!(!valentines.fixed_start_time);
    assert_eq!(valentines.earliest_start, 1_770_976_800);
    assert_eq!(valentines.latest_end, 1_771_171_199);
    assert!(valentines.earliest_start < valentines.start && valentines.latest_end > valentines.end);
    assert_eq!(
        serde_json::to_value(&response).unwrap(),
        serde_json::from_str::<serde_json::Value>(body).unwrap()
    );

    let (sdk, _) = self::sdk(body);
    let facade = sdk.torn().calendar(TornOptions::default()).await.unwrap();
    let event = facade
        .calendar
        .events
        .iter()
        .find(|event| event.title == "Valentine's Day")
        .unwrap();
    assert_eq!(event.earliest_start, 1_770_976_800);
    assert_eq!(event.latest_end, 1_771_171_199);
    assert!(!event.fixed_start_time);
}

#[tokio::test]
async fn racing_races_accept_the_available_category() {
    use torn_sdk::models::generated::openapi::{
        GetRacingGenericCatParameter, RacingRacesCategoryEnum, RacingSelectionName,
    };
    use torn_sdk::wrapper::generated::{GetRacingGenericParams, GetRacingRacesParams};
    use torn_sdk::wrapper::options::BaseOptions;
    use torn_sdk::wrapper::racing::RacingOptions;
    let body = include_str!("fixtures/racing_races_available_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_racing_races(
            GetRacingRacesParams {
                cat: Some(RacingRacesCategoryEnum::Available),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    let request = &transport.requests()[0];
    assert_eq!(request.path, "/racing/races");
    assert_eq!(
        request.query.get("cat").map(String::as_str),
        Some("available")
    );
    assert_eq!(response.races.len(), 3);
    assert!(
        response
            .races
            .iter()
            .all(|race| race.schedule.end.is_none())
    );
    assert_eq!(
        serde_json::to_value(&response).unwrap(),
        serde_json::from_str::<serde_json::Value>(body).unwrap()
    );

    let (sdk, transport) = self::sdk(body);
    let facade = sdk
        .racing()
        .races(RacingOptions::default().with_base(BaseOptions::default().with_cat("available")))
        .await
        .unwrap();
    assert_eq!(facade.races.len(), 3);
    assert_eq!(
        transport.requests()[0].query.get("cat").map(String::as_str),
        Some("available")
    );

    let (sdk, transport) = self::sdk(r#"{"races":[]}"#);
    sdk.openapi()
        .get_racing_generic(
            GetRacingGenericParams {
                selections: Some(vec![RacingSelectionName::Variant1(
                    serde_json::from_value(serde_json::json!("races")).unwrap(),
                )]),
                cat: Some(GetRacingGenericCatParameter::Variant1(
                    RacingRacesCategoryEnum::Available,
                )),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(
        transport.requests()[0].query.get("cat").map(String::as_str),
        Some("available")
    );
}

#[tokio::test]
async fn attacklog_decodes_named_participants_and_stealthed_entries() {
    use torn_sdk::wrapper::generated::GetTornAttackLogParams;
    let body = include_str!("fixtures/torn_attacklog_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_torn_attack_log(
            GetTornAttackLogParams::new("deadbeef".to_string()),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/torn/attacklog");
    let log = &response.attacklog.log;
    let first = log[0].attacker.as_ref().unwrap();
    assert_eq!((first.id, first.name.as_str()), (1001, "PlayerA"));
    assert_eq!(first.item.as_ref().unwrap().name, "Fists");
    assert_eq!(log[0].defender.as_ref().unwrap().id, 1002);
    let stealthed = log.last().unwrap();
    assert!(stealthed.attacker.is_none());
    assert!(stealthed.defender.is_none());
    assert!(stealthed.attacker_item.is_none());
    // A `null` attacker_item and an absent one both decode to `None`; serialization omits it.
    assert_eq!(
        serde_json::to_value(&response).unwrap(),
        without_null_attacker_items(serde_json::from_str(body).unwrap())
    );
}

#[tokio::test]
async fn stockanalysis_reports_decode_restock_timestamps() {
    use torn_sdk::models::generated::openapi::{ReportReport2, ReportTypeEnum};
    use torn_sdk::wrapper::generated::GetMyFactionReportsParams;
    let body = include_str!("fixtures/faction_reports_stockanalysis_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_my_faction_reports(
            GetMyFactionReportsParams {
                cat: Some(ReportTypeEnum::Stockanalysis),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    let request = &transport.requests()[0];
    assert_eq!(request.path, "/faction/reports");
    assert_eq!(
        request.query.get("cat").map(String::as_str),
        Some("stockanalysis")
    );
    let ReportReport2::Variant9(analysis) = &response.reports[0].report else {
        panic!("expected a stock analysis report");
    };
    let items = &analysis.items;
    assert_eq!(items[0].restock_timestamp, Some(1_794_231_200));
    assert_eq!(items[0].item.stock, 0);
    assert_eq!(items[1].restock_timestamp, None);
    assert_eq!(items[1].item.stock, 412);
    assert_eq!(items[2].item.due, Some(1_794_233_000));
    assert_eq!(
        serde_json::to_value(&response).unwrap(),
        serde_json::from_str::<serde_json::Value>(body).unwrap()
    );
}

#[tokio::test]
async fn multi_id_paths_stay_comma_joined() {
    use torn_sdk::wrapper::generated::{
        GetForumThreadsParams, GetTornHonorsSpecificParams, GetTornItemStatsParams,
        GetTornItemsSpecificParams, GetTornMedalsSpecificParams,
    };
    // Torn 6.15.7 switched these path parameters to `style: simple`; ids stay literal commas
    // (never `%2C`). Responses are irrelevant here: the transport records the request first.
    let (sdk, transport) = sdk_with_bodies(&["{}"; 6]);
    let api = sdk.openapi();
    let options = ExecutionOptions::default;
    let _ = api
        .get_torn_items_specific(GetTornItemsSpecificParams::new(vec![1, 2]), options())
        .await;
    let _ = api
        .get_torn_medals_specific(GetTornMedalsSpecificParams::new(vec![3, 4]), options())
        .await;
    let _ = api
        .get_torn_honors_specific(GetTornHonorsSpecificParams::new(vec![5, 6]), options())
        .await;
    let _ = api
        .get_torn_item_details(GetTornItemDetailsParams::new(vec![7, 8]), options())
        .await;
    let _ = api
        .get_torn_item_stats(GetTornItemStatsParams::new(vec![9, 10]), options())
        .await;
    let _ = api
        .get_forum_threads(GetForumThreadsParams::new(vec![11, 12]), options())
        .await;
    let paths: Vec<_> = transport
        .requests()
        .into_iter()
        .map(|request| request.path)
        .collect();
    assert_eq!(
        paths,
        [
            "/torn/1,2/items",
            "/torn/3,4/medals",
            "/torn/5,6/honors",
            "/torn/7,8/itemdetails",
            "/torn/9,10/itemstats",
            "/forum/11,12/threads",
        ]
    );
}

#[tokio::test]
async fn user_log_nanostamp_cursor_survives_prev_link_paging() {
    use torn_sdk::pagination::PageOptions;
    use torn_sdk::wrapper::generated::GetMyLogsParams;
    let body = include_str!("fixtures/user_log_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_my_logs(
            GetMyLogsParams {
                limit: Some(3),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/user/log");
    assert_eq!(response.log.len(), 3);
    assert_eq!(
        response._metadata.nanostamp.as_deref(),
        Some("1794235873988461998")
    );

    let last_page = r#"{"log":[],"_metadata":{"links":{"prev":null,"next":null}}}"#;
    let (sdk, transport) = sdk_with_bodies(&[body, last_page]);
    let mut pager = sdk
        .openapi()
        .get_my_logs_pages(
            GetMyLogsParams {
                limit: Some(3),
                ..Default::default()
            },
            PageOptions::default().backwards(),
        )
        .unwrap();
    assert_eq!(pager.next_page().await.unwrap().unwrap().log.len(), 3);
    assert!(pager.next_page().await.unwrap().unwrap().log.is_empty());
    assert!(pager.next_page().await.is_none());
    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].path, "/user/log");
    assert_eq!(
        requests[1].query.get("nanostamp").map(String::as_str),
        Some("1794235873988461998")
    );
    assert_eq!(
        requests[1].query.get("limit").map(String::as_str),
        Some("3")
    );
    assert!(!requests[1].query.contains_key("to"));
    for request in &requests {
        assert!(!request.query.contains_key("key"));
        assert!(
            !request
                .query
                .values()
                .any(|value| value.contains("test-key"))
        );
    }
}

#[test]
fn spec_6_15_7_capabilities_document_changed_endpoints() {
    let capabilities: serde_json::Value =
        serde_json::from_str(include_str!("../spec/capabilities.json")).unwrap();
    let endpoint = |resource: &str, path: &str| {
        capabilities["resources"][resource]["endpoints"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["path"] == path)
            .unwrap()
            .clone()
    };
    let races = endpoint("racing", "/racing/races");
    assert!(
        races["description"]
            .as_str()
            .unwrap()
            .contains("The 'available' category")
    );
    assert!(
        races.to_string().contains("RacingRacesCategoryEnum")
            && !races.to_string().contains("RacingRaceTypeEnum")
    );
    let log = endpoint("user", "/user/log");
    assert!(log["description"].as_str().unwrap().contains("nanostamp"));
    assert_eq!(log["standalone_only"], true);
    let gym = endpoint("user", "/user/gym");
    assert!(
        gym["description"]
            .as_str()
            .unwrap()
            .contains("Requires minimal access key")
    );
    assert!(
        gym["response_field_paths"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("gym.unlocked_gyms[].available"))
    );
}

// Torn API 6.21.0 ---------------------------------------------------------------------------

fn capabilities_json() -> serde_json::Value {
    serde_json::from_str(include_str!("../spec/capabilities.json")).unwrap()
}

fn capability_endpoint(resource: &str, path: &str) -> serde_json::Value {
    capabilities_json()["resources"][resource]["endpoints"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["path"] == path)
        .unwrap_or_else(|| panic!("missing endpoint {path}"))
        .clone()
}

fn capability_selection(resource: &str, name: &str) -> serde_json::Value {
    capabilities_json()["resources"][resource]["selections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == name)
        .unwrap_or_else(|| panic!("missing selection {resource}.{name}"))
        .clone()
}

fn query<'a>(request: &'a torn_sdk::TransportRequest, name: &str) -> Option<&'a str> {
    request.query.get(name).map(String::as_str)
}

fn round_trips<T: serde::Serialize>(value: &T, body: &str) {
    assert_eq!(
        serde_json::to_value(value).unwrap(),
        serde_json::from_str::<serde_json::Value>(body).unwrap()
    );
}

#[tokio::test]
async fn torn_headlines_decode_null_targets_and_batch() {
    use torn_sdk::models::generated::openapi::{
        GetTornHeadlinesStriptagsParameter, TornHeadlineImportance,
    };
    use torn_sdk::wrapper::generated::GetTornHeadlinesParams;
    use torn_sdk::wrapper::options::BaseOptions;
    use torn_sdk::wrapper::torn::TornOptions;
    let body = include_str!("fixtures/torn_headlines_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_torn_headlines(
            GetTornHeadlinesParams {
                striptags: Some(GetTornHeadlinesStriptagsParameter::True),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    let request = &transport.requests()[0];
    assert_eq!(request.path, "/torn/headlines");
    assert_eq!(query(request, "striptags"), Some("true"));
    assert_eq!(response.headlines.len(), 3);
    assert_eq!(response.headlines[0].id, Some(51));
    assert_eq!(
        response.headlines[0].importance,
        TornHeadlineImportance::Normal
    );
    let urgent = &response.headlines[2];
    assert_eq!((urgent.id, urgent.link.as_deref()), (None, None));
    assert_eq!(urgent.importance, TornHeadlineImportance::Urgent);
    assert!(urgent.has_countdown);
    round_trips(&response, body);

    let (sdk, transport) = self::sdk(body);
    let facade = sdk
        .torn()
        .headlines(TornOptions::default().with_base(BaseOptions::default().with_striptags(false)))
        .await
        .unwrap();
    assert_eq!(facade, response);
    let request = &transport.requests()[0];
    assert_eq!(query(request, "selections"), Some("headlines"));
    assert_eq!(query(request, "striptags"), Some("false"));

    let (sdk, _) = self::sdk(body);
    let raw = sdk
        .torn()
        .headlines_raw(TornOptions::default())
        .await
        .unwrap();
    assert!(raw.get("headlines").unwrap()[2]["id"].is_null());

    let (sdk, transport) = self::sdk(r#"{"timestamp":1,"headlines":[]}"#);
    sdk.torn()
        .raw_selections(["headlines", "timestamp"], TornOptions::default())
        .await
        .unwrap();
    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].path, "/torn");
    assert_eq!(
        query(&requests[0], "selections"),
        Some("headlines,timestamp")
    );
}

#[tokio::test]
async fn faction_headlines_decode_and_route_to_the_dedicated_endpoint() {
    use torn_sdk::wrapper::faction::FactionOptions;
    use torn_sdk::wrapper::generated::GetMyFactionHeadlinesParams;
    let body = include_str!("fixtures/faction_headlines_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_my_faction_headlines(
            GetMyFactionHeadlinesParams::default(),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/faction/headlines");
    assert_eq!(response.headlines[1].id, None);
    round_trips(&response, body);

    let (sdk, transport) = self::sdk(body);
    let facade = sdk
        .faction()
        .headlines(FactionOptions::default())
        .await
        .unwrap();
    assert_eq!(facade, response);
    assert_eq!(
        query(&transport.requests()[0], "selections"),
        Some("headlines")
    );
}

#[tokio::test]
async fn faction_ochistory_details_follow_the_action() {
    use torn_sdk::models::generated::openapi::{
        FactionOcHistoryActionEnum as Action, FactionOcHistoryEntryDetails as Details,
        FactionOcHistoryPayoutDestinationEnum, FactionOcHistoryPayoutTypeEnum,
        FactionOcHistoryResponse, TornOrganizedCrimePositionId,
    };
    use torn_sdk::wrapper::faction::FactionOptions;
    use torn_sdk::wrapper::generated::GetMyFactionOrganizedCrimeHistoryParams;
    let body = include_str!("fixtures/faction_ochistory_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_my_faction_organized_crime_history(
            GetMyFactionOrganizedCrimeHistoryParams::new(123_456),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/faction/123456/ochistory");
    let history = &response.ochistory;
    assert_eq!(history.crime_id, 123_456);
    assert_eq!(history.history.len(), 11);
    for entry in &history.history {
        let details = entry.details.as_ref();
        let expected = match &entry.action {
            Action::PayoutReceived => matches!(
                details,
                Some(Details::Variant1(d)) if d.role.label == "Muscle"
                    && d.crime_id == Some(123_456)
                    && d.destination == Some(FactionOcHistoryPayoutDestinationEnum::Wallet)
            ),
            Action::Payout => matches!(
                details,
                Some(Details::Variant2(d)) if d.r#type == FactionOcHistoryPayoutTypeEnum::Item
                    && d.money.is_none()
                    && d.destination.is_none()
                    && d.participants == [2001, 2002]
            ),
            Action::ItemUsed | Action::ItemLost => {
                matches!(details, Some(Details::Variant3(d)) if d.item_id == 568)
            }
            Action::RoleChanged => matches!(
                details,
                Some(Details::Variant4(d)) if d.old_role.label == "Picklock" && d.new_role.id == Some(TornOrganizedCrimePositionId::P1)
            ),
            Action::Jailed | Action::Hospitalized => matches!(
                details,
                Some(Details::Variant5(d)) if d.reason.is_none() && d.duration == 3600
            ),
            Action::Joined | Action::Left | Action::Kicked => {
                matches!(details, Some(Details::Variant6(_)))
            }
            Action::Spawned => matches!(details, Some(Details::Variant7(d)) if d.scope == 4),
            Action::Injured => matches!(details, Some(Details::Variant8(d)) if d.life_lost == 250),
            Action::Completed | Action::Failed | Action::Expired => details.is_none(),
            Action::Unknown(raw) => raw == "SomeFutureAction" && details.is_none(),
        };
        assert!(
            expected,
            "unexpected details for {:?}: {details:?}",
            entry.action
        );
    }
    assert!(matches!(
        &history.history[8].details,
        Some(Details::Variant6(d)) if d.role.id.is_none() && d.role.label == "Unassigned"
    ));
    round_trips(&response, body);

    // An unknown details shape (a future action) is kept instead of failing the response.
    let mut future: serde_json::Value = serde_json::from_str(body).unwrap();
    future["ochistory"]["history"][10]["details"] = serde_json::json!({"new_field": [1, 2]});
    let decoded: FactionOcHistoryResponse = serde_json::from_value(future.clone()).unwrap();
    let unknown = decoded.ochistory.history[10].details.as_ref().unwrap();
    assert_eq!(
        unknown,
        &Details::Unknown(serde_json::json!({"new_field": [1, 2]}))
    );
    assert!(!unknown.is_known());
    assert_eq!(serde_json::to_value(&decoded).unwrap(), future);
    assert!(
        torn_sdk::decode::decode_strict::<FactionOcHistoryResponse>(&future).is_err(),
        "strict decoding reports unknown union shapes"
    );

    let (sdk, transport) = self::sdk(body);
    let facade = sdk
        .faction()
        .ochistory(FactionOptions::default().with_crime_id("123456"))
        .await
        .unwrap();
    assert_eq!(facade, response);
    // A single selection with an id goes through the generic route (like `faction.crime`).
    let request = &transport.requests()[0];
    assert_eq!(query(request, "selections"), Some("ochistory"));
    assert_eq!(query(request, "id"), Some("123456"));

    let (sdk, transport) = self::sdk(body);
    let error = sdk
        .faction()
        .ochistory(FactionOptions::default())
        .await
        .unwrap_err();
    assert!(error.to_string().contains("crimeId"), "{error}");
    assert!(transport.requests().is_empty());
}

#[tokio::test]
async fn market_history_endpoints_decode_null_points_and_page() {
    use torn_sdk::models::generated::openapi::GetMarketItemHistorySortParameter;
    use torn_sdk::pagination::PageOptions;
    use torn_sdk::wrapper::generated::{GetMarketItemHistoryParams, GetMarketPointsHistoryParams};
    use torn_sdk::wrapper::market::MarketOptions;
    use torn_sdk::wrapper::options::BaseOptions;
    let body = include_str!("fixtures/market_itemhistory_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_market_item_history(
            GetMarketItemHistoryParams {
                limit: Some(3),
                sort: Some(GetMarketItemHistorySortParameter::DESC),
                ..GetMarketItemHistoryParams::new(206)
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    let request = &transport.requests()[0];
    assert_eq!(request.path, "/market/206/itemhistory");
    assert_eq!(query(request, "limit"), Some("3"));
    assert_eq!(query(request, "sort"), Some("DESC"));
    assert_eq!(response.itemhistory.len(), 4);
    assert_eq!(response.itemhistory[0].price, Some(832_389));
    assert_eq!(response.itemhistory[3].price, None);
    assert_eq!(response.itemhistory[3].circulation, Some(9_450_000));
    round_trips(&response, body);

    let (sdk, transport) = self::sdk(body);
    let facade = sdk
        .market()
        .itemhistory(
            MarketOptions::default().with_base(BaseOptions::default().with_id("206").with_limit(3)),
        )
        .await
        .unwrap();
    assert_eq!(facade, response);
    let request = &transport.requests()[0];
    assert_eq!(query(request, "selections"), Some("itemhistory"));
    assert_eq!(query(request, "id"), Some("206"));
    assert_eq!(query(request, "limit"), Some("3"));
    let (sdk, transport) = self::sdk(body);
    assert!(
        sdk.market()
            .itemhistory(MarketOptions::default())
            .await
            .is_err()
    );
    assert!(transport.requests().is_empty());

    // Backwards paging follows the `prev` link; the key never travels in the URL.
    let last = r#"{"itemhistory":[],"_metadata":{"links":{"prev":null,"next":null}}}"#;
    let (sdk, transport) = sdk_with_bodies(&[body, last]);
    let mut pager = sdk
        .openapi()
        .get_market_item_history_pages(
            GetMarketItemHistoryParams {
                limit: Some(3),
                ..GetMarketItemHistoryParams::new(206)
            },
            PageOptions::default().backwards(),
        )
        .unwrap();
    assert_eq!(
        pager.next_page().await.unwrap().unwrap().itemhistory.len(),
        4
    );
    assert!(
        pager
            .next_page()
            .await
            .unwrap()
            .unwrap()
            .itemhistory
            .is_empty()
    );
    assert!(pager.next_page().await.is_none());
    let requests = transport.requests();
    assert_eq!(requests[1].path, "/market/206/itemhistory");
    assert_eq!(query(&requests[1], "to"), Some("1795391999"));
    assert_eq!(query(&requests[1], "sort"), Some("desc"));
    assert!(requests.iter().all(|r| !r.query.contains_key("key")));

    let body = include_str!("fixtures/market_pointshistory_v2.json");
    let (sdk, transport) = self::sdk(body);
    let points = sdk
        .openapi()
        .get_market_points_history(
            GetMarketPointsHistoryParams::default(),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/market/pointshistory");
    assert!(!points.pointshistory.is_empty());
    round_trips(&points, body);
    let (sdk, transport) = self::sdk(body);
    let facade = sdk
        .market()
        .pointshistory(MarketOptions::default())
        .await
        .unwrap();
    assert_eq!(facade, points);
    assert_eq!(
        query(&transport.requests()[0], "selections"),
        Some("pointshistory")
    );
}

#[tokio::test]
async fn market_auctionhouse_ongoing_category_exposes_cache_fields() {
    use torn_sdk::models::generated::openapi::{AuctionHouseResponse, MarketAuctionHouseCategory};
    use torn_sdk::wrapper::generated::GetMarketAuctionHouseParams;
    use torn_sdk::wrapper::market::MarketOptions;
    use torn_sdk::wrapper::options::BaseOptions;
    let body = include_str!("fixtures/market_auctionhouse_ongoing_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_market_auction_house(
            GetMarketAuctionHouseParams {
                cat: Some(MarketAuctionHouseCategory::Ongoing),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    let request = &transport.requests()[0];
    assert_eq!(request.path, "/market/auctionhouse");
    assert_eq!(query(request, "cat"), Some("ongoing"));
    assert_eq!(response.auctionhouse_timestamp, Some(1_795_651_880));
    assert_eq!(response.auctionhouse_delay, Some(900));
    assert_eq!(response.auctionhouse.len(), 2);
    round_trips(&response, body);

    let (sdk, transport) = self::sdk(body);
    let facade = sdk
        .market()
        .auctionhouse(
            MarketOptions::default().with_base(BaseOptions::default().with_cat("ongoing")),
        )
        .await
        .unwrap();
    assert_eq!(facade.auctionhouse_timestamp, Some(1_795_651_880));
    assert_eq!(facade.auctionhouse_delay, Some(900));
    assert_eq!(query(&transport.requests()[0], "cat"), Some("ongoing"));

    let complete = r#"{"auctionhouse":[],"_metadata":{"links":{"prev":null,"next":null}}}"#;
    let decoded: AuctionHouseResponse = serde_json::from_str(complete).unwrap();
    assert_eq!(
        (decoded.auctionhouse_timestamp, decoded.auctionhouse_delay),
        (None, None)
    );
}

#[tokio::test]
async fn user_auctionhouse_decodes_weapon_listings() {
    use torn_sdk::models::generated::openapi::{
        UserAuctionHouseCategory, UserAuctionHouseListingItem,
    };
    use torn_sdk::wrapper::generated::GetMyAuctionHouseListingsParams;
    use torn_sdk::wrapper::options::BaseOptions;
    use torn_sdk::wrapper::user::UserOptions;
    let body = include_str!("fixtures/user_auctionhouse_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_my_auction_house_listings(
            GetMyAuctionHouseListingsParams {
                cat: Some(UserAuctionHouseCategory::All),
                limit: Some(3),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    let request = &transport.requests()[0];
    assert_eq!(request.path, "/user/auctionhouse");
    assert_eq!(query(request, "cat"), Some("all"));
    assert_eq!(response.auctionhouse.len(), 3);
    let listing = &response.auctionhouse[0];
    assert_eq!(listing.buyer.id, 1001);
    let UserAuctionHouseListingItem::Variant1(item) = &listing.item else {
        panic!(
            "weapon listing must decode as TornItemDetails: {:?}",
            listing.item
        );
    };
    assert_eq!(item.name, "Swiss Army Knife");
    // `quality` is a float, so `129` re-serializes as `129.0`: compare decoded values instead.
    let again: torn_sdk::models::generated::openapi::UserAuctionHouseResponse =
        serde_json::from_value(serde_json::to_value(&response).unwrap()).unwrap();
    assert_eq!(again, response);

    let (sdk, transport) = self::sdk(body);
    let facade = sdk
        .user()
        .auctionhouse(UserOptions::default().with_base(BaseOptions::default().with_cat("complete")))
        .await
        .unwrap();
    assert_eq!(facade, response);
    let request = &transport.requests()[0];
    assert_eq!(query(request, "selections"), Some("auctionhouse"));
    assert_eq!(query(request, "cat"), Some("complete"));
}

#[tokio::test]
async fn user_bazaar_decodes_uid_prices_and_empty_bazaars() {
    use torn_sdk::models::generated::openapi::UserItemsCategory;
    use torn_sdk::wrapper::generated::GetMyBazaarParams;
    use torn_sdk::wrapper::user::UserOptions;
    let body = include_str!("fixtures/user_bazaar_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_my_bazaar(
            GetMyBazaarParams {
                cat: Some(UserItemsCategory::Melee),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    let request = &transport.requests()[0];
    assert_eq!(request.path, "/user/bazaar");
    assert_eq!(query(request, "cat"), Some("Melee"));
    let bazaar = &response.bazaar;
    assert!(bazaar.exists && bazaar.is_open);
    let xanax = &bazaar.items[0];
    assert_eq!(xanax.price, Some(830_000));
    assert!(xanax.item_details.is_none() && xanax.uids.is_empty());
    let knife = &bazaar.items[1];
    assert_eq!(knife.price, None);
    assert_eq!(
        knife
            .uids
            .iter()
            .map(|u| (u.uid, u.price))
            .collect::<Vec<_>>(),
        [(10_000_000_001, 950_000), (10_000_000_002, 960_000)]
    );
    let details = knife.item_details.as_ref().unwrap();
    assert_eq!(details.stats.as_ref().unwrap().armor, None);
    assert_eq!(details.rarity, None);
    round_trips(&response, body);

    let empty = include_str!("fixtures/user_bazaar_empty_v2.json");
    let (sdk, transport) = self::sdk(empty);
    let facade = sdk.user().bazaar(UserOptions::default()).await.unwrap();
    assert!(facade.bazaar.items.is_empty());
    round_trips(&facade, empty);
    let request = &transport.requests()[0];
    assert_eq!(request.path, "/user");
    assert_eq!(query(request, "selections"), Some("bazaar"));
}

#[tokio::test]
async fn user_display_pages_by_offset_and_streams_nested_items() {
    use futures_util::StreamExt;
    use std::collections::BTreeMap;
    use torn_sdk::models::generated::openapi::{UserArmouryItemDetailsRarity, UserItemsCategory};
    use torn_sdk::pagination::PageOptions;
    use torn_sdk::wrapper::generated::{GetMyDisplayCaseParams, GetUserDisplayCaseParams};
    use torn_sdk::wrapper::options::BaseOptions;
    use torn_sdk::wrapper::user::UserOptions;
    let body = include_str!("fixtures/user_display_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_my_display_case(
            GetMyDisplayCaseParams {
                cat: Some(UserItemsCategory::Melee),
                offset: Some(3),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    let request = &transport.requests()[0];
    assert_eq!(request.path, "/user/display");
    assert_eq!(query(request, "cat"), Some("Melee"));
    assert_eq!(query(request, "offset"), Some("3"));
    let knife = &response.display.items[2];
    assert_eq!(knife.uids, [10_000_000_000]);
    let details = knife.item_details.as_ref().unwrap();
    assert_eq!(details.stats.as_ref().unwrap().armor, None);
    assert_eq!(details.rarity, Some(UserArmouryItemDetailsRarity::Yellow));
    assert!(response.display.items[0].item_details.is_none());
    round_trips(&response, body);

    let (sdk, transport) = self::sdk(body);
    sdk.openapi()
        .get_user_display_case(
            GetUserDisplayCaseParams::new(UserDiscordPathId::Variant1(1)),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/user/1/display");

    let (sdk, transport) = self::sdk(body);
    let facade = sdk
        .user()
        .display(
            UserOptions::default()
                .with_base(BaseOptions::default().with_cat("Melee").with_offset(3)),
        )
        .await
        .unwrap();
    assert_eq!(facade, response);
    let request = &transport.requests()[0];
    assert_eq!(query(request, "selections"), Some("display"));
    assert_eq!(query(request, "offset"), Some("3"));

    // The `next` link carries the offset; the key never travels in the URL.
    let last = r#"{"display":{"items":[]},"_metadata":{"links":{"prev":null,"next":null}}}"#;
    let (sdk, transport) = sdk_with_bodies(&[body, last]);
    let mut pager = sdk
        .openapi()
        .get_my_display_case_pages(
            GetMyDisplayCaseParams {
                limit: Some(3),
                ..Default::default()
            },
            PageOptions::default(),
        )
        .unwrap();
    assert_eq!(
        pager
            .next_page()
            .await
            .unwrap()
            .unwrap()
            .display
            .items
            .len(),
        3
    );
    assert!(
        pager
            .next_page()
            .await
            .unwrap()
            .unwrap()
            .display
            .items
            .is_empty()
    );
    assert!(pager.next_page().await.is_none());
    let requests = transport.requests();
    assert_eq!(requests[1].path, "/user/display");
    assert_eq!(query(&requests[1], "offset"), Some("3"));
    assert_eq!(query(&requests[1], "cat"), Some("All"));
    assert!(requests.iter().all(|r| !r.query.contains_key("key")));

    // Item streams descend into `display.items`.
    let (sdk, _) = sdk_with_bodies(&[body, last]);
    let names = sdk
        .client()
        .paginate("/user/display", BTreeMap::new(), PageOptions::default())
        .items()
        .map(|item| item.unwrap()["name"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(names.len(), 3);
    assert_eq!(names[2], "Diamond Bladed Knife");
}

#[tokio::test]
async fn criminal_record_versions_are_told_apart() {
    use torn_sdk::models::generated::openapi::UserCriminalRecordResponseCriminalrecord as Record;
    use torn_sdk::wrapper::generated::{GetMyCriminalRecordParams, GetUserCriminalRecordParams};
    use torn_sdk::wrapper::user::UserOptions;
    let v2 = include_str!("fixtures/user_criminalrecord_v2.json");
    let (sdk, transport) = sdk(v2);
    let response = sdk
        .openapi()
        .get_my_criminal_record(
            GetMyCriminalRecordParams::default(),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/user/criminalrecord");
    let Record::Variant1(record) = &response.criminalrecord else {
        panic!("v2 record expected: {:?}", response.criminalrecord);
    };
    assert_eq!((record.counterfeiting, record.total), (2121, 3797));
    round_trips(&response, v2);

    let v1 = include_str!("fixtures/user_criminalrecord_v1_record.json");
    let (sdk, transport) = self::sdk(v1);
    let response = sdk
        .openapi()
        .get_user_criminal_record(
            GetUserCriminalRecordParams::new(UserDiscordPathId::Variant1(1)),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/user/1/criminalrecord");
    let Record::Variant2(record) = &response.criminalrecord else {
        panic!("v1 record expected: {:?}", response.criminalrecord);
    };
    assert_eq!((record.sell_illegal_goods, record.total), (12, 434));
    round_trips(&response, v1);

    let (sdk, transport) = self::sdk(v1);
    let facade = sdk
        .user()
        .criminalrecord(UserOptions::default().with_id("1"))
        .await
        .unwrap();
    assert_eq!(facade, response);
    let request = &transport.requests()[0];
    assert_eq!(query(request, "selections"), Some("criminalrecord"));
    assert_eq!(query(request, "id"), Some("1"));
}

#[tokio::test]
async fn honors_and_medals_categories_return_the_detailed_shape() {
    use torn_sdk::models::generated::openapi::{
        GetMyHonorsResponse, GetMyMedalsResponse, UserHonorsCategory, UserMedalsCategory,
    };
    use torn_sdk::wrapper::generated::{GetMyHonorsParams, GetMyMedalsParams};
    use torn_sdk::wrapper::options::BaseOptions;
    use torn_sdk::wrapper::user::UserOptions;
    let basic = include_str!("fixtures/user_honors_basic_v2.json");
    let (sdk, transport) = sdk(basic);
    let response = sdk
        .openapi()
        .get_my_honors(GetMyHonorsParams::default(), ExecutionOptions::default())
        .await
        .unwrap();
    assert!(!transport.requests()[0].query.contains_key("cat"));
    assert!(matches!(&response, GetMyHonorsResponse::Variant2(r) if r.honors.len() == 3));
    round_trips(&response, basic);
    let (sdk, _) = self::sdk(basic);
    let facade = sdk.user().honors(UserOptions::default()).await.unwrap();
    assert_eq!(facade.honors.len(), 3);

    let detailed = include_str!("fixtures/user_honors_detailed_v2.json");
    let (sdk, transport) = self::sdk(detailed);
    let response = sdk
        .openapi()
        .get_my_honors(
            GetMyHonorsParams {
                cat: Some(UserHonorsCategory::Crimes),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(query(&transport.requests()[0], "cat"), Some("crimes"));
    let GetMyHonorsResponse::Variant1(honors) = &response else {
        panic!("detailed honors expected: {response:?}");
    };
    let locked = &honors.honors[0];
    assert!(!locked.is_unlocked && locked.is_tracked);
    assert_eq!(locked.timestamp, None);
    assert_eq!(
        locked.progress.as_ref().map(|p| (p.current, p.target)),
        Some((5, 8))
    );
    let unlocked = &honors.honors[2];
    assert_eq!(unlocked.timestamp, Some(1_764_862_259));
    assert!(unlocked.progress.is_none());
    round_trips(&response, detailed);

    // `cat=latest` returns only unlocked honors (non-null timestamps), which the basic shape
    // would also accept by ignoring fields: the detailed variant must be tried first.
    let latest = serde_json::json!({"honors": [{"id": 1, "name": "n", "description": "d",
        "is_unlocked": true, "is_tracked": false, "timestamp": 1, "progress": null}]});
    assert!(matches!(
        serde_json::from_value::<GetMyHonorsResponse>(latest).unwrap(),
        GetMyHonorsResponse::Variant1(_)
    ));

    let (sdk, transport) = self::sdk(detailed);
    let facade = sdk
        .user()
        .honors_detailed(UserHonorsCategory::Crimes, UserOptions::default())
        .await
        .unwrap();
    assert_eq!(&facade, honors);
    let request = &transport.requests()[0];
    assert_eq!(query(request, "selections"), Some("honors"));
    assert_eq!(query(request, "cat"), Some("crimes"));

    let medals = include_str!("fixtures/user_medals_detailed_v2.json");
    let (sdk, transport) = self::sdk(medals);
    let response = sdk
        .openapi()
        .get_my_medals(
            GetMyMedalsParams {
                cat: Some(UserMedalsCategory::Latest),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(query(&transport.requests()[0], "cat"), Some("latest"));
    let GetMyMedalsResponse::Variant1(detailed_medals) = &response else {
        panic!("detailed medals expected: {response:?}");
    };
    assert_eq!(
        detailed_medals.medals[0]
            .progress
            .as_ref()
            .map(|p| p.target),
        Some(90)
    );
    assert_eq!(detailed_medals.medals[2].timestamp, Some(1_741_305_512));
    round_trips(&response, medals);
    let (sdk, transport) = self::sdk(medals);
    let facade = sdk
        .user()
        .medals_detailed(UserMedalsCategory::Level, UserOptions::default())
        .await
        .unwrap();
    assert_eq!(&facade, detailed_medals);
    assert_eq!(query(&transport.requests()[0], "cat"), Some("level"));

    // `all` returns the basic shape, and a category on the basic helpers the detailed one.
    let (sdk, transport) = self::sdk(basic);
    assert!(
        sdk.user()
            .honors_detailed(UserHonorsCategory::All, UserOptions::default())
            .await
            .is_err()
    );
    let error = sdk
        .user()
        .medals(UserOptions::default().with_base(BaseOptions::default().with_cat("latest")))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("medals_detailed"), "{error}");
    assert!(transport.requests().is_empty());
}

#[tokio::test]
async fn key_info_reports_sensitive_data_and_legacy_permissions() {
    use torn_sdk::models::generated::openapi::KeyInfoResponse;
    use torn_sdk::wrapper::generated::GetKeyInfoParams;
    let body = include_str!("fixtures/key_info_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_key_info(GetKeyInfoParams::default(), ExecutionOptions::default())
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/key/info");
    let expected: serde_json::Value = serde_json::from_str(body).unwrap();
    let access = &response.info.access;
    assert_eq!(
        Some(access.sensitive_data),
        expected["info"]["access"]["sensitive_data"].as_bool()
    );
    assert_eq!(
        Some(access.legacy_permissions),
        expected["info"]["access"]["legacy_permissions"].as_bool()
    );
    round_trips(&response, body);
    let mut missing = expected;
    missing["info"]["access"]
        .as_object_mut()
        .unwrap()
        .remove("sensitive_data");
    assert!(serde_json::from_value::<KeyInfoResponse>(missing).is_err());
}

#[tokio::test]
async fn ranked_war_templates_decode_named_and_null_modes() {
    use torn_sdk::models::generated::openapi::{
        FactionRankedWarMode, FactionRankedWarModeVariant1, FactionRankedWarResponse,
        FactionRankedWarRule, FactionRankedWarRuleVariant1,
    };
    use torn_sdk::wrapper::generated::GetMyFactionRankedWarsHistoryParams;
    let body = include_str!("fixtures/faction_rankedwars_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_my_faction_ranked_wars_history(
            GetMyFactionRankedWarsHistoryParams::default(),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/faction/rankedwars");
    let named = &response.rankedwars[0].template;
    assert_eq!(
        named.mode,
        Some(FactionRankedWarMode::Variant1(
            FactionRankedWarModeVariant1::TugOfWar
        ))
    );
    assert_eq!(
        named.rules,
        [FactionRankedWarRule::Variant1(
            FactionRankedWarRuleVariant1::DayWar
        )]
    );
    let plain = &response.rankedwars[1].template;
    assert!(plain.mode.is_none() && plain.rules.is_empty());
    round_trips(&response, body);

    // Unknown rules stay strings; `template` itself is required.
    let rule: FactionRankedWarRule = serde_json::from_value(serde_json::json!("Bulk Up")).unwrap();
    assert_eq!(rule, FactionRankedWarRule::Variant2("Bulk Up".into()));
    let mut missing: serde_json::Value = serde_json::from_str(body).unwrap();
    missing["rankedwars"][0]
        .as_object_mut()
        .unwrap()
        .remove("template");
    assert!(serde_json::from_value::<FactionRankedWarResponse>(missing).is_err());
}

#[test]
fn spec_6_21_access_levels_and_capabilities() {
    use torn_sdk::access::{AccessLevel, operation};
    for (operation_id, level) in [
        ("getMyRevives", AccessLevel::Minimal),
        ("getMyRevivesSimplified", AccessLevel::Minimal),
        ("getMyFactionRevives", AccessLevel::Minimal),
        ("getMyFactionRevivesSimplified", AccessLevel::Minimal),
        ("getTornHeadlines", AccessLevel::Public),
        ("getMyFactionHeadlines", AccessLevel::Minimal),
        ("getMyFactionOrganizedCrimeHistory", AccessLevel::Limited),
        ("getMarketPointsHistory", AccessLevel::Public),
        ("getMarketItemHistory", AccessLevel::Public),
        ("getMyAuctionHouseListings", AccessLevel::Limited),
        ("getMyBazaar", AccessLevel::Limited),
        ("getMyDisplayCase", AccessLevel::Public),
        ("getUserDisplayCase", AccessLevel::Public),
        ("getMyCriminalRecord", AccessLevel::Public),
        ("getUserCriminalRecord", AccessLevel::Public),
    ] {
        let info = operation(operation_id).unwrap_or_else(|| panic!("{operation_id}"));
        assert_eq!(info.access, level, "{operation_id}");
    }
    for (resource, path, operation_id, access) in [
        (
            "torn",
            "/torn/headlines",
            "getTornHeadlines",
            "requires public",
        ),
        (
            "faction",
            "/faction/headlines",
            "getMyFactionHeadlines",
            "requires minimal",
        ),
        (
            "faction",
            "/faction/{crimeId}/ochistory",
            "getMyFactionOrganizedCrimeHistory",
            "requires limited",
        ),
        (
            "market",
            "/market/pointshistory",
            "getMarketPointsHistory",
            "requires public",
        ),
        (
            "market",
            "/market/{id}/itemhistory",
            "getMarketItemHistory",
            "requires public",
        ),
        (
            "user",
            "/user/auctionhouse",
            "getMyAuctionHouseListings",
            "requires limited",
        ),
        ("user", "/user/bazaar", "getMyBazaar", "requires limited"),
        (
            "user",
            "/user/display",
            "getMyDisplayCase",
            "requires public",
        ),
        (
            "user",
            "/user/criminalrecord",
            "getMyCriminalRecord",
            "requires public",
        ),
    ] {
        let endpoint = capability_endpoint(resource, path);
        assert_eq!(endpoint["operation_id"], operation_id);
        let description = endpoint["description"].as_str().unwrap();
        assert!(
            description.to_lowercase().contains(access),
            "{path}: {description}"
        );
        assert!(endpoint["stability"].is_string(), "{path}");
    }
    for (resource, name, endpoints) in [
        ("torn", "headlines", vec!["/torn/headlines"]),
        ("faction", "headlines", vec!["/faction/headlines"]),
        ("faction", "ochistory", vec!["/faction/{crimeId}/ochistory"]),
        ("market", "pointshistory", vec!["/market/pointshistory"]),
        ("market", "itemhistory", vec!["/market/{id}/itemhistory"]),
        ("user", "auctionhouse", vec!["/user/auctionhouse"]),
        ("user", "bazaar", vec!["/user/bazaar"]),
        (
            "user",
            "display",
            vec!["/user/display", "/user/{id}/display"],
        ),
        (
            "user",
            "criminalrecord",
            vec!["/user/criminalrecord", "/user/{id}/criminalrecord"],
        ),
    ] {
        let selection = capability_selection(resource, name);
        let key = format!("{resource}.{name}");
        assert_eq!(selection["in_selection_enum"], true, "{key}");
        assert_eq!(selection["can_use_generic_endpoint"], true, "{key}");
        assert_eq!(selection["standalone_only"], false, "{key}");
        assert_eq!(selection["fallback_to_v1"], false, "{key}");
        assert_eq!(
            selection["endpoints"],
            serde_json::json!(endpoints),
            "{key}"
        );
    }
    // Renamed selections stay routable aliases; factionbalance is gone upstream.
    for (resource, alias, endpoint) in [
        ("user", "itemmod", "/user/itemmods"),
        ("faction", "dirtbombs", "/faction/dirtybombs"),
    ] {
        let selection = capability_selection(resource, alias);
        assert_eq!(selection["endpoints"], serde_json::json!([endpoint]));
        assert_eq!(selection["in_selection_enum"], false);
        assert_eq!(selection["can_use_generic_endpoint"], false);
    }
    assert!(
        !capabilities_json()["resources"]["user"]["selections"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["name"] == "factionbalance")
    );
    let honors = capability_endpoint("user", "/user/honors");
    assert!(honors.to_string().contains("UserHonorsDetailedResponse"));
}

#[tokio::test]
async fn torn_rankedwartemplates_decode_and_batch() {
    // Spec 6.22.0 added GET /torn/rankedwartemplates (public). The fixture was recorded live from GET /v2/torn/rankedwartemplates on 2026-12-04 (public data);
    // `description` is nullable.
    use torn_sdk::access::{AccessLevel, operation};
    use torn_sdk::decode::{DecodeMode, decode_with_mode};
    use torn_sdk::models::generated::openapi::TornRankedWarTemplatesResponse;
    use torn_sdk::wrapper::generated::GetTornRankedWarTemplatesParams;
    use torn_sdk::wrapper::torn::TornOptions;
    let body = include_str!("fixtures/torn_rankedwartemplates_v2.json");
    let (sdk, transport) = sdk(body);
    let response = sdk
        .openapi()
        .get_torn_ranked_war_templates(
            GetTornRankedWarTemplatesParams::default(),
            ExecutionOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(transport.requests()[0].path, "/torn/rankedwartemplates");
    let templates = &response.rankedwartemplates;
    assert_eq!(templates.modes.len(), 1);
    assert_eq!(templates.modes[0].description, None);
    assert_eq!(templates.rules[0].name, "50% Reduced score requirement");
    assert!(templates.rules[1].description.is_some());
    round_trips(&response, body);
    let json: serde_json::Value = serde_json::from_str(body).unwrap();
    decode_with_mode::<TornRankedWarTemplatesResponse>(&json, DecodeMode::Strict).unwrap();
    let op = operation("getTornRankedWarTemplates").unwrap();
    assert_eq!(op.access, AccessLevel::Public);
    assert!(!op.paginated);

    let (sdk, transport) = self::sdk(body);
    let facade = sdk
        .torn()
        .rankedwartemplates(TornOptions::default())
        .await
        .unwrap();
    assert_eq!(facade, response);
    let request = &transport.requests()[0];
    assert_eq!(request.path, "/torn");
    assert_eq!(query(request, "selections"), Some("rankedwartemplates"));
}

#[tokio::test]
async fn torn_itemstats_facade_and_operation_decode_the_live_wire_name() {
    // `wire_name`: Torn sends TornItemStatsResponse.itemdetails as `itemstats`.
    use torn_sdk::decode::DecodeMode;
    use torn_sdk::wrapper::generated::GetTornItemStatsParams;
    use torn_sdk::wrapper::torn::TornOptions;
    let body = r#"{"itemstats":[{"id":247,"uid":123456,"name":"Katana","type":"Weapon","sub_type":"Slashing","stats":[{"id":1,"title":"Damage","value":60}]}]}"#;
    for mode in [DecodeMode::Tolerant, DecodeMode::Strict] {
        let transport = MockTransport::with_responses(vec![
            Ok(TransportResponse::new(200, body)),
            Ok(TransportResponse::new(200, body)),
        ]);
        let executor = RequestExecutor::new(
            transport.clone(),
            vec!["test-key".into()],
            ExecutorConfig {
                decode_mode: mode,
                ..ExecutorConfig::default()
            },
        )
        .unwrap();
        let sdk = TornSdk::new(TornClient::new(RequestPlanner::embedded(), executor));
        let response = sdk
            .openapi()
            .get_torn_item_stats(
                GetTornItemStatsParams::new(vec![123456]),
                ExecutionOptions::default(),
            )
            .await
            .unwrap_or_else(|error| panic!("{mode:?}: {error}"));
        assert_eq!(response.itemstats()[0].name, "Katana");
        assert_eq!(transport.requests()[0].path, "/torn/123456/itemstats");
        let facade = sdk
            .torn()
            .itemstats(TornOptions::default().with_ids("123456"))
            .await
            .unwrap_or_else(|error| panic!("{mode:?}: {error}"));
        assert_eq!(facade, response);
        round_trips(&response, body);
    }
}
