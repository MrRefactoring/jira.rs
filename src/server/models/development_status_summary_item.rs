// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DevelopmentStatusSummaryItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overall: Option<DevelopmentStatusOverall>,
    #[serde(rename = "byInstanceType", default, skip_serializing_if = "Option::is_none")]
    pub by_instance_type: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Keys the specification does not describe, kept rather than dropped.
    #[serde(flatten)]
    pub additional: std::collections::HashMap<String, serde_json::Value>,
}

impl crate::core::Extensible for DevelopmentStatusSummaryItem {
    const FIELDS: &'static [&'static str] = &["overall", "byInstanceType"];

    fn additional(&self) -> &std::collections::HashMap<String, serde_json::Value> {
        &self.additional
    }

    fn additional_mut(&mut self) -> &mut std::collections::HashMap<String, serde_json::Value> {
        &mut self.additional
    }
}
