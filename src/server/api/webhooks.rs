// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The Webhooks operations.
pub struct WebhooksService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> WebhooksService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns the webhooks registered in this instance. Requires administrator permission.
    pub fn get_webhooks(&self) -> GetWebhooksRequest<'a> {
        GetWebhooksRequest::new(self.client)
    }

    /// Registers a webhook. Requires administrator permission.
    pub fn create_webhook(&self, webhook_input: WebhookInput) -> CreateWebhookRequest<'a> {
        CreateWebhookRequest::new(self.client, webhook_input)
    }

    /// Returns a registered webhook. Requires administrator permission.
    pub fn get_webhook(&self, webhook_id: i64) -> GetWebhookRequest<'a> {
        GetWebhookRequest::new(self.client, webhook_id)
    }

    /// Replaces a registered webhook. Requires administrator permission.
    pub fn update_webhook(&self, webhook_id: i64, webhook_input: WebhookInput) -> UpdateWebhookRequest<'a> {
        UpdateWebhookRequest::new(self.client, webhook_id, webhook_input)
    }

    /// Unregisters a webhook. Requires administrator permission.
    pub fn delete_webhook(&self, webhook_id: i64) -> DeleteWebhookRequest<'a> {
        DeleteWebhookRequest::new(self.client, webhook_id)
    }

    /// Returns how a webhook has been delivering. Requires administrator permission.
    pub fn get_webhook_statistics(&self, webhook_id: i64) -> GetWebhookStatisticsRequest<'a> {
        GetWebhookStatisticsRequest::new(self.client, webhook_id)
    }

    /// Returns the delivery statistics of a webhook, one entry per event it delivers. Requires administrator permission.
    pub fn get_webhook_statistics_summary(&self, webhook_id: i64) -> GetWebhookStatisticsSummaryRequest<'a> {
        GetWebhookStatisticsSummaryRequest::new(self.client, webhook_id)
    }

    /// Returns the workflow transitions linked to this webhook. Requires administrator permission.
    pub fn get_webhook_transitions(&self, webhook_id: i64) -> GetWebhookTransitionsRequest<'a> {
        GetWebhookTransitionsRequest::new(self.client, webhook_id)
    }

    /// Returns the most recent matching delivery, or undefined if none exists. Requires administrator permission.
    pub fn get_latest_webhook_invocation(&self, webhook_id: i64) -> GetLatestWebhookInvocationRequest<'a> {
        GetLatestWebhookInvocationRequest::new(self.client, webhook_id)
    }
}

/// Returns the webhooks registered in this instance. Requires administrator permission.
#[derive(Clone)]
pub struct GetWebhooksRequest<'a> {
    client: &'a crate::core::Client,
    event: Option<Vec<String>>,
    statistics: Option<bool>,
    start: Option<i64>,
    limit: Option<i64>,
}

