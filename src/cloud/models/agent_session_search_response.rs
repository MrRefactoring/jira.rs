// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.** Agent session summaries grouped by requested work item.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSessionSearchResponse {
    /// One group per visible work item, in request order, or one error per reference that failed.
    #[serde(rename = "workItems", default, skip_serializing_if = "Option::is_none")]
    pub work_items: Option<Vec<AgentSessionSearchWorkItemResult>>,
}
