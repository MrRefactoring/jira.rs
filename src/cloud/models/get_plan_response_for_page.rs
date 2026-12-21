// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// The plan status. This is "Active", "Trashed" or "Archived".
    pub enum GetPlanResponseForPageStatus {
        Active => "Active",
        Trashed => "Trashed",
        Archived => "Archived",
    }
}

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetPlanResponseForPage {
    /// The plan ID.
    pub id: String,
    /// The issue sources included in the plan.
    #[serde(rename = "issueSources", default, skip_serializing_if = "Option::is_none")]
    pub issue_sources: Option<Vec<GetIssueSourceResponse>>,
    /// The plan name.
    pub name: String,
    /// Default scenario ID.
    #[serde(rename = "scenarioId")]
    pub scenario_id: String,
    /// The plan status. This is "Active", "Trashed" or "Archived".
    pub status: GetPlanResponseForPageStatus,
}
