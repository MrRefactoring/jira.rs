// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DevelopmentStatusAppLinkDiagnostic {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(rename = "supportedVersion", default, skip_serializing_if = "Option::is_none")]
    pub supported_version: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accessible: Option<bool>,
    #[serde(rename = "inboundStatus", default, skip_serializing_if = "Option::is_none")]
    pub inbound_status: Option<String>,
    #[serde(rename = "outboundStatus", default, skip_serializing_if = "Option::is_none")]
    pub outbound_status: Option<String>,
    #[serde(rename = "local2LOConfigured", default, skip_serializing_if = "Option::is_none")]
    pub local2_lo_configured: Option<String>,
    #[serde(rename = "remote2LOConfigured", default, skip_serializing_if = "Option::is_none")]
    pub remote2_lo_configured: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working: Option<bool>,
    /// Keys the specification does not describe, kept rather than dropped.
    #[serde(flatten)]
    pub additional: std::collections::HashMap<String, serde_json::Value>,
}

impl crate::core::Extensible for DevelopmentStatusAppLinkDiagnostic {
    const FIELDS: &'static [&'static str] = &[
        "name",
        "type",
        "icon",
        "supportedVersion",
        "accessible",
        "inboundStatus",
        "outboundStatus",
        "local2LOConfigured",
        "remote2LOConfigured",
        "working",
    ];

    fn additional(&self) -> &std::collections::HashMap<String, serde_json::Value> {
        &self.additional
    }

    fn additional_mut(&mut self) -> &mut std::collections::HashMap<String, serde_json::Value> {
        &mut self.additional
    }
}
