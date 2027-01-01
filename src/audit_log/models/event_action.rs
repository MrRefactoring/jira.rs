// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// Resource type for every event-action catalog entry.
    pub enum EventActionType {
        EventActions => "event_actions",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventAction {
    /// Lower-case, de-duplicated identifier accepted by the `action`
    /// event filter.
    pub id: String,
    /// Resource type for every event-action catalog entry.
    pub r#type: EventActionType,
    pub attributes: EventActionAttributes,
}
