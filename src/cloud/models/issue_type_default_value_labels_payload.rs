// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueLabelsPayloadType {
    #[serde(rename = "labels")]
    Labels,
}

/// **Experimental.** Default value for a labels custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueLabelsPayload {
    /// The default labels value.
    pub labels: Vec<String>,
    pub r#type: IssueTypeDefaultValueLabelsPayloadType,
}
