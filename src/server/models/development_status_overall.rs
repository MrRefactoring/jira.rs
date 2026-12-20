// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DevelopmentStatusOverallDetails {
    #[serde(rename = "openCount", default, skip_serializing_if = "Option::is_none")]
    pub open_count: Option<i64>,
    #[serde(rename = "mergedCount", default, skip_serializing_if = "Option::is_none")]
    pub merged_count: Option<i64>,
    #[serde(rename = "declinedCount", default, skip_serializing_if = "Option::is_none")]
    pub declined_count: Option<i64>,
}

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DevelopmentStatusOverall {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    #[serde(rename = "lastUpdated", default, skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(rename = "stateCount", default, skip_serializing_if = "Option::is_none")]
    pub state_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<DevelopmentStatusOverallDetails>,
    #[serde(rename = "failedBuildCount", default, skip_serializing_if = "Option::is_none")]
    pub failed_build_count: Option<i64>,
    #[serde(rename = "successfulBuildCount", default, skip_serializing_if = "Option::is_none")]
    pub successful_build_count: Option<i64>,
    #[serde(rename = "unknownBuildCount", default, skip_serializing_if = "Option::is_none")]
    pub unknown_build_count: Option<i64>,
    #[serde(rename = "successfulCount", default, skip_serializing_if = "Option::is_none")]
    pub successful_count: Option<i64>,
    #[serde(rename = "showProjects", default, skip_serializing_if = "Option::is_none")]
    pub show_projects: Option<bool>,
    #[serde(rename = "topEnvironments", default, skip_serializing_if = "Option::is_none")]
    pub top_environments: Option<Vec<serde_json::Value>>,
    #[serde(rename = "dueDate", default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    #[serde(rename = "overDue", default, skip_serializing_if = "Option::is_none")]
    pub over_due: Option<bool>,
    /// Keys the specification does not describe, kept rather than dropped.
    #[serde(flatten)]
    pub additional: std::collections::HashMap<String, serde_json::Value>,
}

impl crate::core::Extensible for DevelopmentStatusOverall {
    const FIELDS: &'static [&'static str] = &[
        "count",
        "lastUpdated",
        "state",
        "stateCount",
        "details",
        "failedBuildCount",
        "successfulBuildCount",
        "unknownBuildCount",
        "successfulCount",
        "showProjects",
        "topEnvironments",
        "dueDate",
        "overDue",
    ];

    fn additional(&self) -> &std::collections::HashMap<String, serde_json::Value> {
        &self.additional
    }

    fn additional_mut(&mut self) -> &mut std::collections::HashMap<String, serde_json::Value> {
        &mut self.additional
    }
}
