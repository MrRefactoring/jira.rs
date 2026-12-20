// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.** Public summary of one agent session on a work item. Contains no conversation content.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSessionSummary {
    /// Rovo agent ID.
    #[serde(rename = "agentId", default, skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// Agent display name.
    #[serde(rename = "agentName", default, skip_serializing_if = "Option::is_none")]
    pub agent_name: Option<String>,
    /// Advisory: the caller started this session and it is still running. Stopping reauthorizes when it runs.
    #[serde(rename = "canStop", default, skip_serializing_if = "Option::is_none")]
    pub can_stop: Option<bool>,
    /// Canonical conversation ID, accepted by the session detail operation.
    #[serde(rename = "conversationId", default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
    /// When the session state last changed, in ISO-8601 format.
    #[serde(rename = "lastStateChangeAt", default, skip_serializing_if = "Option::is_none")]
    pub last_state_change_at: Option<String>,
    /// When the session started, in ISO-8601 format.
    #[serde(rename = "startedAt", default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// Account ID of the user who started the session.
    #[serde(rename = "startedByAccountId", default, skip_serializing_if = "Option::is_none")]
    pub started_by_account_id: Option<String>,
    /// True only when the caller started this session.
    #[serde(rename = "startedByYou", default, skip_serializing_if = "Option::is_none")]
    pub started_by_you: Option<bool>,
    /// Current session state, for example WORKING or INPUT\_REQUIRED.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}
