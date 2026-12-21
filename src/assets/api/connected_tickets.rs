// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The ConnectedTickets operations.
pub struct ConnectedTicketsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ConnectedTicketsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Relation between Jira issues and Assets objects
    pub fn find_object_tickets(&self, object_id: impl Into<String>) -> FindObjectTicketsRequest<'a> {
        FindObjectTicketsRequest::new(self.client, object_id)
    }
}

/// Relation between Jira issues and Assets objects
#[derive(Clone)]
pub struct FindObjectTicketsRequest<'a> {
    client: &'a crate::core::Client,
    filter_id: Option<i64>,
    filter_cloud_id: Option<String>,
    object_id: String,
}

impl<'a> FindObjectTicketsRequest<'a> {
    fn new(client: &'a crate::core::Client, object_id: impl Into<String>) -> Self {
        Self { client, object_id: object_id.into(), filter_id: None, filter_cloud_id: None }
    }

    /// ID of a saved Jira filter. In cross-site mode, filterCloudId must also be provided to identify the site that owns this filter.
    #[must_use]
    pub fn filter_id(mut self, value: i64) -> Self {
        self.filter_id = Some(value);

        self
    }

    /// Cloud ID of the site owning filterId. Required when filterId is supplied in cross-site mode. This single-valued parameter does not restrict sites when filterId is omitted.
    #[must_use]
    pub fn filter_cloud_id(mut self, value: impl Into<String>) -> Self {
        self.filter_cloud_id = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/objectconnectedtickets/{}/tickets", crate::core::encode_path_segment(&self.object_id)),
        );

        if let Some(value) = &self.filter_id {
            config.query.push(("filterId".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.filter_cloud_id {
            config.query.push(("filterCloudId".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Tickets> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(FindObjectTicketsRequest, Tickets);