impl<'a> GetWebhooksRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, event: None, statistics: None, start: None, limit: None }
    }

    /// Filter by one or more events.
    #[must_use]
    pub fn event(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.event = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// Include delivery statistics with each webhook.
    #[must_use]
    pub fn statistics(mut self, value: bool) -> Self {
        self.statistics = Some(value);

        self
    }

    #[must_use]
    pub fn start(mut self, value: i64) -> Self {
        self.start = Some(value);

        self
    }

    #[must_use]
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/jira-webhook/1.0/webhooks".to_owned());

        if let Some(value) = &self.event {
            config.query.push(("event".to_owned(), crate::core::QueryValue::Scalar(value.join(","))));
        }

        if let Some(value) = &self.statistics {
            config.query.push(("statistics".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.start {
            config.query.push(("start".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.limit {
            config.query.push(("limit".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages advance the offset by the items returned. The stream
    /// ends at an empty page, or at a short page when a page size was set.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<Webhook>> {
        let first = self.start.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start = Some(position);
            let page = request.clone().send().await?;
            let items = page;
            Ok(crate::core::PageStep::offset(items, position, false, None, request.limit))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<Webhook>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetWebhooksRequest, Vec<Webhook>);

/// Registers a webhook. Requires administrator permission.
#[derive(Clone)]
pub struct CreateWebhookRequest<'a> {
    client: &'a crate::core::Client,
    webhook_input: WebhookInput,
}

impl<'a> CreateWebhookRequest<'a> {
    fn new(client: &'a crate::core::Client, webhook_input: WebhookInput) -> Self {
        Self { client, webhook_input }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/jira-webhook/1.0/webhooks".to_owned());

        let body = match serde_json::to_value(&self.webhook_input)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Webhook> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateWebhookRequest, Webhook);

/// Returns a registered webhook. Requires administrator permission.
#[derive(Clone)]
pub struct GetWebhookRequest<'a> {
    client: &'a crate::core::Client,
    webhook_id: i64,
    statistics: Option<bool>,
}

impl<'a> GetWebhookRequest<'a> {
    fn new(client: &'a crate::core::Client, webhook_id: i64) -> Self {
        Self { client, webhook_id, statistics: None }
    }

    #[must_use]
    pub fn statistics(mut self, value: bool) -> Self {
        self.statistics = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/jira-webhook/1.0/webhooks/{}", self.webhook_id),
        );

        if let Some(value) = &self.statistics {
            config.query.push(("statistics".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Webhook> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetWebhookRequest, Webhook);

/// Replaces a registered webhook. Requires administrator permission.
#[derive(Clone)]
pub struct UpdateWebhookRequest<'a> {
    client: &'a crate::core::Client,
    webhook_id: i64,
    webhook_input: WebhookInput,
}

impl<'a> UpdateWebhookRequest<'a> {
    fn new(client: &'a crate::core::Client, webhook_id: i64, webhook_input: WebhookInput) -> Self {
        Self { client, webhook_id, webhook_input }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/jira-webhook/1.0/webhooks/{}", self.webhook_id),
        );

        let body = match serde_json::to_value(&self.webhook_input)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Webhook> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateWebhookRequest, Webhook);

/// Unregisters a webhook. Requires administrator permission.
#[derive(Clone)]
pub struct DeleteWebhookRequest<'a> {
    client: &'a crate::core::Client,
    webhook_id: i64,
}

impl<'a> DeleteWebhookRequest<'a> {
    fn new(client: &'a crate::core::Client, webhook_id: i64) -> Self {
        Self { client, webhook_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/jira-webhook/1.0/webhooks/{}", self.webhook_id),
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

await_request!(DeleteWebhookRequest, ());

/// Returns how a webhook has been delivering. Requires administrator permission.
#[derive(Clone)]
pub struct GetWebhookStatisticsRequest<'a> {
    client: &'a crate::core::Client,
    webhook_id: i64,
    event: Option<String>,
}

impl<'a> GetWebhookStatisticsRequest<'a> {
    fn new(client: &'a crate::core::Client, webhook_id: i64) -> Self {
        Self { client, webhook_id, event: None }
    }

    #[must_use]
    pub fn event(mut self, value: impl Into<String>) -> Self {
        self.event = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/jira-webhook/1.0/webhooks/{}/statistics", self.webhook_id),
        );

        if let Some(value) = &self.event {
            config.query.push(("event".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<WebhookStatistics> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetWebhookStatisticsRequest, WebhookStatistics);

/// Returns the delivery statistics of a webhook, one entry per event it delivers. Requires administrator permission.
#[derive(Clone)]
pub struct GetWebhookStatisticsSummaryRequest<'a> {
    client: &'a crate::core::Client,
    webhook_id: i64,
}

impl<'a> GetWebhookStatisticsSummaryRequest<'a> {
    fn new(client: &'a crate::core::Client, webhook_id: i64) -> Self {
        Self { client, webhook_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/jira-webhook/1.0/webhooks/{}/statistics/summary", self.webhook_id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<GetWebhookStatisticsSummary> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetWebhookStatisticsSummaryRequest, GetWebhookStatisticsSummary);

/// Returns the workflow transitions linked to this webhook. Requires administrator permission.
#[derive(Clone)]
pub struct GetWebhookTransitionsRequest<'a> {
    client: &'a crate::core::Client,
    webhook_id: i64,
    statistics: Option<bool>,
}

impl<'a> GetWebhookTransitionsRequest<'a> {
    fn new(client: &'a crate::core::Client, webhook_id: i64) -> Self {
        Self { client, webhook_id, statistics: None }
    }

    #[must_use]
    pub fn statistics(mut self, value: bool) -> Self {
        self.statistics = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/jira-webhook/1.0/webhooks/{}/transitions", self.webhook_id),
        );

        if let Some(value) = &self.statistics {
            config.query.push(("statistics".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<WebhookTransition>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetWebhookTransitionsRequest, Vec<WebhookTransition>);

/// Returns the most recent matching delivery, or undefined if none exists. Requires administrator permission.
#[derive(Clone)]
pub struct GetLatestWebhookInvocationRequest<'a> {
    client: &'a crate::core::Client,
    webhook_id: i64,
    event: Option<String>,
    outcome: Option<Vec<String>>,
}

impl<'a> GetLatestWebhookInvocationRequest<'a> {
    fn new(client: &'a crate::core::Client, webhook_id: i64) -> Self {
        Self { client, webhook_id, event: None, outcome: None }
    }

    #[must_use]
    pub fn event(mut self, value: impl Into<String>) -> Self {
        self.event = Some(value.into());

        self
    }

    #[must_use]
    pub fn outcome(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.outcome = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/jira-webhook/1.0/webhooks/{}/latest", self.webhook_id),
        );

        if let Some(value) = &self.event {
            config.query.push(("event".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.outcome {
            config.query.push(("outcome".to_owned(), crate::core::QueryValue::Scalar(value.join(","))));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Option<WebhookInvocation>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetLatestWebhookInvocationRequest, Option<WebhookInvocation>);
