// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScreenTabSummary {
    #[serde(rename = "screenId", default, skip_serializing_if = "Option::is_none")]
    pub screen_id: Option<i64>,
    #[serde(rename = "tabId", default, skip_serializing_if = "Option::is_none")]
    pub tab_id: Option<i64>,
    #[serde(rename = "tabName", default, skip_serializing_if = "Option::is_none")]
    pub tab_name: Option<String>,
}
