// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// The write operation. Defaults to set when omitted or null.
    pub enum IssueTypeDefaultValueUpdateOperation {
        Set => "set",
        RemoveOverride => "removeOverride",
    }
}

/// The default value. The shape depends on the custom field's type.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
pub enum IssueTypeDefaultValueUpdateValue {
    IssueTypeDefaultValuePayload(IssueTypeDefaultValuePayload),
    /// A shape the specification does not describe.
    Other(serde_json::Value),
}

crate::core::untagged::untagged!(IssueTypeDefaultValueUpdateValue { IssueTypeDefaultValuePayload, Other });

/// **Experimental.** A default value update for one issue-type scope in a context. The value is required for set. Null clears the base default; removeOverride allows null or an omitted value. Non-null versionOrder and userFilter are unsupported. Do not set contextId inside the value; use contextId on the enclosing context update.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueUpdate {
    /// True when targeting the base default, independently of context applicability.
    #[serde(rename = "isAnyIssueType", default, skip_serializing_if = "Option::is_none")]
    pub is_any_issue_type: Option<bool>,
    /// The ID of the issue type this default value applies to.
    #[serde(rename = "issueTypeId", default, skip_serializing_if = "Option::is_none")]
    pub issue_type_id: Option<String>,
    /// The write operation. Defaults to set when omitted or null.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<IssueTypeDefaultValueUpdateOperation>,
    /// The default value. The shape depends on the custom field's type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<IssueTypeDefaultValueUpdateValue>,
}
