// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum ServiceUnavailableProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsServiceUnavailable => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/service-unavailable",
    }
}

crate::open_enum! {
    pub enum ServiceUnavailableProblemTitle {
        ServiceUnavailable => "Service unavailable",
    }
}

crate::open_enum! {
    pub enum ServiceUnavailableProblemStatus {
        N503 => "503",
    }
}

/// `service-unavailable`: The request couldn't be served right now. Retrying is safe. No extension fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ServiceUnavailableProblem {
    pub r#type: ServiceUnavailableProblemType,
    pub title: ServiceUnavailableProblemTitle,
    pub status: ServiceUnavailableProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
}
