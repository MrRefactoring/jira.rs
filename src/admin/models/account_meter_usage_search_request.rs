// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountMeterUsageSearchRequestFilters {
    /// Account IDs in request order; duplicates are allowed and count toward the limit.
    ///
    /// Every user has a unique ID. Find a user’s account ID by using the [Get users endpoint](https://developer.atlassian.com/cloud/admin/organization/rest/api-group-users/#api-v2-orgs-orgid-directories-directoryid-users-get).
    #[serde(rename = "accountIds")]
    pub account_ids: Vec<String>,
}

/// Read up to 100 accounts. IDs are kept in request order; duplicates count toward the maximum and produce one item per occurrence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountMeterUsageSearchRequest {
    pub filters: AccountMeterUsageSearchRequestFilters,
}
