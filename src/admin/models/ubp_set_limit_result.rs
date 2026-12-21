// @generated. Do not edit: change the generator or the specification.

use serde::Serialize;

/// One item per input row, in request order. `SUCCESS` includes `result`; `FAILURE` includes `error`. Only one is present.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
pub enum UbpSetLimitResult {
    Variant0(serde_json::Value),
    /// A shape the specification does not describe.
    Other(serde_json::Value),
}

crate::core::untagged::untagged!(UbpSetLimitResult { Variant0, Other });
