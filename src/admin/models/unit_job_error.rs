// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// The error payload when the job fails, or null otherwise.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UnitJobError {
    /// HTTP status code for the job failure.
    pub status: String,
    /// Error code for the failed job.
    pub code: String,
    /// Short description of the error.
    pub title: String,
    /// Detailed description of the error.
    pub detail: String,
}
