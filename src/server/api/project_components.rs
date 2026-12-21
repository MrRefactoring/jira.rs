// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The ProjectComponents operations.
pub struct ProjectComponentsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ProjectComponentsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Create a component via POST.
    pub fn create_component(&self, project_component: ProjectComponent) -> CreateComponentRequest<'a> {
        CreateComponentRequest::new(self.client, project_component)
    }

    /// **Experimental.** Returns paginated list of filtered active components
    pub fn get_paginated_components(&self) -> GetPaginatedComponentsRequest<'a> {
        GetPaginatedComponentsRequest::new(self.client)
    }

    /// Returns a project component.
    pub fn get_component(&self, id: impl Into<String>) -> GetComponentRequest<'a> {
        GetComponentRequest::new(self.client, id)
    }

    /// Modify a component via PUT. Any fields present in the PUT will override existing values. As a convenience, if a field is not present, it is silently ignored.
    pub fn update_component(&self, id: impl Into<String>, body: ProjectComponent) -> UpdateComponentRequest<'a> {
        UpdateComponentRequest::new(self.client, id, body)
    }

    /// Delete a project component.
    pub fn delete_component(&self, id: impl Into<String>) -> DeleteComponentRequest<'a> {
        DeleteComponentRequest::new(self.client, id)
    }

    /// Returns counts of issues related to this component.
    pub fn get_component_related_issues(&self, id: impl Into<String>) -> GetComponentRelatedIssuesRequest<'a> {
        GetComponentRelatedIssuesRequest::new(self.client, id)
    }

    /// Contains a full representation of the specified project's components.
    pub fn get_project_components(&self, project_id_or_key: impl Into<String>) -> GetProjectComponentsRequest<'a> {
        GetProjectComponentsRequest::new(self.client, project_id_or_key)
    }
}

/// Create a component via POST.
#[derive(Clone)]
pub struct CreateComponentRequest<'a> {
    client: &'a crate::core::Client,
    project_component: ProjectComponent,
}

impl<'a> CreateComponentRequest<'a> {
    fn new(client: &'a crate::core::Client, project_component: ProjectComponent) -> Self {
        Self { client, project_component }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/2/component".to_owned());

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.project_component)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ProjectComponent> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateComponentRequest, ProjectComponent);

/// **Experimental.** Returns paginated list of filtered active components
#[derive(Clone)]
pub struct GetPaginatedComponentsRequest<'a> {
    client: &'a crate::core::Client,
    max_results: Option<i64>,
    query: Option<String>,
    project_ids: Option<String>,
    start_at: Option<i64>,
}

impl<'a> GetPaginatedComponentsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, max_results: None, query: None, project_ids: None, start_at: None }
    }

    /// the maximum number of components to return
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// the string that components names will be matched with
    #[must_use]
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());

        self
    }

    /// the set of project ids to filter components
    #[must_use]
    pub fn project_ids(mut self, value: impl Into<String>) -> Self {
        self.project_ids = Some(value.into());

        self
    }

    /// the index of the first components to return
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/2/component/page".to_owned());

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.query {
            config.query.push(("query".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.project_ids {
            config.query.push(("projectIds".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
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
    pub fn stream(
        self,
    ) -> futures_util::stream::BoxStream<'a, crate::core::Result<std::collections::HashMap<String, serde_json::Value>>>
    {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values.unwrap_or_default();
            Ok(crate::core::PageStep::offset(
                items,
                page.start_at.unwrap_or(position),
                page.is_last.unwrap_or(false),
                page.total,
                None,
            ))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<PagedResults> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetPaginatedComponentsRequest, PagedResults);

/// Returns a project component.
#[derive(Clone)]
pub struct GetComponentRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
}

impl<'a> GetComponentRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/2/component/{}", crate::core::encode_path_segment(&self.id)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ProjectComponent> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetComponentRequest, ProjectComponent);

/// Modify a component via PUT. Any fields present in the PUT will override existing values. As a convenience, if a field is not present, it is silently ignored.
#[derive(Clone)]
pub struct UpdateComponentRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
    body: ProjectComponent,
}

impl<'a> UpdateComponentRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>, body: ProjectComponent) -> Self {
        Self { client, id: id.into(), body }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/2/component/{}", crate::core::encode_path_segment(&self.id)),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ProjectComponent> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateComponentRequest, ProjectComponent);

/// Delete a project component.
#[derive(Clone)]
pub struct DeleteComponentRequest<'a> {
    client: &'a crate::core::Client,
    move_issues_to: Option<String>,
    id: String,
}

impl<'a> DeleteComponentRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into(), move_issues_to: None }
    }

    /// The new component applied to issues whose 'id' component will be deleted. If this value is null, then the 'id' component is simply removed from the related isues.
    #[must_use]
    pub fn move_issues_to(mut self, value: impl Into<String>) -> Self {
        self.move_issues_to = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/2/component/{}", crate::core::encode_path_segment(&self.id)),
        );

        if let Some(value) = &self.move_issues_to {
            config.query.push(("moveIssuesTo".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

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

await_request!(DeleteComponentRequest, ());

/// Returns counts of issues related to this component.
#[derive(Clone)]
pub struct GetComponentRelatedIssuesRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
}

impl<'a> GetComponentRelatedIssuesRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>) -> Self {
        Self { client, id: id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/2/component/{}/relatedIssueCounts", crate::core::encode_path_segment(&self.id)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ComponentIssuesCount> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetComponentRelatedIssuesRequest, ComponentIssuesCount);

/// Contains a full representation of the specified project's components.
#[derive(Clone)]
pub struct GetProjectComponentsRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
}

impl<'a> GetProjectComponentsRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/2/project/{}/components", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<ProjectComponent>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetProjectComponentsRequest, Vec<ProjectComponent>);
