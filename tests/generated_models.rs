//! Regression coverage for generated schema composition, unions, and wire types.
use serde_json::json;
use torn_sdk::models::generated::openapi::*;

#[test]
fn equipment_flattens_inheritance_and_preserves_nullable_fields() {
    let payload = json!({"uid": 123, "stats": null, "bonuses": [], "rarity": null,
        "id": 1, "name": "Test", "type": "Weapon", "sub_type": null,
        "slot": 1, "mods": [], "ammo": null});
    let equipment: UserEquipment = serde_json::from_value(payload.clone()).unwrap();
    assert_eq!(equipment.id, 1);
    assert_eq!(equipment.slot, 1);
    assert!(equipment.ammo.is_none());
    assert_eq!(serde_json::to_value(equipment).unwrap(), payload);
}

#[test]
fn trade_items_choose_the_correct_typed_union_branch() {
    let money = json!({"user_id": 1, "type": "Money", "details": {"amount": 9000000000_i64}});
    let item: TradeItem = serde_json::from_value(money.clone()).unwrap();
    assert_eq!(serde_json::to_value(item).unwrap(), money);
    let nap = json!({"user_id": 1, "type": "NAP", "details": {"days": 30, "factions": []}});
    let item: TradeItem = serde_json::from_value(nap.clone()).unwrap();
    assert_eq!(serde_json::to_value(item).unwrap(), nap);
    // A shape no variant accepts is kept as `Unknown` (strict decoding rejects it).
    let odd = json!({"user_id":1,"type":"Money","details":{"amount":"invalid"}});
    assert!(matches!(
        serde_json::from_value::<TradeItem>(odd.clone()).unwrap(),
        TradeItem::Unknown(_)
    ));
    assert!(torn_sdk::decode::decode_strict::<TradeItem>(&odd).is_err());
}

#[test]
fn numeric_api_error_codes_remain_numbers() {
    let value = json!({"code": 0, "error": "Unknown error"});
    let error: ApiError = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(error).unwrap(), value);
    // Open enums: tolerant decoding keeps an unexpected code, strict decoding rejects it,
    // and union discrimination still prefers the variant whose discriminator is known.
    let lenient: ErrorUnknown =
        serde_json::from_value(json!({"code":1,"error":"Wrong code"})).unwrap();
    assert_eq!(lenient.code, ErrorUnknownCode::Unknown(1));
    assert!(
        torn_sdk::decode::decode_strict::<ErrorUnknown>(&json!({"code":1,"error":"Wrong code"}))
            .is_err()
    );
    let key_empty: ApiError = serde_json::from_value(json!({"code":1,"error":"x"})).unwrap();
    assert!(matches!(key_empty, ApiError::Variant2(_)));
}

#[test]
fn unknown_enum_values_decode_and_round_trip() {
    let result: FactionTerritoryWarResultEnum =
        serde_json::from_value(json!("end_with_orbital_laser")).unwrap();
    assert_eq!(
        result,
        FactionTerritoryWarResultEnum::Unknown("end_with_orbital_laser".into())
    );
    assert!(!result.is_known());
    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        json!("end_with_orbital_laser")
    );
    assert!(FactionTerritoryWarResultEnum::KNOWN_VALUES.contains(&"end_with_dirty_bomb"));
    let territory: FactionTerritoryEnum = serde_json::from_value(json!("ZZZ")).unwrap();
    assert_eq!(territory.as_str(), "ZZZ");
    // A spec value literally named "Unknown" is renamed so the catch-all stays `Unknown(raw)`.
    let setting: ReviveSetting = serde_json::from_value(json!("Unknown")).unwrap();
    assert_eq!(setting, ReviveSetting::UnknownValue);
    assert!(setting.is_known());
}

