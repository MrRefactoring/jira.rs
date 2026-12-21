// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeterSummaryAllowance {
    /// Included allowance plus committed packs.
    pub total: i64,
    /// Included allowance, including usage packs.
    pub included: i64,
    /// Allowance from active committed packs.
    #[serde(rename = "committedPacks")]
    pub committed_packs: i64,
}
