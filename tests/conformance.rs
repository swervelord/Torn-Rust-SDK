//! Conformance suite.
//!
//! Loads every `spec/shared/conformance/*.json` file and runs each scenario through a scripted
//! mock transport and a virtual clock (no jitter). One reported case per scenario id; a scenario
//! that cannot run fails the suite. Runs with `harness = false` so new scenario files are picked
//! up without code changes: `cargo test --test conformance`.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::Value;
use torn_sdk::access::AccessLevel;
use torn_sdk::clock::{Clock, VirtualClock};
use torn_sdk::decode::DecodeMode;
use torn_sdk::errors::ErrorClass;
use torn_sdk::pagination::PageOptions;
use torn_sdk::wrapper::generated::decode_operation_response;
use torn_sdk::{
    ClientError, DataRequestOptions, ExecutorConfig, HttpTransport, JitterMode, RateLimitConfig,
    RequestExecutor, RequestPlanner, TornClient, TransportError, TransportRequest,
    TransportResponse,
};

#[derive(Debug)]
struct ScriptedTransport {
    exchanges: Mutex<VecDeque<Value>>,
    clock: Arc<VirtualClock>,
    sends: Mutex<u32>,
    violations: Mutex<Vec<String>>,
}

fn as_query_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(items) => items
            .iter()
            .map(as_query_string)
            .collect::<Vec<_>>()
            .join(","),
        other => other.to_string(),
    }
}

impl ScriptedTransport {
    fn check(&self, request: &TransportRequest, expect: &Value) -> Vec<String> {
        let mut problems = Vec::new();
        let base_path = reqwest::Url::parse(&request.base_url)
            .map(|url| url.path().trim_end_matches('/').to_string())
            .unwrap_or_default();
        let full_path = format!("{base_path}{}", request.path);
        if let Some(path) = expect["path"].as_str() {
            if path != full_path {
                problems.push(format!("path: expected {path}, got {full_path}"));
            }
        }
        if let Some(host) = reqwest::Url::parse(&request.base_url)
            .ok()
            .and_then(|url| url.host_str().map(str::to_string))
        {
            if host != "api.torn.com" {
                problems.push(format!("host: {host}"));
            }
        }
        if let Some(query) = expect["query"].as_object() {
            for (name, value) in query {
                let expected = as_query_string(value);
                if request.query.get(name) != Some(&expected) {
                    problems.push(format!(
                        "query {name}: expected {expected}, got {:?}",
                        request.query.get(name)
                    ));
                }
            }
        }
        for name in expect["absentQuery"].as_array().into_iter().flatten() {
            let name = name.as_str().unwrap_or_default();
            if request.query.contains_key(name) {
                problems.push(format!("query {name} must be absent"));
            }
        }
        if let Some(auth) = expect["auth"].as_str() {
            if request.api_key != auth {
                problems.push(format!(
                    "auth: expected key {auth}, got another key ({})",
                    torn_sdk::redact::key_hint(&request.api_key)
                ));
            }
        }
        if let Some(at) = expect["atMs"].as_u64() {
            let now = self.clock.now_ms();
            if now < at {
                problems.push(format!("atMs: expected >= {at}, sent at {now}"));
            }
        }
        problems
    }
}

impl HttpTransport for ScriptedTransport {
    async fn execute(
        &self,
        request: &TransportRequest,
    ) -> Result<TransportResponse, TransportError> {
        *self.sends.lock().unwrap() += 1;
        let Some(exchange) = self.exchanges.lock().unwrap().pop_front() else {
            self.violations
                .lock()
                .unwrap()
                .push(format!("unexpected extra send to {}", request.path));
            return Err(TransportError::Http {
                message: "no scripted exchange left".into(),
            });
        };
        let problems = self.check(request, &exchange["expect"]);
        self.violations.lock().unwrap().extend(problems);
        let respond = &exchange["respond"];
        if respond["networkError"].as_bool() == Some(true) || exchange["networkError"] == true {
            return Err(TransportError::Http {
                message: "simulated network error".into(),
            });
        }
        let body = match &respond["body"] {
            Value::String(text) => text.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        };
        let mut response =
            TransportResponse::new(respond["status"].as_u64().unwrap_or(200) as u16, body);
        for (name, value) in respond["headers"].as_object().into_iter().flatten() {
            response = response.with_header(name, as_query_string(value));
        }
        Ok(response)
    }
}

