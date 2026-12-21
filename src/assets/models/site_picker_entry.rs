// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

/// Site metadata for a Project attribute. This response object is not a request-body property.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SitePickerEntry {
    /// The configured site cloud ID. An empty string when site metadata is masked.
    #[serde(rename = "siteCloudId")]
    pub site_cloud_id: String,
    /// The resolved site URL. Omitted when metadata is masked or the URL is unavailable.
    #[serde(rename = "displayUrl", default, skip_serializing_if = "Option::is_none")]
    pub display_url: Option<String>,
    /// The resolved site name, or a localized Unknown site label when metadata is masked. Omitted when no name can be resolved.
    #[serde(rename = "displayName", default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}
