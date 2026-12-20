// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.** Work items whose agent sessions to list, each paged independently.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AgentSessionSearchRequest {
    /// Between 1 and 20 work item references. The limit applies to submitted entries, before keys and IDs that identify the same work item are combined.
    #[serde(rename = "workItems", default, skip_serializing_if = "Option::is_none")]
    pub work_items: Option<Vec<AgentSessionSearchWorkItem>>,
}
