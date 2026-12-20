// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CustomFieldContextDefaultValueForgeUserFieldType {
    #[serde(rename = "forge.user")]
    ForgeUser,
}

/// Defaults for a Forge user custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CustomFieldContextDefaultValueForgeUserField {
    /// The ID of the default user.
    #[serde(rename = "accountId")]
    pub account_id: String,
    /// The ID of the context.
    #[serde(rename = "contextId")]
    pub context_id: String,
    pub r#type: CustomFieldContextDefaultValueForgeUserFieldType,
    #[serde(rename = "userFilter", default, skip_serializing_if = "Option::is_none")]
    pub user_filter: Option<UserFilter>,
}
