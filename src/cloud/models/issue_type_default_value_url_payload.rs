// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueUrlPayloadType {
    #[serde(rename = "url")]
    Url,
}

/// **Experimental.** The default value for a URL custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueUrlPayload {
    pub r#type: IssueTypeDefaultValueUrlPayloadType,
    /// The default URL.
    pub url: String,
}