#[test]
fn spec_overrides_apply_wire_name_and_type_changes() {
    // The three 6.21 `optional` overrides were fixed upstream and are gone;
    // the shared file now renames TornItemStatsResponse.itemdetails (sent as `itemstats`) and
    // retypes TornItemStats.name as a plain string.
    assert!(SPEC_OVERRIDES.contains(&("TornItemStatsResponse", "itemdetails", "wire_name")));
    assert!(SPEC_OVERRIDES.contains(&("TornItemStats", "name", "type")));
    // 6.24.1 compatibility relaxations: stored key-log rows and reward items predating the new
    // required fields, and the January 1, 2027 torn/stats communication shape.
    for (schema, property) in [
        ("KeyLogResponse", "is_cached"),
        ("KeyLogResponse", "parameters"),
        ("FactionCrimeRewardItem", "uids"),
        ("FactionCrimeRewardPayout", "amount"),
        ("FactionCrimeUser", "name"),
        ("TornCityStatsResponse", "mails_friends"),
        ("TornCityStatsResponse", "mails_coworkers"),
        ("TornCityStatsResponse", "mails_spouses"),
    ] {
        assert!(SPEC_OVERRIDES.contains(&(schema, property, "optional")));
    }
    assert_eq!(SPEC_OVERRIDES.len(), 11);
    // TornHalloweenUpgrade.type is gone from the spec and UserTrade.items is optional upstream.
    let upgrade =
        json!({"id":1,"name":"Basket","description":"d","flavor":"f","cost":5,"requirement":0});
    torn_sdk::decode::decode_strict::<TornHalloweenUpgrade>(&upgrade)
        .expect("upgrade without type is valid at 6.22.0");
}

fn live_itemstats() -> serde_json::Value {
    json!({"itemstats":[{"id":247,"uid":123456,"name":"Katana","type":"Weapon",
        "sub_type":"Slashing","stats":[{"id":1,"title":"Damage","value":60}]}]})
}

#[test]
fn itemstats_wire_name_decodes_in_tolerant_and_strict_mode() {
    use torn_sdk::decode::{DecodeMode, decode_strict, decode_with_mode};
    let live = live_itemstats();
    for mode in [DecodeMode::Tolerant, DecodeMode::Strict] {
        let decoded: TornItemStatsResponse =
            decode_with_mode(&live, mode).unwrap_or_else(|e| panic!("{mode:?}: {e}"));
        assert_eq!(decoded.itemdetails.len(), 1);
        assert_eq!(decoded.itemstats()[0].name, "Katana");
        assert_eq!(decoded.itemstats()[0].id, 247);
        // Serialization emits the wire name.
        assert_eq!(serde_json::to_value(&decoded).unwrap(), live);
    }
    decode_strict::<TornItemStatsResponse>(&live).expect("strict accepts the live shape");
    // The spec name keeps decoding in both modes (both names accepted).
    let spec_shaped = json!({"itemdetails": live["itemstats"].clone()});
    for mode in [DecodeMode::Tolerant, DecodeMode::Strict] {
        let decoded: TornItemStatsResponse = decode_with_mode(&spec_shaped, mode).unwrap();
        assert_eq!(decoded.itemdetails[0].name, "Katana");
        assert_eq!(serde_json::to_value(&decoded).unwrap(), live);
    }
}

#[test]
fn generic_multi_selection_response_preserves_all_selected_envelopes() {
    let payload = json!({"discord":{"discord_id":"123456789012345678","user_id": 1}, "timestamp":123, "_metadata":{"links":{"next":null,"prev":null},"total":42}});
    let response: GetUserGenericResponse = serde_json::from_value(payload.clone()).unwrap();
    assert_eq!(response.discord.unwrap().user_id, 1);
    assert_eq!(response.timestamp, Some(123));
    assert_eq!(response._metadata.unwrap().total, Some(42));
}

#[test]
fn search_response_has_typed_pagination_and_optional_total() {
    let response: UserSearchResponse = serde_json::from_value(
        json!({"search": [], "_metadata":{"links":{"next":null,"prev":null}}}),
    )
    .unwrap();
    assert!(response.search.is_empty());
    assert!(response._metadata.total.is_none());
}

