// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum MeterNotFoundProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsMeterNotFound => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/meter-not-found",
    }
}

crate::open_enum! {
    pub enum MeterNotFoundProblemTitle {
        MeterNotFound => "Meter not found",
    }
}

crate::open_enum! {
    pub enum MeterNotFoundProblemStatus {
        N404 => "404",
    }
}

/// `meter-not-found`: The `meterId` in the path isn't a meter provisioned for the organization, or the meter is deactivated for the organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeterNotFoundProblem {
    pub r#type: MeterNotFoundProblemType,
    pub title: MeterNotFoundProblemTitle,
    pub status: MeterNotFoundProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
    /// The requested meter.
    #[serde(rename = "meterId")]
    pub meter_id: String,
}
