// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct JobStatus {
    /// Job status entries for the requested async unit job.
    pub data: Vec<UnitJobStatus>,
    pub links: LinkSelfModel,
}
