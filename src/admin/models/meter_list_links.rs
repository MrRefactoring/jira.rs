// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeterListLinks {
    /// Relative path for this request.
    #[serde(rename = "self")]
    pub self_: String,
    /// Relative next-page path with only the `cursor` query parameter; the cursor carries the page size. May be present after a short or empty page; continue until absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    /// Relative previous-page path, when supported; otherwise omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev: Option<String>,
}
