// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CustomFieldContextDefaultValueMultipleVersionPickerType {
    #[serde(rename = "version.multiple")]
    VersionMultiple,
}

/// The default value for a multiple version picker custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CustomFieldContextDefaultValueMultipleVersionPicker {
    /// The ID of the context.
    #[serde(rename = "contextId")]
    pub context_id: String,
    pub r#type: CustomFieldContextDefaultValueMultipleVersionPickerType,
    /// The IDs of the default versions.
    #[serde(rename = "versionIds")]
    pub version_ids: Vec<String>,
}
