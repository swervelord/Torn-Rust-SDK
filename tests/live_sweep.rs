//! Live sweep: calls every typed operation reachable with the key owner's
//! own ids and decodes each response into its generated model in default (tolerant) mode.
//!
//! Gated: `#[ignore]` and requires `TORN_API_KEY`.
//! Run: `TORN_API_KEY=... cargo test --test live_sweep -- --ignored --nocapture`.
//! Calls are spaced >= 0.7 s apart; code 5 waits for the rate window via the executor.
//! Decode failures fail the test and are printed with their JSON path. Torn API errors
//! (incorrect id, private data, access level...) are reported as skips, not failures.

use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::Value;
use torn_sdk::decode::DecodeMode;
use torn_sdk::errors::ErrorClass;
use torn_sdk::wrapper::generated::decode_operation_response;
use torn_sdk::{ExecutionOptions, ExecutorConfig, TornClient};

fn live_key() -> Option<String> {
    std::env::var("TORN_API_KEY")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn pointer(value: &Value, path: &[&str]) -> Option<String> {
    let mut current = value;
    for part in path {
        current = match part.parse::<usize>() {
            Ok(index) => current.get(index)?,
            Err(_) => current.get(*part)?,
        };
    }
    match current {
        Value::Number(number) => Some(number.to_string()),
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        _ => None,
    }
}

/// First non-null `uid` anywhere in `value`.
fn find_uid(value: &Value) -> Option<String> {
    match value {
        Value::Object(map) => map
            .get("uid")
            .and_then(Value::as_i64)
            .map(|uid| uid.to_string())
            .or_else(|| map.values().find_map(find_uid)),
        Value::Array(items) => items.iter().find_map(find_uid),
        _ => None,
    }
}

/// (operation path, JSON pointer, pool key) harvesting ids from responses.
const HARVEST: &[(&str, &[&str], &str)] = &[
    ("/key/info", &["info", "user", "id"], "user.id"),
    ("/key/info", &["info", "user", "faction_id"], "faction.id"),
    ("/key/info", &["info", "user", "company_id"], "company.id"),
    ("/user/faction", &["faction", "id"], "faction.id"),
    ("/user/job", &["job", "id"], "company.id"),
    ("/torn/crimes", &["crimes", "0", "id"], "torn.crimeId"),
    ("/torn/crimes", &["crimes", "0", "id"], "user.crimeId"),
    ("/faction/crimes", &["crimes", "0", "id"], "faction.crimeId"),
    ("/faction/chains", &["chains", "0", "id"], "faction.chainId"),
    ("/faction/raids", &["raids", "0", "id"], "faction.raidWarId"),
    (
        "/faction/rankedwars",
        &["rankedwars", "0", "id"],
        "faction.rankedWarId",
    ),
    (
        "/faction/territorywars",
        &["territorywars", "0", "id"],
        "faction.territoryWarId",
    ),
    (
        "/forum/categories",
        &["categories", "0", "id"],
        "forum.categoryIds",
    ),
    ("/forum/threads", &["threads", "0", "id"], "forum.threadId"),
    (
        "/user/properties",
        &["properties", "0", "id"],
        "property.id",
    ),
    ("/user/properties", &["properties", "0", "id"], "query.id"),
    ("/racing/races", &["races", "0", "id"], "racing.raceId"),
    ("/racing/tracks", &["tracks", "0", "id"], "racing.trackId"),
    (
        "/torn/logcategories",
        &["logcategories", "0", "id"],
        "torn.logCategoryId",
    ),
    ("/torn/elimination", &["elimination", "0", "id"], "torn.id"),
    ("/user/trades", &["trades", "0", "id"], "user.tradeId"),
    ("/user/attacks", &["attacks", "0", "code"], "query.log"),
];

fn resolve<'a>(spec: &'a Value, value: &'a Value) -> &'a Value {
    match value["$ref"].as_str() {
        Some(reference) => {
            let mut current = spec;
            for part in reference.trim_start_matches("#/").split('/') {
                current = &current[part];
            }
            current
        }
        None => value,
    }
}

#[tokio::test]
#[ignore = "live: requires TORN_API_KEY; spaced calls take a few minutes"]
async fn live_sweep_decodes_every_reachable_operation() {
    let Some(key) = live_key() else {
        eprintln!("live sweep skipped: TORN_API_KEY not set");
        return;
    };
    let client = TornClient::from_keys(
        vec![key],
        ExecutorConfig {
            timeout: Duration::from_secs(30),
            max_attempts: 2,
            ..ExecutorConfig::default()
        },
    )
    .expect("client");
    let spec: Value = serde_json::from_str(include_str!("../spec/torn-openapi-current.json"))
        .expect("pinned spec");

    let mut pool: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in [
        ("company.typeId", "1"),
        ("torn.typeId", "1"),
        ("market.id", "206"),
        ("market.propertyTypeId", "1"),
        ("torn.shopId", "1"),
        ("torn.stockId", "1"),
    ] {
        pool.insert(name.into(), value.into());
    }
    let ids_defaults: BTreeMap<&str, &str> = [
        ("/torn/{ids}/honors", "1"),
        ("/torn/{ids}/medals", "1"),
        ("/torn/{ids}/items", "206"),
        ("/torn/{ids}/itemstats", "206"),
    ]
    .into_iter()
    .collect();

    // Operations without path parameters first, so their responses seed the id pool.
    let mut operations: Vec<_> = torn_sdk::access::operations().iter().collect();
    operations.sort_by_key(|op| (op.path.contains('{'), op.path));
    // `key/info` first: it names the owner's user, faction and company.
    operations.sort_by_key(|op| op.path != "/key/info");

    let mut passed = Vec::new();
    let mut skipped = Vec::new();
    let mut failed = Vec::new();
    // Two passes: operations whose ids are harvested later (sorted after them) run again.
    let mut queue: Vec<(u8, &torn_sdk::access::OperationInfo)> =
        operations.into_iter().map(|op| (0, op)).collect();
    let mut index = 0;
    while index < queue.len() {
        let (pass, op) = queue[index];
        index += 1;
        let item = &spec["paths"][op.path];
        let operation = &item["get"];
        if operation["responses"]["200"]["content"]
            .get("application/json")
            .is_none()
        {
            skipped.push(format!("{} (CSV)", op.operation_id));
            continue;
        }
        let resource = op
            .path
            .trim_start_matches('/')
            .split('/')
            .next()
            .unwrap_or("");
        let mut path = op.path.to_string();
        let mut missing = None;
        for segment in op.path.split('/').filter(|s| s.starts_with('{')) {
            let name = segment.trim_matches(|c| c == '{' || c == '}');
            let value = if name == "ids" {
                ids_defaults
                    .get(op.path)
                    .map(|v| v.to_string())
                    .or_else(|| pool.get("torn.itemUid").cloned())
            } else {
                pool.get(&format!("{resource}.{name}")).cloned()
            };
            match value {
                Some(value) => path = path.replace(segment, &value),
                None => missing = Some(name.to_string()),
            }
        }
        let mut query = BTreeMap::new();
        let params = item["parameters"]
            .as_array()
            .into_iter()
            .flatten()
            .chain(operation["parameters"].as_array().into_iter().flatten());
        for parameter in params {
            let parameter = resolve(&spec, parameter);
            if parameter["in"] != "query" || parameter["required"] != true {
                continue;
            }
            let name = parameter["name"].as_str().unwrap_or_default();
            let schema = resolve(&spec, &parameter["schema"]);
            let value = schema["enum"]
                .get(0)
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| pool.get(&format!("query.{name}")).cloned());
            match value {
                Some(value) => {
                    query.insert(name.to_string(), value);
                }
                None => missing = Some(name.to_string()),
            }
        }
        if let Some(name) = missing {
            if pass == 0 {
                queue.push((1, op));
            } else {
                skipped.push(format!("{} (no own id for {name})", op.operation_id));
            }
            continue;
        }

        tokio::time::sleep(Duration::from_millis(700)).await;
        let mut result = client
            .raw_get(&path, query.clone(), ExecutionOptions::default())
            .await;
        if result.as_ref().err().and_then(|error| error.code()) == Some(5) {
            // The key is shared with other tools: back off a full window and retry once.
            tokio::time::sleep(Duration::from_secs(61)).await;
            result = client
                .raw_get(&path, query, ExecutionOptions::default())
                .await;
        }
        if result.as_ref().err().and_then(|error| error.code()) == Some(21) {
            // Incorrect category: retry with a category from the operation's `cat` enum.
            let cat = item["parameters"]
                .as_array()
                .into_iter()
                .flatten()
                .chain(operation["parameters"].as_array().into_iter().flatten())
                .map(|parameter| resolve(&spec, parameter))
                .find(|parameter| parameter["name"] == "cat")
                .map(|parameter| resolve(&spec, &parameter["schema"]))
                .and_then(|schema| {
                    let values = schema["enum"].as_array().cloned().unwrap_or_default();
                    values
                        .iter()
                        .find(|value| value.as_str() == Some("all"))
                        .or_else(|| values.first())
                        .and_then(Value::as_str)
                        .map(str::to_string)
                });
            if let Some(cat) = cat {
                let mut query = BTreeMap::new();
                query.insert("cat".to_string(), cat);
                tokio::time::sleep(Duration::from_millis(700)).await;
                result = client
                    .raw_get(&path, query, ExecutionOptions::default())
                    .await;
            }
        }
        match result {
            Ok(json) => {
                for (harvest_path, pointer_path, target) in HARVEST {
                    if *harvest_path == op.path && !pool.contains_key(*target) {
                        if let Some(value) = pointer(&json, pointer_path) {
                            pool.insert(target.to_string(), value);
                        }
                    }
                }
                if !pool.contains_key("torn.itemUid") {
                    if let Some(uid) = find_uid(&json) {
                        pool.insert("torn.itemUid".into(), uid);
                    }
                }
                match decode_operation_response(op.operation_id, &json, DecodeMode::Tolerant) {
                    Some(Ok(observed)) => {
                        let unknown = observed
                            .unknown_enums
                            .iter()
                            .map(|u| format!("{}={}", u.type_name, u.raw))
                            .collect::<Vec<_>>();
                        if unknown.is_empty() {
                            passed.push(op.operation_id.to_string());
                        } else {
                            passed.push(format!(
                                "{} (unknown enums preserved: {})",
                                op.operation_id,
                                unknown.join(", ")
                            ));
                        }
                    }
                    Some(Err(error)) => failed.push(format!("{}: {error}", op.operation_id)),
                    None => skipped.push(format!("{} (no decoder)", op.operation_id)),
                }
            }
            Err(error) => match error.code() {
                Some(code) => skipped.push(format!("{} (Torn code {code})", op.operation_id)),
                None => failed.push(format!("{}: {error}", op.operation_id)),
            },
        }
    }

    println!(
        "live sweep: {} decoded, {} skipped, {} failed",
        passed.len(),
        skipped.len(),
        failed.len()
    );
    for line in &passed {
        println!("  ok      {line}");
    }
    for line in &skipped {
        println!("  skipped {line}");
    }
    for line in &failed {
        println!("  FAILED  {line}");
    }
    assert!(
        failed.is_empty(),
        "{} operations failed to decode",
        failed.len()
    );
}
