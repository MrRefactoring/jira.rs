// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueSingleUserPickerPayloadType {
    #[serde(rename = "single.user.select")]
    SingleUserSelect,
}

/// **Experimental.** Defaults for a User Picker (single) custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueSingleUserPickerPayload {
    /// The ID of the default user.
    #[serde(rename = "accountId")]
    pub account_id: String,
    pub r#type: IssueTypeDefaultValueSingleUserPickerPayloadType,
}
