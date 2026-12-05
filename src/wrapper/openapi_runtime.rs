//! Execution support for generated, exact-path API operations.
use std::collections::BTreeMap;

use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::SdkError;
use crate::{
    ApiVersion, ExecutionOptions, HttpMethod, HttpTransport, PlannedRequest, RequestPlan,
    RequestStrategy, TornClient,
};

fn parameter_value(value: &Value) -> Result<String, SdkError> {
    match value {
        Value::String(value) => Ok(value.clone()),
        Value::Number(_) | Value::Bool(_) => Ok(value.to_string()),
        Value::Array(values) => values
            .iter()
            .map(parameter_value)
            .collect::<Result<Vec<_>, _>>()
            .map(|values| values.join(",")),
        _ => Err(SdkError::Validation(
            "API parameters must be scalar values or arrays of scalars".into(),
        )),
    }
}

fn encode_path(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~,".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            use std::fmt::Write;
            write!(&mut encoded, "%{byte:02X}").expect("write into String");
        }
    }
    encoded
}

pub(super) fn request_plan(
    template: &str,
    path_keys: &[&str],
    params: &impl Serialize,
) -> Result<RequestPlan, SdkError> {
    let Value::Object(mut values) = serde_json::to_value(params)
        .map_err(|error| SdkError::Validation(format!("invalid API parameters: {error}")))?
    else {
        return Err(SdkError::Validation(
            "API parameters must be an object".into(),
        ));
    };
    let mut path = template.to_owned();
    for key in path_keys {
        let value = values
            .remove(*key)
            .filter(|value| !value.is_null())
            .ok_or_else(|| SdkError::Validation(format!("missing path parameter '{key}'")))?;
        let value = parameter_value(&value)?;
        if value.is_empty() {
            return Err(SdkError::Validation(format!(
                "path parameter '{key}' must not be empty"
            )));
        }
        path = path.replace(&format!("{{{key}}}"), &encode_path(&value));
    }
    let query = values
        .into_iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(key, value)| parameter_value(&value).map(|value| (key, value)))
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let resource = template
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or_default()
        .to_owned();
    Ok(RequestPlan {
        resource: resource.clone(),
        requests: vec![PlannedRequest {
            resource,
            path,
            method: HttpMethod::Get,
            query,
            selections: Vec::new(),
            strategy: RequestStrategy::DirectEndpoint,
            fallback_split: Vec::new(),
            api_version: ApiVersion::V2,
        }],
    })
}

pub(super) async fn execute_json<R: DeserializeOwned, T: HttpTransport>(
    client: &TornClient<T>,
    plan: RequestPlan,
    options: ExecutionOptions,
) -> Result<R, SdkError> {
    let operation = plan
        .requests
        .first()
        .map(|request| request.path.clone())
        .unwrap_or_default();
    let report = client
        .executor()
        .execute_plan_with_options(&plan, options)
        .await
        .map_err(crate::client::ClientError::Executor)?;
    super::internal::decode_report(client, &report.merged_json, operation)
}

pub(super) fn first_request(plan: RequestPlan) -> Result<PlannedRequest, SdkError> {
    plan.requests
        .into_iter()
        .next()
        .ok_or_else(|| SdkError::Validation("operation produced no request".into()))
}

pub(super) fn decode_as<R: DeserializeOwned>(
    json: &Value,
    mode: crate::decode::DecodeMode,
) -> Result<crate::models::support::DecodeObservations, crate::decode::DecodeError> {
    // The same strict check as every other call path.
    crate::decode::decode_observed::<R>(json, mode).map(|(_, observed)| observed)
}

pub(super) async fn execute_text<T: HttpTransport>(
    client: &TornClient<T>,
    plan: RequestPlan,
    options: ExecutionOptions,
) -> Result<String, SdkError> {
    let report = client
        .executor()
        .execute_plan_text_with_options(&plan, options)
        .await
        .map_err(crate::client::ClientError::Executor)?;
    Ok(report.body)
}
