// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueProjectPayloadType {
    #[serde(rename = "project")]
    Project,
}

/// **Experimental.** The default value for a project custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueProjectPayload {
    /// The ID of the default project.
    #[serde(rename = "projectId")]
    pub project_id: String,
    pub r#type: IssueTypeDefaultValueProjectPayloadType,
}
