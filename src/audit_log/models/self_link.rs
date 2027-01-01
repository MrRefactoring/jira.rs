// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SelfLink {
    /// Absolute public API URL for this resource or collection at the
    /// canonical or site gateway entry point used by the request.
    #[serde(rename = "self")]
    pub self_: String,
}
