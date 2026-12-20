// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum LimitNotFoundProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsLimitNotFound => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/limit-not-found",
    }
}

crate::open_enum! {
    pub enum LimitNotFoundProblemTitle {
        LimitNotFound => "Limit not found",
    }
}

crate::open_enum! {
    pub enum LimitNotFoundProblemStatus {
        N404 => "404",
    }
}

/// `limit-not-found`: The account has no limit for the meter, a repeated DELETE included.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LimitNotFoundProblem {
    pub r#type: LimitNotFoundProblemType,
    pub title: LimitNotFoundProblemTitle,
    pub status: LimitNotFoundProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
    /// The account without a limit.
    #[serde(rename = "accountId")]
    pub account_id: String,
    /// The meter.
    #[serde(rename = "meterId")]
    pub meter_id: String,
}
