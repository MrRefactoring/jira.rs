// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The DevelopmentStatus operations.
pub struct DevelopmentStatusService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> DevelopmentStatusService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_issue_development_status_summary(
        &self,
        issue_id: impl Into<String>,
    ) -> GetIssueDevelopmentStatusSummaryRequest<'a> {
        GetIssueDevelopmentStatusSummaryRequest::new(self.client, issue_id)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_issue_development_targets(
        &self,
        cta: impl Into<String>,
        issue_id: impl Into<String>,
    ) -> GetIssueDevelopmentTargetsRequest<'a> {
        GetIssueDevelopmentTargetsRequest::new(self.client, cta, issue_id)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn refresh_issue_development_summaries(
        &self,
        issue_id: impl IntoIterator<Item = impl Into<String>>,
    ) -> RefreshIssueDevelopmentSummariesRequest<'a> {
        RefreshIssueDevelopmentSummariesRequest::new(self.client, issue_id)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_stale_issue_ids(&self, version_id: impl Into<String>) -> GetStaleIssueIdsRequest<'a> {
        GetStaleIssueIdsRequest::new(self.client, version_id)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_broken_providers(&self, version_id: impl Into<String>) -> GetBrokenProvidersRequest<'a> {
        GetBrokenProvidersRequest::new(self.client, version_id)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_provider_authentication_status(
        &self,
        application_type: impl IntoIterator<Item = impl Into<String>>,
    ) -> GetProviderAuthenticationStatusRequest<'a> {
        GetProviderAuthenticationStatusRequest::new(self.client, application_type)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_build_trigger_apps(&self) -> GetBuildTriggerAppsRequest<'a> {
        GetBuildTriggerAppsRequest::new(self.client)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_build_trigger_environments(
        &self,
        app_link_id: impl Into<String>,
    ) -> GetBuildTriggerEnvironmentsRequest<'a> {
        GetBuildTriggerEnvironmentsRequest::new(self.client, app_link_id)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_pull_request_trigger_diagnostics(&self) -> GetPullRequestTriggerDiagnosticsRequest<'a> {
        GetPullRequestTriggerDiagnosticsRequest::new(self.client)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_pull_request_reopened_trigger_diagnostics(&self) -> GetPullRequestReopenedTriggerDiagnosticsRequest<'a> {
        GetPullRequestReopenedTriggerDiagnosticsRequest::new(self.client)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_branch_created_trigger_diagnostics(&self) -> GetBranchCreatedTriggerDiagnosticsRequest<'a> {
        GetBranchCreatedTriggerDiagnosticsRequest::new(self.client)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_commit_trigger_diagnostics(&self) -> GetCommitTriggerDiagnosticsRequest<'a> {
        GetCommitTriggerDiagnosticsRequest::new(self.client)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_review_trigger_diagnostics(&self) -> GetReviewTriggerDiagnosticsRequest<'a> {
        GetReviewTriggerDiagnosticsRequest::new(self.client)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn get_labs_opt_in(&self) -> GetLabsOptInRequest<'a> {
        GetLabsOptInRequest::new(self.client)
    }

    /// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
    pub fn update_labs_opt_in(&self, development_status_labs: DevelopmentStatusLabs) -> UpdateLabsOptInRequest<'a> {
        UpdateLabsOptInRequest::new(self.client, development_status_labs)
    }

    /// **Experimental.** Starts an administrative migration of the development summary table.
    pub fn start_development_summary_migration(&self) -> StartDevelopmentSummaryMigrationRequest<'a> {
        StartDevelopmentSummaryMigrationRequest::new(self.client)
    }

    /// **Experimental.** Deletes the stored development summary for an issue and provider. Requires administrative access.
    pub fn delete_development_summary(
        &self,
        issue_id: impl Into<String>,
        provider_key: impl Into<String>,
    ) -> DeleteDevelopmentSummaryRequest<'a> {
        DeleteDevelopmentSummaryRequest::new(self.client, issue_id, provider_key)
    }

    /// **Experimental.** Receives an integration notification. Jira requires a signed request from an authorized provider.
    pub fn update_development_summary_from_webhook(
        &self,
        development_status_update_request: DevelopmentStatusUpdateRequest,
    ) -> UpdateDevelopmentSummaryFromWebhookRequest<'a> {
        UpdateDevelopmentSummaryFromWebhookRequest::new(self.client, development_status_update_request)
    }

    /// **Experimental.** Returns development information associated with an issue. Uses the internal Jira Software Data Center Development panel API, whose contract may change between Jira versions and integrations. Integration-specific response fields are preserved. See [Atlassian development detail examples](https://support.atlassian.com/jira/kb/how-to-retrieve-pull-request-and-bitbucket-repo-and-branch-information-from-an-issue-using-rest-api/) and [a repository response](https://support.atlassian.com/jira/kb/access-git-repo-commit-data-via-jira-rest-api-in-development-panel-data/).
    pub fn get_issue_development_status_detail(
        &self,
        issue_id: impl Into<String>,
        application_type: impl Into<String>,
        data_type: impl Into<String>,
    ) -> GetIssueDevelopmentStatusDetailRequest<'a> {
        GetIssueDevelopmentStatusDetailRequest::new(self.client, issue_id, application_type, data_type)
    }
}

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetIssueDevelopmentStatusSummaryRequest<'a> {
    client: &'a crate::core::Client,
    issue_id: String,
}

