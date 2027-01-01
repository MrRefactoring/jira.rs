// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// Resource type for workspace audit events.
    pub enum WorkspaceEventType {
        Events => "events",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkspaceEvent {
    /// Unique event identifier.
    pub id: String,
    /// Resource type for workspace audit events.
    pub r#type: WorkspaceEventType,
    pub attributes: WorkspaceEventAttributes,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<ApiLinks>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
}