#[test]
fn required_nullable_fields_require_explicit_presence() {
    let value = json!({"next":null,"prev":null});
    let links: RequestLinks = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(links).unwrap(), value);
    assert!(serde_json::from_value::<RequestLinks>(json!({"next":null})).is_err());
}

#[test]
fn simplified_and_detailed_revives_preserve_distinct_nested_records() {
    let common = json!({"id":1,"success_chance":99.0,"result":"success","timestamp":123,
        "reviver":{"id":2,"name":"Reviver","faction":null,"skill":null},
        "target":{"id":3,"name":"Target","faction":null,"hospital_reason":"test",
            "early_discharge":false,"last_action":123,"online_status":"Offline"}});
    let detailed: GetUserGenericResponse =
        serde_json::from_value(json!({"revives":[common.clone()]})).unwrap();
    assert_eq!(
        serde_json::to_value(detailed).unwrap()["revives"][0],
        common
    );
    let simplified = json!({"id":1,"success_chance":99.0,"result":"success","timestamp":123,
        "reviver":{"id":2,"faction_id":null},
        "target":{"id":3,"faction_id":null,"hospital_reason":"test",
            "early_discharge":false,"last_action":123,"online_status":"Offline"}});
    let response: GetUserGenericResponse =
        serde_json::from_value(json!({"revives":[simplified.clone()]})).unwrap();
    assert_eq!(
        serde_json::to_value(response).unwrap()["revives"][0],
        simplified
    );
}

#[test]
fn travel_inventory_slots_require_explicit_nullable_item_and_uid() {
    let empty = json!({"id": 1, "item": null});
    let slot: UserTravelInventorySlot = serde_json::from_value(empty.clone()).unwrap();
    assert!(slot.item.is_none());
    assert_eq!(serde_json::to_value(slot).unwrap(), empty);
    assert!(serde_json::from_value::<UserTravelInventorySlot>(json!({"id": 1})).is_err());

    let item = json!({"id": 738, "uid": null, "name": "Blood Bag : O+", "type": "Medical",
        "is_equipped": false, "is_faction_owned": false, "is_permanent": false});
    let decoded: UserTravelInventoryItem = serde_json::from_value(item.clone()).unwrap();
    assert!(decoded.uid.is_none());
    assert!(!decoded.is_permanent);
    assert_eq!(serde_json::to_value(decoded).unwrap(), item);
    let mut missing_uid = item;
    missing_uid.as_object_mut().unwrap().remove("uid");
    assert!(serde_json::from_value::<UserTravelInventoryItem>(missing_uid).is_err());
}

#[test]
fn travel_inventory_is_a_typed_user_selection() {
    let selection: UserSelectionNameVariant1 =
        serde_json::from_value(json!("travelinventory")).unwrap();
    assert_eq!(selection, UserSelectionNameVariant1::Travelinventory);
    assert_eq!(
        serde_json::to_value(UserSelectionName::Variant1(selection)).unwrap(),
        json!("travelinventory")
    );
}

#[test]
fn spec_6_15_enum_additions_round_trip() {
    let dealer: JobPositionCasinoEnum = serde_json::from_value(json!("Dealer")).unwrap();
    assert_eq!(dealer, JobPositionCasinoEnum::Dealer);
    assert_eq!(serde_json::to_value(dealer).unwrap(), json!("Dealer"));
    let result: FactionTerritoryWarResultEnum =
        serde_json::from_value(json!("end_with_dirty_bomb")).unwrap();
    assert_eq!(result, FactionTerritoryWarResultEnum::EndWithDirtyBomb);
    assert_eq!(
        serde_json::to_value(result).unwrap(),
        json!("end_with_dirty_bomb")
    );
    assert_eq!(
        serde_json::from_value::<JobPositionCasinoEnum>(json!("Casino President")).unwrap(),
        JobPositionCasinoEnum::CasinoPresident
    );
}

