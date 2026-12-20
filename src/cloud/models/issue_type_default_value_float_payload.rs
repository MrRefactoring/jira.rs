// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueFloatPayloadType {
    #[serde(rename = "float")]
    Float,
}

/// **Experimental.** Default value for a float (number) custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueFloatPayload {
    /// The default floating-point number.
    pub number: f64,
    pub r#type: IssueTypeDefaultValueFloatPayloadType,
}
