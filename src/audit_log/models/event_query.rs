// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum EventQueryType {
        EventQueries => "eventQueries",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventQuery {
    pub id: String,
    pub r#type: EventQueryType,
    pub attributes: EventQueryAttributes,
    pub links: EventQueryLinks,
}
