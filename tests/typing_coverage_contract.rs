#[path = "support/typing_gap.rs"]
mod typing_gap;

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn report() -> typing_gap::TypingGapReport {
    typing_gap::load_report(workspace_root()).expect("typing gap report should load")
}

#[test]
fn every_capability_selection_has_a_non_raw_typed_helper() {
    let report = report();
    assert_eq!(
        report.typed_helpers, report.total_selections,
        "typed helper coverage must stay complete"
    );

    let missing_helpers = report
        .missing_helpers()
        .into_iter()
        .map(typing_gap::SelectionTyping::key)
        .collect::<Vec<_>>();
    assert!(
        missing_helpers.is_empty(),
        "capability selections missing typed helpers: {missing_helpers:?}"
    );

    let raw_helpers = report
        .unexpected_raw_helpers()
        .into_iter()
        .map(|selection| {
            format!(
                "{} returned {:?}",
                selection.key(),
                selection.return_type.as_deref()
            )
        })
        .collect::<Vec<_>>();
    assert!(
        raw_helpers.is_empty(),
        "typed helpers must not return RawSelectionBundle: {raw_helpers:?}"
    );
}

#[test]
fn openapi_capabilities_and_metadata_versions_match() {
    let root = workspace_root();
    let openapi: Value =
        serde_json::from_str(&read("spec/torn-openapi-current.json")).expect("OpenAPI JSON");
    let metadata: Value = serde_json::from_str(&read("spec/metadata.json")).expect("metadata JSON");
    let capabilities =
        torn_sdk::CapabilitiesDocument::from_path(root.join("spec/capabilities.json"))
            .expect("capabilities JSON");

    let openapi_version = openapi
        .pointer("/info/version")
        .and_then(Value::as_str)
        .expect("OpenAPI info.version");
    let metadata_version = metadata
        .get("current_version")
        .and_then(Value::as_str)
        .expect("metadata current_version");

    assert_eq!(capabilities.spec.version, openapi_version);
    assert_eq!(metadata_version, openapi_version);
}

fn read(relative_path: &str) -> String {
    fs::read_to_string(workspace_root().join(relative_path))
        .unwrap_or_else(|error| panic!("failed to read {relative_path}: {error}"))
}

#[test]
fn only_spec_open_maps_are_untyped_json() {
    // UserLog.data and UserLog.params are documented open maps; nothing else may be raw.
    assert_eq!(
        report().untyped_generated_fields,
        vec!["UserLog.data".to_string(), "UserLog.params".to_string()]
    );
}
