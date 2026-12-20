// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DevelopmentStatusBulkUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<serde_json::Value>>,
    #[serde(rename = "configErrors", default, skip_serializing_if = "Option::is_none")]
    pub config_errors: Option<Vec<serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<bool>,
    #[serde(rename = "devSummaryStale", default, skip_serializing_if = "Option::is_none")]
    pub dev_summary_stale: Option<bool>,
    #[serde(rename = "changedIssues", default, skip_serializing_if = "Option::is_none")]
    pub changed_issues: Option<Vec<i64>>,
    /// Keys the specification does not describe, kept rather than dropped.
    #[serde(flatten)]
    pub additional: std::collections::HashMap<String, serde_json::Value>,
}

impl crate::core::Extensible for DevelopmentStatusBulkUpdate {
    const FIELDS: &'static [&'static str] = &["errors", "configErrors", "changed", "devSummaryStale", "changedIssues"];

    fn additional(&self) -> &std::collections::HashMap<String, serde_json::Value> {
        &self.additional
    }

    fn additional_mut(&mut self) -> &mut std::collections::HashMap<String, serde_json::Value> {
        &mut self.additional
    }
}
