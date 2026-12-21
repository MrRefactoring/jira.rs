// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LimitsInfo {
    /// Whether this meter supports setting usage limits through the public API.
    pub supported: bool,
    /// Dimensions the limits can be keyed on; empty when supported is false.
    pub dimensions: Vec<LimitDimension>,
}
