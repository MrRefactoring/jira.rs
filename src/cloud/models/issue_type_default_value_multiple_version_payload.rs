// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueMultipleVersionPayloadType {
    #[serde(rename = "version.multiple")]
    VersionMultiple,
}

/// **Experimental.** The default value for a multiple version picker custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueMultipleVersionPayload {
    pub r#type: IssueTypeDefaultValueMultipleVersionPayloadType,
    /// The IDs of the default versions.
    #[serde(rename = "versionIds")]
    pub version_ids: Vec<String>,
}
