// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DevelopmentStatusDetailItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repositories: Option<Vec<DevelopmentStatusRepository>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branches: Option<Vec<DevelopmentStatusBranch>>,
    #[serde(rename = "pullRequests", default, skip_serializing_if = "Option::is_none")]
    pub pull_requests: Option<Vec<DevelopmentStatusPullRequest>>,
    /// Keys the specification does not describe, kept rather than dropped.
    #[serde(flatten)]
    pub additional: std::collections::HashMap<String, serde_json::Value>,
}

impl crate::core::Extensible for DevelopmentStatusDetailItem {
    const FIELDS: &'static [&'static str] = &["repositories", "branches", "pullRequests"];

    fn additional(&self) -> &std::collections::HashMap<String, serde_json::Value> {
        &self.additional
    }

    fn additional_mut(&mut self) -> &mut std::collections::HashMap<String, serde_json::Value> {
        &mut self.additional
    }
}
