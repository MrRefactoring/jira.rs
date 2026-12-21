// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.** Result of updating field scheme parameters for a specific field, scheme, and optional work type.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateFieldSchemeParametersPartialFailure {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(rename = "fieldId")]
    pub field_id: String,
    #[serde(rename = "schemeId")]
    pub scheme_id: i64,
    pub success: bool,
    #[serde(rename = "workTypeId", default, skip_serializing_if = "Option::is_none")]
    pub work_type_id: Option<i64>,
}
