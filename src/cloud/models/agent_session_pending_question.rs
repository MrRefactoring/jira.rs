// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSessionPendingQuestion {
    #[serde(rename = "allowFreeText", default, skip_serializing_if = "Option::is_none")]
    pub allow_free_text: Option<bool>,
    /// Whether the input declares multiple selection. Absent for native questions without a declared restriction; false for the single-choice A2UI component.
    #[serde(rename = "allowMultiple", default, skip_serializing_if = "Option::is_none")]
    pub allow_multiple: Option<bool>,
    /// Native ask\_question: zero-based question position encoded as a string. A2UI: the runtime's question ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<AgentSessionQuestionOption>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
}
