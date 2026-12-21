// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.** Default values grouped by custom field context.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContextDefaultValues {
    /// The ID of the context.
    #[serde(rename = "contextId")]
    pub context_id: i64,
    /// The base default and explicitly stored issue-type overrides for this context. Inherited defaults are not duplicated.
    #[serde(rename = "defaultValues", default, skip_serializing_if = "Option::is_none")]
    pub default_values: Option<Vec<IssueTypeDefaultValue>>,
}
