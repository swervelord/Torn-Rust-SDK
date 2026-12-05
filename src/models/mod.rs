//! Response model modules used by typed and raw wrapper APIs.

/// Auto-generated model definitions.
pub mod generated;
/// Runtime support for generated models (open enums, untagged unions, decode modes).
#[macro_use]
pub mod support;
/// Manually curated typed model definitions for high-value selections.
pub mod manual;
/// Path-tracking deserializer behind strict unknown-property detection.
pub(crate) mod probe;
