use std::path::PathBuf;
use std::time::Duration;

use torn_sdk::{
    ApiVersion, BaseOptions, ClientError, CompanyOptions, DataRequestOptions, ExecutionOptions,
    ExecutorConfig, ExecutorError, FactionOptions, SdkError, TornClient, TornOptions, TornSdk,
    UserOptions,
    models::generated::openapi::UserJobResponseJob,
    wrapper::generated::{GetMyJobParams, GetMyTravelInventoryParams},
};

fn capabilities_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("spec")
        .join("capabilities.json")
}

fn get_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

// TORN_API_KEY, else the first key of TORN_API_KEYS.
fn live_api_key() -> Option<String> {
    if let Some(value) = get_env("TORN_API_KEY") {
        return Some(value);
    }
    get_env("TORN_API_KEYS").and_then(|keys| {
        keys.split(',')
            .map(str::trim)
            .find(|key| !key.is_empty())
            .map(ToOwned::to_owned)
    })
}

fn test_executor_config() -> ExecutorConfig {
    ExecutorConfig {
        timeout: Duration::from_secs(20),
        max_attempts: 1,
        // The live key is shared with other tools: at most one request per 0.7 s.
        rate_limits: torn_sdk::RateLimitConfig {
            per_key_per_minute: 1,
            window: Duration::from_millis(700),
            ..Default::default()
        },
        ..ExecutorConfig::default()
    }
}

fn is_torn_incorrect_id(error: &SdkError) -> bool {
    matches!(
        error,
        SdkError::Client(ClientError::Executor(ExecutorError::Api {
            code: Some(6),
            ..
        }))
    ) || error.to_string().contains("Incorrect ID")
}

fn is_torn_live_environment_skip(error: &SdkError) -> bool {
    is_torn_incorrect_id(error)
        || matches!(
            error,
            SdkError::Client(ClientError::Executor(ExecutorError::Api {
                code: Some(5),
                ..
            }))
        )
        || error.to_string().contains("Too many requests")
}

fn skip_faction_live_check(context: &str, faction_id: i64) {
    eprintln!(
        "skipping faction live smoke checks after {context}: Torn returned Incorrect ID for faction {faction_id}"
    );
}

