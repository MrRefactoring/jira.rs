// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// The role assignment for the user.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MultiDirectoryUserRoleAssignment {
    #[serde(rename = "resourceId", default, skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<ResourceId>,
    #[serde(rename = "resourceOwner", default, skip_serializing_if = "Option::is_none")]
    pub resource_owner: Option<ResourceOwner>,
    /// Deprecated. This field will be removed on May 15, 2027. Use `roleAssignments[].role` instead to read the roles assigned to the resource ID.
    #[deprecated(note = "Deprecated.")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<String>>,
    /// Roles grouped with their role assignment methods. This field supersedes `roles`.
    #[serde(rename = "roleAssignments", default, skip_serializing_if = "Option::is_none")]
    pub role_assignments: Option<Vec<MultiDirectoryRoleAssignment>>,
    /// The directory ID mapped to this resource. This field will be null for platform roles  (such as org-admin or site-admin) that are not associated with a specific directory.
    #[serde(rename = "directoryId", default, skip_serializing_if = "Option::is_none")]
    pub directory_id: Option<String>,
    /// The user's membership status in the directory mapped to this resource. This field will be null  for platform roles (such as org-admin or site-admin) that are not associated with a specific directory.
    #[serde(rename = "userDirectoryStatus", default, skip_serializing_if = "Option::is_none")]
    pub user_directory_status: Option<MultiDirectoryMembershipStatus>,
}