#[test]
fn facade_profile_accepts_new_donator_status() {
    use torn_sdk::models::manual::user::UserProfileBundle;
    let bundle: UserProfileBundle = serde_json::from_value(
        json!({"profile": {"id": 1, "donator_status": "Patron", "revive_setting": "Nobody new"}}),
    )
    .unwrap();
    assert_eq!(
        bundle.profile.donator_status,
        Some(UserDonatorStatusEnum::Unknown("Patron".into()))
    );
    assert!(!bundle.profile.revive_setting.unwrap().is_known());
}

#[test]
fn unlocked_gyms_are_required_and_typed() {
    let gym = json!({"id": 26, "name": "Frontline Fitness",
        "unlocked_gyms": [{"id": 25, "name": "Balboas Gym", "available": false}]});
    let decoded: UserGymResponseGym = serde_json::from_value(gym.clone()).unwrap();
    let unlocked: &UserUnlockedGym = &decoded.unlocked_gyms[0];
    assert_eq!((unlocked.id, unlocked.available), (25, false));
    assert_eq!(serde_json::to_value(&decoded).unwrap(), gym);
    assert!(serde_json::from_value::<UserGymResponseGym>(json!({"id": 26, "name": "x"})).is_err());
    assert!(
        serde_json::from_value::<UserUnlockedGym>(json!({"id": 1, "name": "Premier Fitness"}))
            .is_err()
    );
}

#[test]
fn calendar_activity_requires_time_window_and_fixed_start_time() {
    let activity = json!({"title": "St Patrick's Day", "description": "x",
        "start": 1773705600, "end": 1773791999, "earliest_start": 1773655200,
        "latest_end": 1773849599, "fixed_start_time": false});
    let decoded: TornCalendarActivity = serde_json::from_value(activity.clone()).unwrap();
    assert_eq!(decoded.earliest_start, 1_773_655_200);
    assert_eq!(decoded.latest_end, 1_773_849_599);
    assert!(!decoded.fixed_start_time);
    assert_eq!(serde_json::to_value(decoded).unwrap(), activity);
    for field in ["earliest_start", "latest_end", "fixed_start_time"] {
        let mut missing = activity.clone();
        missing.as_object_mut().unwrap().remove(field);
        assert!(
            serde_json::from_value::<TornCalendarActivity>(missing).is_err(),
            "{field} is required"
        );
    }
}

#[test]
fn attack_log_participants_are_required_nullable_and_item_is_optional_nullable() {
    let stealthed = json!({"text": "Someone hit PlayerB", "timestamp": 1, "action": "hit",
        "icon": "attacking-events-hit", "attacker": null, "defender": null, "attacker_item": null});
    let decoded: AttackLog = serde_json::from_value(stealthed.clone()).unwrap();
    assert!(decoded.attacker.is_none() && decoded.defender.is_none());
    assert!(decoded.attacker_item.is_none());
    let mut absent_item = stealthed.clone();
    absent_item.as_object_mut().unwrap().remove("attacker_item");
    assert!(serde_json::from_value::<AttackLog>(absent_item).is_ok());
    let mut missing_attacker = stealthed;
    missing_attacker.as_object_mut().unwrap().remove("attacker");
    assert!(serde_json::from_value::<AttackLog>(missing_attacker).is_err());

    let attacker: AttackLogAttacker =
        serde_json::from_value(json!({"id": 1, "name": "PlayerA", "item": null})).unwrap();
    assert!(attacker.item.is_none());
    assert!(serde_json::from_value::<AttackLogAttacker>(json!({"id": 1, "name": "A"})).is_err());
    let item: AttackLogItem =
        serde_json::from_value(json!({"id": 177, "name": "Cobra Derringer"})).unwrap();
    assert_eq!(item.id, 177);
    assert!(serde_json::from_value::<AttackLogItem>(json!({"id": 177})).is_err());
    let defender: AttackLogDefender =
        serde_json::from_value(json!({"id": 2, "name": "PlayerB"})).unwrap();
    assert_eq!(defender.name, "PlayerB");
}