fn dotted<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.')
        .try_fold(value, |current, part| current.get(part))
}

fn build_config(config: &Value) -> ExecutorConfig {
    let mut executor = ExecutorConfig {
        jitter: if config["jitter"] == "none" {
            JitterMode::None
        } else {
            JitterMode::Full
        },
        ..ExecutorConfig::default()
    };
    if let Some(max) = config["maxAttempts"].as_u64() {
        executor.max_attempts = max as u32;
    }
    if let Some(per_key) = config["perKeyPerMinute"].as_u64() {
        executor.rate_limits = RateLimitConfig {
            per_key_per_minute: per_key as u32,
            ..RateLimitConfig::default()
        };
    }
    if let Some(groups) = config["keyGroups"].as_array() {
        executor.key_groups = groups
            .iter()
            .map(|group| {
                group
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|key| key.as_str().map(str::to_string))
                    .collect()
            })
            .collect();
    }
    executor.check_access = config["checkAccess"].as_bool().unwrap_or(false);
    for (key, level) in config["keyAccess"].as_object().into_iter().flatten() {
        if let Some(level) = level.as_str().and_then(AccessLevel::parse) {
            executor.key_access.insert(key.clone(), level);
        }
    }
    executor
}

enum Outcome {
    Data(Value, usize),
    Error(ClientError),
}

