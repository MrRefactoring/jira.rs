// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// The data residency realm for the unit.
    pub enum CreateUnitRequestDataResidencyRealm {
        Global => "global",
        Us => "us",
        Eu => "eu",
        Au => "au",
        De => "de",
        Ca => "ca",
        Sg => "sg",
        Gb => "gb",
        Jp => "jp",
        Ch => "ch",
        In => "in",
        Kr => "kr",
    }
}

/// The unit's data residency setting. If you omit `dataResidency`, the unit is created with the `global` realm. If you include it, you must specify `realm`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateUnitRequestDataResidency {
    /// The data residency realm for the unit.
    pub realm: CreateUnitRequestDataResidencyRealm,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateUnitRequest {
    /// The unit name. Must be unique among all units in the organization. Must start and end with an alphanumeric character, and contain only alphanumeric characters, spaces, and hyphens.
    pub name: String,
    /// The unit description. Use this field to describe what your unit is used for. Max length 350 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The unit's data residency setting. If you omit `dataResidency`, the unit is created with the `global` realm. If you include it, you must specify `realm`.
    #[serde(rename = "dataResidency", default, skip_serializing_if = "Option::is_none")]
    pub data_residency: Option<CreateUnitRequestDataResidency>,
}
