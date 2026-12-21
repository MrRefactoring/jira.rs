// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum AccountNotFoundProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsAccountNotFound => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/account-not-found",
    }
}

crate::open_enum! {
    pub enum AccountNotFoundProblemTitle {
        AccountNotFound => "Account not found",
    }
}

crate::open_enum! {
    pub enum AccountNotFoundProblemStatus {
        N404 => "404",
    }
}

/// `account-not-found`: The account doesn't exist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountNotFoundProblem {
    pub r#type: AccountNotFoundProblemType,
    pub title: AccountNotFoundProblemTitle,
    pub status: AccountNotFoundProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
    /// ID for the account that doesn't exist.
    #[serde(rename = "accountId")]
    pub account_id: String,
}
