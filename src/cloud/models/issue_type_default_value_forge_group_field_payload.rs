// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueForgeGroupFieldPayloadType {
    #[serde(rename = "forge.group")]
    ForgeGroup,
}

/// **Experimental.** The default value for a Forge group custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueForgeGroupFieldPayload {
    /// The ID of the the default group.
    #[serde(rename = "groupId")]
    pub group_id: String,
    pub r#type: IssueTypeDefaultValueForgeGroupFieldPayloadType,
}
