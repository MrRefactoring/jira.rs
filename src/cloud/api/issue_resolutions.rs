// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The IssueResolutions operations.
pub struct IssueResolutionsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> IssueResolutionsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** Creates an issue resolution.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_resolution(&self, create_resolution_details: CreateResolutionDetails) -> CreateResolutionRequest<'a> {
        CreateResolutionRequest::new(self.client, create_resolution_details)
    }

    /// **Experimental.** Sets default issue resolution.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn set_default_resolution(
        &self,
        set_default_resolution_request: SetDefaultResolutionRequest,
    ) -> IssueResolutionsSetDefaultResolutionRequest<'a> {
        IssueResolutionsSetDefaultResolutionRequest::new(self.client, set_default_resolution_request)
    }

    /// **Experimental.** Changes the order of issue resolutions.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn move_resolutions(
        &self,
        reorder_issue_resolutions_request: ReorderIssueResolutionsRequest,
    ) -> MoveResolutionsRequest<'a> {
        MoveResolutionsRequest::new(self.client, reorder_issue_resolutions_request)
    }

    /// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of resolutions. The list can contain all resolutions or a subset determined by any combination of these criteria:
    ///
    ///  *  a list of resolutions IDs.
    ///  *  whether the field configuration is a default. This returns resolutions from company-managed (classic) projects only, as there is no concept of default resolutions in team-managed projects.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Permission to access Jira.
    pub fn search_resolutions(&self) -> SearchResolutionsRequest<'a> {
        SearchResolutionsRequest::new(self.client)
    }

    /// Returns an issue resolution value.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Permission to access Jira.
    pub fn get_resolution(&self, id: impl Into<String>) -> GetResolutionRequest<'a> {
        GetResolutionRequest::new(self.client, id)
    }

    /// **Experimental.** Updates an issue resolution.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_resolution(
        &self,
        id: impl Into<String>,
        update_resolution_details: UpdateResolutionDetails,
    ) -> UpdateResolutionRequest<'a> {
        UpdateResolutionRequest::new(self.client, id, update_resolution_details)
    }

    /// **Experimental.** Deletes an issue resolution.
    ///
    /// This operation is [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `location` link in the response to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain subsequent updates.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_resolution(
        &self,
        id: impl Into<String>,
        replace_with: impl Into<String>,
    ) -> DeleteResolutionRequest<'a> {
        DeleteResolutionRequest::new(self.client, id, replace_with)
    }
}

/// **Experimental.** Creates an issue resolution.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct CreateResolutionRequest<'a> {
    client: &'a crate::core::Client,
    create_resolution_details: CreateResolutionDetails,
}

impl<'a> CreateResolutionRequest<'a> {
    fn new(client: &'a crate::core::Client, create_resolution_details: CreateResolutionDetails) -> Self {
        Self { client, create_resolution_details }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/3/resolution".to_owned());

        let body = match serde_json::to_value(&self.create_resolution_details)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ResolutionId> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateResolutionRequest, ResolutionId);

/// **Experimental.** Sets default issue resolution.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct IssueResolutionsSetDefaultResolutionRequest<'a> {
    client: &'a crate::core::Client,
    set_default_resolution_request: SetDefaultResolutionRequest,
}

impl<'a> IssueResolutionsSetDefaultResolutionRequest<'a> {
    fn new(client: &'a crate::core::Client, set_default_resolution_request: SetDefaultResolutionRequest) -> Self {
        Self { client, set_default_resolution_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::PUT, "/rest/api/3/resolution/default".to_owned());

        let body = match serde_json::to_value(&self.set_default_resolution_request)? {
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

await_request!(IssueResolutionsSetDefaultResolutionRequest, ());

/// **Experimental.** Changes the order of issue resolutions.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct MoveResolutionsRequest<'a> {
    client: &'a crate::core::Client,
    reorder_issue_resolutions_request: ReorderIssueResolutionsRequest,
}

impl<'a> MoveResolutionsRequest<'a> {
    fn new(client: &'a crate::core::Client, reorder_issue_resolutions_request: ReorderIssueResolutionsRequest) -> Self {
        Self { client, reorder_issue_resolutions_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::PUT, "/rest/api/3/resolution/move".to_owned());

        let body = match serde_json::to_value(&self.reorder_issue_resolutions_request)? {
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

await_request!(MoveResolutionsRequest, ());

/// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of resolutions. The list can contain all resolutions or a subset determined by any combination of these criteria:
///
///  *  a list of resolutions IDs.
///  *  whether the field configuration is a default. This returns resolutions from company-managed (classic) projects only, as there is no concept of default resolutions in team-managed projects.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Permission to access Jira.
#[derive(Clone)]
pub struct SearchResolutionsRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    id: Option<Vec<String>>,
    only_default: Option<bool>,
}

impl<'a> SearchResolutionsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, start_at: None, max_results: None, id: None, only_default: None }
    }

    /// The index of the first item to return in a page of results (page offset).
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// The maximum number of items to return per page.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The list of resolutions IDs to be filtered out
    #[must_use]
    pub fn id(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.id = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// When set to true, return default only, when IDs provided, if none of them is default, return empty page. Default value is false
    #[must_use]
    pub fn only_default(mut self, value: bool) -> Self {
        self.only_default = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/resolution/search".to_owned());

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.id {
            config.query.push(("id".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        if let Some(value) = &self.only_default {
            config.query.push(("onlyDefault".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages advance the offset. The stream ends at the last page,
    /// a known total, or an empty page.
    /// The stream also ends without an error at an empty page even if `total` promised more, since the
    /// listing can change while it is read.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<ResolutionJson>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<ResolutionJson>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SearchResolutionsRequest, Page<ResolutionJson>);

/// Returns an issue resolution value.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Permission to access Jira.
#[derive(Clone)]
pub struct GetResolutionRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
}

impl<'a> GetResolutionRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/resolution/{}", crate::core::encode_path_segment(&self.id)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Resolution> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetResolutionRequest, Resolution);

/// **Experimental.** Updates an issue resolution.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct UpdateResolutionRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
    update_resolution_details: UpdateResolutionDetails,
}

impl<'a> UpdateResolutionRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        id: impl Into<String>,
        update_resolution_details: UpdateResolutionDetails,
    ) -> Self {
        Self { client, id: id.into(), update_resolution_details }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/resolution/{}", crate::core::encode_path_segment(&self.id)),
        );

        let body = match serde_json::to_value(&self.update_resolution_details)? {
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

await_request!(UpdateResolutionRequest, ());

/// **Experimental.** Deletes an issue resolution.
///
/// This operation is [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `location` link in the response to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain subsequent updates.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeleteResolutionRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
    replace_with: String,
}

impl<'a> DeleteResolutionRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>, replace_with: impl Into<String>) -> Self {
        Self { client, id: id.into(), replace_with: replace_with.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/resolution/{}", crate::core::encode_path_segment(&self.id)),
        );

        config.query.push(("replaceWith".to_owned(), crate::core::QueryValue::Scalar(self.replace_with.clone())));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<TaskProgressObject> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(DeleteResolutionRequest, TaskProgressObject);
