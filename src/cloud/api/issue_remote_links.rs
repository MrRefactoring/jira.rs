// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The IssueRemoteLinks operations.
pub struct IssueRemoteLinksService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> IssueRemoteLinksService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns the remote issue links for an issue. When a remote issue link global ID is provided the record with that global ID is returned, otherwise all remote issue links are returned. Where a global ID includes reserved URL characters these must be escaped in the request. For example, pass `system=http://www.mycompany.com/support&id=1` as `system%3Dhttp%3A%2F%2Fwww.mycompany.com%2Fsupport%26id%3D1`.
    ///
    /// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    pub fn get_remote_issue_links(&self, issue_id_or_key: impl Into<String>) -> GetRemoteIssueLinksRequest<'a> {
        GetRemoteIssueLinksRequest::new(self.client, issue_id_or_key)
    }

    /// Creates or updates a remote issue link for an issue.
    ///
    /// If a `globalId` is provided and a remote issue link with that global ID is found it is updated. Any fields without values in the request are set to null. Otherwise, the remote issue link is created.
    ///
    /// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  *Browse projects* and *Link issues* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    pub fn create_or_update_remote_issue_link(
        &self,
        issue_id_or_key: impl Into<String>,
        remote_issue_link_request: RemoteIssueLinkRequest,
    ) -> CreateOrUpdateRemoteIssueLinkRequest<'a> {
        CreateOrUpdateRemoteIssueLinkRequest::new(self.client, issue_id_or_key, remote_issue_link_request)
    }

    /// Deletes the remote issue link from the issue using the link's global ID. Where the global ID includes reserved URL characters these must be escaped in the request. For example, pass `system=http://www.mycompany.com/support&id=1` as `system%3Dhttp%3A%2F%2Fwww.mycompany.com%2Fsupport%26id%3D1`.
    ///
    /// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  *Browse projects* and *Link issues* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is implemented, issue-level security permission to view the issue.
    pub fn delete_remote_issue_link_by_global_id(
        &self,
        issue_id_or_key: impl Into<String>,
        global_id: impl Into<String>,
    ) -> DeleteRemoteIssueLinkByGlobalIdRequest<'a> {
        DeleteRemoteIssueLinkByGlobalIdRequest::new(self.client, issue_id_or_key, global_id)
    }

    /// Returns a remote issue link for an issue.
    ///
    /// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    pub fn get_remote_issue_link_by_id(
        &self,
        issue_id_or_key: impl Into<String>,
        link_id: impl Into<String>,
    ) -> GetRemoteIssueLinkByIdRequest<'a> {
        GetRemoteIssueLinkByIdRequest::new(self.client, issue_id_or_key, link_id)
    }

    /// Updates a remote issue link for an issue.
    ///
    /// Note: Fields without values in the request are set to null.
    ///
    /// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  *Browse projects* and *Link issues* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    pub fn update_remote_issue_link(
        &self,
        issue_id_or_key: impl Into<String>,
        link_id: impl Into<String>,
        remote_issue_link_request: RemoteIssueLinkRequest,
    ) -> UpdateRemoteIssueLinkRequest<'a> {
        UpdateRemoteIssueLinkRequest::new(self.client, issue_id_or_key, link_id, remote_issue_link_request)
    }

    /// Deletes a remote issue link from an issue.
    ///
    /// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  *Browse projects*, *Edit issues*, and *Link issues* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    pub fn delete_remote_issue_link_by_id(
        &self,
        issue_id_or_key: impl Into<String>,
        link_id: impl Into<String>,
    ) -> DeleteRemoteIssueLinkByIdRequest<'a> {
        DeleteRemoteIssueLinkByIdRequest::new(self.client, issue_id_or_key, link_id)
    }
}

/// Returns the remote issue links for an issue. When a remote issue link global ID is provided the record with that global ID is returned, otherwise all remote issue links are returned. Where a global ID includes reserved URL characters these must be escaped in the request. For example, pass `system=http://www.mycompany.com/support&id=1` as `system%3Dhttp%3A%2F%2Fwww.mycompany.com%2Fsupport%26id%3D1`.
///
/// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
#[derive(Clone)]
pub struct GetRemoteIssueLinksRequest<'a> {
    client: &'a crate::core::Client,
    issue_id_or_key: String,
    global_id: Option<String>,
}

impl<'a> GetRemoteIssueLinksRequest<'a> {
    fn new(client: &'a crate::core::Client, issue_id_or_key: impl Into<String>) -> Self {
        Self { client, issue_id_or_key: issue_id_or_key.into(), global_id: None }
    }

    /// The global ID of the remote issue link.
    #[must_use]
    pub fn global_id(mut self, value: impl Into<String>) -> Self {
        self.global_id = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/issue/{}/remotelink", crate::core::encode_path_segment(&self.issue_id_or_key)),
        );

