// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum InternalErrorProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsInternalError => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/internal-error",
    }
}

crate::open_enum! {
    pub enum InternalErrorProblemTitle {
        InternalError => "Internal error",
    }
}

crate::open_enum! {
    pub enum InternalErrorProblemStatus {
        N500 => "500",
    }
}

/// `internal-error`: An unexpected error. Retry later, and contact support if it keeps happening. No extension fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InternalErrorProblem {
    pub r#type: InternalErrorProblemType,
    pub title: InternalErrorProblemTitle,
    pub status: InternalErrorProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
}
