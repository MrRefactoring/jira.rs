// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// The definition of the attribute that is associated with an object type
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ObjectTypeAttribute {
    #[serde(rename = "workspaceId")]
    pub workspace_id: String,
    #[serde(rename = "globalId")]
    pub global_id: String,
    pub id: String,
    #[serde(rename = "objectType", default, skip_serializing_if = "Option::is_none")]
    pub object_type: Option<ObjectType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "displayName", default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    pub label: bool,
    /// | Value | Description|
    /// | ----- | ----------- |
    /// | 0 | Default|
    /// | 1 | Object reference|
    /// | 2 | User|
    /// | 4 | Group |
    /// | 7 | Status |
    /// | 12 | People |
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "defaultType", default, skip_serializing_if = "Option::is_none")]
    pub default_type: Option<DefaultType>,
    #[serde(rename = "typeValue", default, skip_serializing_if = "Option::is_none")]
    pub type_value: Option<String>,
    #[serde(rename = "typeValueMulti", default, skip_serializing_if = "Option::is_none")]
    pub type_value_multi: Option<Vec<String>>,
    /// Valid for Type People (12). Allowed identity kinds that can be stored as values. One or more of `user`, `group`, `team`. Required when creating a People attribute.
    #[serde(rename = "ariTypeValidationConfiguration", default, skip_serializing_if = "Option::is_none")]
    pub ari_type_validation_configuration: Option<Vec<String>>,
    #[serde(rename = "additionalValue", default, skip_serializing_if = "Option::is_none")]
    pub additional_value: Option<String>,
    #[serde(rename = "referenceType", default, skip_serializing_if = "Option::is_none")]
    pub reference_type: Option<ReferenceType>,
    #[serde(rename = "referenceObjectTypeId", default, skip_serializing_if = "Option::is_none")]
    pub reference_object_type_id: Option<String>,
    #[serde(rename = "referenceObjectType", default, skip_serializing_if = "Option::is_none")]
    pub reference_object_type: Option<ObjectType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<bool>,
    /// Describes if this object type attribute is indexed. For an indexed attribute the AQL search will be faster, but this will affect memory consumption.
    pub indexed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sortable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summable: Option<bool>,
    #[serde(rename = "minimumCardinality", default, skip_serializing_if = "Option::is_none")]
    pub minimum_cardinality: Option<i64>,
    #[serde(rename = "maximumCardinality", default, skip_serializing_if = "Option::is_none")]
    pub maximum_cardinality: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(rename = "includeChildObjectTypes", default, skip_serializing_if = "Option::is_none")]
    pub include_child_object_types: Option<bool>,
    #[serde(rename = "uniqueAttribute", default, skip_serializing_if = "Option::is_none")]
    pub unique_attribute: Option<bool>,
    #[serde(rename = "regexValidation", default, skip_serializing_if = "Option::is_none")]
    pub regex_validation: Option<String>,
    #[serde(rename = "qlQuery", default, skip_serializing_if = "Option::is_none")]
    pub ql_query: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<String>,
    pub position: i64,
}
