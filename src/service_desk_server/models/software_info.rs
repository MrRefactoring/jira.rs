// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SoftwareInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(rename = "platformVersion", default, skip_serializing_if = "Option::is_none")]
    pub platform_version: Option<String>,
    #[serde(rename = "buildDate", default, skip_serializing_if = "Option::is_none")]
    pub build_date: Option<Date>,
    #[serde(rename = "buildChangeSet", default, skip_serializing_if = "Option::is_none")]
    pub build_change_set: Option<String>,
    #[serde(rename = "isLicensedForUse", default, skip_serializing_if = "Option::is_none")]
    pub is_licensed_for_use: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub get_links: Option<SelfLink>,
    #[serde(rename = "_links", default, skip_serializing_if = "Option::is_none")]
    pub links: Option<SelfLink>,
}
