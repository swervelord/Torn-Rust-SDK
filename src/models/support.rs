//! Runtime support for generated models: open enums, diagnosable untagged unions and the
//! decode-mode switches behind tolerant/strict decoding.
//!
//! The generated code in [`crate::models::generated::openapi`] invokes the `open_str_enum!`,
//! `open_int_enum!` and `untagged_union!` macros defined here. Hand-written code normally
//! only needs the [`OpenEnum`](crate::models::support::OpenEnum) trait and
//! [`crate::decode`].

use std::cell::{Cell, RefCell};

use serde::Deserialize;
use serde_json::Value;

/// Implemented by every generated enum: unknown upstream values decode into an
/// `Unknown(raw)` variant instead of failing.
pub trait OpenEnum {
    /// Returns `false` when the value was not in the pinned OpenAPI spec.
    fn is_known(&self) -> bool;
    /// Wire representation of the value (the raw string/number for unknown values).
    fn wire_value(&self) -> Value;
}

/// One unknown enum value observed while decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownEnumValue {
    /// Generated Rust type name, for example `UserGenderEnum`.
    pub type_name: &'static str,
    /// Raw wire value (JSON-encoded for integer enums).
    pub raw: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnumMode {
    /// Unknown values decode into `Unknown(raw)` (default).
    Tolerant,
    /// Unknown values are decode errors (strict mode and untagged-union discrimination).
    Reject,
}

thread_local! {
    static ENUM_MODE: Cell<EnumMode> = const { Cell::new(EnumMode::Tolerant) };
    static UNKNOWN_LOG: RefCell<Option<Vec<UnknownEnumValue>>> = const { RefCell::new(None) };
    static RELAXED_LOG: RefCell<Option<Vec<&'static str>>> = const { RefCell::new(None) };
    static IGNORED_LOG: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    static PROBING: Cell<bool> = const { Cell::new(false) };
    static PROBE_PATH: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Runs `f` with strict unknown-property probing enabled: untagged unions decode their
/// variants through a path-tracking [`crate::models::probe`] deserializer.
pub(crate) fn probing<R>(f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            PROBING.with(|cell| cell.set(self.0));
        }
    }
    let _restore = Restore(PROBING.with(|cell| cell.replace(true)));
    f()
}

/// Records the JSON path the probe is visiting (read by untagged unions as their root path).
pub(crate) fn note_probe_path(path: &str) {
    if PROBING.with(Cell::get) {
        PROBE_PATH.with(|current| {
            let mut current = current.borrow_mut();
            current.clear();
            current.push_str(path);
        });
    }
}

fn probe_path() -> String {
    PROBE_PATH.with(|current| current.borrow().clone())
}

/// Records a property the typed model ignored (strict decoding reports it).
pub(crate) fn note_ignored_property(path: &str) {
    IGNORED_LOG.with(|log| {
        if let Some(log) = log.borrow_mut().as_mut() {
            log.push(path.to_owned());
        }
    });
}

fn with_enum_mode<R>(mode: EnumMode, f: impl FnOnce() -> R) -> R {
    struct Restore(EnumMode);
    impl Drop for Restore {
        fn drop(&mut self) {
            ENUM_MODE.with(|cell| cell.set(self.0));
        }
    }
    let _restore = Restore(ENUM_MODE.with(|cell| cell.replace(mode)));
    f()
}

/// Called by generated enum deserializers for a value outside the pinned spec.
///
/// Returns an error message when the current decode mode rejects unknown values.
#[doc(hidden)]
pub fn note_unknown_enum(type_name: &'static str, raw: String) -> Result<(), String> {
    if ENUM_MODE.with(Cell::get) == EnumMode::Reject {
        return Err(format!(
            "unknown {type_name} value {raw} (strict enum decoding)"
        ));
    }
    UNKNOWN_LOG.with(|log| {
        if let Some(log) = log.borrow_mut().as_mut() {
            log.push(UnknownEnumValue { type_name, raw });
        }
    });
    Ok(())
}

/// Called by generated `#[serde(default = ...)]` functions of fields relaxed by
/// `spec/shared/spec-overrides.json` when the field is missing.
#[doc(hidden)]
pub fn note_relaxed_field(field: &'static str) {
    RELAXED_LOG.with(|log| {
        if let Some(log) = log.borrow_mut().as_mut() {
            log.push(field);
        }
    });
}

