// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueForgeStringFieldPayloadType {
    #[serde(rename = "forge.string")]
    ForgeString,
}

/// **Experimental.** The default text for a Forge string custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueForgeStringFieldPayload {
    /// The default text. The maximum length is 254 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    pub r#type: IssueTypeDefaultValueForgeStringFieldPayloadType,
}
