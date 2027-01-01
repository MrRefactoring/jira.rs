// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventActionPage {
    /// Unpaginated product catalog. The array is empty when no eligible
    /// actions are available and has no guaranteed order.
    pub data: Vec<EventAction>,
    pub links: SelfLink,
    pub meta: TotalMeta,
}
