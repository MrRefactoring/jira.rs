// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// One item per input row, in request order. `FAILURE` includes `error`; `SUCCESS` carries nothing else, because a removed limit has no value left to report.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UbpDeleteLimitResult {
    #[serde(rename = "accountId", default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Outcome of this row, not an HTTP status. Known values are `SUCCESS` and `FAILURE`. Clients must tolerate unknown values.
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<UbpDeleteLimitsRowProblem>,
}
