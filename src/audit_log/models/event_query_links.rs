// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventQueryLinks {
    /// Absolute public API URL for retrieving this query.
    #[serde(rename = "self")]
    pub self_: String,
    /// Absolute public API URL for retrieving this query's results.
    pub results: String,
    /// Absolute public API URL for cancelling this query.
    pub cancel: String,
}
