mod support;

use std::path::PathBuf;
use std::time::Duration;

use support::MockTransport;
use torn_sdk::{
    BaseOptions, CapabilitiesDocument, ExecutorConfig, FactionOptions, MarketOptions,
    RateLimitConfig, RequestExecutor, RequestPlanner, TornClient, TornOptions, TornSdk,
    TransportError, TransportResponse, UserOptions,
};

fn test_config() -> ExecutorConfig {
    ExecutorConfig {
        base_url_v2: "https://api.torn.com/v2".to_string(),
        base_url_v1: "https://api.torn.com".to_string(),
        timeout: Duration::from_secs(5),
        user_agent: "user-typed-contract-test".to_string(),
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

// These fixtures follow the pinned live schemas, including the newly migrated v2 shapes.
#[tokio::test]
async fn live_torn_facades_decode_current_shapes() {
    let (sdk, transport) = make_sdk_with_responses(vec![
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"bank":[{"days":1,"rate":1}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"cards":[{"name":"example","short_name":"example","class":"example"}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"cityshops":[{"id":1,"name":"example","items":[{"id":1,"name":"example","price":1,"stock":{"current":1,"default":1}}]}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"companies":[{"id":1,"name":"example","cost":1,"employees":1,"positions":[{"id":1,"name":"example","description":"example","ability":"example","working_stats":{"required":{"intelligence":1,"manual_labor":1,"endurance":1},"daily_gains":{"intelligence":1,"manual_labor":1,"endurance":1}}}],"specials":[{"id":1,"name":"example","effect":"example","cost":1,"rating":1}],"stock":[{"id":1,"name":"example","cost":1,"rrp":1}]}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"gyms":[{"id":1,"name":"example","class":"Basic","energy_cost":1,"cost":1,"modifiers":{"strength":1,"speed":1,"defense":1,"dexterity":1},"note":"example"}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"itemdetails":[{"uid":1,"stats":{"damage":1,"accuracy":1,"armor":1,"quality":1},"bonuses":[{"id":1,"title":"example","description":"example","value":1}],"rarity":"yellow","id":1,"name":"example","type":"Alcohol","sub_type":"Heavy artillery"}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"itemdetails":[{"id":1,"uid":1,"name":"Damage","type":"Alcohol","sub_type":"Heavy artillery","stats":[{"id":1,"title":"example","value":1}]}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"pokertables":[{"id":1,"name":"example","blinds":{"big":1,"small":1},"players":{"current":1,"maximum":1},"speed":1}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"rockpaperscissors":[{"type":"rock","count":1}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"searchforcash":[{"id":1,"title":"example","percentage":1}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"shoplifting":[{"id":1,"status":[{"title":"One camera","disabled":false}]}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"stats":{"users":{"total":1,"male":1,"female":1,"enby":1,"married":1},"items":{"found_in_city":1,"found_in_dump":1,"trashed":1,"total":1},"trading":{"sold_on_market":1,"sold_in_bazaar":1,"sold_points":1,"bazaar_profit":1,"auctions":1,"trades":1,"items_sent":1},"currency":{"money_on_hand":1,"money_on_hand_average":1,"money_in_bank":1,"points_total":1,"points_players":1,"points_factions":1,"points_market":1,"points_used":1,"points_bought":1,"points_average_cost":1},"attacking":{"attacks_won":1,"attacks_lost":1,"attacks_stalemated":1,"attacks_stealthed":1,"escapes":1,"hits":1,"misses":1,"critical_hits":1,"rounds_fired":1,"money_mugged":1,"respect_gained":1,"wars_ranked":1,"wars_territory":1,"wars_raid":1},"jobs":{"army":1,"grocer":1,"casino":1,"education":1,"medical":1,"law":1,"company":1,"unemployed":1},"jail":{"jailings":1,"busts":1,"busts_failed":1,"bails":1,"bails_spent":1},"hospital":{"trips":1,"medical_items_used":1,"revives":1},"drugs":{"total_used":1,"overdoses":1,"cannabis":1,"ecstasy":1,"ketamine":1,"lsd":1,"opium":1,"shrooms":1,"speed":1,"pcp":1,"xanax":1,"vicodin":1},"traveling":{"items_bought_abroad":1,"total_trips":1,"argentina":1,"mexico":1,"united_arab_emirates":1,"hawaii":1,"japan":1,"united_kingdom":1,"south_africa":1,"switzerland":1,"china":1,"cayman_islands":1,"canada":1},"bounties":{"placed":1,"money_spent":1},"crimes":{"total":1,"jail_sentences":1,"today":1},"communication":{"total_messages":1,"friends":1,"coworkers":1,"spouses":1,"classified_ads_placed":1,"personals_placed":1,"messages":1,"mails_friends":1,"mails_coworkers":1,"mails_spouses":1,"mails_faction":1,"mails_total":1,"chats":1,"articles":1,"article_views":1,"article_reads":1,"events":1,"total_events":1,"forum_posts":1,"forum_threads":1,"forum_likes":1,"forum_dislikes":1},"other":{"logins":1,"years_played":1,"merits_bought":1,"energy_refills":1,"company_trains":1,"stat_enhancers_used":1,"users_daily":1,"gym_trains":1}}}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"museum":[{"name":"example","points":1,"items":[1]}]}"#.to_string() }),
    ]);
    let response = sdk
        .torn()
        .bank(TornOptions::default())
        .await
        .expect("torn.bank must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("bank")
            .is_some()
    );
    let response = sdk
        .torn()
        .cards(TornOptions::default())
        .await
        .expect("torn.cards must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("cards")
            .is_some()
    );
    let response = sdk
        .torn()
        .cityshops(TornOptions::default())
        .await
        .expect("torn.cityshops must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("cityshops")
            .is_some()
    );
    let response = sdk
        .torn()
        .companies(TornOptions::default())
        .await
        .expect("torn.companies must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("companies")
            .is_some()
    );
    let response = sdk
        .torn()
        .gyms(TornOptions::default())
        .await
        .expect("torn.gyms must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("gyms")
            .is_some()
    );
    let response = sdk
        .torn()
        .itemdetails(TornOptions::default().with_ids("100,101"))
        .await
        .expect("torn.itemdetails must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("itemdetails")
            .is_some()
    );
    let response = sdk
        .torn()
        .itemstats(TornOptions::default().with_ids("100,101"))
        .await
        .expect("torn.itemstats must decode its live shape");
    // `wire_name`: serialization emits the wire name `itemstats`.
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("itemstats")
            .is_some()
    );
    let response = sdk
        .torn()
        .pokertables(TornOptions::default())
        .await
        .expect("torn.pokertables must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("pokertables")
            .is_some()
    );
    let response = sdk
        .torn()
        .rockpaperscissors(TornOptions::default())
        .await
        .expect("torn.rockpaperscissors must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("rockpaperscissors")
            .is_some()
    );
    let response = sdk
        .torn()
        .searchforcash(TornOptions::default())
        .await
        .expect("torn.searchforcash must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("searchforcash")
            .is_some()
    );
    let response = sdk
        .torn()
        .shoplifting(TornOptions::default())
        .await
        .expect("torn.shoplifting must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("shoplifting")
            .is_some()
    );
    let response = sdk
        .torn()
        .stats(TornOptions::default())
        .await
        .expect("torn.stats must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("stats")
            .is_some()
    );
    let response = sdk
        .torn()
        .museum(TornOptions::default())
        .await
        .expect("torn.museum must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("museum")
            .is_some()
    );
    assert_eq!(transport.requests().len(), 13);
    assert!(
        transport
            .requests()
            .iter()
            .all(|request| request.base_url.ends_with("/v2"))
    );
}

#[tokio::test]
async fn live_user_facades_decode_current_shapes() {
    let (sdk, transport) = make_sdk_with_responses(vec![
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"gym":{"id":1,"name":"example","unlocked_gyms":[{"id":1,"name":"example","available":true}]}}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"networth":{"money":{"pending":1,"wallet":1,"vault":1,"bookie":1,"city_bank":1,"cayman_bank":1,"piggy_bank":1,"loans":1,"unpaid_fees":1},"items":{"inventory":1,"display_case":1,"bazaar":1,"trades":1,"item_market":1,"auction_house":1,"enlisted_cars":1},"assets":{"property":1,"stock_market":1,"company":1},"points":1,"total":1,"timestamp":1}}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"perks":{"faction":["example"],"job":["example"],"property":["example"],"education":["example"],"enhancer":["example"],"book":["example"],"stock":["example"],"merit":["example"]}}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"search":[{"id":1,"name":"example","level":1,"online":"Online","faction_id":1,"icons":[{"id":1,"title":"example","description":"example"}]}],"_metadata":{"links":{"next":"example","prev":"example"}}}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"virus":{"item":{"id":1,"name":"example"},"until":1}}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"organizedcrimes":[{"id":1,"previous_crime_id":1,"name":"example","difficulty":1,"status":"Recruiting","created_at":1,"planning_at":1,"ready_at":1,"expired_at":1,"executed_at":1,"slots":[{"position":"example","position_info":{"id":"P1","label":"example","number":1},"item_requirement":{"id":1,"is_reusable":false,"is_available":false},"user":{"id":1,"outcome":"Successful","item_outcome":{"owned_by":"user","item_id":1,"item_uid":1,"outcome":"lost"},"joined_at":1,"progress":1},"checkpoint_pass_rate":1}],"rewards":{"money":1,"items":[{"id":1,"quantity":1}],"respect":1,"scope":1,"payout":{"type":"balance","percentage":1,"paid_by":1,"paid_at":1}}}]}"#.to_string() }),
    ]);
    let response = sdk
        .user()
        .gym(UserOptions::default())
        .await
        .expect("user.gym must decode its live shape");
    assert!(serde_json::to_value(response).unwrap().get("gym").is_some());
    let response = sdk
        .user()
        .networth(UserOptions::default())
        .await
        .expect("user.networth must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("networth")
            .is_some()
    );
    let response = sdk
        .user()
        .perks(UserOptions::default())
        .await
        .expect("user.perks must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("perks")
            .is_some()
    );
    let response = sdk
        .user()
        .search(UserOptions::default())
        .await
        .expect("user.search must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("search")
            .is_some()
    );
    let response = sdk
        .user()
        .virus(UserOptions::default())
        .await
        .expect("user.virus must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("virus")
            .is_some()
    );
    let response = sdk
        .user()
        .organizedcrimes(UserOptions::default())
        .await
        .expect("user.organizedcrimes must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("organizedcrimes")
            .is_some()
    );
    assert_eq!(transport.requests().len(), 6);
    assert!(
        transport
            .requests()
            .iter()
            .all(|request| request.base_url.ends_with("/v2"))
    );
}

#[tokio::test]
async fn live_market_facades_decode_current_shapes() {
    let (sdk, transport) = make_sdk_with_responses(vec![Ok(TransportResponse {
        headers: Default::default(),
        status: 200,
        body: r#"{"pointsmarket":[{"id":1,"quantity":1,"cost":1,"total_cost":1}]}"#.to_string(),
    })]);
    let response = sdk
        .market()
        .pointsmarket(MarketOptions::default())
        .await
        .expect("market.pointsmarket must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("pointsmarket")
            .is_some()
    );
    assert_eq!(transport.requests().len(), 1);
    assert!(
        transport
            .requests()
            .iter()
            .all(|request| request.base_url.ends_with("/v2"))
    );
}

#[tokio::test]
async fn live_faction_facades_decode_current_shapes() {
    let (sdk, transport) = make_sdk_with_responses(vec![
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"inventory_timestamp":1,"inventory":[{"id":1,"name":"example","type":"Alcohol","amount":1,"uids":[1],"loaned":{"id":1,"name":"example"}}],"_metadata":{"links":{"next":"example","prev":"example"}}}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"dirtybombs":[{"id":1,"planted_at":1,"detonated_at":1,"faction":{"id":1,"name":"example","respect_lost":1},"user":{"id":1,"name":"example"}}]}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"warfarechains":[{"id":1,"chain":1,"respect":1,"start":1,"end":1,"faction":{"id":1,"name":"example"}}],"_metadata":{"links":{"next":"example","prev":"example"}}}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"warfareraids":[{"id":1,"start":1,"end":1,"aggressor":{"id":1,"name":"example","score":1},"defender":{"id":1,"name":"example","score":1}}],"_metadata":{"links":{"next":"example","prev":"example"}}}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"warfareranked":[{"id":1,"start":1,"end":1,"target":1,"winner":1,"template":{"mode":"Tug of War","rules":["Day War"]},"factions":[{"id":1,"name":"example","score":1,"chain":1}]}],"_metadata":{"links":{"next":"example","prev":"example"}}}"#.to_string() }),
        Ok(TransportResponse { headers: Default::default(), status: 200, body: r#"{"warfareterritory":[{"id":1,"territory":"AAB","start":1,"end":1,"target":1,"aggressor":{"id":1,"name":"example","score":1},"defender":{"id":1,"name":"example","score":1},"result":"example"}],"_metadata":{"links":{"next":"example","prev":"example"}}}"#.to_string() }),
    ]);
    let response = sdk
        .faction()
        .inventory(FactionOptions::default().with_base(BaseOptions::default().with_cat("medical")))
        .await
        .expect("faction.inventory must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("inventory_timestamp")
            .is_some()
    );
    let response = sdk
        .faction()
        .dirtybombs(FactionOptions::default())
        .await
        .expect("faction.dirtybombs must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("dirtybombs")
            .is_some()
    );
    let response = sdk
        .faction()
        .warfarechains(
            FactionOptions::default().with_base(BaseOptions::default().with_cat("active")),
        )
        .await
        .expect("faction.warfarechains must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("warfarechains")
            .is_some()
    );
    let response = sdk
        .faction()
        .warfareraids(FactionOptions::default())
        .await
        .expect("faction.warfareraids must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("warfareraids")
            .is_some()
    );
    let response = sdk
        .faction()
        .warfareranked(FactionOptions::default())
        .await
        .expect("faction.warfareranked must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("warfareranked")
            .is_some()
    );
    let response = sdk
        .faction()
        .warfareterritory(FactionOptions::default())
        .await
        .expect("faction.warfareterritory must decode its live shape");
    assert!(
        serde_json::to_value(response)
            .unwrap()
            .get("warfareterritory")
            .is_some()
    );
    assert_eq!(transport.requests().len(), 6);
    assert!(
        transport
            .requests()
            .iter()
            .all(|request| request.base_url.ends_with("/v2"))
    );
}
#[tokio::test]
async fn snapshots_preserve_csv_and_reject_json_entrypoints() {
    let (sdk, transport) = make_sdk_with_responses(vec![
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: "id,name\n1,Alice\n".to_string(),
        }),
        Ok(TransportResponse {
            headers: Default::default(),
            status: 200,
            body: "id,name\n2,Faction\n".to_string(),
        }),
    ]);
    assert!(
        sdk.user()
            .raw_selection("snapshot", UserOptions::default())
            .await
            .is_err()
    );
    assert!(
        sdk.faction()
            .raw_selections(["snapshot", "basic"], FactionOptions::default())
            .await
            .is_err()
    );
    assert!(transport.requests().is_empty());
    assert_eq!(
        sdk.user().snapshot(UserOptions::default()).await.unwrap(),
        "id,name\n1,Alice\n"
    );
    assert_eq!(
        sdk.faction()
            .snapshot(FactionOptions::default())
            .await
            .unwrap(),
        "id,name\n2,Faction\n"
    );
}

