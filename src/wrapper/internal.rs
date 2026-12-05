use serde::de::DeserializeOwned;

use crate::client::{DataRequestOptions, TornClient};
use crate::models::generated::RawSelectionBundle;
use crate::transport::HttpTransport;
use crate::wrapper::error::SdkError;

pub(crate) async fn execute_raw<T: HttpTransport>(
    client: &TornClient<T>,
    resource: &str,
    selections: Vec<String>,
    options: DataRequestOptions,
) -> Result<RawSelectionBundle, SdkError> {
    execute_typed(client, resource, selections, options).await
}

pub(crate) async fn execute_typed<R: DeserializeOwned, T: HttpTransport>(
    client: &TornClient<T>,
    resource: &str,
    selections: Vec<String>,
    options: DataRequestOptions,
) -> Result<R, SdkError> {
    let label = format!("{resource}:{}", selections.join(","));
    let report = client
        .get_resource_data(resource, selections, options)
        .await?;
    decode_report(client, &report.merged_json, label)
}

pub(crate) fn decode_report<R: DeserializeOwned, T: HttpTransport>(
    client: &TornClient<T>,
    json: &serde_json::Value,
    operation: String,
) -> Result<R, SdkError> {
    crate::decode::decode_with_mode(json, client.executor().config().decode_mode)
        .map_err(|error| SdkError::Decode(error.with_operation(operation)))
}

pub(crate) async fn execute_text<T: HttpTransport>(
    client: &TornClient<T>,
    resource: &str,
    selections: Vec<String>,
    options: DataRequestOptions,
) -> Result<String, SdkError> {
    let report = client
        .get_resource_text(resource, selections, options)
        .await?;
    Ok(report.body)
}

/// Facade selection helpers accept selection names unknown to the pinned spec: they are
/// sent through the v2 generic endpoint. Only empty names are rejected.
pub(crate) fn validate_selection(resource: &str, selection: &str) -> Result<(), SdkError> {
    if selection.trim().is_empty() {
        return Err(SdkError::Validation(format!(
            "resource '{resource}' selections must not be empty"
        )));
    }
    Ok(())
}

/// Raw multi-selection helpers accept selection names unknown to the pinned spec.
pub(crate) fn validate_selections(resource: &str, selections: &[String]) -> Result<(), SdkError> {
    selections
        .iter()
        .try_for_each(|selection| validate_selection(resource, selection))
}

pub(crate) fn validate_required_path_arg(
    resource: &str,
    selection: &str,
    parameter: &str,
    present: bool,
) -> Result<(), SdkError> {
    if present {
        return Ok(());
    }

    Err(SdkError::Validation(format!(
        "resource '{resource}' selection '{selection}' requires '{parameter}' to be provided"
    )))
}

pub(crate) fn validate_required_query_arg(
    resource: &str,
    selection: &str,
    parameter: &str,
    present: bool,
) -> Result<(), SdkError> {
    if present {
        return Ok(());
    }

    Err(SdkError::Validation(format!(
        "resource '{resource}' selection '{selection}' requires query parameter '{parameter}' to be provided"
    )))
}

pub(crate) fn validate_range(
    resource: &str,
    from: Option<u64>,
    to: Option<u64>,
) -> Result<(), SdkError> {
    match (from, to) {
        (Some(from), Some(to)) if from > to => {
            return Err(SdkError::Validation(format!(
                "resource '{resource}' requires 'from' <= 'to' (received from={from}, to={to})"
            )));
        }
        _ => {}
    }

    Ok(())
}
