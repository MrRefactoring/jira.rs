// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AddIssueTypesToContext {
    /// Whether to replace applicability with all issue types. Mutually exclusive with specific issueTypeIds. Defaults to false.
    #[serde(rename = "isAnyIssueType", default, skip_serializing_if = "Option::is_none")]
    pub is_any_issue_type: Option<bool>,
    /// The issue type IDs to add. Optional when isAnyIssueType is true.
    #[serde(rename = "issueTypeIds", default, skip_serializing_if = "Option::is_none")]
    pub issue_type_ids: Option<Vec<Option<String>>>,
}
