// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum InvalidParameterProblemType {
        HttpsDeveloperAtlassianComCloudAdminOrganizationMetersProblemsInvalidParameter => "https://developer.atlassian.com/cloud/admin/organization/meters/problems/invalid-parameter",
    }
}

crate::open_enum! {
    pub enum InvalidParameterProblemTitle {
        InvalidParameter => "Invalid parameter",
    }
}

crate::open_enum! {
    pub enum InvalidParameterProblemStatus {
        N400 => "400",
    }
}

/// `invalid-parameter`: An unknown query parameter, or a value the endpoint doesn't support, such as a page limit outside 1-100 or a cursor built for another path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InvalidParameterProblem {
    pub r#type: InvalidParameterProblemType,
    pub title: InvalidParameterProblemTitle,
    pub status: InvalidParameterProblemStatus,
    /// Explanation of this error.
    pub detail: String,
    /// Request path without the internal `/api` prefix.
    pub instance: String,
    /// Name of the unsupported or invalid query parameter, such as `limit`, `cursor` or `orderBy`.
    pub parameter: String,
}
