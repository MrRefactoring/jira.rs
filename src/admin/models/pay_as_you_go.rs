// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PayAsYouGo {
    /// Whether pay as you go is enabled for this meter (allowing usage beyond the included allowance).
    pub enabled: bool,
    /// Null when disabled or enabled without a cap. When enabled, a nonnegative pay-as-you-go cap; zero stops usage at the total allowance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}
