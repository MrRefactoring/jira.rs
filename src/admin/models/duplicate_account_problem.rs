// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum DuplicateAccountProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsDuplicateAccount => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/duplicate-account",
    }
}

crate::open_enum! {
    pub enum DuplicateAccountProblemTitle {
        DuplicateAccount => "Duplicate account",
    }
}

crate::open_enum! {
    pub enum DuplicateAccountProblemStatus {
        N400 => "400",
    }
}

/// `duplicate-account`: The API rejects the entire request because it contains the same `accountId` more than once.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DuplicateAccountProblem {
    pub r#type: DuplicateAccountProblemType,
    pub title: DuplicateAccountProblemTitle,
    pub status: DuplicateAccountProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
    /// The repeated account.
    #[serde(rename = "accountId")]
    pub account_id: String,
    /// JSON Pointer (starting with `/`) to the repeated row, such as `/rows/1`.
    pub field: String,
}
