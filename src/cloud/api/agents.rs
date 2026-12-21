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

    /// **Experimental.** Returns verified repository choices or selection validation for the current repository question on one agent session. Use the conversation ID returned when the session was started or listed. Every read checks access to the work item, that the session is associated with this work item, that the agent is supported, that you started it, and that a supported repository action is currently pending.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  Browse [project permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-permissions/) in the project that contains the work item.
    ///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the work item.
    ///  *  You started the agent session.
    ///
    /// With no query parameters, Jira resolves verified repositories suggested by the current action and preserves their order. It does not enumerate the site catalog. Pass `repositorySearch` to find connected repositories by name among those the question accepts and that you can currently read. Before answering, pass the chosen stable ID as `selectedRepositoryId` together with its canonical name as `repositorySearch`.
    pub fn get_repositories(
        &self,
        issue_id_or_key: impl Into<String>,
        conversation_id: impl Into<String>,
    ) -> GetRepositoriesRequest<'a> {
        GetRepositoriesRequest::new(self.client, issue_id_or_key, conversation_id)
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

await_request!(StartBatchRequest, BulkAgentSessionsResponse);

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

await_request!(StartUniformRequest, BulkAgentSessionsResponse);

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

await_request!(SearchAgentSessionsRequest, AgentSessionSearchResponse);

/// **Experimental.** Returns verified repository choices or selection validation for the current repository question on one agent session. Use the conversation ID returned when the session was started or listed. Every read checks access to the work item, that the session is associated with this work item, that the agent is supported, that you started it, and that a supported repository action is currently pending.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  Browse [project permission](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-permissions/) in the project that contains the work item.
///  *  If [issue-level security](https://confluence.atlassian.com/x/J4lKLg) is configured, issue-level security permission to view the work item.
///  *  You started the agent session.
///
/// With no query parameters, Jira resolves verified repositories suggested by the current action and preserves their order. It does not enumerate the site catalog. Pass `repositorySearch` to find connected repositories by name among those the question accepts and that you can currently read. Before answering, pass the chosen stable ID as `selectedRepositoryId` together with its canonical name as `repositorySearch`.
#[derive(Clone)]
pub struct GetRepositoriesRequest<'a> {
    client: &'a crate::core::Client,
    issue_id_or_key: String,
    conversation_id: String,
    repository_search: Option<String>,
    selected_repository_id: Option<String>,
}

impl<'a> GetRepositoriesRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        issue_id_or_key: impl Into<String>,
        conversation_id: impl Into<String>,
    ) -> Self {
        Self {
            client,
            issue_id_or_key: issue_id_or_key.into(),
            conversation_id: conversation_id.into(),
            repository_search: None,
            selected_repository_id: None,
        }
    }

    /// a repository name, such as `octo-org/payments-api`, to find among the connected repositories you can read. At most 200 characters.
    #[must_use]
    pub fn repository_search(mut self, value: impl Into<String>) -> Self {
        self.repository_search = Some(value.into());

        self
    }

    /// the stable ID of a repository returned by a search, to validate before answering. Requires `repositorySearch` with the selected repository's name as a lookup hint.
    #[must_use]
    pub fn selected_repository_id(mut self, value: impl Into<String>) -> Self {
        self.selected_repository_id = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/api/3/issue/{}/agents/sessions/{}/repositories",
                crate::core::encode_path_segment(&self.issue_id_or_key),
                crate::core::encode_path_segment(&self.conversation_id)
            ),
        );

        if let Some(value) = &self.repository_search {
            config.query.push(("repositorySearch".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.selected_repository_id {
            config.query.push(("selectedRepositoryId".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<AgentSessionRepositories> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetRepositoriesRequest, AgentSessionRepositories);
