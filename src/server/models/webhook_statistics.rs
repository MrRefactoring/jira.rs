// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WebhookStatisticsCountsWindow {
    /// Epoch milliseconds the window opened at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    /// How long the window is, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WebhookStatisticsCounts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub errors: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failures: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<WebhookStatisticsCountsWindow>,
}

/// How a webhook has been delivering, over the window the instance keeps.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WebhookStatistics {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts: Option<WebhookStatisticsCounts>,
    #[serde(rename = "lastError", default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<WebhookInvocation>,
    #[serde(rename = "lastFailure", default, skip_serializing_if = "Option::is_none")]
    pub last_failure: Option<WebhookInvocation>,
    #[serde(rename = "lastSuccess", default, skip_serializing_if = "Option::is_none")]
    pub last_success: Option<WebhookInvocation>,
}
