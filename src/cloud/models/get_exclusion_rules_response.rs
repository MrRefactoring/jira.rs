// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetExclusionRulesResponse {
    /// The IDs of the issues excluded from the plan.
    #[serde(rename = "issueIds", default, skip_serializing_if = "Option::is_none")]
    pub issue_ids: Option<Vec<i64>>,
    /// The IDs of the issue types excluded from the plan.
    #[serde(rename = "issueTypeIds", default, skip_serializing_if = "Option::is_none")]
    pub issue_type_ids: Option<Vec<i64>>,
    /// Issues completed this number of days ago are excluded from the plan.
    #[serde(rename = "numberOfDaysToShowCompletedIssues")]
    pub number_of_days_to_show_completed_issues: i64,
    /// The IDs of the releases excluded from the plan.
    #[serde(rename = "releaseIds", default, skip_serializing_if = "Option::is_none")]
    pub release_ids: Option<Vec<i64>>,
    /// The IDs of the work status categories excluded from the plan.
    #[serde(rename = "workStatusCategoryIds", default, skip_serializing_if = "Option::is_none")]
    pub work_status_category_ids: Option<Vec<i64>>,
    /// The IDs of the work statuses excluded from the plan.
    #[serde(rename = "workStatusIds", default, skip_serializing_if = "Option::is_none")]
    pub work_status_ids: Option<Vec<i64>>,
}
