// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LimitDimension {
    /// Dimension key, for example accountId.
    pub key: String,
    /// Dimension value type.
    pub r#type: String,
}
