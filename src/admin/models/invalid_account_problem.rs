// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum InvalidAccountProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsInvalidAccount => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/invalid-account",
    }
}

crate::open_enum! {
    pub enum InvalidAccountProblemTitle {
        InvalidAccount => "Invalid account",
    }
}

crate::open_enum! {
    pub enum InvalidAccountProblemStatus {
        N400 => "400",
    }
}

/// `invalid-account`: A missing or malformed `accountId` in a body, a batch read or the `{accountId}` path segment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InvalidAccountProblem {
    pub r#type: InvalidAccountProblemType,
    pub title: InvalidAccountProblemTitle,
    pub status: InvalidAccountProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
    /// The malformed account ID. Omitted when the value isn't a string.
    #[serde(rename = "accountId", default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// JSON Pointer (starting with `/`) to the bad element of a body, such as `/filters/accountIds/1`. Absent for the `{accountId}` path segment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
}
