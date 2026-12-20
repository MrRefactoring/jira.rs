// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueSingleOptionPayloadType {
    #[serde(rename = "option.single")]
    OptionSingle,
}

/// **Experimental.** The default value for a single select custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueSingleOptionPayload {
    /// The ID of the default option.
    #[serde(rename = "optionId")]
    pub option_id: String,
    pub r#type: IssueTypeDefaultValueSingleOptionPayloadType,
}
