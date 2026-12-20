// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// The meter list isn't paginated, so it has only self.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeterCatalogLinks {
    /// Relative path for this request, including the key filter when present.
    #[serde(rename = "self")]
    pub self_: String,
}
