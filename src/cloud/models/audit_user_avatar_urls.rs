// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditUserAvatarUrls {
    #[serde(rename = "16x16", default, skip_serializing_if = "Option::is_none")]
    pub n16x16: Option<String>,
    #[serde(rename = "24x24", default, skip_serializing_if = "Option::is_none")]
    pub n24x24: Option<String>,
    #[serde(rename = "32x32", default, skip_serializing_if = "Option::is_none")]
    pub n32x32: Option<String>,
    #[serde(rename = "48x48", default, skip_serializing_if = "Option::is_none")]
    pub n48x48: Option<String>,
}
