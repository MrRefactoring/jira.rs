// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// The permission type. This is "View" or "Edit".
    pub enum GetPermissionResponseType {
        View => "View",
        Edit => "Edit",
    }
}

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetPermissionResponse {
    pub holder: GetPermissionHolderResponse,
    /// The permission type. This is "View" or "Edit".
    pub r#type: GetPermissionResponseType,
}
