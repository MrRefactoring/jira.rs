// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// The status of the asynchronous unit creation request.
    pub enum UnitJobStatusStatus {
        Success => "SUCCESS",
        Pending => "PENDING",
        Failed => "FAILED",
    }
}

crate::open_enum! {
    /// The type of async job.
    pub enum UnitJobStatusJobType {
        UnitCreate => "UNIT_CREATE",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UnitJobStatus {
    /// The status of the asynchronous unit creation request.
    pub status: UnitJobStatusStatus,
    /// The type of async job.
    #[serde(rename = "jobType")]
    pub job_type: UnitJobStatusJobType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<UnitCreateResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<UnitJobError>,
}
