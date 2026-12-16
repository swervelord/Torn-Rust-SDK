//! Every resource helper returns the spec-generated response model of its selection. For each
//! helper the mock transport serves an example synthesized from the pinned OpenAPI schema
//! (shared spec overrides applied), and the helper must decode it in strict mode. Helpers whose selection has no schema in the spec
//! return compatibility models and are covered by their own tests.
#[allow(dead_code)]
mod support;

use std::sync::OnceLock;

use serde_json::{Map, Value, json};
use support::MockTransport;
use torn_sdk::decode::DecodeMode;
use torn_sdk::models::generated::openapi::{UserHonorsCategory, UserMedalsCategory};
use torn_sdk::{
    BaseOptions, CompanyOptions, ExecutorConfig, FactionOptions, ForumOptions, KeyOptions,
    MarketOptions, PropertyOptions, RacingOptions, RequestExecutor, RequestPlanner, TornClient,
    TornOptions, TornSdk, TransportResponse, UserOptions, UserTarget,
};

struct Spec {
    schemas: Map<String, Value>,
}

fn spec() -> &'static Spec {
    static SPEC: OnceLock<Spec> = OnceLock::new();
    SPEC.get_or_init(|| {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let document: Value = serde_json::from_str(
            &std::fs::read_to_string(root.join("spec/torn-openapi-current.json")).unwrap(),
        )
        .unwrap();
        let mut schemas = document["components"]["schemas"]
            .as_object()
            .unwrap()
            .clone();
        // `type` overrides replace the property schema; `wire_name` keeps the spec name
        // (decoding accepts both names).
        let overrides: Value = serde_json::from_str(
            &std::fs::read_to_string(root.join("spec/shared/spec-overrides.json")).unwrap(),
        )
        .unwrap();
        for entry in overrides["overrides"].as_array().unwrap() {
            if entry["change"] == "type" {
                let schema = entry["schema"].as_str().unwrap();
                let property = entry["property"].as_str().unwrap();
                // `within` is a path of inline properties; an array descends into its items.
                let mut node = &mut schemas[schema];
                for step in entry["within"].as_str().unwrap_or("").split_terminator('.') {
                    node = &mut node["properties"][step];
                    if node["type"] == "array" {
                        node = &mut node["items"];
                    }
                }
                node["properties"][property] = entry["schema_override"].clone();
            }
        }
        Spec { schemas }
    })
}

