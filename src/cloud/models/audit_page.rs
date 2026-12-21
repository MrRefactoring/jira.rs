// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditPage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entries: Option<Vec<AuditEntry>>,
    #[serde(rename = "isLast", default, skip_serializing_if = "Option::is_none")]
    pub is_last: Option<bool>,
    #[serde(rename = "nextPageToken", default, skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<String>,
    #[serde(rename = "nextPageURL", default, skip_serializing_if = "Option::is_none")]
    pub next_page_url: Option<String>,
}
