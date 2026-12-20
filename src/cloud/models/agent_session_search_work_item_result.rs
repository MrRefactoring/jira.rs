// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.** A page of session summaries, or an error, for one work item.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSessionSearchWorkItemResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<AgentSessionSearchWorkItemError>,
    /// The first spelling submitted for this work item.
    #[serde(rename = "issueIdOrKey", default, skip_serializing_if = "Option::is_none")]
    pub issue_id_or_key: Option<String>,
    /// Pass as this work item's cursor to read its next page. Absent on the final page.
    #[serde(rename = "nextCursor", default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// Summaries on this page. Absent when error is set; empty when this page holds no supported sessions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sessions: Option<Vec<AgentSessionSummary>>,
}
