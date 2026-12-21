// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SetProjectPoliciesRequest {
    #[serde(rename = "policyIds", default, skip_serializing_if = "Option::is_none")]
    pub policy_ids: Option<Vec<String>>,
}
