// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.** Request bean for updating field scheme parameters across multiple schemes and work types.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateFieldSchemeParametersRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<FieldsSchemeItemParameter>,
    /// The list of field scheme IDs to update
    #[serde(rename = "schemeIds", default, skip_serializing_if = "Option::is_none")]
    pub scheme_ids: Option<Vec<i64>>,
    /// The list of work type-specific parameter overrides, may be empty if only default parameters are being updated
    #[serde(rename = "workTypeParameters", default, skip_serializing_if = "Option::is_none")]
    pub work_type_parameters: Option<Vec<FieldsSchemeItemWorkTypeParameter>>,
}
