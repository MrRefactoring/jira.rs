// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SecuritySchemeLevelMember {
    /// The value corresponding to the specified member type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// The issue security level member type, e.g `reporter`, `group`, `user`, `projectrole`, `applicationRole`.
    pub r#type: String,
}
