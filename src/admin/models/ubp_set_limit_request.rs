// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// Sets an absolute limit. Unknown fields are ignored.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct UbpSetLimitRequest {
    /// Absolute usage limit. Must be an integer greater than or equal to 25; strings and fractional values are invalid.
    pub limit: i64,
}
