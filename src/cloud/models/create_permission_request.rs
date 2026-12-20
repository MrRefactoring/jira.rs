// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// The permission type. This must be "View" or "Edit".
    pub enum CreatePermissionRequestType {
        View => "View",
        Edit => "Edit",
    }
}

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreatePermissionRequest {
    pub holder: CreatePermissionHolderRequest,
    /// The permission type. This must be "View" or "Edit".
    pub r#type: CreatePermissionRequestType,
}