#[tokio::test]
#[ignore = "requires real Torn credentials; run with --ignored and env vars set"]
async fn live_multi_resource_smoke_typed_and_raw() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();
    let Some(api_key) = live_api_key() else {
        return Ok(());
    };

    let user_id = get_env("TORN_LIVE_TEST_USER_ID").unwrap_or_else(|| "3637232".to_string());
    let item_id = get_env("TORN_LIVE_TEST_ITEM_ID").unwrap_or_else(|| "1".to_string());

    let client = TornClient::from_capabilities_file(
        capabilities_path(),
        vec![api_key],
        test_executor_config(),
    )?;
    let sdk = TornSdk::new(client);
    let profile = sdk.user().profile(&user_id).await?;
    assert!(profile.profile.id > 0);
    let basic = sdk.user().basic(&user_id).await?;
    assert!(basic.profile.id > 0);
    let discord = sdk.user().discord(&user_id).await?;
    assert!(discord.discord.user_id > 0);
    let money = sdk.user().money(UserOptions::default()).await?;
    assert!(money.money.wallet >= 0 && money.money.points >= 0);
    let bars = sdk.user().bars(UserOptions::default()).await?;
    assert!(bars.bars.energy.maximum > 0 && bars.bars.life.maximum > 0);
    let cooldowns = sdk.user().cooldowns(UserOptions::default()).await?;
    assert!(
        cooldowns.cooldowns.booster >= 0
            && cooldowns.cooldowns.drug >= 0
            && cooldowns.cooldowns.medical >= 0
    );
    let casino = sdk.user().casino().await?;
    assert!(casino.casino.tokens >= 0);
    let inventory = sdk
        .user()
        .inventory(
            UserOptions::default().with_base(
                BaseOptions::default()
                    .with_cat("Other")
                    .with_limit(1)
                    .with_offset(0),
            ),
        )
        .await?;
    assert!(!inventory.inventory.items.is_empty() || inventory._metadata.total.is_some());
    let ongoing_trades = sdk
        .user()
        .trades(
            UserOptions::default()
                .with_base(BaseOptions::default().with_cat("ongoing").with_limit(1)),
        )
        .await?;
    let _ = &ongoing_trades._metadata.links;
    let travel = sdk.user().travel(UserOptions::default()).await?;
    assert!(travel.travel.time_left >= 0);
    // Requires a Limited access key.
    let travelinventory = sdk.user().travelinventory(UserOptions::default()).await?;
    let capacity = &travelinventory.travelinventory.capacity;
    assert!(capacity.base >= 0 && capacity.special >= 0);
    assert!(
        travelinventory
            .travelinventory
            .inventory
            .iter()
            .filter_map(|slot| slot.item.as_ref())
            .all(|item| item.id > 0 && !item.name.is_empty())
    );
    let generated_travelinventory = sdk
        .openapi()
        .get_my_travel_inventory(
            GetMyTravelInventoryParams::default(),
            ExecutionOptions::default(),
        )
        .await?;
    assert_eq!(
        generated_travelinventory.travelinventory.capacity,
        travelinventory.travelinventory.capacity
    );
    // Strict decoding through the generated job union (including JobPosition*Enum) is the check.
    sdk.openapi()
        .get_my_job(GetMyJobParams::default(), ExecutionOptions::default())
        .await?;
    let batched = sdk
        .user()
        .raw_selections(
            ["travelinventory", "job", "timestamp"],
            UserOptions::default(),
        )
        .await?;
    assert!(batched.get("travelinventory").is_some());
    assert!(batched.get("job").is_some());

    let mut trade_id = ongoing_trades.trades.first().map(|trade| trade.id);
    if trade_id.is_none() {
        let finished_trades = sdk
            .user()
            .trades(
                UserOptions::default()
                    .with_base(BaseOptions::default().with_cat("finished").with_limit(1)),
            )
            .await?;
        trade_id = finished_trades.trades.first().map(|trade| trade.id);
    }

    if let Some(trade_id) = trade_id {
        let trade = sdk
            .user()
            .trade(UserOptions::default().with_trade_id(trade_id.to_string()))
            .await?;
        assert_eq!(trade.trade.id, trade_id);
    }
    let user_faction = match sdk.user().faction(&user_id).await {
        Ok(user_faction) => user_faction,
        Err(error) if is_torn_live_environment_skip(&error) => {
            eprintln!("skipping faction live smoke checks while resolving user faction: {error}");
            torn_sdk::models::generated::openapi::UserFactionResponse { faction: None }
        }
        Err(error) => return Err(Box::<dyn std::error::Error>::from(error)),
    };
    if let Some(faction_id) = user_faction.faction.as_ref().map(|faction| faction.id) {
        'faction_smoke: {
            let faction = match sdk
                .faction()
                .basic(FactionOptions::default().with_id(faction_id.to_string()))
                .await
            {
                Ok(faction) => faction,
                Err(error) if is_torn_live_environment_skip(&error) => {
                    skip_faction_live_check("basic", faction_id);
                    break 'faction_smoke;
                }
                Err(error) => return Err(Box::<dyn std::error::Error>::from(error)),
            };
            assert_eq!(faction.basic.id, faction_id);
            let faction_lookup = match sdk.faction().lookup(FactionOptions::default()).await {
                Ok(lookup) => lookup,
                Err(error) if is_torn_live_environment_skip(&error) => {
                    skip_faction_live_check("lookup", faction_id);
                    break 'faction_smoke;
                }
                Err(error) => return Err(Box::<dyn std::error::Error>::from(error)),
            };
            assert!(
                faction_lookup
                    .selections
                    .iter()
                    .any(|selection| serde_json::to_value(selection).unwrap() == "armor")
            );
            assert!(
                faction_lookup
                    .selections
                    .iter()
                    .any(|selection| serde_json::to_value(selection).unwrap() == "crimeexp")
            );
            let territorywars = match sdk
                .faction()
                .territorywars(
                    FactionOptions::default().with_base(BaseOptions::default().with_limit(1)),
                )
                .await
            {
                Ok(territorywars) => territorywars,
                Err(error) if is_torn_live_environment_skip(&error) => {
                    skip_faction_live_check("territorywars", faction_id);
                    break 'faction_smoke;
                }
                Err(error) => return Err(Box::<dyn std::error::Error>::from(error)),
            };
            let _ = territorywars.territorywars.len();
            let rankedwars = match sdk
                .faction()
                .rankedwars(
                    FactionOptions::default()
                        .with_base(BaseOptions::default().with_limit(1))
                        .with_id(faction_id.to_string()),
                )
                .await
            {
                Ok(rankedwars) => rankedwars,
                Err(error) if is_torn_live_environment_skip(&error) => {
                    skip_faction_live_check("rankedwars", faction_id);
                    break 'faction_smoke;
                }
                Err(error) => return Err(Box::<dyn std::error::Error>::from(error)),
            };
            let _ = &rankedwars._metadata.links;
            let raids = match sdk
                .faction()
                .raids(FactionOptions::default().with_base(BaseOptions::default().with_limit(1)))
                .await
            {
                Ok(raids) => raids,
                Err(error) if is_torn_live_environment_skip(&error) => {
                    skip_faction_live_check("raids", faction_id);
                    break 'faction_smoke;
                }
                Err(error) => return Err(Box::<dyn std::error::Error>::from(error)),
            };
            let _ = &raids._metadata.links;

            if let Some(raid_war_id) = raids.raids.first().map(|raid| raid.id) {
                let raidreport = match sdk
                    .faction()
                    .raidreport(FactionOptions::default().with_raid_war_id(raid_war_id.to_string()))
                    .await
                {
                    Ok(raidreport) => raidreport,
                    Err(error) if is_torn_live_environment_skip(&error) => {
                        skip_faction_live_check("raidreport", faction_id);
                        break 'faction_smoke;
                    }
                    Err(error) => return Err(Box::<dyn std::error::Error>::from(error)),
                };
                assert_eq!(raidreport.raidreport.id, raid_war_id);
            }

            if let Some(ranked_war_id) = rankedwars.rankedwars.first().map(|war| war.id) {
                let rankedwarreport = match sdk
                    .faction()
                    .rankedwarreport(
                        FactionOptions::default().with_ranked_war_id(ranked_war_id.to_string()),
                    )
                    .await
                {
                    Ok(rankedwarreport) => rankedwarreport,
                    Err(error) if is_torn_live_environment_skip(&error) => {
                        skip_faction_live_check("rankedwarreport", faction_id);
                        break 'faction_smoke;
                    }
                    Err(error) => return Err(Box::<dyn std::error::Error>::from(error)),
                };
                assert_eq!(rankedwarreport.rankedwarreport.id, ranked_war_id);
            }

            if let Some(territory_war_id) = territorywars.territorywars.first().map(|war| war.id) {
                let territorywarreport = match sdk
                    .faction()
                    .territorywarreport(
                        FactionOptions::default()
                            .with_territory_war_id(territory_war_id.to_string()),
                    )
                    .await
                {
                    Ok(territorywarreport) => territorywarreport,
                    Err(error) if is_torn_live_environment_skip(&error) => {
                        skip_faction_live_check("territorywarreport", faction_id);
                        break 'faction_smoke;
                    }
                    Err(error) => return Err(Box::<dyn std::error::Error>::from(error)),
                };
                assert_eq!(territorywarreport.territorywarreport.id, territory_war_id);
            }
        }
    }
    let user_job = sdk.user().job(UserOptions::default()).await?;
    if let Some(UserJobResponseJob::Variant1(company_job)) = user_job.job {
        let company_lookup = sdk.company().lookup(CompanyOptions::default()).await?;
        assert!(
            company_lookup
                .selections
                .iter()
                .any(|selection| serde_json::to_value(selection).unwrap() == "profile")
        );
        let company_timestamp = sdk.company().timestamp(CompanyOptions::default()).await?;
        assert!(company_timestamp.timestamp > 0);

        let company_id = company_job.id;
        let company_options = CompanyOptions::default().with_id(company_id.to_string());
        let company_profile = sdk.company().profile(company_options.clone()).await?;
        assert!(company_profile.company.id.is_some());
        let company_employees = sdk.company().employees(company_options.clone()).await?;
        assert!(
            company_employees.company_employees.is_some()
                || !company_employees.employees.is_empty()
        );
        let company_stock = sdk.company().stock(company_options.clone()).await?;
        let _ = company_stock.stock.len();
    }
    let itemmarket = sdk
        .market()
        .itemmarket(
            torn_sdk::MarketOptions::default()
                .with_base(torn_sdk::BaseOptions::default().with_limit(1))
                .with_id(item_id),
        )
        .await?;
    assert!(itemmarket.itemmarket.item.id > 0);
    let key_info = sdk.key().info(torn_sdk::KeyOptions::default()).await?;
    assert!(key_info.info.access.level >= 0);
    let calendar = sdk.torn().calendar(TornOptions::default()).await?;
    assert!(!calendar.calendar.events.is_empty() || !calendar.calendar.competitions.is_empty());
    let raw_forum_lookup = sdk
        .forum()
        .lookup_raw(torn_sdk::ForumOptions::default())
        .await?;
    assert!(!raw_forum_lookup.selections.is_empty());
    let raw_property_lookup = sdk
        .property()
        .lookup_raw(torn_sdk::PropertyOptions::default())
        .await?;
    assert!(!raw_property_lookup.selections.is_empty());
    let raw_racing_lookup = sdk
        .racing()
        .lookup_raw(torn_sdk::RacingOptions::default())
        .await?;
    assert!(!raw_racing_lookup.selections.is_empty());

    Ok(())
}

