// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// COMPLETE: all eligible candidates in this bounded DevAI response were checked; this does not mean every connected repository was enumerated. INCOMPLETE: a provider or permission lookup failed, or a known bound was reached; only verified matches are returned, so try a narrower search. NOT\_AVAILABLE: the session has no current repository question that can be answered here; no search ran.
    pub enum AgentSessionRepositorySearchStatus {
        Complete => "COMPLETE",
        Incomplete => "INCOMPLETE",
        NotAvailable => "NOT_AVAILABLE",
    }
}

/// **Experimental.** Outcome of a repository suggestions or name-search lookup on the dedicated repositories resource. Verified matches are returned in pendingInteraction.repositories. A search never selects a repository.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSessionRepositorySearch {
    /// COMPLETE: all eligible candidates in this bounded DevAI response were checked; this does not mean every connected repository was enumerated. INCOMPLETE: a provider or permission lookup failed, or a known bound was reached; only verified matches are returned, so try a narrower search. NOT\_AVAILABLE: the session has no current repository question that can be answered here; no search ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<AgentSessionRepositorySearchStatus>,
}
