// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExternalPlatformIndexReplaySummary {
    #[serde(rename = "lastConsumedOperation", default, skip_serializing_if = "Option::is_none")]
    pub last_consumed_operation: Option<ExternalPlatformIndexReplayEntry>,
    #[serde(rename = "lastOperationInQueue", default, skip_serializing_if = "Option::is_none")]
    pub last_operation_in_queue: Option<ExternalPlatformIndexReplayEntry>,
    #[serde(rename = "queueSize", default, skip_serializing_if = "Option::is_none")]
    pub queue_size: Option<i64>,
}
