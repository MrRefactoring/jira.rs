// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueForgeMultiGroupFieldPayloadType {
    #[serde(rename = "forge.group.list")]
    ForgeGroupList,
}

/// **Experimental.** The default value for a Forge collection of groups custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueForgeMultiGroupFieldPayload {
    /// The IDs of the default groups.
    #[serde(rename = "groupIds")]
    pub group_ids: Vec<String>,
    pub r#type: IssueTypeDefaultValueForgeMultiGroupFieldPayloadType,
}
