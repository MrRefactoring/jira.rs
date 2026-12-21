// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SecuritySchemeLevel {
    /// The description of the issue security scheme level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Specifies whether the level is the default level. False by default.
    #[serde(rename = "isDefault", default, skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
    /// The list of level members which should be added to the issue security scheme level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<SecuritySchemeLevelMember>>,
    /// The name of the issue security scheme level. Must be unique.
    pub name: String,
}
