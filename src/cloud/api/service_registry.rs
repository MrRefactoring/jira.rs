// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The ServiceRegistry operations.
pub struct ServiceRegistryService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ServiceRegistryService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** Retrieve the attributes of given service registries.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Only Connect apps can make this request and the servicesIds belong to the tenant you are requesting
    pub fn services(&self, service_ids: impl IntoIterator<Item = impl Into<String>>) -> ServicesRequest<'a> {
        ServicesRequest::new(self.client, service_ids)
    }
}

/// **Experimental.** Retrieve the attributes of given service registries.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Only Connect apps can make this request and the servicesIds belong to the tenant you are requesting
#[derive(Clone)]
pub struct ServicesRequest<'a> {
    client: &'a crate::core::Client,
    service_ids: Vec<String>,
}

impl<'a> ServicesRequest<'a> {
    fn new(client: &'a crate::core::Client, service_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { client, service_ids: service_ids.into_iter().map(Into::into).collect() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/atlassian-connect/1/service-registry".to_owned(),
        );

        config.query.push(("serviceIds".to_owned(), crate::core::QueryValue::List(self.service_ids.clone())));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<ServiceRegistry>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(ServicesRequest, Vec<ServiceRegistry>);
