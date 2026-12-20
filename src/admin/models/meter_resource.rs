// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeterResource {
    /// Meter identifier.
    pub id: String,
    /// Stable, non-localized meter key shared across organizations, such as rovo-credits.
    pub key: String,
    /// Meter display name.
    pub name: String,
    /// Usage unit.
    pub unit: String,
    pub limits: LimitsInfo,
    /// Start of the UTC day on which the next reset happens, as an ISO 8601 timestamp (always `T00:00:00Z`). The reset can happen at any time during that UTC day. Null when unavailable.
    #[cfg(feature = "jiff")]
    #[serde(
        rename = "resetDate",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime"
    )]
    pub reset_date: Option<jiff::Timestamp>,
    /// Start of the UTC day on which the next reset happens, as an ISO 8601 timestamp (always `T00:00:00Z`). The reset can happen at any time during that UTC day. Null when unavailable.
    #[cfg(not(feature = "jiff"))]
    #[serde(
        rename = "resetDate",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_timestamp"
    )]
    pub reset_date: Option<String>,
    #[serde(rename = "payAsYouGo")]
    pub pay_as_you_go: PayAsYouGo,
}
