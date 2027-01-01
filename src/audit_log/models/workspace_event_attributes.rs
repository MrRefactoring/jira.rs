// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// Public workspace event attributes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkspaceEventAttributes {
    /// Time at which the event occurred.
    #[cfg(feature = "jiff")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime_rfc3339"
    )]
    pub time: Option<jiff::Timestamp>,
    /// Time at which the event occurred.
    #[cfg(not(feature = "jiff"))]
    #[serde(deserialize_with = "crate::core::deserialize_required_timestamp")]
    pub time: String,
    /// Stable action identifier for the event.
    pub action: String,
    pub actor: Actor,
    /// Containers to which the event belongs, when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<Vec<EventObject>>,
    /// Resources that provide context for the event.
    pub context: Vec<EventObject>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<EventLocation>,
}
