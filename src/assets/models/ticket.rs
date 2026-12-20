// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ticket {
    #[serde(rename = "workspaceId")]
    pub workspace_id: String,
    #[serde(rename = "globalId")]
    pub global_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub id: String,
    pub reporter: String,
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
    #[cfg(feature = "jiff")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime_rfc3339"
    )]
    pub updated: Option<jiff::Timestamp>,
    #[cfg(not(feature = "jiff"))]
    #[serde(deserialize_with = "crate::core::deserialize_required_timestamp")]
    pub updated: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<TicketStatus>,
    pub r#type: TicketType,
    pub priority: TicketPriority,
    /// The cloudId of the Jira site that hosts this issue. Returned when the Assets workspace is part of a Unit with multiple connected Jira sites.
    #[serde(rename = "cloudId", default, skip_serializing_if = "Option::is_none")]
    pub cloud_id: Option<String>,
    /// The full base URL of the Jira site that hosts this issue (e.g. <https://site-b.atlassian.net>). Use this to render issue links and icons against the correct tenant in a Units context.
    #[serde(rename = "siteUrl", default, skip_serializing_if = "Option::is_none")]
    pub site_url: Option<String>,
}
