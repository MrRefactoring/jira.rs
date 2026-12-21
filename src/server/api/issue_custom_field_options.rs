// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The IssueCustomFieldOptions operations.
pub struct IssueCustomFieldOptionsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> IssueCustomFieldOptionsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns a full representation of the Custom Field Option that has the given id.
    pub fn get_custom_field_option(&self, id: impl Into<String>) -> GetCustomFieldOptionRequest<'a> {
        GetCustomFieldOptionRequest::new(self.client, id)
    }
}

/// Returns a full representation of the Custom Field Option that has the given id.
#[derive(Clone)]
pub struct GetCustomFieldOptionRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
}

impl<'a> GetCustomFieldOptionRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/2/customFieldOption/{}", crate::core::encode_path_segment(&self.id)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<CustomFieldOption> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetCustomFieldOptionRequest, CustomFieldOption);
