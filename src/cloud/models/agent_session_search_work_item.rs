// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.** One work item reference with optional paging.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AgentSessionSearchWorkItem {
    /// The nextCursor returned for this work item by a previous call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Work item key or numeric ID.
    #[serde(rename = "issueIdOrKey", default, skip_serializing_if = "Option::is_none")]
    pub issue_id_or_key: Option<String>,
    /// Maximum associations to read for this work item, from 1 to 25. Defaults to 20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}
