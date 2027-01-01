// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GetWorkspaceEventsRequestActors {
    /// Atlassian account or application actor identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Human-readable actor name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Actor email address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GetWorkspaceEventsRequestLocations {
    /// City name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Region or first-level administrative area name.
    #[serde(rename = "regionName", default, skip_serializing_if = "Option::is_none")]
    pub region_name: Option<String>,
    /// Country name.
    #[serde(rename = "countryName", default, skip_serializing_if = "Option::is_none")]
    pub country_name: Option<String>,
}

/// The Events operations.
pub struct EventsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> EventsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns a cursor-paginated page of events for a Jira or Confluence
    /// workspace. Actor and location objects are ORed within their arrays,
    /// while properties within one object are ANDed. Other repeated values
    /// within one filter are ORed, and different filters are ANDed.
    pub fn get_workspace_events(&self, workspace_id: impl Into<String>) -> GetWorkspaceEventsRequest<'a> {
        GetWorkspaceEventsRequest::new(self.client, workspace_id)
    }
}

/// Returns a cursor-paginated page of events for a Jira or Confluence
/// workspace. Actor and location objects are ORed within their arrays,
/// while properties within one object are ANDed. Other repeated values
/// within one filter are ORed, and different filters are ANDed.
#[derive(Clone)]
pub struct GetWorkspaceEventsRequest<'a> {
    client: &'a crate::core::Client,
    from: Option<EventTimeInput>,
    to: Option<EventTimeInput>,
    action: Option<Vec<String>>,
    actors: Option<Vec<GetWorkspaceEventsRequestActors>>,
    ip: Option<Vec<String>>,
    locations: Option<Vec<GetWorkspaceEventsRequestLocations>>,
    q: Option<String>,
    cursor: Option<String>,
    limit: Option<i64>,
    accept_language: Option<String>,
    workspace_id: String,
}

impl<'a> GetWorkspaceEventsRequest<'a> {
    fn new(client: &'a crate::core::Client, workspace_id: impl Into<String>) -> Self {
        Self {
            client,
            workspace_id: workspace_id.into(),
            from: None,
            to: None,
            action: None,
            actors: None,
            ip: None,
            locations: None,
            q: None,
            cursor: None,
            limit: None,
            accept_language: None,
        }
    }

    /// Earliest event time, as Unix epoch milliseconds or an ISO-8601 timestamp.
    #[must_use]
    pub fn from(mut self, value: EventTimeInput) -> Self {
        self.from = Some(value);

        self
    }

    /// Latest event time, as Unix epoch milliseconds or an ISO-8601 timestamp.
    #[must_use]
    pub fn to(mut self, value: EventTimeInput) -> Self {
        self.to = Some(value);

        self
    }

    /// Event action identifier. Repeat the query parameter to request more
    /// than one action.
    #[must_use]
    pub fn action(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.action = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// A non-repeatable, URL-percent-encoded JSON array of actor objects.
    /// Objects are ORed; populated properties within one object are ANDed and
    /// matched exactly.
    #[must_use]
    pub fn actors(mut self, value: impl IntoIterator<Item = GetWorkspaceEventsRequestActors>) -> Self {
        self.actors = Some(value.into_iter().collect());

        self
    }

    /// Actor IP address. Repeat the query parameter for up to 10 addresses.
    #[must_use]
    pub fn ip(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ip = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// A non-repeatable, URL-percent-encoded JSON array of location objects.
    /// Objects are ORed; populated properties within one object are ANDed and
    /// matched exactly.
    #[must_use]
    pub fn locations(mut self, value: impl IntoIterator<Item = GetWorkspaceEventsRequestLocations>) -> Self {
        self.locations = Some(value.into_iter().collect());

        self
    }

    /// Attribute-based search that matches the complete input against context
    /// attribute values.
    #[must_use]
    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());

        self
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
                "/audit-log/v1/workspaces/{}/events",
                crate::core::encode_path_segment(&self.workspace_id).replace(':', "%3A")
            ),
        );

        if let Some(value) = &self.from {
            config.query.push(("from".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.to {
            config.query.push(("to".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.action {
            config.query.push(("action".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        if let Some(value) = &self.actors {
            config.query.push(("actors".to_owned(), crate::core::QueryValue::Json(serde_json::to_value(value)?)));
        }

        if let Some(value) = &self.ip {
            config.query.push(("ip".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        if let Some(value) = &self.locations {
            config.query.push(("locations".to_owned(), crate::core::QueryValue::Json(serde_json::to_value(value)?)));
        }

        if let Some(value) = &self.q {
            config.query.push(("q".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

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

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages follow the next cursor under `links`. The stream ends
    /// at the last page or when no next cursor remains.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<WorkspaceEvent>> {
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
    pub async fn send(self) -> crate::core::Result<WorkspaceEventPage> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetWorkspaceEventsRequest, WorkspaceEventPage);
