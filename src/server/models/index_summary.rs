// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IndexSummary {
    #[serde(rename = "externalPlatformIndexReplay", default, skip_serializing_if = "Option::is_none")]
    pub external_platform_index_replay: Option<std::collections::HashMap<String, ExternalPlatformIndexReplaySummary>>,
    #[serde(rename = "issueIndex", default, skip_serializing_if = "Option::is_none")]
    pub issue_index: Option<IssueIndexSummary>,
    #[serde(rename = "nodeId", default, skip_serializing_if = "Option::is_none")]
    pub node_id: Option<String>,
    #[serde(rename = "replicationQueues", default, skip_serializing_if = "Option::is_none")]
    pub replication_queues: Option<std::collections::HashMap<String, IndexReplicationQueueSummary>>,
    #[cfg(feature = "jiff")]
    #[serde(
        rename = "reportTime",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime"
    )]
    pub report_time: Option<jiff::Timestamp>,
    #[cfg(not(feature = "jiff"))]
    #[serde(
        rename = "reportTime",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_timestamp"
    )]
    pub report_time: Option<String>,
}
