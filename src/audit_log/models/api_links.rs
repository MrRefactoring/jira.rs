// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// Resource links that are included when available.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApiLinks {
    /// Canonical API URL for the resource.
    #[serde(rename = "self", default, skip_serializing_if = "Option::is_none")]
    pub self_: Option<String>,
    /// Alternate destination URL for the resource. This link is not currently returned for events in asynchronous query results.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
}
