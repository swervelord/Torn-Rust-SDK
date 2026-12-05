//! Typed decoding with JSON-path diagnostics and tolerant/strict modes.
//!
//! Default decoding is **tolerant**: unknown enum values decode into `Unknown(raw)`,
//! fields relaxed by `spec/shared/spec-overrides.json` may be missing, and unknown
//! properties are ignored. **Strict** decoding (used by the SDK's own tests and CI)
//! reports all three as errors, identically on every call path: exact operations,
//! resource facades, batches, raw typed decodes and pagers all go through
//! [`decode_with_mode`](crate::decode::decode_with_mode), which needs no `Serialize` bound. `wire_name` and `type` overrides
//! are the corrected contract and apply in both modes.

use std::fmt;
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::models::support::{self, DecodeObservations};

/// How typed responses are decoded.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DecodeMode {
    /// Accept unknown enum values, missing override-relaxed fields and unknown properties.
    #[default]
    Tolerant,
    /// Reject unknown enum values, override-relaxed fields that are missing, and unknown
    /// properties.
    Strict,
}

/// Maximum characters of the offending value kept in a [`DecodeError`].
pub const EXCERPT_MAX_CHARS: usize = 200;

/// A typed decode failure with enough context to diagnose it without losing data.
///
/// The details are boxed to keep `Result<T, DecodeError>` small; fields are reachable
/// through `Deref` (`error.path`, `error.message`, ...).
#[derive(Clone)]
pub struct DecodeError(Box<DecodeErrorDetails>);

/// Fields of a [`DecodeError`].
#[derive(Clone)]
pub struct DecodeErrorDetails {
    /// Operation id (for example `getMyAttacks`) or `resource:selections` label.
    pub operation: Option<String>,
    /// JSON path of the failure (`.` for the document root).
    pub path: String,
    /// Rust type the payload was decoded into.
    pub expected: String,
    /// Decoder message.
    pub message: String,
    /// Offending value at `path`, truncated to [`EXCERPT_MAX_CHARS`] and redacted.
    pub excerpt: Option<String>,
    /// Strict-mode findings (unknown enums/properties, missing relaxed fields).
    pub strict_issues: Vec<String>,
    raw: Arc<Value>,
}

impl std::ops::Deref for DecodeError {
    type Target = DecodeErrorDetails;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for DecodeError {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl DecodeError {
    /// The complete response JSON that failed to decode.
    pub fn raw_json(&self) -> &Value {
        &self.raw
    }

    /// Stable error kind name: always `decode`.
    pub fn kind(&self) -> &'static str {
        "decode"
    }

    /// Attaches an operation label.
    pub fn with_operation(mut self, operation: impl Into<String>) -> Self {
        self.operation = Some(operation.into());
        self
    }

    /// Builds an error for a failure that did not come from serde (for example a missing
    /// selection in a batch response).
    pub fn custom(
        operation: Option<String>,
        path: impl Into<String>,
        expected: impl Into<String>,
        message: impl Into<String>,
        raw: Value,
    ) -> Self {
        Self(Box::new(DecodeErrorDetails {
            operation,
            path: path.into(),
            expected: expected.into(),
            message: message.into(),
            excerpt: None,
            strict_issues: Vec::new(),
            raw: Arc::new(raw),
        }))
    }
}

impl fmt::Debug for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DecodeError")
            .field("operation", &self.operation)
            .field("path", &self.path)
            .field("expected", &self.expected)
            .field("message", &self.message)
            .field("excerpt", &self.excerpt)
            .field("strict_issues", &self.strict_issues)
            .finish_non_exhaustive()
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "failed to decode {}", self.expected)?;
        if let Some(operation) = &self.operation {
            write!(f, " for {operation}")?;
        }
        write!(f, " at `{}`: {}", self.path, self.message)?;
        if let Some(excerpt) = &self.excerpt {
            write!(f, " (value: {excerpt})")?;
        }
        Ok(())
    }
}

impl std::error::Error for DecodeError {}

/// Decodes `value` tolerantly into `T`.
pub fn decode<T: DeserializeOwned>(value: &Value) -> Result<T, DecodeError> {
    decode_with_mode(value, DecodeMode::Tolerant)
}

/// Decodes `value` into `T` using `mode`.
///
/// Strict mode rejects unknown enum values, missing override-relaxed fields and unknown
/// properties (keys the typed model would drop), for any `T: DeserializeOwned`.
pub fn decode_with_mode<T: DeserializeOwned>(
    value: &Value,
    mode: DecodeMode,
) -> Result<T, DecodeError> {
    decode_observed::<T>(value, mode).map(|(decoded, _)| decoded)
}

/// Decodes `value` and also returns what the decoder observed (unknown enum values and
/// missing relaxed fields; in strict mode also unknown properties, which then fail).
pub fn decode_observed<T: DeserializeOwned>(
    value: &Value,
    mode: DecodeMode,
) -> Result<(T, DecodeObservations), DecodeError> {
    let (result, observations) = match mode {
        DecodeMode::Tolerant => {
            support::observe(|| serde_path_to_error::deserialize::<_, T>(value))
        }
        DecodeMode::Strict => support::observe(|| {
            support::rejecting_unknown_enums(|| {
                support::probing(|| {
                    serde_path_to_error::deserialize::<_, T>(crate::models::probe::Probe::new(
                        value,
                        String::new(),
                    ))
                })
            })
        }),
    };
    let decoded = result.map_err(|error| {
        let path = error.path().to_string();
        let message = error.inner().to_string();
        from_parts::<T>(value, path, message)
    })?;
    if mode == DecodeMode::Strict && !observations.relaxed_fields.is_empty() {
        let issues = observations
            .relaxed_fields
            .iter()
            .map(|field| format!("override-relaxed field `{field}` is missing"))
            .collect::<Vec<_>>();
        let mut error = from_parts::<T>(value, ".".into(), issues.join("; "));
        error.strict_issues = issues;
        return Err(error);
    }
    if mode == DecodeMode::Strict && !observations.unknown_properties.is_empty() {
        let mut unknown = observations.unknown_properties.clone();
        unknown.dedup();
        let issues = unknown
            .iter()
            .map(|path| format!("unknown property `{path}`"))
            .collect::<Vec<_>>();
        let mut error = from_parts::<T>(value, unknown[0].clone(), issues.join("; "));
        error.strict_issues = issues;
        return Err(error);
    }
    Ok((decoded, observations))
}

