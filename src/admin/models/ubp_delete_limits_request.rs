// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// Duplicate account IDs reject the entire request. Invalid row fields produce per-row errors.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct UbpDeleteLimitsRequest {
    pub rows: Vec<UbpDeleteLimitsRow>,
}
