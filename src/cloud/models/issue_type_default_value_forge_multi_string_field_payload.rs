// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueForgeMultiStringFieldPayloadType {
    #[serde(rename = "forge.string.list")]
    ForgeStringList,
}

/// **Experimental.** The default text for a Forge collection of strings custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueForgeMultiStringFieldPayload {
    pub r#type: IssueTypeDefaultValueForgeMultiStringFieldPayloadType,
    /// List of string values. The maximum length for a value is 254 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
}