#[tokio::test]
#[ignore = "requires real Torn credentials; run with --ignored and env vars set"]
async fn live_runtime_v2_to_v1_fallback_smoke() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();
    let Some(api_key) = live_api_key() else {
        return Ok(());
    };
    let user_id = get_env("TORN_LIVE_TEST_USER_ID").unwrap_or_else(|| "3637232".to_string());
    let require_runtime_fallback = matches!(
        get_env("TORN_LIVE_TEST_REQUIRE_RUNTIME_FALLBACK")
            .as_deref()
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("1" | "true" | "yes")
    );

    let client = TornClient::from_capabilities_file(
        capabilities_path(),
        vec![api_key],
        test_executor_config(),
    )?;

    let report = client
        .get_user_data(
            vec!["networth"],
            DataRequestOptions::default()
                .with_id(user_id)
                .with_filter("limit", "1"),
        )
        .await?;

    let saw_runtime_v2_to_v1 = report
        .calls
        .iter()
        .any(|call| call.fallback && call.api_version == ApiVersion::V1);
    let saw_any_v1 = report
        .calls
        .iter()
        .any(|call| call.api_version == ApiVersion::V1);

    if require_runtime_fallback {
        assert!(
            saw_runtime_v2_to_v1,
            "expected runtime v2->v1 fallback for networth when TORN_LIVE_TEST_REQUIRE_RUNTIME_FALLBACK=true"
        );
    } else {
        // Networth may be routed straight to v1 by capabilities or served by v2 depending on rollout state.
        assert!(
            saw_any_v1
                || report
                    .calls
                    .iter()
                    .any(|call| call.api_version == ApiVersion::V2)
        );
    }

    Ok(())
}

