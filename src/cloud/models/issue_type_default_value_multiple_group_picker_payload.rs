// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueMultipleGroupPickerPayloadType {
    #[serde(rename = "grouppicker.multiple")]
    GrouppickerMultiple,
}

/// **Experimental.** The default value for a multiple group picker custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueMultipleGroupPickerPayload {
    /// The IDs of the default groups.
    #[serde(rename = "groupIds")]
    pub group_ids: Vec<String>,
    pub r#type: IssueTypeDefaultValueMultipleGroupPickerPayloadType,
}
