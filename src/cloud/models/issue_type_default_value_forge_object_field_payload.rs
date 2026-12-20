// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueForgeObjectFieldPayloadType {
    #[serde(rename = "forge.object")]
    ForgeObject,
}

/// **Experimental.** The default value for a Forge object custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueForgeObjectFieldPayload {
    /// The default JSON object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object: Option<std::collections::HashMap<String, serde_json::Value>>,
    pub r#type: IssueTypeDefaultValueForgeObjectFieldPayloadType,
}
