// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// How to handle omitted defaults.
    pub enum ContextDefaultValueUpdateMode {
        Merge => "merge",
        Replace => "replace",
    }
}

/// **Experimental.** Updates for one custom field context.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ContextDefaultValueUpdate {
    /// The ID of the context.
    #[serde(rename = "contextId")]
    pub context_id: i64,
    /// The default values to update.
    #[serde(rename = "defaultValues")]
    pub default_values: Vec<IssueTypeDefaultValueUpdate>,
    /// How to handle omitted defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<ContextDefaultValueUpdateMode>,
}
