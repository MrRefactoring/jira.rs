// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueSingleGroupPickerPayloadType {
    #[serde(rename = "grouppicker.single")]
    GrouppickerSingle,
}

/// **Experimental.** The default value for a group picker custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueSingleGroupPickerPayload {
    /// The ID of the the default group.
    #[serde(rename = "groupId")]
    pub group_id: String,
    pub r#type: IssueTypeDefaultValueSingleGroupPickerPayloadType,
}
