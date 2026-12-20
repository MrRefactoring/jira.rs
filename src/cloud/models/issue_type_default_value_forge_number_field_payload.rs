// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueForgeNumberFieldPayloadType {
    #[serde(rename = "forge.number")]
    ForgeNumber,
}

/// **Experimental.** Default value for a Forge number custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueForgeNumberFieldPayload {
    /// The default floating-point number.
    pub number: f64,
    pub r#type: IssueTypeDefaultValueForgeNumberFieldPayloadType,
}