/// A deterministic, spec-valid example: every property present, first `oneOf`/`anyOf`
/// branch, first enum value, one array element.
fn example(schema: &Value, depth: usize) -> Value {
    if let Some(reference) = schema["$ref"].as_str() {
        let name = reference.rsplit('/').next().unwrap();
        return example(&spec().schemas[name], depth + 1);
    }
    if let Some(value) = schema.get("enum").and_then(|values| values.get(0)) {
        return value.clone();
    }
    if let Some(branches) = schema["allOf"].as_array() {
        let mut merged = Map::new();
        for branch in branches {
            if let Value::Object(part) = example(branch, depth + 1) {
                merged.extend(part);
            }
        }
        return Value::Object(merged);
    }
    for key in ["oneOf", "anyOf"] {
        if let Some(branches) = schema[key].as_array() {
            let branch = branches
                .iter()
                .find(|branch| branch["type"] != "null")
                .unwrap_or(&branches[0]);
            return example(branch, depth + 1);
        }
    }
    let kind = match &schema["type"] {
        Value::Array(kinds) => kinds
            .iter()
            .find(|kind| *kind != "null")
            .and_then(Value::as_str)
            .unwrap_or("null"),
        Value::String(kind) => kind.as_str(),
        _ if schema.get("properties").is_some() => "object",
        _ => "object",
    };
    match kind {
        "integer" => json!(1),
        "number" => json!(1.5),
        "boolean" => json!(true),
        "string" => json!("example"),
        "null" => Value::Null,
        "array" if depth > 24 => json!([]),
        "array" => json!([example(&schema["items"], depth + 1)]),
        _ => {
            let mut object = Map::new();
            let required: Vec<&str> = schema["required"]
                .as_array()
                .map(|names| names.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            if let Some(properties) = schema["properties"].as_object() {
                for (name, property) in properties {
                    if depth > 24 && !required.contains(&name.as_str()) {
                        continue;
                    }
                    object.insert(name.clone(), example(property, depth + 1));
                }
            } else if let Some(additional) = schema
                .get("additionalProperties")
                .filter(|additional| additional.is_object())
            {
                object.insert("1".to_string(), example(additional, depth + 1));
            }
            Value::Object(object)
        }
    }
}

fn example_for(schema: &str) -> String {
    example(
        &json!({ "$ref": format!("#/components/schemas/{schema}") }),
        0,
    )
    .to_string()
}

fn sdk_serving(body: String) -> (TornSdk<MockTransport>, MockTransport) {
    let transport = MockTransport::with_responses(vec![Ok(TransportResponse::new(200, body))]);
    let executor = RequestExecutor::new(
        transport.clone(),
        vec!["FACADEKEY0000001".to_string()],
        ExecutorConfig {
            max_attempts: 1,
            decode_mode: DecodeMode::Strict,
            ..ExecutorConfig::default()
        },
    )
    .expect("executor");
    (
        TornSdk::new(TornClient::new(RequestPlanner::embedded(), executor)),
        transport,
    )
}

macro_rules! facades {
    ($($label:literal => $schema:literal, |$sdk:ident| $call:expr;)*) => {{
        let mut failures = Vec::new();
        let mut checked = 0usize;
        $(
            {
                let ($sdk, transport) = sdk_serving(example_for($schema));
                match Box::pin($call).await {
                    Ok(value) => {
                        checked += 1;
                        assert!(!format!("{value:?}").is_empty(), "{}", $label);
                        assert_eq!(transport.requests().len(), 1, "{} sends once", $label);
                    }
                    Err(error) => failures.push(format!("{} ({}): {error}", $label, $schema)),
                }
            }
        )*
        (checked, failures)
    }};
}

#[tokio::test]
async fn every_schema_backed_helper_returns_the_spec_model() {
    let (checked, failures) = facades! {
        "company.applications" => "CompanyApplicationsResponse", |s| s.company().applications(CompanyOptions::default());
        "company.companies" => "CompaniesResponse", |s| s.company().companies(CompanyOptions::default().with_type_id("1"));
        "company.lookup" => "CompanyLookupResponse", |s| s.company().lookup(CompanyOptions::default());
        "company.news" => "NewsResponse", |s| s.company().news(CompanyOptions::default());
        "company.search" => "CompaniesSearchResponse", |s| s.company().search(CompanyOptions::default());
        "company.incomechart" => "CompanyIncomeChartResponse", |s| s.company().incomechart(CompanyOptions::default());
        "company.stock" => "CompanyStockResponse", |s| s.company().stock(CompanyOptions::default());
        "company.timestamp" => "TimestampResponse", |s| s.company().timestamp(CompanyOptions::default());
        "company.profile (compat, own)" => "CompanyProfileResponseMixed", |s| s.company().profile(CompanyOptions::default());
        "company.profile (compat, id)" => "CompanyProfileResponse", |s| s.company().profile(CompanyOptions::default().with_id("1"));
        "company.employees (compat, own)" => "CompanyEmployeesResponse", |s| s.company().employees(CompanyOptions::default());
        "company.employees (compat, id)" => "CompanyEmployeesResponseBasic", |s| s.company().employees(CompanyOptions::default().with_id("1"));

        "faction.applications" => "FactionApplicationsResponse", |s| s.faction().applications(FactionOptions::default());
        "faction.attacks" => "AttacksResponse", |s| s.faction().attacks(FactionOptions::default());
        "faction.attacksfull" => "AttacksFullResponse", |s| s.faction().attacksfull(FactionOptions::default());
        "faction.balance" => "FactionBalanceResponse", |s| s.faction().balance(FactionOptions::default());
        "faction.basic" => "FactionBasicResponse", |s| s.faction().basic(FactionOptions::default());
        "faction.chain" => "FactionOngoingChainResponse", |s| s.faction().chain(FactionOptions::default());
        "faction.chainreport" => "FactionChainReportResponse", |s| s.faction().chainreport(FactionOptions::default());
        "faction.chains" => "FactionChainsResponse", |s| s.faction().chains(FactionOptions::default());
        "faction.contributors" => "FactionContributorsResponse", |s| s.faction().contributors(FactionOptions::default().with_base(BaseOptions::default().with_stat("revives")));
        "faction.crime" => "FactionCrimeResponse", |s| s.faction().crime(FactionOptions::default().with_crime_id("1"));
        "faction.crimeexp" => "FactionCrimeExpResponse", |s| s.faction().crimeexp(FactionOptions::default());
        "faction.crimes" => "FactionCrimesResponse", |s| s.faction().crimes(FactionOptions::default());
        "faction.dirtybombs" => "FactionWarfareDirtyBombsResponse", |s| s.faction().dirtybombs(FactionOptions::default());
        "faction.headlines" => "FactionHeadlinesResponse", |s| s.faction().headlines(FactionOptions::default());
        "faction.hof" => "FactionHofResponse", |s| s.faction().hof(FactionOptions::default());
        "faction.inventory" => "FactionInventoryResponse", |s| s.faction().inventory(FactionOptions::default().with_base(BaseOptions::default().with_cat("Melee")));
        "faction.lookup" => "FactionLookupResponse", |s| s.faction().lookup(FactionOptions::default());
        "faction.members" => "FactionMembersResponse", |s| s.faction().members(FactionOptions::default());
        "faction.news" => "FactionNewsResponse", |s| s.faction().news(FactionOptions::default().with_base(BaseOptions::default().with_cat("main")));
        "faction.ochistory" => "FactionOcHistoryResponse", |s| s.faction().ochistory(FactionOptions::default().with_crime_id("1"));
        "faction.positions" => "FactionPositionsResponse", |s| s.faction().positions(FactionOptions::default());
        "faction.rackets" => "FactionRacketsResponse", |s| s.faction().rackets(FactionOptions::default());
        "faction.raidreport" => "FactionRaidWarReportResponse", |s| s.faction().raidreport(FactionOptions::default().with_raid_war_id("1"));
        "faction.raids" => "FactionRaidsResponse", |s| s.faction().raids(FactionOptions::default());
        "faction.rankedwarreport" => "FactionRankedWarReportResponse", |s| s.faction().rankedwarreport(FactionOptions::default().with_ranked_war_id("1"));
        "faction.rankedwars" => "FactionRankedWarResponse", |s| s.faction().rankedwars(FactionOptions::default());
        "faction.reports" => "ReportsResponse", |s| s.faction().reports(FactionOptions::default());
        "faction.revives" => "RevivesResponse", |s| s.faction().revives(FactionOptions::default());
        "faction.revivesfull" => "RevivesFullResponse", |s| s.faction().revivesfull(FactionOptions::default());
        "faction.search" => "FactionSearchResponse", |s| s.faction().search(FactionOptions::default().with_base(BaseOptions::default().with_name("x")));
        "faction.stats" => "FactionStatsResponse", |s| s.faction().stats(FactionOptions::default());
        "faction.territory" => "FactionTerritoriesResponse", |s| s.faction().territory(FactionOptions::default());
        "faction.territoryownership" => "FactionTerritoriesOwnershipResponse", |s| s.faction().territoryownership(FactionOptions::default());
        "faction.territorywarreport" => "FactionTerritoryWarReportResponse", |s| s.faction().territorywarreport(FactionOptions::default().with_territory_war_id("1"));
        "faction.territorywars" => "FactionTerritoryWarsHistoryResponse", |s| s.faction().territorywars(FactionOptions::default());
        "faction.timestamp" => "TimestampResponse", |s| s.faction().timestamp(FactionOptions::default());
        "faction.upgrades" => "FactionUpgradesResponse", |s| s.faction().upgrades(FactionOptions::default());
        "faction.warfare" => "FactionWarfareResponse", |s| s.faction().warfare(FactionOptions::default().with_base(BaseOptions::default().with_cat("raid")));
        "faction.warfarechains" => "FactionWarfareChainsResponse", |s| s.faction().warfarechains(FactionOptions::default().with_base(BaseOptions::default().with_cat("ongoing")));
        "faction.warfareraids" => "FactionWarfareRaidsResponse", |s| s.faction().warfareraids(FactionOptions::default());
        "faction.warfareranked" => "FactionWarfareRankedResponse", |s| s.faction().warfareranked(FactionOptions::default());
        "faction.warfareterritory" => "FactionWarfareTerritoryWarsResponse", |s| s.faction().warfareterritory(FactionOptions::default());
        "faction.wars" => "FactionWarsResponse", |s| s.faction().wars(FactionOptions::default());

        "forum.categories" => "ForumCategoriesResponse", |s| s.forum().categories(ForumOptions::default());
        "forum.lookup" => "ForumLookupResponse", |s| s.forum().lookup(ForumOptions::default());
        "forum.posts" => "ForumPostsResponse", |s| s.forum().posts(ForumOptions::default().with_thread_id("1"));
        "forum.thread" => "ForumThreadResponse", |s| s.forum().thread(ForumOptions::default().with_thread_id("1"));
        "forum.threads" => "ForumThreadsResponse", |s| s.forum().threads(ForumOptions::default());
        "forum.timestamp" => "TimestampResponse", |s| s.forum().timestamp(ForumOptions::default());

        "key.info" => "KeyInfoResponse", |s| s.key().info(KeyOptions::default());
        "key.log" => "KeyLogResponse", |s| s.key().log(KeyOptions::default());

        "market.auctionhouse" => "AuctionHouseResponse", |s| s.market().auctionhouse(MarketOptions::default());
        "market.auctionhouselisting" => "AuctionHouseListingResponse", |s| s.market().auctionhouselisting(MarketOptions::default().with_id("1"));
        "market.itemhistory" => "MarketItemHistoryResponse", |s| s.market().itemhistory(MarketOptions::default().with_id("1"));
        "market.itemmarket" => "MarketItemMarketResponse", |s| s.market().itemmarket(MarketOptions::default().with_id("1"));
        "market.lookup" => "MarketLookupResponse", |s| s.market().lookup(MarketOptions::default());
        "market.pointshistory" => "MarketPointsHistoryResponse", |s| s.market().pointshistory(MarketOptions::default());
        "market.pointsmarket" => "PointsMarketResponse", |s| s.market().pointsmarket(MarketOptions::default());
        "market.properties" => "MarketPropertiesResponse", |s| s.market().properties(MarketOptions::default().with_property_type_id("1"));
        "market.rentals" => "MarketRentalsResponse", |s| s.market().rentals(MarketOptions::default().with_property_type_id("1"));
        "market.timestamp" => "TimestampResponse", |s| s.market().timestamp(MarketOptions::default());
        "market.bazaar (compat, directory)" => "BazaarResponse", |s| s.market().bazaar(MarketOptions::default());
        "market.bazaar (compat, id)" => "BazaarResponseSpecialized", |s| s.market().bazaar(MarketOptions::default().with_id("1"));

        "property.lookup" => "PropertyLookupResponse", |s| s.property().lookup(PropertyOptions::default());
        "property.property" => "PropertyPropertyResponse", |s| s.property().property(PropertyOptions::default().with_id("1"));
        "property.timestamp" => "TimestampResponse", |s| s.property().timestamp(PropertyOptions::default());

        "racing.cars" => "RacingCarsResponse", |s| s.racing().cars(RacingOptions::default());
        "racing.carupgrades" => "RacingCarUpgradesResponse", |s| s.racing().carupgrades(RacingOptions::default());
        "racing.lookup" => "RacingLookupResponse", |s| s.racing().lookup(RacingOptions::default());
        "racing.race" => "RacingRaceDetailsResponse", |s| s.racing().race(RacingOptions::default().with_race_id("1"));
        "racing.races" => "RacingRacesResponse", |s| s.racing().races(RacingOptions::default());
        "racing.records" => "RacingTrackRecordsResponse", |s| s.racing().records(RacingOptions::default().with_track_id("1").with_base(BaseOptions::default().with_cat("A")));
        "racing.timestamp" => "TimestampResponse", |s| s.racing().timestamp(RacingOptions::default());
        "racing.tracks" => "RacingTracksResponse", |s| s.racing().tracks(RacingOptions::default());

        "torn.attacklog" => "AttackLogResponse", |s| s.torn().attacklog(TornOptions::default().with_base(BaseOptions::default().with_log("abc")));
        "torn.bank" => "TornBankResponse", |s| s.torn().bank(TornOptions::default());
        "torn.bounties" => "TornBountiesResponse", |s| s.torn().bounties(TornOptions::default());
        "torn.calendar" => "TornCalendarResponse", |s| s.torn().calendar(TornOptions::default());
        "torn.cards" => "TornCardsResponse", |s| s.torn().cards(TornOptions::default());
        "torn.cityshops" => "TornCityShopsResponse", |s| s.torn().cityshops(TornOptions::default());
        "torn.companies" => "TornCompaniesResponse", |s| s.torn().companies(TornOptions::default());
        "torn.crimes" => "TornCrimesResponse", |s| s.torn().crimes(TornOptions::default());
        "torn.education" => "TornEducationResponse", |s| s.torn().education(TornOptions::default());
        "torn.elimination" => "TornEliminationTeamsResponse", |s| s.torn().elimination(TornOptions::default());
        "torn.eliminationteam" => "TornEliminationTeamPlayersResponse", |s| s.torn().eliminationteam(TornOptions::default().with_id("1"));
        "torn.factionhof" => "TornFactionHofResponse", |s| s.torn().factionhof(TornOptions::default().with_base(BaseOptions::default().with_cat("respect")));
        "torn.factiontree" => "TornFactionTreeResponse", |s| s.torn().factiontree(TornOptions::default());
        "torn.gyms" => "TornGymsResponse", |s| s.torn().gyms(TornOptions::default());
        "torn.halloween" => "TornHalloweenResponse", |s| s.torn().halloween(TornOptions::default());
        "torn.headlines" => "TornHeadlinesResponse", |s| s.torn().headlines(TornOptions::default());
        "torn.hof" => "TornHofResponse", |s| s.torn().hof(TornOptions::default().with_base(BaseOptions::default().with_cat("level")));
        "torn.itembonuses" => "TornItemBonusesResponse", |s| s.torn().itembonuses(TornOptions::default());
        "torn.honors" => "TornHonorsResponse", |s| s.torn().honors(TornOptions::default());
        "torn.itemammo" => "TornItemAmmoResponse", |s| s.torn().itemammo(TornOptions::default());
        "torn.itemdetails" => "TornItemDetailsResponse", |s| s.torn().itemdetails(TornOptions::default().with_ids("1"));
        "torn.itemmods" => "TornItemModsResponse", |s| s.torn().itemmods(TornOptions::default());
        "torn.items" => "TornItemsResponse", |s| s.torn().items(TornOptions::default());
        "torn.itemstats" => "TornItemStatsResponse", |s| s.torn().itemstats(TornOptions::default().with_ids("1"));
        "torn.logcategories" => "TornLogCategoriesResponse", |s| s.torn().logcategories(TornOptions::default());
        "torn.logtypes" => "TornLogTypesResponse", |s| s.torn().logtypes(TornOptions::default());
        "torn.lookup" => "TornLookupResponse", |s| s.torn().lookup(TornOptions::default());
        "torn.medals" => "TornMedalsResponse", |s| s.torn().medals(TornOptions::default());
        "torn.merits" => "TornMeritsResponse", |s| s.torn().merits(TornOptions::default());
        "torn.museum" => "TornMuseumResponse", |s| s.torn().museum(TornOptions::default());
        "torn.organizedcrimes" => "TornOrganizedCrimeResponse", |s| s.torn().organizedcrimes(TornOptions::default());
        "torn.pokertables" => "TornPokerTablesResponse", |s| s.torn().pokertables(TornOptions::default());
        "torn.properties" => "TornProperties", |s| s.torn().properties(TornOptions::default());
        "torn.rankedwartemplates" => "TornRankedWarTemplatesResponse", |s| s.torn().rankedwartemplates(TornOptions::default());
        "torn.rockpaperscissors" => "TornRockPaperScissorsResponse", |s| s.torn().rockpaperscissors(TornOptions::default());
        "torn.searchforcash" => "TornSearchForCashResponse", |s| s.torn().searchforcash(TornOptions::default());
        "torn.shoplifting" => "TornShopliftingResponse", |s| s.torn().shoplifting(TornOptions::default());
        "torn.stats" => "TornCityStatsResponse", |s| s.torn().stats(TornOptions::default());
        "torn.subcrimes" => "TornSubcrimesResponse", |s| s.torn().subcrimes(TornOptions::default().with_crime_id("1"));
        "torn.territory" => "TornTerritoriesResponse", |s| s.torn().territory(TornOptions::default());
        "torn.timestamp" => "TimestampResponse", |s| s.torn().timestamp(TornOptions::default());
        "torn.stocks (compat, all)" => "TornStocksResponse", |s| s.torn().stocks(TornOptions::default());
        "torn.stock (compat, id)" => "TornStockDetailedResponse", |s| s.torn().stock(TornOptions::default().with_stock_id("1"));

        "user.ammo" => "UserAmmoResponse", |s| s.user().ammo(UserOptions::default());
        "user.attacks" => "AttacksResponse", |s| s.user().attacks(UserOptions::default());
        "user.attacksfull" => "AttacksFullResponse", |s| s.user().attacksfull(UserOptions::default());
        "user.auctionhouse" => "UserAuctionHouseResponse", |s| s.user().auctionhouse(UserOptions::default());
        "user.bars" => "UserBarsResponse", |s| s.user().bars(UserOptions::default());
        "user.basic" => "UserBasicResponse", |s| s.user().basic(UserTarget::me());
        "user.battlestats" => "UserBattleStatsResponse", |s| s.user().battlestats(UserOptions::default());
        "user.bazaar" => "UserBazaarResponse", |s| s.user().bazaar(UserOptions::default());
        "user.bounties" => "UserBountiesResponse", |s| s.user().bounties("1");
        "user.calendar" => "UserCalendarResponse", |s| s.user().calendar(UserOptions::default());
        "user.casino" => "UserCasinoResponse", |s| s.user().casino();
        "user.competition" => "UserCompetitionResponse", |s| s.user().competition(UserOptions::default());
        "user.cooldowns" => "UserCooldownsResponse", |s| s.user().cooldowns(UserOptions::default());
        "user.crimes" => "UserCrimesResponse", |s| s.user().crimes(UserOptions::default().with_crime_id("1"));
        "user.criminalrecord" => "UserCriminalRecordResponse", |s| s.user().criminalrecord(UserOptions::default());
        "user.discord" => "UserDiscordResponse", |s| s.user().discord(UserTarget::me());
        "user.display" => "UserDisplayResponse", |s| s.user().display(UserOptions::default());
        "user.education" => "UserEducationResponse", |s| s.user().education(UserOptions::default());
        "user.enlistedcars" => "UserEnlistedCarsResponse", |s| s.user().enlistedcars(UserOptions::default());
        "user.equipment" => "UserEquipmentResponse", |s| s.user().equipment(UserOptions::default());
        "user.events" => "UserEventsResponse", |s| s.user().events(UserOptions::default());
        "user.faction" => "UserFactionResponse", |s| s.user().faction(UserTarget::me());
        "user.forumfeed" => "UserForumFeedResponse", |s| s.user().forumfeed(UserOptions::default());
        "user.forumfriends" => "UserForumFriendsResponse", |s| s.user().forumfriends(UserOptions::default());
        "user.forumposts" => "UserForumPostsResponse", |s| s.user().forumposts("1");
        "user.forumsubscribedthreads" => "UserForumSubscribedThreadsResponse", |s| s.user().forumsubscribedthreads(UserOptions::default());
        "user.forumthreads" => "UserForumThreadsResponse", |s| s.user().forumthreads("1");
        "user.gym" => "UserGymResponse", |s| s.user().gym(UserOptions::default());
        "user.halloween" => "UserHalloweenResponse", |s| s.user().halloween(UserOptions::default());
        "user.hof" => "UserHofResponse", |s| s.user().hof(UserTarget::me());
        "user.honors" => "UserHonorsResponse", |s| s.user().honors(UserOptions::default());
        "user.honors (detailed)" => "UserHonorsDetailedResponse", |s| s.user().honors_detailed(UserHonorsCategory::from_wire("crimes"), UserOptions::default());
        "user.icons" => "UserIconsResponse", |s| s.user().icons(UserOptions::default());
        "user.inventory" => "UserInventoryResponse", |s| s.user().inventory(UserOptions::default().with_base(BaseOptions::default().with_cat("Melee")));
        "user.itemmarket" => "UserItemMarketResponse", |s| s.user().itemmarket(UserOptions::default());
        "user.itemmod (deprecated)" => "UserItemModsResponse", |s| s.user().itemmod(UserOptions::default());
        "user.itemmods" => "UserItemModsResponse", |s| s.user().itemmods(UserOptions::default());
        "user.job" => "UserJobResponse", |s| s.user().job(UserOptions::default());
        "user.jobpoints" => "UserJobPointsResponse", |s| s.user().jobpoints(UserOptions::default());
        "user.bloodtype" => "UserBloodTypeResponse", |s| s.user().bloodtype(UserOptions::default());
        "user.playerlists" => "UserPlayerListsResponse", |s| s.user().playerlists(UserOptions::default().with_base(BaseOptions::default().with_cat("friends")));
        "user.referrals" => "UserReferralsResponse", |s| s.user().referrals(UserOptions::default());
        "user.jobranks" => "UserJobRanksResponse", |s| s.user().jobranks(UserOptions::default());
        "user.list" => "UserListResponse", |s| s.user().list(UserOptions::default().with_base(BaseOptions::default().with_cat("Friends")));
        "user.log" => "UserLogsResponse", |s| s.user().log(UserOptions::default());
        "user.lookup" => "UserLookupResponse", |s| s.user().lookup(UserOptions::default());
        "user.medals" => "UserMedalsResponse", |s| s.user().medals(UserOptions::default());
        "user.medals (detailed)" => "UserMedalsDetailedResponse", |s| s.user().medals_detailed(UserMedalsCategory::from_wire("crimes"), UserOptions::default());
        "user.merits" => "UserMeritsResponse", |s| s.user().merits(UserOptions::default());
        "user.messages" => "UserMessagesResponse", |s| s.user().messages(UserOptions::default());
        "user.missions" => "UserMissionsResponse", |s| s.user().missions(UserOptions::default());
        "user.money" => "UserMoneyResponse", |s| s.user().money(UserOptions::default());
        "user.networth" => "UserNetworthResponse", |s| s.user().networth(UserOptions::default());
        "user.newevents" => "UserNewEventsResponse", |s| s.user().newevents(UserOptions::default());
        "user.newmessages" => "UserNewMessagesResponse", |s| s.user().newmessages(UserOptions::default());
        "user.notifications" => "UserNotificationsResponse", |s| s.user().notifications(UserOptions::default());
        "user.organizedcrime" => "UserOrganizedCrimeResponse", |s| s.user().organizedcrime(UserOptions::default());
        "user.organizedcrimes" => "UserOrganizedCrimesResponse", |s| s.user().organizedcrimes(UserOptions::default());
        "user.perks" => "UserPerksResponse", |s| s.user().perks(UserOptions::default());
        "user.personalstats" => "UserPersonalStatsResponse", |s| s.user().personalstats(UserOptions::default().with_base(BaseOptions::default().with_cat("all")));
        "user.profile" => "UserProfileResponse", |s| s.user().profile(UserTarget::me());
        "user.properties" => "UserPropertiesResponse", |s| s.user().properties("1");
        "user.property" => "UserPropertyResponse", |s| s.user().property("1");
        "user.races" => "UserRacesResponse", |s| s.user().races(UserOptions::default());
        "user.racingrecords" => "UserRacingRecordsResponse", |s| s.user().racingrecords(UserOptions::default());
        "user.refills" => "UserRefillsResponse", |s| s.user().refills(UserOptions::default());
        "user.reports" => "ReportsResponse", |s| s.user().reports(UserOptions::default());
        "user.revives" => "RevivesResponse", |s| s.user().revives(UserOptions::default());
        "user.revivesfull" => "RevivesFullResponse", |s| s.user().revivesfull(UserOptions::default());
        "user.search" => "UserSearchResponse", |s| s.user().search(UserOptions::default());
        "user.skills" => "UserSkillsResponse", |s| s.user().skills(UserOptions::default());
        "user.stocks" => "UserStocksResponse", |s| s.user().stocks(UserOptions::default());
        "user.timestamp" => "TimestampResponse", |s| s.user().timestamp(UserOptions::default());
        "user.trade" => "UserTradeResponse", |s| s.user().trade(UserOptions::default().with_trade_id("1"));
        "user.trades" => "UserTradesResponse", |s| s.user().trades(UserOptions::default());
        "user.travel" => "UserTravelResponse", |s| s.user().travel(UserOptions::default());
        "user.travelinventory" => "UserTravelInventoryResponse", |s| s.user().travelinventory(UserOptions::default());
        "user.virus" => "UserVirusResponse", |s| s.user().virus(UserOptions::default());
        "user.weaponexp" => "UserWeaponExpResponse", |s| s.user().weaponexp(UserOptions::default());
        "user.workstats" => "UserWorkStatsResponse", |s| s.user().workstats(UserOptions::default());
    };
    assert!(
        failures.is_empty(),
        "{} helper(s) failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert!(checked >= 190, "checked {checked} helpers");
}
