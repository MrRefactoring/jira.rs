// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// JIRA\_WORK\_ITEM\_NOT\_VISIBLE: missing or not visible to the caller. INVALID\_PAGING\_OPTIONS: references to the same work item supplied different limits or cursors, or the cursor does not belong to this work item. AGENT\_SESSIONS\_UNAVAILABLE: sessions could not be read; retry later.
    pub enum AgentSessionSearchWorkItemErrorCode {
        JiraWorkItemNotVisible => "JIRA_WORK_ITEM_NOT_VISIBLE",
        InvalidPagingOptions => "INVALID_PAGING_OPTIONS",
        AgentSessionsUnavailable => "AGENT_SESSIONS_UNAVAILABLE",
    }
}

/// **Experimental.** A per-work-item error inside an HTTP 200 response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSessionSearchWorkItemError {
    /// JIRA\_WORK\_ITEM\_NOT\_VISIBLE: missing or not visible to the caller. INVALID\_PAGING\_OPTIONS: references to the same work item supplied different limits or cursors, or the cursor does not belong to this work item. AGENT\_SESSIONS\_UNAVAILABLE: sessions could not be read; retry later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<AgentSessionSearchWorkItemErrorCode>,
    /// Error message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}
