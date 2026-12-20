// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// The issue source type. This is "Board", "Project" or "Filter".
    pub enum GetIssueSourceResponseType {
        Board => "Board",
        Project => "Project",
        Filter => "Filter",
        Custom => "Custom",
    }
}

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetIssueSourceResponse {
    /// The issue source type. This is "Board", "Project" or "Filter".
    pub r#type: GetIssueSourceResponseType,
    /// The issue source value. This is a board ID if the type is "Board", a project ID if the type is "Project" or a filter ID if the type is "Filter".
    pub value: i64,
}
