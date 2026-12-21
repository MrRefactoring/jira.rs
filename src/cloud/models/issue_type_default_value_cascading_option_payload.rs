// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueCascadingOptionPayloadType {
    #[serde(rename = "option.cascading")]
    OptionCascading,
}

/// **Experimental.** The default value for a cascading select custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueCascadingOptionPayload {
    /// The ID of the default cascading option.
    #[serde(rename = "cascadingOptionId", default, skip_serializing_if = "Option::is_none")]
    pub cascading_option_id: Option<String>,
    /// The ID of the default option.
    #[serde(rename = "optionId")]
    pub option_id: String,
    pub r#type: IssueTypeDefaultValueCascadingOptionPayloadType,
}
