// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueMultiUserPickerPayloadType {
    #[serde(rename = "multi.user.select")]
    MultiUserSelect,
}

/// **Experimental.** The default value for a User Picker (multiple) custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueMultiUserPickerPayload {
    /// The IDs of the default users.
    #[serde(rename = "accountIds")]
    pub account_ids: Vec<String>,
    pub r#type: IssueTypeDefaultValueMultiUserPickerPayloadType,
}
