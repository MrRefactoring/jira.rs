// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The ServerInfo operations.
pub struct ServerInfoService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ServerInfoService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns information about the Jira instance.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** None.
    pub fn get_server_info(&self) -> GetServerInfoRequest<'a> {
        GetServerInfoRequest::new(self.client)
    }
}

/// Returns information about the Jira instance.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** None.
#[derive(Clone)]
pub struct GetServerInfoRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetServerInfoRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/serverInfo".to_owned());

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ServerInformation> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetServerInfoRequest, ServerInformation);
