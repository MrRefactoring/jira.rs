// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// The renderer type for the field for this work type, null to use default or preserve current
    pub enum FieldsSchemeItemWorkTypeParameterRendererType {
        JiraTextRenderer => "jira-text-renderer",
        AtlassianWikiRenderer => "atlassian-wiki-renderer",
    }
}

/// **Experimental.** The list of work type-specific parameter overrides, may be empty if only default parameters are being updated
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FieldsSchemeItemWorkTypeParameter {
    /// The custom description for the field for this work type, null to use default or preserve current
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the field is required for this work type, null to use default or preserve current
    #[serde(rename = "isRequired", default, skip_serializing_if = "Option::is_none")]
    pub is_required: Option<bool>,
    /// The renderer type for the field for this work type, null to use default or preserve current
    #[serde(rename = "rendererType", default, skip_serializing_if = "Option::is_none")]
    pub renderer_type: Option<FieldsSchemeItemWorkTypeParameterRendererType>,
    /// The ID of the work type (issue type) for which these parameters apply
    #[serde(rename = "workTypeId", default, skip_serializing_if = "Option::is_none")]
    pub work_type_id: Option<i64>,
}
