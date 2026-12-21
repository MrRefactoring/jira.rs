// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DevelopmentStatusAccountDiagnostic {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "dvcsType", default, skip_serializing_if = "Option::is_none")]
    pub dvcs_type: Option<String>,
    #[serde(rename = "hasRepos", default, skip_serializing_if = "Option::is_none")]
    pub has_repos: Option<bool>,
    #[serde(rename = "hasLinkedRepos", default, skip_serializing_if = "Option::is_none")]
    pub has_linked_repos: Option<bool>,
    /// Keys the specification does not describe, kept rather than dropped.
    #[serde(flatten)]
    pub additional: std::collections::HashMap<String, serde_json::Value>,
}

impl crate::core::Extensible for DevelopmentStatusAccountDiagnostic {
    const FIELDS: &'static [&'static str] = &["name", "dvcsType", "hasRepos", "hasLinkedRepos"];

    fn additional(&self) -> &std::collections::HashMap<String, serde_json::Value> {
        &self.additional
    }

    fn additional_mut(&mut self) -> &mut std::collections::HashMap<String, serde_json::Value> {
        &mut self.additional
    }
}
