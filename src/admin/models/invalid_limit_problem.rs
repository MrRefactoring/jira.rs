// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum InvalidLimitProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsInvalidLimit => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/invalid-limit",
    }
}

crate::open_enum! {
    pub enum InvalidLimitProblemTitle {
        InvalidLimit => "Invalid limit",
    }
}

crate::open_enum! {
    pub enum InvalidLimitProblemStatus {
        N400 => "400",
    }
}

/// `invalid-limit`: A missing or non-integer `limit`, or one below 25.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InvalidLimitProblem {
    pub r#type: InvalidLimitProblemType,
    pub title: InvalidLimitProblemTitle,
    pub status: InvalidLimitProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
    /// JSON Pointer (starting with `/`) to the limit, such as `/limit`.
    pub field: String,
}