#[test]
fn stock_analysis_restock_timestamp_is_required_nullable() {
    let entry = json!({"country": "Mexico", "item": {"id": 258, "name": "Jaguar Plushie",
        "stock": 0, "price": 10000, "value": 36500, "due": null},
        "trip_duration": 1560, "hourly_profit": 1015384, "restock_timestamp": null});
    let decoded: ReportStockAnalysisItemsItem = serde_json::from_value(entry.clone()).unwrap();
    assert_eq!(decoded.restock_timestamp, None);
    assert_eq!(decoded.item.stock, 0);
    assert_eq!(serde_json::to_value(&decoded).unwrap(), entry);
    let mut restocking = entry.clone();
    restocking["restock_timestamp"] = json!(1794231200);
    let decoded: ReportStockAnalysisItemsItem = serde_json::from_value(restocking).unwrap();
    assert_eq!(decoded.restock_timestamp, Some(1_794_231_200));
    let mut missing = entry;
    missing.as_object_mut().unwrap().remove("restock_timestamp");
    assert!(serde_json::from_value::<ReportStockAnalysisItemsItem>(missing).is_err());
}

#[test]
fn racing_races_category_enum_round_trips_and_race_type_enum_remains() {
    for (value, expected) in [
        ("official", RacingRacesCategoryEnum::Official),
        ("custom", RacingRacesCategoryEnum::Custom),
        ("available", RacingRacesCategoryEnum::Available),
    ] {
        let decoded: RacingRacesCategoryEnum = serde_json::from_value(json!(value)).unwrap();
        assert_eq!(decoded, expected);
        assert!(decoded.is_known());
        assert_eq!(serde_json::to_value(decoded).unwrap(), json!(value));
    }
    let cat: GetRacingGenericCatParameter = serde_json::from_value(json!("available")).unwrap();
    assert_eq!(
        cat,
        GetRacingGenericCatParameter::Variant1(RacingRacesCategoryEnum::Available)
    );
    let params: torn_sdk::wrapper::generated::GetRacingRacesParams =
        serde_json::from_value(json!({"cat": "available"})).unwrap();
    assert_eq!(params.cat, Some(RacingRacesCategoryEnum::Available));
    assert_eq!(
        serde_json::from_value::<RacingRaceTypeEnum>(json!("custom")).unwrap(),
        RacingRaceTypeEnum::Custom
    );
}

#[test]
fn log_metadata_carries_the_nanostamp_cursor() {
    let metadata: RequestMetadataWithLinksAndNanostamp = serde_json::from_value(json!({
        "links": {"prev": "https://api.torn.com/v2/user/log?&limit=3&nanostamp=1794235873988461998", "next": null},
        "nanostamp": "1794235873988461998"}))
    .unwrap();
    assert_eq!(metadata.nanostamp.as_deref(), Some("1794235873988461998"));
}

