// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DevelopmentStatusDiagnosticsDvcsDiagnosticResult {
    #[serde(rename = "dvcsAccountDiagnosticResults", default, skip_serializing_if = "Option::is_none")]
    pub dvcs_account_diagnostic_results: Option<Vec<DevelopmentStatusAccountDiagnostic>>,
}

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DevelopmentStatusDiagnostics {
    #[serde(rename = "appLinkDiagnosticResults", default, skip_serializing_if = "Option::is_none")]
    pub app_link_diagnostic_results: Option<Vec<DevelopmentStatusAppLinkDiagnostic>>,
    #[serde(rename = "dvcsDiagnosticResult", default, skip_serializing_if = "Option::is_none")]
    pub dvcs_diagnostic_result: Option<DevelopmentStatusDiagnosticsDvcsDiagnosticResult>,
    #[serde(rename = "devToolsDocoUrl", default, skip_serializing_if = "Option::is_none")]
    pub dev_tools_doco_url: Option<String>,
    /// Keys the specification does not describe, kept rather than dropped.
    #[serde(flatten)]
    pub additional: std::collections::HashMap<String, serde_json::Value>,
}

impl crate::core::Extensible for DevelopmentStatusDiagnostics {
    const FIELDS: &'static [&'static str] = &["appLinkDiagnosticResults", "dvcsDiagnosticResult", "devToolsDocoUrl"];

    fn additional(&self) -> &std::collections::HashMap<String, serde_json::Value> {
        &self.additional
    }

    fn additional_mut(&mut self) -> &mut std::collections::HashMap<String, serde_json::Value> {
        &mut self.additional
    }
}
