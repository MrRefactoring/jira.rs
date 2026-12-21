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

/// `too-many-rows`: The batch is empty or contains more than `maxRows` items.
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
    /// The maximum number of items the endpoint accepts in one request.
    #[serde(rename = "maxRows")]
    pub max_rows: i64,
}
