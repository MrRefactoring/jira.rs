// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum RequestTypePermissionCheckRequestPermissions {
        CanCreateRequest => "canCreateRequest",
        CanAdminister => "canAdminister",
    }
}

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RequestTypePermissionCheckRequest {
    /// The account ID of a user.
    #[serde(rename = "accountId", default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// List of requested permissions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<RequestTypePermissionCheckRequestPermissions>>,
    /// List of request type IDs.
    #[serde(rename = "requestTypeIds", default, skip_serializing_if = "Option::is_none")]
    pub request_type_ids: Option<Vec<i64>>,
}