impl<'a> GetIssueDevelopmentStatusSummaryRequest<'a> {
    fn new(client: &'a crate::core::Client, issue_id: impl Into<String>) -> Self {
        Self { client, issue_id: issue_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/dev-status/1.0/issue/summary".to_owned());

        config.query.push(("issueId".to_owned(), crate::core::QueryValue::Scalar(self.issue_id.clone())));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DevelopmentStatusSummary> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetIssueDevelopmentStatusSummaryRequest, DevelopmentStatusSummary);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetIssueDevelopmentTargetsRequest<'a> {
    client: &'a crate::core::Client,
    cta: String,
    issue_id: String,
}

impl<'a> GetIssueDevelopmentTargetsRequest<'a> {
    fn new(client: &'a crate::core::Client, cta: impl Into<String>, issue_id: impl Into<String>) -> Self {
        Self { client, cta: cta.into(), issue_id: issue_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/dev-status/1.0/issue/targets".to_owned());

        config.query.push(("cta".to_owned(), crate::core::QueryValue::Scalar(self.cta.clone())));

        config.query.push(("issueId".to_owned(), crate::core::QueryValue::Scalar(self.issue_id.clone())));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DevelopmentStatusTargets> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetIssueDevelopmentTargetsRequest, DevelopmentStatusTargets);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct RefreshIssueDevelopmentSummariesRequest<'a> {
    client: &'a crate::core::Client,
    issue_id: Vec<String>,
}

impl<'a> RefreshIssueDevelopmentSummariesRequest<'a> {
    fn new(client: &'a crate::core::Client, issue_id: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { client, issue_id: issue_id.into_iter().map(Into::into).collect() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/dev-status/1.0/issue/bulksummary".to_owned(),
        );

        config.query.push(("issueId".to_owned(), crate::core::QueryValue::List(self.issue_id.clone())));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DevelopmentStatusBulkUpdate> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(RefreshIssueDevelopmentSummariesRequest, DevelopmentStatusBulkUpdate);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetStaleIssueIdsRequest<'a> {
    client: &'a crate::core::Client,
    version_id: String,
    max_results: Option<i64>,
}

impl<'a> GetStaleIssueIdsRequest<'a> {
    fn new(client: &'a crate::core::Client, version_id: impl Into<String>) -> Self {
        Self { client, version_id: version_id.into(), max_results: None }
    }

    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/dev-status/1.0/issue/stale-issues".to_owned(),
        );

        config.query.push(("versionId".to_owned(), crate::core::QueryValue::Scalar(self.version_id.clone())));

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<f64>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetStaleIssueIdsRequest, Vec<f64>);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetBrokenProvidersRequest<'a> {
    client: &'a crate::core::Client,
    version_id: String,
}