/// Side observations collected while decoding one value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DecodeObservations {
    /// Unknown enum values that were preserved as `Unknown(raw)`.
    pub unknown_enums: Vec<UnknownEnumValue>,
    /// Override-relaxed fields (`Schema.property`) that were missing in the payload.
    pub relaxed_fields: Vec<&'static str>,
    /// JSON paths of properties the typed model does not know (collected in strict mode).
    pub unknown_properties: Vec<String>,
}

/// Runs `f` while recording unknown enum values and relaxed-field defaults.
pub fn observe<R>(f: impl FnOnce() -> R) -> (R, DecodeObservations) {
    let previous_unknown = UNKNOWN_LOG.with(|log| log.replace(Some(Vec::new())));
    let previous_relaxed = RELAXED_LOG.with(|log| log.replace(Some(Vec::new())));
    let previous_ignored = IGNORED_LOG.with(|log| log.replace(Some(Vec::new())));
    let result = f();
    let unknown_enums = UNKNOWN_LOG
        .with(|log| log.replace(previous_unknown))
        .unwrap_or_default();
    let relaxed_fields = RELAXED_LOG
        .with(|log| log.replace(previous_relaxed))
        .unwrap_or_default();
    let unknown_properties = IGNORED_LOG
        .with(|log| log.replace(previous_ignored))
        .unwrap_or_default();
    // Nested observers (for example a union inside an observed decode) forward their
    // findings to the enclosing observer.
    UNKNOWN_LOG.with(|log| {
        if let Some(outer) = log.borrow_mut().as_mut() {
            outer.extend(unknown_enums.iter().cloned());
        }
    });
    RELAXED_LOG.with(|log| {
        if let Some(outer) = log.borrow_mut().as_mut() {
            outer.extend(relaxed_fields.iter().copied());
        }
    });
    IGNORED_LOG.with(|log| {
        if let Some(outer) = log.borrow_mut().as_mut() {
            outer.extend(unknown_properties.iter().cloned());
        }
    });
    (
        result,
        DecodeObservations {
            unknown_enums,
            relaxed_fields,
            unknown_properties,
        },
    )
}

/// Runs `f` with unknown enum values rejected (strict decoding).
pub fn rejecting_unknown_enums<R>(f: impl FnOnce() -> R) -> R {
    with_enum_mode(EnumMode::Reject, f)
}

fn log_len() -> (usize, usize, usize) {
    (
        UNKNOWN_LOG.with(|log| log.borrow().as_ref().map_or(0, Vec::len)),
        RELAXED_LOG.with(|log| log.borrow().as_ref().map_or(0, Vec::len)),
        IGNORED_LOG.with(|log| log.borrow().as_ref().map_or(0, Vec::len)),
    )
}

fn truncate_logs(len: (usize, usize, usize)) {
    IGNORED_LOG.with(|log| {
        if let Some(log) = log.borrow_mut().as_mut() {
            log.truncate(len.2);
        }
    });
    UNKNOWN_LOG.with(|log| {
        if let Some(log) = log.borrow_mut().as_mut() {
            log.truncate(len.0);
        }
    });
    RELAXED_LOG.with(|log| {
        if let Some(log) = log.borrow_mut().as_mut() {
            log.truncate(len.1);
        }
    });
}

/// One candidate of an untagged union.
#[doc(hidden)]
pub type UnionCandidate<'a, T> = (
    &'static str,
    &'a dyn Fn(&Value) -> Result<T, serde_path_to_error::Error<serde_json::Error>>,
);

