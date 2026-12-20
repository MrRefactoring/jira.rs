// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// Representing a history event
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ObjectHistory {
    /// Who performed the operation
    pub actor: User,
    pub id: String,
    /// The name of the affected attribute
    #[serde(rename = "affectedAttribute", default, skip_serializing_if = "Option::is_none")]
    pub affected_attribute: Option<String>,
    #[serde(rename = "oldValue", default, skip_serializing_if = "Option::is_none")]
    pub old_value: Option<String>,
    #[serde(rename = "newValue", default, skip_serializing_if = "Option::is_none")]
    pub new_value: Option<String>,
    pub r#type: i64,
    #[cfg(feature = "jiff")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime_rfc3339"
    )]
    pub created: Option<jiff::Timestamp>,
    #[cfg(not(feature = "jiff"))]
    #[serde(deserialize_with = "crate::core::deserialize_required_timestamp")]
    pub created: String,
    #[serde(rename = "objectId")]
    pub object_id: String,
    /// The cloud ID of the site recorded as the source of a JSM automation change on a units-enabled tenant. Omitted for non-units tenants and history entries without recorded source-site information.
    #[serde(rename = "sourceCloudId", default, skip_serializing_if = "Option::is_none")]
    pub source_cloud_id: Option<String>,
    /// The URL resolved for sourceCloudId. Omitted when sourceCloudId is absent or the source site URL cannot be resolved. This property can be absent even when sourceCloudId is present.
    #[serde(rename = "sourceCloudUrl", default, skip_serializing_if = "Option::is_none")]
    pub source_cloud_url: Option<String>,
}
