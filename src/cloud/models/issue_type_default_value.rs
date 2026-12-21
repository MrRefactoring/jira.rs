// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// The default value, or null when unset. The shape depends on the custom field's type.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
pub enum IssueTypeDefaultValueValue {
    IssueTypeDefaultValuePayload(IssueTypeDefaultValuePayload),
    /// A shape the specification does not describe.
    Other(serde_json::Value),
}

crate::core::untagged::untagged!(IssueTypeDefaultValueValue { IssueTypeDefaultValuePayload, Other });

/// **Experimental.** A default value associated with an issue type within a context.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IssueTypeDefaultValue {
    /// True when this entry is the base default scope, independently of context applicability. Only present when true; omitted otherwise.
    #[serde(rename = "isAnyIssueType", default, skip_serializing_if = "Option::is_none")]
    pub is_any_issue_type: Option<bool>,
    /// The ID of the issue type this default value applies to. Null when isAnyIssueType is true.
    #[serde(rename = "issueTypeId", default, skip_serializing_if = "Option::is_none")]
    pub issue_type_id: Option<String>,
    /// The default value, or null when unset. The shape depends on the custom field's type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<IssueTypeDefaultValueValue>,
}