/// Decodes an untagged union with diagnostics.
///
/// Variants are tried in order, first with unknown enum values rejected (so single-value
/// discriminator enums still select the right branch) and then tolerantly (so a new
/// upstream enum value never fails the whole response). When no variant matches, the error
/// lists every variant with the JSON path and reason of its failure.
#[doc(hidden)]
pub fn decode_untagged<T>(
    type_name: &str,
    value: &Value,
    candidates: &[UnionCandidate<'_, T>],
) -> Result<T, String> {
    // Strict probing: every variant decodes from the union's own JSON path.
    let root = probe_path();
    let try_all = |collect: bool| -> Result<T, Vec<String>> {
        let mut failures = Vec::new();
        for (variant, decode) in candidates {
            let mark = log_len();
            note_probe_path(&root);
            match decode(value) {
                Ok(decoded) => return Ok(decoded),
                Err(error) => {
                    truncate_logs(mark);
                    if collect {
                        let path = error.path().to_string();
                        let mut reason = error.inner().to_string();
                        if reason.len() > 240 {
                            let mut cut = 240;
                            while !reason.is_char_boundary(cut) {
                                cut -= 1;
                            }
                            reason.truncate(cut);
                            reason.push_str("...");
                        }
                        failures.push(format!("{variant} at `{path}`: {reason}"));
                    }
                }
            }
        }
        Err(failures)
    };

    if ENUM_MODE.with(Cell::get) == EnumMode::Tolerant {
        if let Ok(decoded) = with_enum_mode(EnumMode::Reject, || try_all(false)) {
            return Ok(decoded);
        }
    }
    match try_all(true) {
        Ok(decoded) => Ok(decoded),
        Err(failures) => Err(format!(
            "data did not match any variant of untagged enum {type_name}: {}",
            failures.join("; ")
        )),
    }
}

/// Helper used by `untagged_union!` to decode one variant with path tracking.
#[doc(hidden)]
pub fn decode_variant<'de, V: Deserialize<'de>>(
    value: &'de Value,
) -> Result<V, serde_path_to_error::Error<serde_json::Error>> {
    if PROBING.with(Cell::get) {
        return serde_path_to_error::deserialize(crate::models::probe::Probe::new(
            value,
            probe_path(),
        ));
    }
    serde_path_to_error::deserialize(value)
}

/// Declares an open string enum: known variants plus `Unknown(String)`.
#[doc(hidden)]
#[macro_export]
macro_rules! open_str_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $value:literal),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant,)*
            /// A value that was not in the pinned OpenAPI spec; the raw string is preserved.
            Unknown(String),
        }
        impl $name {
            /// Every value known to the pinned OpenAPI spec, in spec order.
            pub const KNOWN_VALUES: &'static [&'static str] = &[$($value),*];
            /// Wire string of this value (the raw string for unknown values).
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $value,)*
                    Self::Unknown(raw) => raw.as_str(),
                }
            }
            /// Returns `false` for values outside the pinned spec.
            pub fn is_known(&self) -> bool {
                !matches!(self, Self::Unknown(_))
            }
            /// Maps a wire string to a variant without failing.
            pub fn from_wire(raw: &str) -> Self {
                match raw {
                    $($value => Self::$variant,)*
                    other => Self::Unknown(other.to_owned()),
                }
            }
        }
        impl $crate::models::support::OpenEnum for $name {
            fn is_known(&self) -> bool {
                $name::is_known(self)
            }
            fn wire_value(&self) -> serde_json::Value {
                serde_json::Value::String(self.as_str().to_owned())
            }
        }
        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
        impl ::std::str::FromStr for $name {
            type Err = ::std::convert::Infallible;
            fn from_str(raw: &str) -> Result<Self, Self::Err> {
                Ok(Self::from_wire(raw))
            }
        }
        /// Converts to the wire string, so typed values feed string option setters
        /// (`BaseOptions::with_cat(UserListEnum::Friends)`).
        impl ::std::convert::From<$name> for String {
            fn from(value: $name) -> String {
                value.as_str().to_owned()
            }
        }
        impl ::std::convert::From<&$name> for String {
            fn from(value: &$name) -> String {
                value.as_str().to_owned()
            }
        }
        /// Compares with the wire string (`selection == "profile"`).
        impl PartialEq<str> for $name {
            fn eq(&self, other: &str) -> bool {
                self.as_str() == other
            }
        }
        impl PartialEq<&str> for $name {
            fn eq(&self, other: &&str) -> bool {
                self.as_str() == *other
            }
        }
        impl PartialEq<$name> for &str {
            fn eq(&self, other: &$name) -> bool {
                *self == other.as_str()
            }
        }
        impl From<&str> for $name {
            fn from(raw: &str) -> Self {
                Self::from_wire(raw)
            }
        }
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let raw = <String as serde::Deserialize>::deserialize(deserializer)?;
                let value = Self::from_wire(&raw);
                if !value.is_known() {
                    $crate::models::support::note_unknown_enum(stringify!($name), raw)
                        .map_err(<D::Error as serde::de::Error>::custom)?;
                }
                Ok(value)
            }
        }
    };
}

