// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum AgentSessionPendingInteractionType {
        RepositoryChoice => "REPOSITORY_CHOICE",
        QuestionSet => "QUESTION_SET",
        A2UiAction => "A2UI_ACTION",
        Unsupported => "UNSUPPORTED",
    }
}

/// **Experimental.** A current outstanding question. Identifiers come from the runtime; a write must recheck them before answering.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSessionPendingInteraction {
    #[serde(rename = "actionName", default, skip_serializing_if = "Option::is_none")]
    pub action_name: Option<String>,
    #[serde(rename = "canSkip", default, skip_serializing_if = "Option::is_none")]
    pub can_skip: Option<bool>,
    #[serde(rename = "invocationId", default, skip_serializing_if = "Option::is_none")]
    pub invocation_id: Option<String>,
    #[serde(rename = "messageId", default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<String>,
    #[serde(rename = "modelSelection", default, skip_serializing_if = "Option::is_none")]
    pub model_selection: Option<AgentSessionModelSelection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub questions: Option<Vec<AgentSessionPendingQuestion>>,
    /// Verified repository choices. Empty means none were supplied by a verified repository lookup; it does not describe which repositories are connected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repositories: Option<Vec<AgentSessionRepositoryChoice>>,
    /// Whether this known input has an available native response transport. This is not write authorization.
    #[serde(rename = "supportedInMcp", default, skip_serializing_if = "Option::is_none")]
    pub supported_in_mcp: Option<bool>,
    #[serde(rename = "supportedRepositoryHosts", default, skip_serializing_if = "Option::is_none")]
    pub supported_repository_hosts: Option<Vec<String>>,
    #[serde(rename = "surfaceId", default, skip_serializing_if = "Option::is_none")]
    pub surface_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<AgentSessionPendingInteractionType>,
}
