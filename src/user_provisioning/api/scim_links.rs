// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The SCIMLinks operations.
pub struct SCIMLinksService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> SCIMLinksService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Get SCIM Links for a Atlassian Account ID (AAID).
    pub fn get_scim_links(&self, org_id: impl Into<String>, aa_id: impl Into<String>) -> GetScimLinksRequest<'a> {
        GetScimLinksRequest::new(self.client, org_id, aa_id)
    }

    /// Get SCIM Links for an email address in an organization.
    pub fn get_scim_links_by_email(
        &self,
        org_id: impl Into<String>,
        get_scim_links_for_email_request: GetScimLinksForEmailRequest,
    ) -> GetScimLinksByEmailRequest<'a> {
        GetScimLinksByEmailRequest::new(self.client, org_id, get_scim_links_for_email_request)
    }

    /// Unlinks a SCIM user from their Atlassian account without deleting the user.
    pub fn unlink_scim_user(
        &self,
        org_id: impl Into<String>,
        scim_directory_id: impl Into<String>,
        scim_user_id: impl Into<String>,
    ) -> UnlinkScimUserRequest<'a> {
        UnlinkScimUserRequest::new(self.client, org_id, scim_directory_id, scim_user_id)
    }

    /// Delete a user in our SCIM DB with a Atlassian Account ID (AAID). This will apply to all directories in your organization matching that AAID and only works for managed users.
    ///
    /// You will have to completely reprovision the user to their respective groups after deletion.
    ///
    /// Explore more about [updating managed SCIM email addresses](https://developer.atlassian.com/cloud/admin/user-provisioning/email-change/).
    pub fn delete_provisioning_record(
        &self,
        org_id: impl Into<String>,
        aa_id: impl Into<String>,
    ) -> DeleteProvisioningRecordRequest<'a> {
        DeleteProvisioningRecordRequest::new(self.client, org_id, aa_id)
    }
}

/// Get SCIM Links for a Atlassian Account ID (AAID).
#[derive(Clone)]
pub struct GetScimLinksRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    aa_id: String,
}

impl<'a> GetScimLinksRequest<'a> {
    fn new(client: &'a crate::core::Client, org_id: impl Into<String>, aa_id: impl Into<String>) -> Self {
        Self { client, org_id: org_id.into(), aa_id: aa_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/admin/user-provisioning/v1/org/{}/user/{}/get-scim-links",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.aa_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<GetScimLinksForAaIdInAnOrgResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetScimLinksRequest, GetScimLinksForAaIdInAnOrgResponse);

/// Get SCIM Links for an email address in an organization.
#[derive(Clone)]
pub struct GetScimLinksByEmailRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    get_scim_links_for_email_request: GetScimLinksForEmailRequest,
}

impl<'a> GetScimLinksByEmailRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        get_scim_links_for_email_request: GetScimLinksForEmailRequest,
    ) -> Self {
        Self { client, org_id: org_id.into(), get_scim_links_for_email_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!(
                "/admin/user-provisioning/v1/org/{}/get-scim-links-for-email",
                crate::core::encode_path_segment(&self.org_id)
            ),
        );

        let body = match serde_json::to_value(&self.get_scim_links_for_email_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<GetScimLinksForEmailResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetScimLinksByEmailRequest, GetScimLinksForEmailResponse);

/// Unlinks a SCIM user from their Atlassian account without deleting the user.
#[derive(Clone)]
pub struct UnlinkScimUserRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    scim_directory_id: String,
    scim_user_id: String,
}

impl<'a> UnlinkScimUserRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        scim_directory_id: impl Into<String>,
        scim_user_id: impl Into<String>,
    ) -> Self {
        Self {
            client,
            org_id: org_id.into(),
            scim_directory_id: scim_directory_id.into(),
            scim_user_id: scim_user_id.into(),
        }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::PATCH,
            format!(
                "/admin/user-provisioning/v1/org/{}/scimDirectoryId/{}/scimUserId/{}/unlink",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.scim_directory_id),
                crate::core::encode_path_segment(&self.scim_user_id)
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

await_request!(UnlinkScimUserRequest, ());

/// Delete a user in our SCIM DB with a Atlassian Account ID (AAID). This will apply to all directories in your organization matching that AAID and only works for managed users.
///
/// You will have to completely reprovision the user to their respective groups after deletion.
///
/// Explore more about [updating managed SCIM email addresses](https://developer.atlassian.com/cloud/admin/user-provisioning/email-change/).
#[derive(Clone)]
pub struct DeleteProvisioningRecordRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    aa_id: String,
}

impl<'a> DeleteProvisioningRecordRequest<'a> {
    fn new(client: &'a crate::core::Client, org_id: impl Into<String>, aa_id: impl Into<String>) -> Self {
        Self { client, org_id: org_id.into(), aa_id: aa_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!(
                "/admin/user-provisioning/v1/org/{}/user/{}/onlyDeleteUserInDB",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.aa_id)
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

await_request!(DeleteProvisioningRecordRequest, ());
