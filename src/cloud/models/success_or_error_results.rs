// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SuccessOrErrorResults {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<RemoveFieldParametersResultError>,
    #[serde(rename = "fieldId", default, skip_serializing_if = "Option::is_none")]
    pub field_id: Option<String>,
    #[serde(rename = "schemeId", default, skip_serializing_if = "Option::is_none")]
    pub scheme_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
    #[serde(rename = "workTypeIds", default, skip_serializing_if = "Option::is_none")]
    pub work_type_ids: Option<Vec<i64>>,
}
