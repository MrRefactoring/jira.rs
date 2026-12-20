// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// A description of the changes that a workflow update made, provided by a user.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkflowChangeSummary {
    /// The workflow version that the update was made from.
    #[serde(rename = "fromVersion", default, skip_serializing_if = "Option::is_none")]
    pub from_version: Option<i64>,
    /// The description of the changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The timestamp when the description was last written.
    #[serde(rename = "writtenAt", default, skip_serializing_if = "Option::is_none")]
    pub written_at: Option<String>,
}