impl<'a> GetBrokenProvidersRequest<'a> {
    fn new(client: &'a crate::core::Client, version_id: impl Into<String>) -> Self {
        Self { client, version_id: version_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/dev-status/1.0/issue/broken-providers".to_owned(),
        );

        config.query.push(("versionId".to_owned(), crate::core::QueryValue::Scalar(self.version_id.clone())));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<DevelopmentStatusSource>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetBrokenProvidersRequest, Vec<DevelopmentStatusSource>);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetProviderAuthenticationStatusRequest<'a> {
    client: &'a crate::core::Client,
    application_type: Vec<String>,
}

impl<'a> GetProviderAuthenticationStatusRequest<'a> {
    fn new(client: &'a crate::core::Client, application_type: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { client, application_type: application_type.into_iter().map(Into::into).collect() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/dev-status/1.0/provider/auth-status".to_owned(),
        );

        config.query.push(("applicationType".to_owned(), crate::core::QueryValue::List(self.application_type.clone())));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DevelopmentStatusAuthentication> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetProviderAuthenticationStatusRequest, DevelopmentStatusAuthentication);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetBuildTriggerAppsRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetBuildTriggerAppsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/dev-status/1.0/trigger/build/config/apps".to_owned(),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<DevelopmentStatusBuildApp>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetBuildTriggerAppsRequest, Vec<DevelopmentStatusBuildApp>);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetBuildTriggerEnvironmentsRequest<'a> {
    client: &'a crate::core::Client,
    app_link_id: String,
}

impl<'a> GetBuildTriggerEnvironmentsRequest<'a> {
    fn new(client: &'a crate::core::Client, app_link_id: impl Into<String>) -> Self {
        Self { client, app_link_id: app_link_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/dev-status/1.0/trigger/build/config/apps/{}/environments",
                crate::core::encode_path_segment(&self.app_link_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<DevelopmentStatusDeploymentProject>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetBuildTriggerEnvironmentsRequest, Vec<DevelopmentStatusDeploymentProject>);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetPullRequestTriggerDiagnosticsRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetPullRequestTriggerDiagnosticsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/dev-status/1.0/trigger/diagnostics/pullrequests".to_owned(),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DevelopmentStatusDiagnostics> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetPullRequestTriggerDiagnosticsRequest, DevelopmentStatusDiagnostics);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetPullRequestReopenedTriggerDiagnosticsRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetPullRequestReopenedTriggerDiagnosticsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/dev-status/1.0/trigger/diagnostics/pullrequestreopened".to_owned(),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DevelopmentStatusDiagnostics> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetPullRequestReopenedTriggerDiagnosticsRequest, DevelopmentStatusDiagnostics);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetBranchCreatedTriggerDiagnosticsRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetBranchCreatedTriggerDiagnosticsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/dev-status/1.0/trigger/diagnostics/branchcreated".to_owned(),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DevelopmentStatusDiagnostics> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetBranchCreatedTriggerDiagnosticsRequest, DevelopmentStatusDiagnostics);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetCommitTriggerDiagnosticsRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetCommitTriggerDiagnosticsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/dev-status/1.0/trigger/diagnostics/commit".to_owned(),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DevelopmentStatusDiagnostics> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetCommitTriggerDiagnosticsRequest, DevelopmentStatusDiagnostics);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetReviewTriggerDiagnosticsRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetReviewTriggerDiagnosticsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/dev-status/1.0/trigger/diagnostics/review".to_owned(),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DevelopmentStatusDiagnostics> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetReviewTriggerDiagnosticsRequest, DevelopmentStatusDiagnostics);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct GetLabsOptInRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetLabsOptInRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/dev-status/1.0/labs-opt-in".to_owned());

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DevelopmentStatusLabs> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetLabsOptInRequest, DevelopmentStatusLabs);

/// **Experimental.** Internal Jira Software Data Center API. Availability depends on the Jira version and enabled features.
#[derive(Clone)]
pub struct UpdateLabsOptInRequest<'a> {
    client: &'a crate::core::Client,
    development_status_labs: DevelopmentStatusLabs,
}

