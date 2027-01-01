// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The EventQueries operations.
pub struct EventQueriesService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> EventQueriesService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns event queries visible to the caller in the workspace.
    pub fn list_workspace_event_queries(
        &self,
        workspace_id: impl Into<String>,
    ) -> ListWorkspaceEventQueriesRequest<'a> {
        ListWorkspaceEventQueriesRequest::new(self.client, workspace_id)
    }

    /// Creates and queues an asynchronous workspace event query. The `from`
    /// and `to` filters must either both be supplied or both be omitted.
    pub fn create_workspace_event_query(
        &self,
        workspace_id: impl Into<String>,
        event_query_create_request: EventQueryCreateRequest,
    ) -> CreateWorkspaceEventQueryRequest<'a> {
        CreateWorkspaceEventQueryRequest::new(self.client, workspace_id, event_query_create_request)
    }

    /// Returns the current status and details of an event query.
    pub fn get_workspace_event_query(
        &self,
        workspace_id: impl Into<String>,
        query_id: impl Into<String>,
    ) -> GetWorkspaceEventQueryRequest<'a> {
        GetWorkspaceEventQueryRequest::new(self.client, workspace_id, query_id)
    }

    /// Returns a page of results for a completed event query. While the query
    /// is queued or in progress, the response is `202 Accepted` with a
    /// `Retry-After` header.
    pub fn get_workspace_event_query_results(
        &self,
        workspace_id: impl Into<String>,
        query_id: impl Into<String>,
    ) -> GetWorkspaceEventQueryResultsRequest<'a> {
        GetWorkspaceEventQueryResultsRequest::new(self.client, workspace_id, query_id)
    }

    /// Cancels an event query that has not reached a terminal state.
    pub fn cancel_workspace_event_query(
        &self,
        workspace_id: impl Into<String>,
        query_id: impl Into<String>,
    ) -> CancelWorkspaceEventQueryRequest<'a> {
        CancelWorkspaceEventQueryRequest::new(self.client, workspace_id, query_id)
    }
}

/// Returns event queries visible to the caller in the workspace.
#[derive(Clone)]
pub struct ListWorkspaceEventQueriesRequest<'a> {
    client: &'a crate::core::Client,
    cursor: Option<String>,
    limit: Option<i64>,
    workspace_id: String,
}

impl<'a> ListWorkspaceEventQueriesRequest<'a> {
    fn new(client: &'a crate::core::Client, workspace_id: impl Into<String>) -> Self {
        Self { client, workspace_id: workspace_id.into(), cursor: None, limit: None }
    }