        if let Some(value) = &self.global_id {
            config.query.push(("globalId".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<GetRemoteIssueLinks> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetRemoteIssueLinksRequest, GetRemoteIssueLinks);

/// Creates or updates a remote issue link for an issue.
///
/// If a `globalId` is provided and a remote issue link with that global ID is found it is updated. Any fields without values in the request are set to null. Otherwise, the remote issue link is created.
///
/// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  *Browse projects* and *Link issues* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
#[derive(Clone)]
pub struct CreateOrUpdateRemoteIssueLinkRequest<'a> {
    client: &'a crate::core::Client,
    issue_id_or_key: String,
    remote_issue_link_request: RemoteIssueLinkRequest,
}

impl<'a> CreateOrUpdateRemoteIssueLinkRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        issue_id_or_key: impl Into<String>,
        remote_issue_link_request: RemoteIssueLinkRequest,
    ) -> Self {
        Self { client, issue_id_or_key: issue_id_or_key.into(), remote_issue_link_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/issue/{}/remotelink", crate::core::encode_path_segment(&self.issue_id_or_key)),
        );

        let body = match serde_json::to_value(&self.remote_issue_link_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<RemoteIssueLinkIdentifies> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateOrUpdateRemoteIssueLinkRequest, RemoteIssueLinkIdentifies);

/// Deletes the remote issue link from the issue using the link's global ID. Where the global ID includes reserved URL characters these must be escaped in the request. For example, pass `system=http://www.mycompany.com/support&id=1` as `system%3Dhttp%3A%2F%2Fwww.mycompany.com%2Fsupport%26id%3D1`.
///
/// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  *Browse projects* and *Link issues* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is implemented, issue-level security permission to view the issue.
#[derive(Clone)]
pub struct DeleteRemoteIssueLinkByGlobalIdRequest<'a> {
    client: &'a crate::core::Client,
    issue_id_or_key: String,
    global_id: String,
}

impl<'a> DeleteRemoteIssueLinkByGlobalIdRequest<'a> {
    fn new(client: &'a crate::core::Client, issue_id_or_key: impl Into<String>, global_id: impl Into<String>) -> Self {
        Self { client, issue_id_or_key: issue_id_or_key.into(), global_id: global_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/issue/{}/remotelink", crate::core::encode_path_segment(&self.issue_id_or_key)),
        );

        config.query.push(("globalId".to_owned(), crate::core::QueryValue::Scalar(self.global_id.clone())));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<()> {
        self.client.send_empty(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(DeleteRemoteIssueLinkByGlobalIdRequest, ());

/// Returns a remote issue link for an issue.
///
/// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
#[derive(Clone)]
pub struct GetRemoteIssueLinkByIdRequest<'a> {
    client: &'a crate::core::Client,
    issue_id_or_key: String,
    link_id: String,
}

impl<'a> GetRemoteIssueLinkByIdRequest<'a> {
    fn new(client: &'a crate::core::Client, issue_id_or_key: impl Into<String>, link_id: impl Into<String>) -> Self {
        Self { client, issue_id_or_key: issue_id_or_key.into(), link_id: link_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/api/3/issue/{}/remotelink/{}",
                crate::core::encode_path_segment(&self.issue_id_or_key),
                crate::core::encode_path_segment(&self.link_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<RemoteIssueLink> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetRemoteIssueLinkByIdRequest, RemoteIssueLink);

/// Updates a remote issue link for an issue.
///
/// Note: Fields without values in the request are set to null.
///
/// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  *Browse projects* and *Link issues* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
#[derive(Clone)]
pub struct UpdateRemoteIssueLinkRequest<'a> {
    client: &'a crate::core::Client,
    issue_id_or_key: String,
    link_id: String,
    remote_issue_link_request: RemoteIssueLinkRequest,
}

impl<'a> UpdateRemoteIssueLinkRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        issue_id_or_key: impl Into<String>,
        link_id: impl Into<String>,
        remote_issue_link_request: RemoteIssueLinkRequest,
    ) -> Self {
        Self { client, issue_id_or_key: issue_id_or_key.into(), link_id: link_id.into(), remote_issue_link_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/api/3/issue/{}/remotelink/{}",
                crate::core::encode_path_segment(&self.issue_id_or_key),
                crate::core::encode_path_segment(&self.link_id)
            ),
        );

        let body = match serde_json::to_value(&self.remote_issue_link_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<()> {
        self.client.send_empty(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateRemoteIssueLinkRequest, ());

/// Deletes a remote issue link from an issue.
///
/// This operation requires [issue linking to be active](https://confluence.atlassian.com/x/yoXKM).
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  *Browse projects*, *Edit issues*, and *Link issues* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
#[derive(Clone)]
pub struct DeleteRemoteIssueLinkByIdRequest<'a> {
    client: &'a crate::core::Client,
    issue_id_or_key: String,
    link_id: String,
}

impl<'a> DeleteRemoteIssueLinkByIdRequest<'a> {
    fn new(client: &'a crate::core::Client, issue_id_or_key: impl Into<String>, link_id: impl Into<String>) -> Self {
        Self { client, issue_id_or_key: issue_id_or_key.into(), link_id: link_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!(
                "/rest/api/3/issue/{}/remotelink/{}",
                crate::core::encode_path_segment(&self.issue_id_or_key),
                crate::core::encode_path_segment(&self.link_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<()> {
        self.client.send_empty(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(DeleteRemoteIssueLinkByIdRequest, ());
