// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateUnitResponseData {
    /// Unique identifier of the asynchronous unit creation job.
    #[serde(rename = "jobId")]
    pub job_id: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateUnitResponseLinks {
    /// URL to fetch the job status.
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateUnitResponse {
    pub data: CreateUnitResponseData,
    pub links: CreateUnitResponseLinks,
}