impl<'a> UpdateLabsOptInRequest<'a> {
    fn new(client: &'a crate::core::Client, development_status_labs: DevelopmentStatusLabs) -> Self {
        Self { client, development_status_labs }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::PUT, "/rest/dev-status/1.0/labs-opt-in".to_owned());

        let body = match serde_json::to_value(&self.development_status_labs)? {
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

await_request!(UpdateLabsOptInRequest, ());

/// **Experimental.** Starts an administrative migration of the development summary table.
#[derive(Clone)]
pub struct StartDevelopmentSummaryMigrationRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> StartDevelopmentSummaryMigrationRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            "/rest/dev-status/1.0/devsummarytable/migrate".to_owned(),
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

await_request!(StartDevelopmentSummaryMigrationRequest, ());

/// **Experimental.** Deletes the stored development summary for an issue and provider. Requires administrative access.
#[derive(Clone)]
pub struct DeleteDevelopmentSummaryRequest<'a> {
    client: &'a crate::core::Client,
    issue_id: String,
    provider_key: String,
}

impl<'a> DeleteDevelopmentSummaryRequest<'a> {
    fn new(client: &'a crate::core::Client, issue_id: impl Into<String>, provider_key: impl Into<String>) -> Self {
        Self { client, issue_id: issue_id.into(), provider_key: provider_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            "/rest/dev-status/1.0/devsummarytable/delete".to_owned(),
        );

        config.query.push(("issueId".to_owned(), crate::core::QueryValue::Scalar(self.issue_id.clone())));

        config.query.push(("providerKey".to_owned(), crate::core::QueryValue::Scalar(self.provider_key.clone())));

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

await_request!(DeleteDevelopmentSummaryRequest, ());

/// **Experimental.** Receives an integration notification. Jira requires a signed request from an authorized provider.
#[derive(Clone)]
pub struct UpdateDevelopmentSummaryFromWebhookRequest<'a> {
    client: &'a crate::core::Client,
    development_status_update_request: DevelopmentStatusUpdateRequest,
}

impl<'a> UpdateDevelopmentSummaryFromWebhookRequest<'a> {
    fn new(client: &'a crate::core::Client, development_status_update_request: DevelopmentStatusUpdateRequest) -> Self {
        Self { client, development_status_update_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            "/rest/dev-status/1.0/webhooks/update-summary".to_owned(),
        );

        config.headers.push(("Accept".to_owned(), "text/plain".to_owned()));

        let body = match serde_json::to_value(&self.development_status_update_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<String> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateDevelopmentSummaryFromWebhookRequest, String);

/// **Experimental.** Returns development information associated with an issue. Uses the internal Jira Software Data Center Development panel API, whose contract may change between Jira versions and integrations. Integration-specific response fields are preserved. See [Atlassian development detail examples](https://support.atlassian.com/jira/kb/how-to-retrieve-pull-request-and-bitbucket-repo-and-branch-information-from-an-issue-using-rest-api/) and [a repository response](https://support.atlassian.com/jira/kb/access-git-repo-commit-data-via-jira-rest-api-in-development-panel-data/).
#[derive(Clone)]
pub struct GetIssueDevelopmentStatusDetailRequest<'a> {
    client: &'a crate::core::Client,
    issue_id: String,
    application_type: String,
    data_type: String,
}

impl<'a> GetIssueDevelopmentStatusDetailRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        issue_id: impl Into<String>,
        application_type: impl Into<String>,
        data_type: impl Into<String>,
    ) -> Self {
        Self {
            client,
            issue_id: issue_id.into(),
            application_type: application_type.into(),
            data_type: data_type.into(),
        }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/dev-status/1.0/issue/detail".to_owned());

        config.query.push(("issueId".to_owned(), crate::core::QueryValue::Scalar(self.issue_id.clone())));

        config
            .query
            .push(("applicationType".to_owned(), crate::core::QueryValue::Scalar(self.application_type.clone())));

        config.query.push(("dataType".to_owned(), crate::core::QueryValue::Scalar(self.data_type.clone())));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DevelopmentStatusDetail> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetIssueDevelopmentStatusDetailRequest, DevelopmentStatusDetail);