/// Strict decode: rejects unknown enum values, missing override-relaxed fields and
/// unknown properties (keys the typed model would drop). Same as
/// `decode_with_mode(value, DecodeMode::Strict)`.
pub fn decode_strict<T: DeserializeOwned>(value: &Value) -> Result<T, DecodeError> {
    decode_with_mode(value, DecodeMode::Strict)
}

fn from_parts<T>(value: &Value, path: String, message: String) -> DecodeError {
    let excerpt = value_at_path(value, &path).map(|found| excerpt(&found.to_string()));
    DecodeError(Box::new(DecodeErrorDetails {
        operation: None,
        path,
        expected: short_type_name::<T>(),
        message: crate::redact::redact_text(&message),
        excerpt,
        strict_issues: Vec::new(),
        raw: Arc::new(value.clone()),
    }))
}

fn short_type_name<T>() -> String {
    let full = std::any::type_name::<T>();
    // Strip module paths but keep generic structure readable.
    let mut out = String::with_capacity(full.len());
    let mut segment = String::new();
    for c in full.chars() {
        if c.is_alphanumeric() || c == '_' || c == ':' {
            segment.push(c);
        } else {
            out.push_str(segment.rsplit("::").next().unwrap_or(&segment));
            segment.clear();
            out.push(c);
        }
    }
    out.push_str(segment.rsplit("::").next().unwrap_or(&segment));
    out
}

fn excerpt(text: &str) -> String {
    let redacted = crate::redact::redact_text(text);
    if redacted.chars().count() <= EXCERPT_MAX_CHARS {
        return redacted;
    }
    let mut out: String = redacted.chars().take(EXCERPT_MAX_CHARS).collect();
    out.push_str("...");
    out
}

/// Resolves a `serde_path_to_error` style path (`a.b[2].c`, `.` for root) in `value`.
pub fn value_at_path<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    if path.is_empty() || path == "." {
        return Some(value);
    }
    let mut current = value;
    for part in path.split('.') {
        let mut rest = part;
        let name_end = rest.find('[').unwrap_or(rest.len());
        let name = &rest[..name_end];
        if !name.is_empty() && name != "?" {
            current = current.get(name)?;
        }
        rest = &rest[name_end..];
        while let Some(stripped) = rest.strip_prefix('[') {
            let close = stripped.find(']')?;
            let index: usize = stripped[..close].parse().ok()?;
            current = current.get(index)?;
            rest = &stripped[close + 1..];
        }
    }
    Some(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::generated::openapi::{UserBasicResponse, UserGenderEnum};
    use serde_json::json;

    fn basic(gender: &str) -> Value {
        json!({"profile": {"id": 1, "name": "Test", "level": 10, "gender": gender,
            "status": {"description": "Okay", "details": null, "state": "Okay",
            "color": "green", "until": null}}})
    }

    #[test]
    fn tolerant_decode_preserves_unknown_enum_values() {
        let (decoded, seen) =
            decode_observed::<UserBasicResponse>(&basic("Futuregender"), DecodeMode::Tolerant)
                .expect("tolerant decode");
        assert_eq!(
            decoded.profile.gender,
            UserGenderEnum::Unknown("Futuregender".into())
        );
        assert_eq!(seen.unknown_enums[0].raw, "Futuregender");
    }

    #[test]
    fn strict_decode_reports_unknown_enum_with_path() {
        let error = decode_strict::<UserBasicResponse>(&basic("Futuregender"))
            .expect_err("strict decode must fail");
        assert_eq!(error.path, "profile.gender");
        assert_eq!(error.excerpt.as_deref(), Some("\"Futuregender\""));
        assert!(error.to_string().contains("UserBasicResponse"));
    }

    #[test]
    fn strict_decode_reports_unknown_properties() {
        let mut value = basic("Male");
        value["profile"]["brand_new"] = json!(1);
        assert!(decode::<UserBasicResponse>(&value).is_ok());
        let error = decode_strict::<UserBasicResponse>(&value).expect_err("strict");
        assert_eq!(error.path, "profile.brand_new");
    }

    #[test]
    fn decode_errors_carry_path_excerpt_and_raw_body() {
        let mut value = basic("Male");
        value["profile"]["level"] = json!("ten");
        let error = decode::<UserBasicResponse>(&value).expect_err("must fail");
        assert_eq!(error.path, "profile.level");
        assert_eq!(error.excerpt.as_deref(), Some("\"ten\""));
        assert_eq!(error.raw_json(), &value);
    }

    #[test]
    fn value_at_path_handles_indices() {
        let value = json!({"a": [{"b": 1}, {"b": 2}]});
        assert_eq!(value_at_path(&value, "a[1].b"), Some(&json!(2)));
        assert_eq!(value_at_path(&value, "."), Some(&value));
    }
}
