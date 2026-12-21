// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum TooManyRowsProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsTooManyRows => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/too-many-rows",
    }
}

crate::open_enum! {
    pub enum TooManyRowsProblemTitle {
        TooManyRows => "Too many rows",
    }
}

crate::open_enum! {
    pub enum TooManyRowsProblemStatus {
        N400 => "400",
    }
}

/// `too-many-rows`: More than 50 rows (batch PUT) or more than 100 account IDs (batch reads), or an empty batch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TooManyRowsProblem {
    pub r#type: TooManyRowsProblemType,
    pub title: TooManyRowsProblemTitle,
    pub status: TooManyRowsProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
    /// Maximum accepted row count: 50 for batch PUT, 100 for batch search.
    #[serde(rename = "maxRows")]
    pub max_rows: i64,
}