#[tokio::test]
async fn new_armory_and_warfare_categories_are_required_before_transport() {
    let (sdk, transport) = make_sdk_with_responses(vec![]);
    assert!(
        sdk.faction()
            .inventory(FactionOptions::default())
            .await
            .is_err()
    );
    assert!(
        sdk.faction()
            .warfarechains(FactionOptions::default())
            .await
            .is_err()
    );
    assert!(transport.requests().is_empty());
}

#[test]
fn compatibility_models_expose_new_fields() {
    use torn_sdk::models::manual::user::{UserAttack, UserProfile, UserResourceBar, UserTrade};
    let attack: UserAttack =
        serde_json::from_str(r#"{"chain":null,"is_territory_war":true,"territory_war_id":123}"#)
            .unwrap();
    assert_eq!(attack.chain, None);
    assert_eq!(attack.is_territory_war, Some(true));
    assert_eq!(attack.territory_war_id, Some(123));
    let bar: UserResourceBar = serde_json::from_str(r#"{"current":1,"maximum":100,"increment":5,"interval":600,"tick_time":10,"full_time":1000}"#).unwrap();
    assert_eq!(bar.tick_time, Some(10));
    assert_eq!(bar.full_time, Some(1000));
    let trade: UserTrade = serde_json::from_str(
        r#"{"completed_at":null,"expires_at":1700000000,"modified_at":1700000010}"#,
    )
    .unwrap();
    assert_eq!(trade.completed_at, None);
    assert_eq!(trade.modified_at, Some(1700000010));
    let profile: UserProfile =
        serde_json::from_str(r#"{"donator_status":null,"revive_setting":"Everyone"}"#).unwrap();
    assert!(profile.donator_status.is_none());
    assert!(profile.revive_setting.is_some());
}
