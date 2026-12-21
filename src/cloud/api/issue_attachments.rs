// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The IssueAttachments operations.
pub struct IssueAttachmentsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> IssueAttachmentsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns the contents of an attachment. A `Range` header can be set to define a range of bytes within the attachment to download. See the [HTTP Range header standard](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Range) for details.
    ///
    /// To return a thumbnail of the attachment, use [Get attachment thumbnail](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-attachment/#api-rest-api-3-attachment-thumbnail-id-get).
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** For the issue containing the attachment:
    ///
    ///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    ///  *  If attachments are added in private comments, the comment-level restriction will be applied.
    pub fn get_attachment_content(&self, id: impl Into<String>) -> GetAttachmentContentRequest<'a> {
        GetAttachmentContentRequest::new(self.client, id)
    }

    /// Returns the attachment settings, that is, whether attachments are enabled and the maximum attachment size allowed.
    ///
    /// Note that there are also [project permissions](https://confluence.atlassian.com/x/yodKLg) that restrict whether users can create and delete attachments.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** None.
    pub fn get_attachment_meta(&self) -> GetAttachmentMetaRequest<'a> {
        GetAttachmentMetaRequest::new(self.client)
    }

    /// Returns the thumbnail of an attachment.
    ///
    /// To return the attachment contents, use [Get attachment content](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-attachment/#api-rest-api-3-attachment-content-id-get).
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** For the issue containing the attachment:
    ///
    ///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    ///  *  If attachments are added in private comments, the comment-level restriction will be applied.
    pub fn get_attachment_thumbnail(&self, id: impl Into<String>) -> GetAttachmentThumbnailRequest<'a> {
        GetAttachmentThumbnailRequest::new(self.client, id)
    }

    /// Returns the metadata for an attachment. Note that the attachment itself is not returned.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    ///  *  If attachments are added in private comments, the comment-level restriction will be applied.
    pub fn get_attachment(&self, id: impl Into<String>) -> GetAttachmentRequest<'a> {
        GetAttachmentRequest::new(self.client, id)
    }

    /// Deletes an attachment from an issue.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** For the project holding the issue containing the attachment:
    ///
    ///  *  *Delete own attachments* [project permission](https://confluence.atlassian.com/x/yodKLg) to delete an attachment created by the calling user.
    ///  *  *Delete all attachments* [project permission](https://confluence.atlassian.com/x/yodKLg) to delete an attachment created by any user.
    pub fn remove_attachment(&self, id: impl Into<String>) -> RemoveAttachmentRequest<'a> {
        RemoveAttachmentRequest::new(self.client, id)
    }

    /// **Experimental.** Returns the metadata for the contents of an attachment, if it is an archive, and metadata for the attachment itself. For example, if the attachment is a ZIP archive, then information about the files in the archive is returned and metadata for the ZIP archive. Currently, only the ZIP archive format is supported.
    ///
    /// Use this operation to retrieve data that is presented to the user, as this operation returns the metadata for the attachment itself, such as the attachment's ID and name. Otherwise, use [ Get contents metadata for an expanded attachment](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-attachment/#api-rest-api-3-attachment-id-expand-raw-get), which only returns the metadata for the attachment's contents.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** For the issue containing the attachment:
    ///
    ///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    ///  *  If attachments are added in private comments, the comment-level restriction will be applied.
    pub fn expand_attachment_for_humans(&self, id: impl Into<String>) -> ExpandAttachmentForHumansRequest<'a> {
        ExpandAttachmentForHumansRequest::new(self.client, id)
    }

    /// **Experimental.** Returns the metadata for the contents of an attachment, if it is an archive. For example, if the attachment is a ZIP archive, then information about the files in the archive is returned. Currently, only the ZIP archive format is supported.
    ///
    /// Use this operation if you are processing the data without presenting it to the user, as this operation only returns the metadata for the contents of the attachment. Otherwise, to retrieve data to present to the user, use [ Get all metadata for an expanded attachment](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-attachment/#api-rest-api-3-attachment-id-expand-human-get) which also returns the metadata for the attachment itself, such as the attachment's ID and name.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** For the issue containing the attachment:
    ///
    ///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    ///  *  If attachments are added in private comments, the comment-level restriction will be applied.
    pub fn expand_attachment_for_machines(&self, id: impl Into<String>) -> ExpandAttachmentForMachinesRequest<'a> {
        ExpandAttachmentForMachinesRequest::new(self.client, id)
    }

    /// Adds one or more attachments to an issue.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  *Browse Projects* and *Create attachments* [ project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    pub fn add_attachment(
        &self,
        issue_id_or_key: impl Into<String>,
        attachments: impl IntoIterator<Item = crate::core::Attachment>,
    ) -> AddAttachmentRequest<'a> {
        AddAttachmentRequest::new(self.client, issue_id_or_key, attachments)
    }
}

