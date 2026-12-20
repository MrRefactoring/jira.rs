// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.** Default value updates grouped by context and issue type.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CustomFieldContextDefaultValuesUpdate {
    /// The contexts to update.
    pub contexts: Vec<ContextDefaultValueUpdate>,
}
