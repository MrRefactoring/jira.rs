// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum EventQueryAttributesStatus {
        Queued => "QUEUED",
        InProgress => "IN_PROGRESS",
        Completed => "COMPLETED",
        Failed => "FAILED",
        Cancelled => "CANCELLED",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventQueryAttributes {
    pub status: EventQueryAttributesStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters: Option<EventQueryResponseFilters>,
}
