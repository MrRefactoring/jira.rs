// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventActionAttributes {
    /// Localized action name, or an empty string when no label is registered.
    #[serde(rename = "displayName")]
    pub display_name: String,
    /// Localized filter-group names; may be empty.
    #[serde(rename = "groupDisplayNames")]
    pub group_display_names: Vec<String>,
}
