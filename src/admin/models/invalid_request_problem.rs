// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum InvalidRequestProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsInvalidRequest => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/invalid-request",
    }
}

crate::open_enum! {
    pub enum InvalidRequestProblemTitle {
        InvalidRequest => "Invalid request",
    }
}

crate::open_enum! {
    pub enum InvalidRequestProblemStatus {
        N400 => "400",
    }
}

/// `invalid-request`: A body that isn't JSON or has the wrong shape, for fields without a type of their own. Nothing is written.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InvalidRequestProblem {
    pub r#type: InvalidRequestProblemType,
    pub title: InvalidRequestProblemTitle,
    pub status: InvalidRequestProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
    /// JSON Pointer (starting with `/`) to the body member with the wrong shape, such as `/rows` or `/rows/3`. An empty string, which identifies the entire body, when the body isn't valid JSON.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
}