#[tokio::test]
#[ignore = "requires real Torn credentials; run with --ignored and env vars set"]
async fn live_spec_6_15_7_changed_selections_smoke() -> Result<(), Box<dyn std::error::Error>> {
    use torn_sdk::models::generated::openapi::RacingRacesCategoryEnum;
    use torn_sdk::pagination::PageOptions;
    use torn_sdk::wrapper::generated::{
        GetMyAttacksParams, GetMyGymParams, GetMyLogsParams, GetRacingRacesParams,
        GetTornAttackLogParams, GetTornCalendarParams,
    };
    let _ = dotenvy::dotenv();
    let Some(api_key) = live_api_key() else {
        return Ok(());
    };
    let client = TornClient::from_capabilities_file(
        capabilities_path(),
        vec![api_key],
        test_executor_config(),
    )?;
    let sdk = TornSdk::new(client);

    // user/gym: Torn 6.15.7 adds the required `unlocked_gyms` list.
    let gym = sdk.user().gym(UserOptions::default()).await?;
    assert!(!gym.gym.unlocked_gyms.is_empty());
    assert!(
        gym.gym
            .unlocked_gyms
            .iter()
            .all(|unlocked| unlocked.id > 0 && !unlocked.name.is_empty())
    );
    let generated_gym = sdk
        .openapi()
        .get_my_gym(GetMyGymParams::default(), ExecutionOptions::default())
        .await?;
    assert_eq!(generated_gym.gym.id, gym.gym.id);
    let batched = sdk
        .user()
        .raw_selections(["gym", "timestamp"], UserOptions::default())
        .await?;
    assert!(batched.get("gym").unwrap()["unlocked_gyms"].is_array());

    // torn/calendar: required earliest_start, latest_end and fixed_start_time.
    let calendar = sdk
        .openapi()
        .get_torn_calendar(
            GetTornCalendarParams::default(),
            ExecutionOptions::default(),
        )
        .await?;
    let activities: Vec<_> = calendar
        .calendar
        .competitions
        .iter()
        .chain(calendar.calendar.events.iter())
        .collect();
    assert!(!activities.is_empty());
    // Personal-time events have their own start/end; earliest_start/latest_end bound the window.
    assert!(activities.iter().all(
        |activity| activity.earliest_start > 0 && activity.latest_end > activity.earliest_start
    ));

    // racing/races: the new `available` category.
    let races = sdk
        .openapi()
        .get_racing_races(
            GetRacingRacesParams {
                cat: Some(RacingRacesCategoryEnum::Available),
                limit: Some(5),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await?;
    assert!(races.races.len() <= 5);
    let facade_races = sdk
        .racing()
        .races(
            torn_sdk::RacingOptions::default()
                .with_base(BaseOptions::default().with_cat("available").with_limit(5)),
        )
        .await?;
    assert!(facade_races.races.len() <= 5);

    // user/log: `_metadata.nanostamp` cursor and prev-link paging (requires a Full key).
    let logs = sdk
        .openapi()
        .get_my_logs(
            GetMyLogsParams {
                limit: Some(3),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await?;
    if !logs.log.is_empty() {
        assert!(logs._metadata.nanostamp.is_some());
        let mut pager = sdk.openapi().get_my_logs_pages(
            GetMyLogsParams {
                limit: Some(3),
                ..Default::default()
            },
            PageOptions::default().backwards().with_max_pages(2),
        )?;
        while let Some(page) = pager.next_page().await {
            page?;
        }
        assert!(pager.pages_fetched() >= 1);
    }

    // torn/attacklog: named participant/item schemas (stealthed entries are all-null).
    let attacks = sdk
        .openapi()
        .get_my_attacks(
            GetMyAttacksParams {
                limit: Some(1),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await?;
    if let Some(attack) = attacks.attacks.first() {
        let log = sdk
            .openapi()
            .get_torn_attack_log(
                GetTornAttackLogParams::new(attack.code.clone()),
                ExecutionOptions::default(),
            )
            .await?;
        assert!(
            log.attacklog
                .log
                .iter()
                .filter_map(|entry| entry.attacker.as_ref())
                .all(|attacker| attacker.id > 0)
        );
    }
    Ok(())
}

fn is_torn_code(error: &SdkError, expected: i64) -> bool {
    matches!(
        error,
        SdkError::Client(ClientError::Executor(ExecutorError::Api { code: Some(code), .. }))
            if *code == expected
    )
}

#[tokio::test]
#[ignore = "requires real Torn credentials; run with --ignored and env vars set"]
async fn live_spec_6_21_new_selections_smoke() -> Result<(), Box<dyn std::error::Error>> {
    use torn_sdk::models::generated::openapi::{
        GetMyHonorsResponse, GetMyMedalsResponse, MarketAuctionHouseCategory, UserHonorsCategory,
        UserMedalsCategory,
    };
    use torn_sdk::wrapper::generated::{
        GetKeyInfoParams, GetMarketAuctionHouseParams, GetMarketItemHistoryParams,
        GetMarketPointsHistoryParams, GetMyCriminalRecordParams, GetMyFactionHeadlinesParams,
        GetMyHonorsParams, GetMyMedalsParams, GetTornHeadlinesParams,
    };
    let _ = dotenvy::dotenv();
    let Some(api_key) = live_api_key() else {
        return Ok(());
    };
    let client = TornClient::from_capabilities_file(
        capabilities_path(),
        vec![api_key],
        test_executor_config(),
    )?;
    let sdk = TornSdk::new(client);
    let user_id = get_env("TORN_LIVE_TEST_USER_ID").unwrap_or_else(|| "1".into());

    // torn/headlines (public) and its facade.
    let headlines = sdk
        .openapi()
        .get_torn_headlines(
            GetTornHeadlinesParams::default(),
            ExecutionOptions::default(),
        )
        .await?;
    assert!(headlines.headlines.iter().all(|h| !h.headline.is_empty()));
    sdk.torn().headlines(TornOptions::default()).await?;

    // market history endpoints (public, paginated).
    let points = sdk
        .openapi()
        .get_market_points_history(
            GetMarketPointsHistoryParams {
                limit: Some(3),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await?;
    assert!(points.pointshistory.len() <= 3);
    let items = sdk
        .openapi()
        .get_market_item_history(
            GetMarketItemHistoryParams {
                limit: Some(3),
                ..GetMarketItemHistoryParams::new(206)
            },
            ExecutionOptions::default(),
        )
        .await?;
    assert!(items.itemhistory.len() <= 3);

    // market/auctionhouse?cat=ongoing exposes the cache timestamp and delay.
    let ongoing = sdk
        .openapi()
        .get_market_auction_house(
            GetMarketAuctionHouseParams {
                cat: Some(MarketAuctionHouseCategory::Ongoing),
                limit: Some(2),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await?;
    assert!(ongoing.auctionhouse_timestamp.is_some());

    // user selections that left the v1 fallback, plus the new auctionhouse (Limited key).
    let record = sdk
        .openapi()
        .get_my_criminal_record(
            GetMyCriminalRecordParams::default(),
            ExecutionOptions::default(),
        )
        .await?;
    let _ = record.criminalrecord;
    sdk.user()
        .criminalrecord(UserOptions::default().with_id(user_id.clone()))
        .await?;
    sdk.user().display(UserOptions::default()).await?;
    sdk.user().bazaar(UserOptions::default()).await?;
    sdk.user()
        .auctionhouse(UserOptions::default().with_base(BaseOptions::default().with_limit(3)))
        .await?;
    let batched = sdk
        .user()
        .raw_selections(
            ["criminalrecord", "display", "timestamp"],
            UserOptions::default(),
        )
        .await?;
    assert!(batched.get("criminalrecord").is_some());

    // honors/medals categories return the detailed shape.
    let honors = sdk
        .openapi()
        .get_my_honors(
            GetMyHonorsParams {
                cat: Some(UserHonorsCategory::Latest),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await?;
    assert!(matches!(honors, GetMyHonorsResponse::Variant1(_)));
    let medals = sdk
        .openapi()
        .get_my_medals(
            GetMyMedalsParams {
                cat: Some(UserMedalsCategory::Latest),
                ..Default::default()
            },
            ExecutionOptions::default(),
        )
        .await?;
    assert!(matches!(medals, GetMyMedalsResponse::Variant1(_)));
    sdk.user()
        .honors_detailed(UserHonorsCategory::Latest, UserOptions::default())
        .await?;

    // key/info access flags are required booleans now.
    let info = sdk
        .openapi()
        .get_key_info(GetKeyInfoParams::default(), ExecutionOptions::default())
        .await?;
    let _ = (
        info.info.access.sensitive_data,
        info.info.access.legacy_permissions,
    );

    // Faction-only selections: code 7 (no faction / no faction API access) is an expected skip.
    match sdk
        .openapi()
        .get_my_faction_headlines(
            GetMyFactionHeadlinesParams::default(),
            ExecutionOptions::default(),
        )
        .await
    {
        Ok(response) => assert!(response.headlines.iter().all(|h| !h.r#type.is_empty())),
        Err(error) if is_torn_code(&error, 7) || is_torn_live_environment_skip(&error) => {
            eprintln!("skipping faction/headlines: {error}");
        }
        Err(error) => return Err(error.into()),
    }
    match sdk
        .faction()
        .ochistory(FactionOptions::default().with_crime_id("1"))
        .await
    {
        Ok(_) => {}
        Err(error) if is_torn_code(&error, 7) || is_torn_live_environment_skip(&error) => {
            eprintln!("skipping faction/ochistory: {error}");
        }
        Err(error) => return Err(error.into()),
    }
    Ok(())
}
