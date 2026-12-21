// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// AVAILABLE: the authorized conversation and a complete visible message page were read for the current repository action. NOT\_AVAILABLE: that history could not be projected; no repository lookup ran.
    pub enum AgentSessionRepositoriesConversationSnapshot {
        Available => "AVAILABLE",
        NotAvailable => "NOT_AVAILABLE",
    }
}

crate::open_enum! {
    /// CONVERSATION: state came from the current authorized conversation read. ASSOCIATION: no current conversation state was available, so public association state is shown.
    pub enum AgentSessionRepositoriesStateSource {
        Conversation => "CONVERSATION",
        Association => "ASSOCIATION",
    }
}

/// **Experimental.** Verified repository choices or selection validation for one current repository action on an agent session. Does not return conversation history or the latest reply.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSessionRepositories {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentSessionRepositoriesAgent>,
    /// Canonical conversation ID.
    #[serde(rename = "conversationId", default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
    /// AVAILABLE: the authorized conversation and a complete visible message page were read for the current repository action. NOT\_AVAILABLE: that history could not be projected; no repository lookup ran.
    #[serde(rename = "conversationSnapshot", default, skip_serializing_if = "Option::is_none")]
    pub conversation_snapshot: Option<AgentSessionRepositoriesConversationSnapshot>,
    /// Numeric work item ID.
    #[serde(rename = "issueId", default, skip_serializing_if = "Option::is_none")]
    pub issue_id: Option<String>,
    /// Work item key.
    #[serde(rename = "issueKey", default, skip_serializing_if = "Option::is_none")]
    pub issue_key: Option<String>,
    #[serde(rename = "pendingInteraction", default, skip_serializing_if = "Option::is_none")]
    pub pending_interaction: Option<AgentSessionPendingInteraction>,
    #[serde(rename = "repositorySearch", default, skip_serializing_if = "Option::is_none")]
    pub repository_search: Option<AgentSessionRepositorySearch>,
    #[serde(rename = "repositorySelection", default, skip_serializing_if = "Option::is_none")]
    pub repository_selection: Option<AgentSessionRepositorySelection>,
    /// Current conversation state, for example INPUT\_REQUIRED.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// CONVERSATION: state came from the current authorized conversation read. ASSOCIATION: no current conversation state was available, so public association state is shown.
    #[serde(rename = "stateSource", default, skip_serializing_if = "Option::is_none")]
    pub state_source: Option<AgentSessionRepositoriesStateSource>,
}