    /// Opaque pagination cursor returned by a previous request.
    #[must_use]
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());

        self
    }

    /// Maximum number of event queries to return.
    #[must_use]
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/audit-log/v1/workspaces/{}/event-queries",
                crate::core::encode_path_segment(&self.workspace_id).replace(':', "%3A")
            ),
        );

        if let Some(value) = &self.cursor {
            config.query.push(("cursor".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.limit {
            config.query.push(("limit".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages follow the next cursor under `links`. The stream ends
    /// at the last page or when no next cursor remains.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<EventQuery>> {
        let first = self.cursor.clone();

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.cursor = position.clone();
            let page = request.send().await?;
            let items = page.data;
            Ok(crate::core::PageStep::cursor(
                items,
                crate::core::cursor_from_url(page.links.next.clone())?.map(Some),
                false,
            ))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<EventQueryPage> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(ListWorkspaceEventQueriesRequest, EventQueryPage);

/// Creates and queues an asynchronous workspace event query. The `from`
/// and `to` filters must either both be supplied or both be omitted.
#[derive(Clone)]
pub struct CreateWorkspaceEventQueryRequest<'a> {
    client: &'a crate::core::Client,
    workspace_id: String,
    event_query_create_request: EventQueryCreateRequest,
}

impl<'a> CreateWorkspaceEventQueryRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        workspace_id: impl Into<String>,
        event_query_create_request: EventQueryCreateRequest,
    ) -> Self {
        Self { client, workspace_id: workspace_id.into(), event_query_create_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let filters = &self.event_query_create_request.filters;
        if filters == &EventQueryFilters::default() {
            return Err(crate::core::Error::config("Supply at least one event filter."));
        }

        if filters.from.is_some() != filters.to.is_some() {
            return Err(crate::core::Error::config("Supply from and to together."));
        }

        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!(
                "/audit-log/v1/workspaces/{}/event-queries",
                crate::core::encode_path_segment(&self.workspace_id).replace(':', "%3A")
            ),
        );

        let body = match serde_json::to_value(&self.event_query_create_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<EventQueryEnvelope> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateWorkspaceEventQueryRequest, EventQueryEnvelope);

/// Returns the current status and details of an event query.
#[derive(Clone)]
pub struct GetWorkspaceEventQueryRequest<'a> {
    client: &'a crate::core::Client,
    workspace_id: String,
    query_id: String,
}

impl<'a> GetWorkspaceEventQueryRequest<'a> {
    fn new(client: &'a crate::core::Client, workspace_id: impl Into<String>, query_id: impl Into<String>) -> Self {
        Self { client, workspace_id: workspace_id.into(), query_id: query_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/audit-log/v1/workspaces/{}/event-queries/{}",
                crate::core::encode_path_segment(&self.workspace_id).replace(':', "%3A"),
                crate::core::encode_path_segment(&self.query_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<EventQueryEnvelope> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetWorkspaceEventQueryRequest, EventQueryEnvelope);

/// Returns a page of results for a completed event query. While the query
/// is queued or in progress, the response is `202 Accepted` with a
/// `Retry-After` header.
#[derive(Clone)]
pub struct GetWorkspaceEventQueryResultsRequest<'a> {
    client: &'a crate::core::Client,
    cursor: Option<String>,
    limit: Option<i64>,
    accept_language: Option<String>,
    workspace_id: String,
    query_id: String,
}

impl<'a> GetWorkspaceEventQueryResultsRequest<'a> {
    fn new(client: &'a crate::core::Client, workspace_id: impl Into<String>, query_id: impl Into<String>) -> Self {
        Self {
            client,
            workspace_id: workspace_id.into(),
            query_id: query_id.into(),
            cursor: None,
            limit: None,
            accept_language: None,
        }
    }

    /// Opaque pagination cursor returned by a previous request.
    #[must_use]
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());

        self
    }

    /// Maximum number of resources to return.
    #[must_use]
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);

        self
    }

    /// A single BCP 47 language tag used to localize display content, for
    /// example `de-DE`. Omit the header to use US English. Weighted language
    /// lists and quality values are not negotiated.
    #[must_use]
    pub fn accept_language(mut self, value: impl Into<String>) -> Self {
        self.accept_language = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/audit-log/v1/workspaces/{}/event-queries/{}/results",
                crate::core::encode_path_segment(&self.workspace_id).replace(':', "%3A"),
                crate::core::encode_path_segment(&self.query_id)
            ),
        );

        if let Some(value) = &self.cursor {
            config.query.push(("cursor".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.limit {
            config.query.push(("limit".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.accept_language {
            config.headers.push(("Accept-Language".to_owned(), value.clone()));
        }

        Ok(config)
    }

    /// Fetch one result page and the Retry-After delay. A pending query returns no page.
    pub async fn poll(&self) -> crate::core::Result<(Option<WorkspaceEventPage>, Option<std::time::Duration>)> {
        self.client.poll(&self.config()?).await
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Option<WorkspaceEventPage>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetWorkspaceEventQueryResultsRequest, Option<WorkspaceEventPage>);

/// Cancels an event query that has not reached a terminal state.
#[derive(Clone)]
pub struct CancelWorkspaceEventQueryRequest<'a> {
    client: &'a crate::core::Client,
    workspace_id: String,
    query_id: String,
}

impl<'a> CancelWorkspaceEventQueryRequest<'a> {
    fn new(client: &'a crate::core::Client, workspace_id: impl Into<String>, query_id: impl Into<String>) -> Self {
        Self { client, workspace_id: workspace_id.into(), query_id: query_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!(
                "/audit-log/v1/workspaces/{}/event-queries/{}/cancel",
                crate::core::encode_path_segment(&self.workspace_id).replace(':', "%3A"),
                crate::core::encode_path_segment(&self.query_id)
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

await_request!(CancelWorkspaceEventQueryRequest, ());
