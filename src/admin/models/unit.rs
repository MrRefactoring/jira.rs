// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Unit {
    /// Your unit has a unique ID. Find this ID in your Atlassian Administration URL when viewing the unit’s details. This ID is also returned by the jobs API after successfully creating a unit.
    pub id: String,
    /// The new unit name. Must start and end with an alphanumeric character, and contain only alphanumeric characters, spaces, and hyphens. Min length 3, max length 60 characters.
    pub name: String,
    /// The new unit description. Max length 350 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}
