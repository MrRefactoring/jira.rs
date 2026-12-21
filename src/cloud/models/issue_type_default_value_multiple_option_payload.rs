// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueMultipleOptionPayloadType {
    #[serde(rename = "option.multiple")]
    OptionMultiple,
}

/// **Experimental.** The default value for a multi-select custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueMultipleOptionPayload {
    /// The list of IDs of the default options.
    #[serde(rename = "optionIds")]
    pub option_ids: Vec<String>,
    pub r#type: IssueTypeDefaultValueMultipleOptionPayloadType,
}