/// Per-selection failures of a batch: `(selection, kind, code)`.
type Failures = Vec<(String, &'static str, Option<i64>)>;

async fn run_scenario(scenario: &Value) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    let start = scenario["clock"]["startMs"].as_u64().unwrap_or(0);
    let clock = Arc::new(VirtualClock::new(start));
    let keys: Vec<String> = scenario["config"]["keys"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|key| key.as_str().map(str::to_string))
        .collect();
    let transport = ScriptedTransport {
        exchanges: Mutex::new(
            scenario["exchanges"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into(),
        ),
        clock: clock.clone(),
        sends: Mutex::new(0),
        violations: Mutex::new(Vec::new()),
    };
    let executor = RequestExecutor::new(transport, keys.clone(), build_config(&scenario["config"]))
        .map_err(|error| vec![format!("executor init: {error}")])?
        .with_clock(clock.clone());
    for preload in scenario["preload"].as_array().into_iter().flatten() {
        let key = preload["key"].as_str().unwrap_or_default();
        for at in preload["sendsAtMs"].as_array().into_iter().flatten() {
            executor
                .rate_limiter()
                .record_send_ms(key, at.as_u64().unwrap_or(0));
        }
    }
    let client = TornClient::new(RequestPlanner::embedded(), executor);

    let request = &scenario["request"];
    let params: BTreeMap<String, String> = request["params"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, value)| (name.clone(), as_query_string(value)))
        .collect();
    let kind = request["kind"].as_str().unwrap_or_default();
    let mut failures: Failures = Vec::new();
    let outcome = match kind {
        "selections" => {
            let selections: Vec<String> = request["selections"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| s.as_str().map(str::to_string))
                .collect();
            let mut options = DataRequestOptions::default();
            if let Some(id) = request["id"].as_str() {
                options = options.with_id(id);
            } else if let Some(id) = request["id"].as_i64() {
                options = options.with_id(id.to_string());
            }
            for (name, value) in &params {
                options = options.with_filter(name, value);
            }
            match client
                .get_resource_data(
                    request["resource"].as_str().unwrap_or_default(),
                    selections,
                    options,
                )
                .await
            {
                Ok(report) => {
                    for failure in &report.failures {
                        for selection in &failure.selections {
                            failures.push((selection.clone(), failure.kind, failure.code));
                        }
                    }
                    Outcome::Data(report.merged_json, 0)
                }
                Err(error) => Outcome::Error(error),
            }
        }
        "paginate" => {
            let mut options = PageOptions::default();
            if let Some(max) = request["maxPages"].as_u64() {
                options = options.with_max_pages(max as usize);
            }
            let mut pager = client.paginate(
                request["path"].as_str().unwrap_or_default(),
                params,
                options,
            );
            let mut last = Value::Null;
            let mut failure = None;
            while let Some(page) = pager.next_page().await {
                match page {
                    Ok(page) => last = page,
                    Err(error) => {
                        failure = Some(error);
                        break;
                    }
                }
            }
            match failure {
                Some(error) => Outcome::Error(error),
                None => Outcome::Data(last, pager.pages_fetched()),
            }
        }
        "raw" => match client
            .raw_get(
                request["path"].as_str().unwrap_or_default(),
                params,
                Default::default(),
            )
            .await
        {
            Ok(json) => Outcome::Data(json, 0),
            Err(error) => Outcome::Error(error),
        },
        other => return Err(vec![format!("unsupported request kind '{other}'")]),
    };

    let expect = &scenario["expect"];
    let elapsed = clock.now_ms() - start;
    match (&outcome, expect["outcome"].as_str()) {
        (Outcome::Data(..), Some("ok")) | (Outcome::Error(_), Some("error")) => {}
        (Outcome::Data(..), other) => problems.push(format!("expected {other:?}, got ok")),
        (Outcome::Error(error), other) => {
            problems.push(format!("expected {other:?}, got error: {error}"))
        }
    }
    if let (Outcome::Error(error), Some(expected)) = (&outcome, expect["error"].as_object()) {
        let executor_error = match error {
            ClientError::Executor(inner) => Some(inner),
            _ => None,
        };
        let kind = error.kind();
        if let Some(expected_kind) = expected.get("kind").and_then(Value::as_str) {
            if kind != expected_kind {
                problems.push(format!(
                    "error kind: expected {expected_kind}, got {kind} ({error})"
                ));
            }
        }
        if let Some(code) = expected.get("code").and_then(Value::as_i64) {
            if error.code() != Some(code) {
                problems.push(format!(
                    "error code: expected {code}, got {:?}",
                    error.code()
                ));
            }
        }
        if let Some(required) = expected.get("requiredAccess").and_then(Value::as_str) {
            let got = executor_error.and_then(|e| e.required_access());
            if got.map(|level| level.as_str()) != Some(required) {
                problems.push(format!("requiredAccess: expected {required}, got {got:?}"));
            }
        }
    }
    if let Some(secret) = expect["secretNotIn"].as_str() {
        let mut rendered = vec![
            format!("{:?}", client),
            format!("{:#?}", client.key_states()),
        ];
        if let Outcome::Error(error) = &outcome {
            rendered.extend([
                error.to_string(),
                format!("{error:?}"),
                format!("{error:#?}"),
            ]);
        }
        for text in rendered {
            if text.contains(secret) {
                problems.push(format!("secret leaked in: {text}"));
            }
        }
    }
    if let Some(expected) = expect["failures"].as_object() {
        // Exactly these selections failed, each with its own error; every other
        // requested selection is present in the result data.
        let mut actual: BTreeMap<String, (&str, Option<i64>)> = BTreeMap::new();
        for (selection, kind, code) in &failures {
            actual.insert(selection.clone(), (kind, *code));
        }
        let expected_names: Vec<&String> = expected.keys().collect();
        let actual_names: Vec<&String> = actual.keys().collect();
        if expected_names != actual_names {
            problems.push(format!(
                "failures: expected {expected_names:?}, got {actual_names:?}"
            ));
        }
        for (selection, spec) in expected {
            if let Some((kind, code)) = actual.get(selection) {
                if let Some(expected_kind) = spec["kind"].as_str() {
                    if *kind != expected_kind {
                        problems.push(format!(
                            "failure {selection}: kind {kind}, expected {expected_kind}"
                        ));
                    }
                }
                if let Some(expected_code) = spec["code"].as_i64() {
                    if *code != Some(expected_code) {
                        problems.push(format!(
                            "failure {selection}: code {code:?}, expected {expected_code}"
                        ));
                    }
                }
            }
        }
        if let Outcome::Data(data, _) = &outcome {
            for selection in request["selections"].as_array().into_iter().flatten() {
                let selection = selection.as_str().unwrap_or_default();
                if !expected.contains_key(selection) && data.get(selection).is_none() {
                    problems.push(format!("selection {selection} missing from the result"));
                }
            }
        }
    }
    if let Outcome::Data(data, pages) = &outcome {
        for (path, expected) in expect["data"].as_object().into_iter().flatten() {
            if dotted(data, path) != Some(expected) {
                problems.push(format!(
                    "data {path}: expected {expected}, got {:?}",
                    dotted(data, path)
                ));
            }
        }
        if let Some(expected_pages) = expect["pages"].as_u64() {
            if *pages as u64 != expected_pages {
                problems.push(format!("pages: expected {expected_pages}, got {pages}"));
            }
        }
        if let Some(typed) = expect["typedDecode"].as_str() {
            let resource = request["resource"].as_str().unwrap_or_default();
            let mut decoded_ok = true;
            let mut unknown = Vec::new();
            for selection in request["selections"].as_array().into_iter().flatten() {
                let selection = selection.as_str().unwrap_or_default();
                let Some(op) =
                    torn_sdk::access::operation_for_path(&format!("/{resource}/{selection}"))
                else {
                    problems.push(format!("no operation for {resource}.{selection}"));
                    continue;
                };
                match decode_operation_response(op.operation_id, data, DecodeMode::Tolerant) {
                    Some(Ok(observed)) => unknown.extend(observed.unknown_enums),
                    Some(Err(error)) => {
                        decoded_ok = false;
                        problems.push(format!("typed decode {}: {error}", op.operation_id));
                    }
                    None => problems.push(format!("no decoder for {}", op.operation_id)),
                }
            }
            if (typed == "ok") != decoded_ok {
                problems.push(format!("typedDecode: expected {typed}"));
            }
            if let Some(path) = expect["unknownEnum"].as_str() {
                let raw = dotted(data, path)
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                if !unknown.iter().any(|value| value.raw == raw) {
                    problems.push(format!(
                        "unknownEnum {path}: '{raw}' not preserved as unknown ({unknown:?})"
                    ));
                }
            }
        }
    }
    if let Some(expected) = expect["sends"].as_u64() {
        let sent = client
            .executor()
            .transport()
            .sends
            .lock()
            .unwrap()
            .to_owned();
        if u64::from(sent) != expected {
            problems.push(format!("sends: expected {expected}, got {sent}"));
        }
    }
    problems.extend(
        client
            .executor()
            .transport()
            .violations
            .lock()
            .unwrap()
            .iter()
            .cloned(),
    );
    for (key, state) in expect["keyStates"].as_object().into_iter().flatten() {
        let index = keys.iter().position(|k| k == key);
        let actual = index.map(|index| client.key_states()[index].state.name());
        if actual != state.as_str() {
            problems.push(format!("keyState {key}: expected {state}, got {actual:?}"));
        }
    }
    if let Some(min) = expect["minElapsedMs"].as_u64() {
        if elapsed < min {
            problems.push(format!("elapsed {elapsed} < min {min}"));
        }
    }
    if let Some(max) = expect["maxElapsedMs"].as_u64() {
        if elapsed > max {
            problems.push(format!("elapsed {elapsed} > max {max}"));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

fn main() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("spec/shared/conformance");
    let mut files: Vec<_> = std::fs::read_dir(&directory)
        .expect("spec/shared/conformance exists")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    let filter = std::env::args().skip(1).find(|arg| !arg.starts_with('-'));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let mut passed = 0;
    let mut executed = 0;
    let mut failed = Vec::new();
    let mut ids = std::collections::BTreeSet::new();
    for file in files {
        let document: Value =
            serde_json::from_str(&std::fs::read_to_string(&file).expect("read scenario file"))
                .expect("scenario JSON");
        for scenario in document["scenarios"].as_array().into_iter().flatten() {
            let id = scenario["id"]
                .as_str()
                .unwrap_or("<missing id>")
                .to_string();
            assert!(ids.insert(id.clone()), "duplicate scenario id {id}");
            if filter.as_deref().is_some_and(|f| !id.contains(f)) {
                continue;
            }
            executed += 1;
            match runtime.block_on(run_scenario(scenario)) {
                Ok(()) => {
                    passed += 1;
                    println!("test conformance::{id} ... ok");
                }
                Err(problems) => {
                    println!("test conformance::{id} ... FAILED");
                    for problem in &problems {
                        println!("    {problem}");
                    }
                    failed.push(id);
                }
            }
        }
    }
    println!(
        "\nconformance result: {passed} passed; {} failed (of {} scenarios)",
        failed.len(),
        ids.len()
    );
    if !failed.is_empty() {
        std::process::exit(1);
    }
    // Every scenario in the files ran (nothing skipped silently).
    if filter.is_none() && executed != ids.len() {
        println!(
            "conformance error: executed {executed} of {} scenarios",
            ids.len()
        );
        std::process::exit(1);
    }
}
