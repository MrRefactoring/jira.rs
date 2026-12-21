// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// The job result when the request succeeds, or null otherwise.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UnitCreateResult {
    /// Your unit has a unique ID. Find this ID in your Atlassian Administration URL when viewing the unit’s details. This ID is also returned by the jobs API after successfully creating a unit.
    #[serde(rename = "unitId")]
    pub unit_id: String,
}
