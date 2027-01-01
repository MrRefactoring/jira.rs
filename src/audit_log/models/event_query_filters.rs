// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// Public asynchronous event-query filters. `from` and `to` must be
/// provided together.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct EventQueryFilters {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<EventTimeInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<EventTimeInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actors: Option<ActorFilterArray>,
    /// Attribute-based search that matches the complete input against
    /// context attribute values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locations: Option<LocationFilterArray>,
}