#[test]
fn spec_6_21_enums_round_trip_and_stay_open() {
    fn round_trip<T>(values: &[&str])
    where
        T: serde::de::DeserializeOwned + serde::Serialize + torn_sdk::models::support::OpenEnum,
    {
        for value in values {
            let decoded: T = serde_json::from_value(json!(value)).unwrap();
            assert!(decoded.is_known(), "{value}");
            assert_eq!(serde_json::to_value(&decoded).unwrap(), json!(value));
        }
        let future: T = serde_json::from_value(json!("FutureValue")).unwrap();
        assert!(!future.is_known());
    }
    round_trip::<FactionOcHistoryActionEnum>(&[
        "Joined",
        "Left",
        "Kicked",
        "RoleChanged",
        "Spawned",
        "ItemUsed",
        "ItemLost",
        "Jailed",
        "Hospitalized",
        "Injured",
        "Completed",
        "Failed",
        "Expired",
        "Payout",
        "PayoutReceived",
    ]);
    round_trip::<FactionOcHistoryPayoutTypeEnum>(&["money", "item"]);
    round_trip::<FactionOcHistoryPayoutDestinationEnum>(&["wallet", "balance"]);
    round_trip::<FactionRankedWarModeVariant1>(&["Tug of War"]);
    round_trip::<FactionRankedWarRuleVariant1>(&[
        "Day War",
        "50% Reduced score requirement",
        "Frying Pans",
    ]);
    round_trip::<MarketAuctionHouseCategory>(&["complete", "ongoing"]);
    round_trip::<UserAuctionHouseCategory>(&["all", "ongoing", "complete"]);
    round_trip::<UserArmouryItemDetailsRarity>(&["yellow", "orange", "red"]);
    round_trip::<TornHeadlineImportance>(&["normal", "urgent"]);
    round_trip::<UserItemsCategory>(&["All", "Melee", "Energy Drink", "Supply Pack"]);
    round_trip::<UserHonorsCategory>(&["all", "latest", "crimes", "misc"]);
    round_trip::<UserMedalsCategory>(&["all", "latest", "level", "networth"]);
    round_trip::<UserCriminalRecordV1Version>(&["v1"]);
    round_trip::<UserCriminalRecordV2Version>(&["v2"]);
    round_trip::<UserSelectionNameVariant1>(&[
        "auctionhouse",
        "bazaar",
        "criminalrecord",
        "display",
        "itemmods",
        "organizedcrimes",
        "virus",
    ]);
    round_trip::<FactionSelectionNameVariant1>(&[
        "dirtybombs",
        "headlines",
        "inventory",
        "ochistory",
        "warfare",
    ]);
    round_trip::<TornSelectionNameVariant1>(&["headlines"]);
    round_trip::<MarketSelectionNameVariant1>(&["itemhistory", "pointshistory"]);
    // Names upstream dropped from the selection enums still decode (open enums).
    for (removed, known) in [
        (
            serde_json::from_value::<UserSelectionNameVariant1>(json!("factionbalance"))
                .unwrap()
                .is_known(),
            false,
        ),
        (
            serde_json::from_value::<UserSelectionNameVariant1>(json!("itemmod"))
                .unwrap()
                .is_known(),
            false,
        ),
        (
            serde_json::from_value::<FactionSelectionNameVariant1>(json!("dirtbombs"))
                .unwrap()
                .is_known(),
            false,
        ),
        (
            serde_json::from_value::<CompanySelectionNameVariant1>(json!("snapshot"))
                .unwrap()
                .is_known(),
            false,
        ),
    ] {
        assert_eq!(removed, known);
    }
}

#[test]
fn spec_6_21_required_nullable_fields_accept_null_and_reject_missing() {
    let entry = json!({"timestamp": 1, "price": null, "circulation": null});
    let decoded: MarketHistoryEntry = serde_json::from_value(entry).unwrap();
    assert_eq!((decoded.price, decoded.circulation), (None, None));
    assert!(
        serde_json::from_value::<MarketHistoryEntry>(json!({"timestamp": 1, "price": 5})).is_err()
    );

    let headline = json!({"id": null, "headline": "h", "link": null, "type": "t",
        "importance": "urgent", "start_at": 1, "end_at": 2, "has_countdown": false});
    let decoded: TornHeadline = serde_json::from_value(headline.clone()).unwrap();
    assert_eq!((decoded.id, decoded.link), (None, None));
    let mut missing = headline;
    missing.as_object_mut().unwrap().remove("link");
    assert!(serde_json::from_value::<TornHeadline>(missing).is_err());

    let details = json!({"stats": null, "bonuses": [], "rarity": null});
    let decoded: UserArmouryItemDetails = serde_json::from_value(details).unwrap();
    assert!(decoded.stats.is_none() && decoded.rarity.is_none());
    assert!(serde_json::from_value::<UserArmouryItemDetails>(json!({"bonuses": []})).is_err());

    let template: FactionRankedWarTemplate =
        serde_json::from_value(json!({"mode": null, "rules": []})).unwrap();
    assert!(template.mode.is_none());
    assert!(serde_json::from_value::<FactionRankedWarTemplate>(json!({"rules": []})).is_err());

    let role: FactionOcHistoryRole =
        serde_json::from_value(json!({"id": null, "label": "Unassigned"})).unwrap();
    assert!(role.id.is_none());

    let honor = json!({"id": 1, "name": "n", "description": "d", "is_unlocked": false,
        "is_tracked": false, "timestamp": null, "progress": null});
    let decoded: UserHonorDetailed = serde_json::from_value(honor).unwrap();
    assert!(decoded.timestamp.is_none() && decoded.progress.is_none());
}

