// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum LimitRejectedProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsLimitRejected => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/limit-rejected",
    }
}

crate::open_enum! {
    pub enum LimitRejectedProblemTitle {
        LimitRejected => "Limit rejected",
    }
}

crate::open_enum! {
    pub enum LimitRejectedProblemStatus {
        N409 => "409",
    }
}

/// `limit-rejected`: The limit write couldn't be applied because the account's limit changed while the request was being processed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LimitRejectedProblem {
    pub r#type: LimitRejectedProblemType,
    pub title: LimitRejectedProblemTitle,
    pub status: LimitRejectedProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
    /// The account whose limit couldn't be set.
    #[serde(rename = "accountId")]
    pub account_id: String,
}
