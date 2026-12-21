// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CSATFeedbackFull {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<AdditionalComment>,
    /// A numeric representation of the rating, this must be an integer value between 1 and 5.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<i64>,
    /// Indicates the type of feedback, supported values: `csat`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}
