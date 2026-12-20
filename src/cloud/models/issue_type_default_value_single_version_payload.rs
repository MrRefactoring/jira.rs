// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueSingleVersionPayloadType {
    #[serde(rename = "version.single")]
    VersionSingle,
}

/// **Experimental.** The default value for a version picker custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueSingleVersionPayload {
    pub r#type: IssueTypeDefaultValueSingleVersionPayloadType,
    /// The ID of the default version.
    #[serde(rename = "versionId")]
    pub version_id: String,
}
