// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountMeterUsage {
    #[serde(rename = "accountId")]
    pub account_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    pub usage: i64,
    /// max(0, limit - usage), or null when no limit exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub balance: Option<i64>,
    /// Describes usage relative to the account's configured limit only. Known values are `WITHIN_LIMIT` and `LIMIT_REACHED`. `LIMIT_REACHED` applies when a limit exists and usage is greater than or equal to it; otherwise, `WITHIN_LIMIT` applies. `WITHIN_LIMIT` does not guarantee that usage is permitted; organization-level and system limits can still block the account. Clients must tolerate unknown values as new states are added.
    #[serde(rename = "usageState")]
    pub usage_state: String,
}
