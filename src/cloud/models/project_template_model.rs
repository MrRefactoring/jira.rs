// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum ProjectTemplateModelType {
        Live => "LIVE",
        Snapshot => "SNAPSHOT",
    }
}

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProjectTemplateModel {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archetype: Option<ProjectArchetype>,
    #[serde(rename = "defaultBoardView", default, skip_serializing_if = "Option::is_none")]
    pub default_board_view: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "liveTemplateProjectIdReference", default, skip_serializing_if = "Option::is_none")]
    pub live_template_project_id_reference: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "projectTemplateKey", default, skip_serializing_if = "Option::is_none")]
    pub project_template_key: Option<ProjectTemplateKey>,
    #[serde(rename = "snapshotTemplate", default, skip_serializing_if = "Option::is_none")]
    pub snapshot_template: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(rename = "templateGenerationOptions", default, skip_serializing_if = "Option::is_none")]
    pub template_generation_options: Option<CustomTemplateOptions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<ProjectTemplateModelType>,
}
