// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// Properties that identify a workflow.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct WorkflowId {
    /// The name of the workflow.
    pub name: String,
}