/// Declares an open integer enum: known variants plus `Unknown(i64)`.
#[doc(hidden)]
#[macro_export]
macro_rules! open_int_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $value:literal),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant,)*
            /// A value that was not in the pinned OpenAPI spec; the raw number is preserved.
            Unknown(i64),
        }
        impl $name {
            /// Every value known to the pinned OpenAPI spec, in spec order.
            pub const KNOWN_VALUES: &'static [i64] = &[$($value),*];
            /// Wire number of this value (the raw number for unknown values).
            pub fn value(&self) -> i64 {
                match self {
                    $(Self::$variant => $value,)*
                    Self::Unknown(raw) => *raw,
                }
            }
            /// Returns `false` for values outside the pinned spec.
            pub fn is_known(&self) -> bool {
                !matches!(self, Self::Unknown(_))
            }
            /// Maps a wire number to a variant without failing.
            pub fn from_wire(raw: i64) -> Self {
                match raw {
                    $($value => Self::$variant,)*
                    other => Self::Unknown(other),
                }
            }
        }
        impl $crate::models::support::OpenEnum for $name {
            fn is_known(&self) -> bool {
                $name::is_known(self)
            }
            fn wire_value(&self) -> serde_json::Value {
                serde_json::Value::from(self.value())
            }
        }
        impl From<i64> for $name {
            fn from(raw: i64) -> Self {
                Self::from_wire(raw)
            }
        }
        impl From<$name> for i64 {
            fn from(value: $name) -> Self {
                value.value()
            }
        }
        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                write!(f, "{}", self.value())
            }
        }
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_i64(self.value())
            }
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let raw = <i64 as serde::Deserialize>::deserialize(deserializer)?;
                let value = Self::from_wire(raw);
                if !value.is_known() {
                    $crate::models::support::note_unknown_enum(stringify!($name), raw.to_string())
                        .map_err(<D::Error as serde::de::Error>::custom)?;
                }
                Ok(value)
            }
        }
    };
}

/// Declares an untagged union whose decode errors name every variant's failing JSON path.
#[doc(hidden)]
#[macro_export]
macro_rules! untagged_union {
    ($(#[$meta:meta])* $name:ident { $($variant:ident($ty:ty)),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, serde::Serialize)]
        #[serde(untagged)]
        pub enum $name {
            $($variant($ty),)*
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
                $crate::models::support::decode_untagged(
                    stringify!($name),
                    &value,
                    &[$((
                        stringify!($variant),
                        &|value: &serde_json::Value| {
                            $crate::models::support::decode_variant::<$ty>(value).map(Self::$variant)
                        },
                    )),*],
                )
                .map_err(<D::Error as serde::de::Error>::custom)
            }
        }
    };
}

/// Called by `open_untagged_union!` when a payload matches none of the known variants.
///
/// Tolerant decoding records the value (as an [`UnknownEnumValue`] whose `raw` is a
/// truncated JSON excerpt) and keeps it as `Unknown(value)`; strict decoding rejects it.
#[doc(hidden)]
pub fn note_unknown_union(
    type_name: &'static str,
    value: &Value,
    failure: &str,
) -> Result<(), String> {
    if ENUM_MODE.with(Cell::get) == EnumMode::Reject {
        return Err(failure.to_owned());
    }
    let mut raw = value.to_string();
    if raw.len() > 240 {
        let mut cut = 240;
        while !raw.is_char_boundary(cut) {
            cut -= 1;
        }
        raw.truncate(cut);
        raw.push_str("...");
    }
    note_unknown_enum(type_name, raw)
}

/// Declares an untagged union that keeps payloads matching no known variant as
/// `Unknown(serde_json::Value)` (every generated union is open; for example shapes chosen by
/// an open discriminator such as an `action` enum).
#[doc(hidden)]
#[macro_export]
macro_rules! open_untagged_union {
    ($(#[$meta:meta])* $name:ident { $($variant:ident($ty:ty)),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, serde::Serialize)]
        #[serde(untagged)]
        pub enum $name {
            $($variant($ty),)*
            /// A payload that matched none of the variants known to the pinned spec.
            Unknown(serde_json::Value),
        }
        impl $name {
            /// Returns `false` when the payload matched no variant of the pinned spec.
            pub fn is_known(&self) -> bool {
                !matches!(self, Self::Unknown(_))
            }
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
                match $crate::models::support::decode_untagged(
                    stringify!($name),
                    &value,
                    &[$((
                        stringify!($variant),
                        &|value: &serde_json::Value| {
                            $crate::models::support::decode_variant::<$ty>(value).map(Self::$variant)
                        },
                    )),*],
                ) {
                    Ok(decoded) => Ok(decoded),
                    Err(failure) => {
                        $crate::models::support::note_unknown_union(stringify!($name), &value, &failure)
                            .map_err(<D::Error as serde::de::Error>::custom)?;
                        Ok(Self::Unknown(value))
                    }
                }
            }
        }
    };
}

