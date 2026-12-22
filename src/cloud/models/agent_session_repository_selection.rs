// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// ACCEPTED: the repository is connected to this site, offered by the question and readable by you, and any SCM Write access the question requires was confirmed. DENIED: required SCM access is missing. NOT\_FOUND: the ID is not a connected repository that this question accepts. UNAVAILABLE: access could not be verified; do not answer. NOT\_AVAILABLE: the session has no current repository question that can be answered here.
    pub enum AgentSessionRepositorySelectionStatus {
        Accepted => "ACCEPTED",
        Denied => "DENIED",
        NotFound => "NOT_FOUND",
        Unavailable => "UNAVAILABLE",
        NotAvailable => "NOT_AVAILABLE",
    }
}

/// **Experimental.** Validation of selectedRepositoryId against the current repository question, site and caller. Answer only when the status is ACCEPTED and the identifiers still match the question being answered.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSessionRepositorySelection {
    /// Runtime invocation ID of the validated question.
    #[serde(rename = "invocationId", default, skip_serializing_if = "Option::is_none")]
    pub invocation_id: Option<String>,
    /// Runtime message ID of the validated question.
    #[serde(rename = "messageId", default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<AgentSessionRepositoryChoice>,
    /// ACCEPTED: the repository is connected to this site, offered by the question and readable by you, and any SCM Write access the question requires was confirmed. DENIED: required SCM access is missing. NOT\_FOUND: the ID is not a connected repository that this question accepts. UNAVAILABLE: access could not be verified; do not answer. NOT\_AVAILABLE: the session has no current repository question that can be answered here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<AgentSessionRepositorySelectionStatus>,
    /// Whether the question required SCM Write access and it was confirmed for this selection.
    #[serde(rename = "writeAccessVerified", default, skip_serializing_if = "Option::is_none")]
    pub write_access_verified: Option<bool>,
}