/// Returns the contents of an attachment. A `Range` header can be set to define a range of bytes within the attachment to download. See the [HTTP Range header standard](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Range) for details.
///
/// To return a thumbnail of the attachment, use [Get attachment thumbnail](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-attachment/#api-rest-api-3-attachment-thumbnail-id-get).
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** For the issue containing the attachment:
///
///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
///  *  If attachments are added in private comments, the comment-level restriction will be applied.
#[derive(Clone)]
pub struct GetAttachmentContentRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
    redirect: Option<bool>,
}

impl<'a> GetAttachmentContentRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into(), redirect: None }
    }

    /// Whether a redirect is provided for the attachment download. Clients that do not automatically follow redirects can set this to `false` to avoid making multiple requests to download the attachment.
    #[must_use]
    pub fn redirect(mut self, value: bool) -> Self {
        self.redirect = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/attachment/content/{}", crate::core::encode_path_segment(&self.id)),
        );

        if let Some(value) = &self.redirect {
            config.query.push(("redirect".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<bytes::Bytes> {
        self.client.send_bytes(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAttachmentContentRequest, bytes::Bytes);

/// Returns the attachment settings, that is, whether attachments are enabled and the maximum attachment size allowed.
///
/// Note that there are also [project permissions](https://confluence.atlassian.com/x/yodKLg) that restrict whether users can create and delete attachments.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** None.
#[derive(Clone)]
pub struct GetAttachmentMetaRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetAttachmentMetaRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/attachment/meta".to_owned());

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<AttachmentSettings> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAttachmentMetaRequest, AttachmentSettings);

/// Returns the thumbnail of an attachment.
///
/// To return the attachment contents, use [Get attachment content](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-attachment/#api-rest-api-3-attachment-content-id-get).
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** For the issue containing the attachment:
///
///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
///  *  If attachments are added in private comments, the comment-level restriction will be applied.
#[derive(Clone)]
pub struct GetAttachmentThumbnailRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
    redirect: Option<bool>,
    fallback_to_default: Option<bool>,
    width: Option<i64>,
    height: Option<i64>,
}

impl<'a> GetAttachmentThumbnailRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into(), redirect: None, fallback_to_default: None, width: None, height: None }
    }

    /// Whether a redirect is provided for the attachment download. Clients that do not automatically follow redirects can set this to `false` to avoid making multiple requests to download the attachment.
    #[must_use]
    pub fn redirect(mut self, value: bool) -> Self {
        self.redirect = Some(value);

        self
    }

    /// Whether a default thumbnail is returned when the requested thumbnail is not found.
    #[must_use]
    pub fn fallback_to_default(mut self, value: bool) -> Self {
        self.fallback_to_default = Some(value);

        self
    }

    /// The maximum width to scale the thumbnail to.
    #[must_use]
    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);

        self
    }

    /// The maximum height to scale the thumbnail to.
    #[must_use]
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/attachment/thumbnail/{}", crate::core::encode_path_segment(&self.id)),
        );

        if let Some(value) = &self.redirect {
            config.query.push(("redirect".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.fallback_to_default {
            config.query.push(("fallbackToDefault".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.width {
            config.query.push(("width".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.height {
            config.query.push(("height".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<bytes::Bytes> {
        self.client.send_bytes(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAttachmentThumbnailRequest, bytes::Bytes);

/// Returns the metadata for an attachment. Note that the attachment itself is not returned.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
///  *  If attachments are added in private comments, the comment-level restriction will be applied.
#[derive(Clone)]
pub struct GetAttachmentRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
}

impl<'a> GetAttachmentRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/attachment/{}", crate::core::encode_path_segment(&self.id)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<AttachmentMetadata> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAttachmentRequest, AttachmentMetadata);

/// Deletes an attachment from an issue.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** For the project holding the issue containing the attachment:
///
///  *  *Delete own attachments* [project permission](https://confluence.atlassian.com/x/yodKLg) to delete an attachment created by the calling user.
///  *  *Delete all attachments* [project permission](https://confluence.atlassian.com/x/yodKLg) to delete an attachment created by any user.
#[derive(Clone)]
pub struct RemoveAttachmentRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
}

impl<'a> RemoveAttachmentRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/attachment/{}", crate::core::encode_path_segment(&self.id)),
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

await_request!(RemoveAttachmentRequest, ());

/// **Experimental.** Returns the metadata for the contents of an attachment, if it is an archive, and metadata for the attachment itself. For example, if the attachment is a ZIP archive, then information about the files in the archive is returned and metadata for the ZIP archive. Currently, only the ZIP archive format is supported.
///
/// Use this operation to retrieve data that is presented to the user, as this operation returns the metadata for the attachment itself, such as the attachment's ID and name. Otherwise, use [ Get contents metadata for an expanded attachment](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-attachment/#api-rest-api-3-attachment-id-expand-raw-get), which only returns the metadata for the attachment's contents.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** For the issue containing the attachment:
///
///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
///  *  If attachments are added in private comments, the comment-level restriction will be applied.
#[derive(Clone)]
pub struct ExpandAttachmentForHumansRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
}

impl<'a> ExpandAttachmentForHumansRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/attachment/{}/expand/human", crate::core::encode_path_segment(&self.id)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<AttachmentArchiveMetadataReadable> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(ExpandAttachmentForHumansRequest, AttachmentArchiveMetadataReadable);

/// **Experimental.** Returns the metadata for the contents of an attachment, if it is an archive. For example, if the attachment is a ZIP archive, then information about the files in the archive is returned. Currently, only the ZIP archive format is supported.
///
/// Use this operation if you are processing the data without presenting it to the user, as this operation only returns the metadata for the contents of the attachment. Otherwise, to retrieve data to present to the user, use [ Get all metadata for an expanded attachment](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-attachment/#api-rest-api-3-attachment-id-expand-human-get) which also returns the metadata for the attachment itself, such as the attachment's ID and name.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** For the issue containing the attachment:
///
///  *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
///  *  If attachments are added in private comments, the comment-level restriction will be applied.
#[derive(Clone)]
pub struct ExpandAttachmentForMachinesRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
}

impl<'a> ExpandAttachmentForMachinesRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/attachment/{}/expand/raw", crate::core::encode_path_segment(&self.id)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<AttachmentArchiveImpl> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(ExpandAttachmentForMachinesRequest, AttachmentArchiveImpl);

/// Adds one or more attachments to an issue.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  *Browse Projects* and *Create attachments* [ project permission](https://confluence.atlassian.com/x/yodKLg) for the project that the issue is in.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
#[derive(Clone)]
pub struct AddAttachmentRequest<'a> {
    client: &'a crate::core::Client,
    issue_id_or_key: String,
    attachments: Vec<crate::core::Attachment>,
    content_type: Option<String>,
}

impl<'a> AddAttachmentRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        issue_id_or_key: impl Into<String>,
        attachments: impl IntoIterator<Item = crate::core::Attachment>,
    ) -> Self {
        Self {
            client,
            issue_id_or_key: issue_id_or_key.into(),
            attachments: attachments.into_iter().collect(),
            content_type: None,
        }
    }

    /// The media type of the bytes being sent, e.g. `image/png`.
    #[must_use]
    pub fn content_type(mut self, value: impl Into<String>) -> Self {
        self.content_type = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/issue/{}/attachments", crate::core::encode_path_segment(&self.issue_id_or_key)),
        );

        config.headers.push(("X-Atlassian-Token".to_owned(), "no-check".to_owned()));

        config.body =
            Some(crate::core::Body::Multipart(crate::core::MultipartBody::new("file", self.attachments.clone())));

        config.content_type = self.content_type.clone().or(None);

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<Attachment>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(AddAttachmentRequest, Vec<Attachment>);
