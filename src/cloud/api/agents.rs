// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The Agents operations.
pub struct AgentsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> AgentsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** Starts agent sessions for a batch of issues, with an agent and optional prompt specified per invocation. You can submit between 1 and 50 invocations in one request, including multiple invocations for the same issue. Supply numeric issue-ID strings and Rovo agent IDs. Session-start outcomes are returned inline; the agent's work continues asynchronously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  Global bulk change [permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-global-permissions/).
    ///  *  Browse [project permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-permissions/) in all projects that contain the selected issues.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    pub fn start_batch(
        &self,
        bulk_start_agent_sessions_batch_request: BulkStartAgentSessionsBatchRequest,
    ) -> StartBatchRequest<'a> {
        StartBatchRequest::new(self.client, bulk_start_agent_sessions_batch_request)
    }

    /// **Experimental.** Starts the same agent on between 1 and 50 issues, with an optional prompt shared by every invocation. Supply numeric issue-ID strings, and a Rovo agent ID. Session-start outcomes are returned inline; the agent's work continues asynchronously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  Global bulk change [permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-global-permissions/).
    ///  *  Browse [project permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-permissions/) in all projects that contain the selected issues.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
    pub fn start_uniform(
        &self,
        bulk_start_uniform_agent_sessions_request: BulkStartUniformAgentSessionsRequest,
    ) -> StartUniformRequest<'a> {
        StartUniformRequest::new(self.client, bulk_start_uniform_agent_sessions_request)
    }

    /// **Experimental.** Lists public summaries of the supported agent sessions on between 1 and 20 work items. Each work item is authorized and paged independently: pass a work item's nextCursor as its cursor to read its next page. A page can be empty and still return a nextCursor. A work item that is missing or not visible returns JIRA\_WORK\_ITEM\_NOT\_VISIBLE without affecting the other work items. Summaries contain no conversation content.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** for each work item,
    ///
    ///  *  Browse [project permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-permissions/) in the project that contains the work item.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the work item.
    pub fn search_agent_sessions(
        &self,
        agent_session_search_request: AgentSessionSearchRequest,
    ) -> SearchAgentSessionsRequest<'a> {
        SearchAgentSessionsRequest::new(self.client, agent_session_search_request)
    }
}

/// **Experimental.** Starts agent sessions for a batch of issues, with an agent and optional prompt specified per invocation. You can submit between 1 and 50 invocations in one request, including multiple invocations for the same issue. Supply numeric issue-ID strings and Rovo agent IDs. Session-start outcomes are returned inline; the agent's work continues asynchronously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  Global bulk change [permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-global-permissions/).
///  *  Browse [project permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-permissions/) in all projects that contain the selected issues.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
#[derive(Clone)]
pub struct StartBatchRequest<'a> {
    client: &'a crate::core::Client,
    bulk_start_agent_sessions_batch_request: BulkStartAgentSessionsBatchRequest,
}

impl<'a> StartBatchRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        bulk_start_agent_sessions_batch_request: BulkStartAgentSessionsBatchRequest,
    ) -> Self {
        Self { client, bulk_start_agent_sessions_batch_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            "/rest/api/3/agents/bulk/invoke/batch".to_owned(),
        );

        let body = match serde_json::to_value(&self.bulk_start_agent_sessions_batch_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<BulkAgentSessionsResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

/// **Experimental.** Starts the same agent on between 1 and 50 issues, with an optional prompt shared by every invocation. Supply numeric issue-ID strings, and a Rovo agent ID. Session-start outcomes are returned inline; the agent's work continues asynchronously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  Global bulk change [permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-global-permissions/).
///  *  Browse [project permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-permissions/) in all projects that contain the selected issues.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the issue.
#[derive(Clone)]
pub struct StartUniformRequest<'a> {
    client: &'a crate::core::Client,
    bulk_start_uniform_agent_sessions_request: BulkStartUniformAgentSessionsRequest,
}

impl<'a> StartUniformRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        bulk_start_uniform_agent_sessions_request: BulkStartUniformAgentSessionsRequest,
    ) -> Self {
        Self { client, bulk_start_uniform_agent_sessions_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            "/rest/api/3/agents/bulk/invoke/uniform".to_owned(),
        );

        let body = match serde_json::to_value(&self.bulk_start_uniform_agent_sessions_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<BulkAgentSessionsResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

/// **Experimental.** Lists public summaries of the supported agent sessions on between 1 and 20 work items. Each work item is authorized and paged independently: pass a work item's nextCursor as its cursor to read its next page. A page can be empty and still return a nextCursor. A work item that is missing or not visible returns JIRA\_WORK\_ITEM\_NOT\_VISIBLE without affecting the other work items. Summaries contain no conversation content.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** for each work item,
///
///  *  Browse [project permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-permissions/) in the project that contains the work item.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the work item.
#[derive(Clone)]
pub struct SearchAgentSessionsRequest<'a> {
    client: &'a crate::core::Client,
    agent_session_search_request: AgentSessionSearchRequest,
}

impl<'a> SearchAgentSessionsRequest<'a> {
    fn new(client: &'a crate::core::Client, agent_session_search_request: AgentSessionSearchRequest) -> Self {
        Self { client, agent_session_search_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/3/agents/sessions/search".to_owned());

        let body = match serde_json::to_value(&self.agent_session_search_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<AgentSessionSearchResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}
