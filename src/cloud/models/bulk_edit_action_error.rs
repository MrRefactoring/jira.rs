// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.** Errors of bulk edit action.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BulkEditActionError {
    /// The error messages.
    #[serde(rename = "errorMessages")]
    pub error_messages: Vec<String>,
    /// The errors.
    pub errors: std::collections::HashMap<String, String>,
}
