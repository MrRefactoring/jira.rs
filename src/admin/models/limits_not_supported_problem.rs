// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum LimitsNotSupportedProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsLimitsNotSupported => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/limits-not-supported",
    }
}

crate::open_enum! {
    pub enum LimitsNotSupportedProblemTitle {
        MeterDoesnTSupportLimits => "Meter doesn't support limits",
    }
}

crate::open_enum! {
    pub enum LimitsNotSupportedProblemStatus {
        N400 => "400",
    }
}

/// `limits-not-supported`: The meter has `limits.supported` set to `false`. Returned on its `/limits` path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LimitsNotSupportedProblem {
    pub r#type: LimitsNotSupportedProblemType,
    pub title: LimitsNotSupportedProblemTitle,
    pub status: LimitsNotSupportedProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
    /// The meter that doesn't support limits.
    #[serde(rename = "meterId")]
    pub meter_id: String,
}
