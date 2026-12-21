// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// Details about the Jira instance.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ServerInformation {
    /// The base URL of the Jira instance.
    #[serde(rename = "baseUrl", default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// The timestamp when the Jira version was built.
    #[cfg(feature = "jiff")]
    #[serde(
        rename = "buildDate",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime"
    )]
    pub build_date: Option<jiff::Timestamp>,
    /// The timestamp when the Jira version was built.
    #[cfg(not(feature = "jiff"))]
    #[serde(
        rename = "buildDate",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_timestamp"
    )]
    pub build_date: Option<String>,
    /// The build number of the Jira version.
    #[serde(rename = "buildNumber", default, skip_serializing_if = "Option::is_none")]
    pub build_number: Option<i64>,
    /// The type of server deployment. This is always returned as *Cloud*.
    #[serde(rename = "deploymentType", default, skip_serializing_if = "Option::is_none")]
    pub deployment_type: Option<String>,
    /// The display URL of the Jira instance.
    #[serde(rename = "displayUrl", default, skip_serializing_if = "Option::is_none")]
    pub display_url: Option<String>,
    /// The display URL of the CSM support site.
    #[serde(rename = "displayUrlCSMHelpSeeker", default, skip_serializing_if = "Option::is_none")]
    pub display_url_csm_help_seeker: Option<String>,
    /// The display URL of Confluence.
    #[serde(rename = "displayUrlConfluence", default, skip_serializing_if = "Option::is_none")]
    pub display_url_confluence: Option<String>,
    /// The display URL of the Servicedesk Help Center.
    #[serde(rename = "displayUrlServicedeskHelpCenter", default, skip_serializing_if = "Option::is_none")]
    pub display_url_servicedesk_help_center: Option<String>,
    /// Jira instance health check results. Deprecated and no longer returned.
    #[deprecated(note = "Deprecated and no longer returned.")]
    #[serde(rename = "healthChecks", default, skip_serializing_if = "Option::is_none")]
    pub health_checks: Option<Vec<HealthCheckResult>>,
    /// The unique identifier of the Jira version.
    #[serde(rename = "scmInfo", default, skip_serializing_if = "Option::is_none")]
    pub scm_info: Option<String>,
    /// The time in Jira when this request was responded to.
    #[cfg(feature = "jiff")]
    #[serde(
        rename = "serverTime",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime"
    )]
    pub server_time: Option<jiff::Timestamp>,
    /// The time in Jira when this request was responded to.
    #[cfg(not(feature = "jiff"))]
    #[serde(
        rename = "serverTime",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_timestamp"
    )]
    pub server_time: Option<String>,
    /// The default timezone of the Jira server. In a format known as Olson Time Zones, IANA Time Zones or TZ Database Time Zones.
    #[serde(rename = "serverTimeZone", default, skip_serializing_if = "Option::is_none")]
    pub server_time_zone: Option<String>,
    /// The name of the Jira instance.
    #[serde(rename = "serverTitle", default, skip_serializing_if = "Option::is_none")]
    pub server_title: Option<String>,
    /// The version of Jira.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The major, minor, and revision version numbers of the Jira version.
    #[serde(rename = "versionNumbers", default, skip_serializing_if = "Option::is_none")]
    pub version_numbers: Option<Vec<i64>>,
    #[serde(rename = "defaultLocale", default, skip_serializing_if = "Option::is_none")]
    pub default_locale: Option<std::collections::HashMap<String, serde_json::Value>>,
}