#[cfg(test)]
#[allow(dead_code, private_interfaces)]
mod tests {
    use super::*;

    crate::open_str_enum!(Color { Red => "red", Green => "green" });
    crate::open_int_enum!(Level { One => 1, Two => 2 });

    #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
    pub struct Tagged {
        kind: OnlyA,
        value: i64,
    }
    crate::open_str_enum!(OnlyA { A => "a" });
    crate::open_str_enum!(OnlyB { B => "b" });
    #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
    pub struct TaggedB {
        kind: OnlyB,
        value: i64,
    }
    crate::untagged_union!(Either { Variant1(Tagged), Variant2(TaggedB) });

    #[test]
    fn open_enums_round_trip_unknown_values() {
        let color: Color = serde_json::from_str("\"blue\"").expect("decode");
        assert_eq!(color, Color::Unknown("blue".into()));
        assert!(!color.is_known());
        assert_eq!(serde_json::to_string(&color).expect("encode"), "\"blue\"");
        assert_eq!(Color::KNOWN_VALUES, &["red", "green"]);
        let level: Level = serde_json::from_str("7").expect("decode");
        assert_eq!(level, Level::Unknown(7));
        assert_eq!(serde_json::to_string(&level).expect("encode"), "7");
        assert_eq!(
            serde_json::from_str::<Level>("2").expect("decode"),
            Level::Two
        );
    }

    #[test]
    fn strict_mode_rejects_unknown_enum_values() {
        let result = rejecting_unknown_enums(|| serde_json::from_str::<Color>("\"blue\""));
        assert!(result.is_err());
        assert!(serde_json::from_str::<Color>("\"blue\"").is_ok());
    }

    #[test]
    fn unions_prefer_known_discriminators_then_fall_back() {
        let b: Either = serde_json::from_str(r#"{"kind":"b","value":1}"#).expect("decode");
        assert!(matches!(b, Either::Variant2(_)));
        let (unknown, seen) =
            observe(|| serde_json::from_str::<Either>(r#"{"kind":"z","value":1}"#));
        assert!(matches!(unknown.expect("decode"), Either::Variant1(_)));
        assert_eq!(seen.unknown_enums.len(), 1);
        let error = serde_json::from_str::<Either>(r#"{"kind":"a","value":"x"}"#)
            .expect_err("must fail")
            .to_string();
        assert!(error.contains("Variant1 at `value`"), "{error}");
        assert!(error.contains("Variant2 at `"), "{error}");
    }

    crate::open_untagged_union!(OpenEither { Variant1(Tagged), Variant2(TaggedB) });

    #[test]
    fn open_unions_keep_unmatched_payloads_unless_strict() {
        let known: OpenEither = serde_json::from_str(r#"{"kind":"b","value":1}"#).expect("decode");
        assert!(matches!(known, OpenEither::Variant2(_)));
        assert!(known.is_known());
        let raw = r#"{"other":true}"#;
        let (unknown, seen) = observe(|| serde_json::from_str::<OpenEither>(raw));
        let unknown = unknown.expect("tolerant decode keeps the payload");
        assert_eq!(
            unknown,
            OpenEither::Unknown(serde_json::json!({"other": true}))
        );
        assert!(!unknown.is_known());
        assert_eq!(serde_json::to_string(&unknown).expect("encode"), raw);
        assert_eq!(seen.unknown_enums.len(), 1);
        assert_eq!(seen.unknown_enums[0].type_name, "OpenEither");
        let strict = rejecting_unknown_enums(|| serde_json::from_str::<OpenEither>(raw))
            .expect_err("strict decoding rejects unknown shapes")
            .to_string();
        assert!(
            strict.contains("did not match any variant of untagged enum OpenEither"),
            "{strict}"
        );
    }
}