#[test]
fn renamed_fields_and_fixed_enum_values_decode() {
    // UserCrimeDetailsBootlegging.dvds_copied is an integer.
    let bootlegging = json!({"online_store":{"earnings":1,"visits":2,"customers":3,"sales":4},
        "dvd_sales":{"action":1,"comedy":0,"drama":0,"fantasy":0,"horror":0,"romance":0,
        "thriller":0,"sci_fi":0,"total":1,"earnings":5},"dvds_copied":42});
    let decoded: UserCrimeDetailsBootlegging =
        torn_sdk::decode::decode_strict(&bootlegging).unwrap();
    assert_eq!(decoded.dvds_copied, 42);
    // FactionTerritoryWarsCategoryEnum fixed the `finsihed` typo; the old value still decodes
    // (open enum).
    let fixed: FactionTerritoryWarsCategoryEnum =
        serde_json::from_value(json!("finished")).unwrap();
    assert_eq!(fixed, FactionTerritoryWarsCategoryEnum::Finished);
    let old: FactionTerritoryWarsCategoryEnum = serde_json::from_value(json!("finsihed")).unwrap();
    assert_eq!(old.as_str(), "finsihed");
    assert!(!old.is_known());
    // rankedwartemplates joined TornSelectionName.
    let name: TornSelectionNameVariant1 =
        serde_json::from_value(json!("rankedwartemplates")).unwrap();
    assert!(name.is_known());
}

#[test]
fn strict_mode_accepts_properties_from_every_allof_branch() {
    // Strict unknown-property checks must consider the union of all
    // `allOf` branches. UserPropertyDetailsExtendedWithRent = UserPropertyBasicDetails +
    // {used_by, rented_by}; the Rust generator merges allOf into one struct.
    let value = json!({"id": 1, "owner": {"id": 2, "name": "Owner"},
        "property": {"id": 13, "name": "Private Island"}, "happy": 100,
        "upkeep": {"property": 1, "staff": 0}, "market_price": 1,
        "modifications": [], "staff": [], "used_by": [{"id": 3, "name": "Guest"}],
        "rented_by": {"id": 4, "name": "Renter"}});
    let decoded: UserPropertyDetailsExtendedWithRent =
        torn_sdk::decode::decode_strict(&value).expect("valid in strict mode");
    assert_eq!(decoded.used_by.len(), 1);
    let mut extra = value.clone();
    extra["surprise"] = json!(1);
    let error = torn_sdk::decode::decode_strict::<UserPropertyDetailsExtendedWithRent>(&extra)
        .expect_err("a truly unknown property still fails");
    assert_eq!(error.path, "surprise");
}

#[test]
fn every_generated_union_is_open_in_tolerant_mode_and_rejected_in_strict_mode() {
    // A competition shape this spec does not know decodes as `Unknown(raw)`.
    use torn_sdk::models::generated::openapi::{
        UserCompetitionResponse, UserCompetitionResponseCompetition,
    };
    let payload = serde_json::json!({"competition": {"name": "Winter Games", "snowballs": 7}});
    let decoded: UserCompetitionResponse =
        torn_sdk::decode::decode(&payload).expect("tolerant decode keeps unknown shapes");
    match &decoded.competition {
        UserCompetitionResponseCompetition::Unknown(raw) => {
            assert_eq!(raw["snowballs"], 7);
        }
        other => panic!("expected Unknown, got {other:?}"),
    }
    assert!(!decoded.competition.is_known());
    // The raw payload round-trips byte-for-byte through serialization.
    assert_eq!(serde_json::to_value(&decoded).unwrap(), payload);
    assert!(torn_sdk::decode::decode_strict::<UserCompetitionResponse>(&payload).is_err());
}
