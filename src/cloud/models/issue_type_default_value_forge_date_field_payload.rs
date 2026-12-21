// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueForgeDateFieldPayloadType {
    #[serde(rename = "forge.date")]
    ForgeDate,
}

/// **Experimental.** The default value for a Forge date custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueForgeDateFieldPayload {
    /// The default date in ISO format. Ignored if `useCurrent` is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    pub r#type: IssueTypeDefaultValueForgeDateFieldPayloadType,
    /// Whether to use the current date.
    #[serde(rename = "useCurrent", default, skip_serializing_if = "Option::is_none")]
    pub use_current: Option<bool>,
}
