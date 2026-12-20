// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct UbpSetLimitsRow {
    /// Every user has a unique ID. Find a user’s account ID by using the [Get users endpoint](https://developer.atlassian.com/cloud/admin/organization/rest/api-group-users/#api-v2-orgs-orgid-directories-directoryid-users-get).
    #[serde(rename = "accountId")]
    pub account_id: String,
    pub limit: i64,
}
