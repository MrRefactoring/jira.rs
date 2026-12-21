// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueForgeUserFieldPayloadType {
    #[serde(rename = "forge.user")]
    ForgeUser,
}

/// **Experimental.** Defaults for a Forge user custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueForgeUserFieldPayload {
    /// The ID of the default user.
    #[serde(rename = "accountId")]
    pub account_id: String,
    pub r#type: IssueTypeDefaultValueForgeUserFieldPayloadType,
}
