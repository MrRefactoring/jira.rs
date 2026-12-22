// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The WorkflowSchemeDrafts operations.
pub struct WorkflowSchemeDraftsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> WorkflowSchemeDraftsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Create a draft workflow scheme from an active workflow scheme, by copying the active workflow scheme. Note that an active workflow scheme can only have one draft workflow scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_workflow_scheme_draft_from_parent(&self, id: i64) -> CreateWorkflowSchemeDraftFromParentRequest<'a> {
        CreateWorkflowSchemeDraftFromParentRequest::new(self.client, id)
    }

    /// Returns the draft workflow scheme for an active workflow scheme. Draft workflow schemes allow changes to be made to the active workflow schemes: When an active workflow scheme is updated, a draft copy is created. The draft is modified, then the changes in the draft are copied back to the active workflow scheme. See [Configuring workflow schemes](https://confluence.atlassian.com/x/tohKLg) for more information.
    /// Note that:
    ///
    ///  *  Only active workflow schemes can have draft workflow schemes.
    ///  *  An active workflow scheme can only have one draft workflow scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_workflow_scheme_draft(&self, id: i64) -> GetWorkflowSchemeDraftRequest<'a> {
        GetWorkflowSchemeDraftRequest::new(self.client, id)
    }

    /// Updates a draft workflow scheme. If a draft workflow scheme does not exist for the active workflow scheme, then a draft is created. Note that an active workflow scheme can only have one draft workflow scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_workflow_scheme_draft(&self, id: i64, body: WorkflowScheme) -> UpdateWorkflowSchemeDraftRequest<'a> {
        UpdateWorkflowSchemeDraftRequest::new(self.client, id, body)
    }

    /// Deletes a draft workflow scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_workflow_scheme_draft(&self, id: i64) -> DeleteWorkflowSchemeDraftRequest<'a> {
        DeleteWorkflowSchemeDraftRequest::new(self.client, id)
    }

    /// Returns the default workflow for a workflow scheme's draft. The default workflow is the workflow that is assigned any issue types that have not been mapped to any other workflow. The default workflow has *All Unassigned Issue Types* listed in its issue types for the workflow scheme in Jira.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_draft_default_workflow(&self, id: i64) -> GetDraftDefaultWorkflowRequest<'a> {
        GetDraftDefaultWorkflowRequest::new(self.client, id)
    }

    /// Sets the default workflow for a workflow scheme's draft.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_draft_default_workflow(
        &self,
        id: i64,
        default_workflow: DefaultWorkflow,
    ) -> UpdateDraftDefaultWorkflowRequest<'a> {
        UpdateDraftDefaultWorkflowRequest::new(self.client, id, default_workflow)
    }

    /// Resets the default workflow for a workflow scheme's draft. That is, the default workflow is set to Jira's system workflow (the *jira* workflow).
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_draft_default_workflow(&self, id: i64) -> DeleteDraftDefaultWorkflowRequest<'a> {
        DeleteDraftDefaultWorkflowRequest::new(self.client, id)
    }

    /// Returns the issue type-workflow mapping for an issue type in a workflow scheme's draft.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_workflow_scheme_draft_issue_type(
        &self,
        id: i64,
        issue_type: impl Into<String>,
    ) -> GetWorkflowSchemeDraftIssueTypeRequest<'a> {
        GetWorkflowSchemeDraftIssueTypeRequest::new(self.client, id, issue_type)
    }

    /// Sets the workflow for an issue type in a workflow scheme's draft.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn set_workflow_scheme_draft_issue_type(
        &self,
        id: i64,
        issue_type: impl Into<String>,
        body: IssueTypeWorkflowMapping,
    ) -> SetWorkflowSchemeDraftIssueTypeRequest<'a> {
        SetWorkflowSchemeDraftIssueTypeRequest::new(self.client, id, issue_type, body)
    }

    /// Deletes the issue type-workflow mapping for an issue type in a workflow scheme's draft.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_workflow_scheme_draft_issue_type(
        &self,
        id: i64,
        issue_type: impl Into<String>,
    ) -> DeleteWorkflowSchemeDraftIssueTypeRequest<'a> {
        DeleteWorkflowSchemeDraftIssueTypeRequest::new(self.client, id, issue_type)
    }

    /// Publishes a draft workflow scheme.
    ///
    /// Where the draft workflow includes new workflow statuses for an issue type, mappings are provided to update issues with the original workflow status to the new workflow status.
    ///
    /// This operation is [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `location` link in the response to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain updates.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn publish_draft_workflow_scheme(
        &self,
        id: i64,
        publish_draft_workflow_scheme: PublishDraftWorkflowScheme,
    ) -> PublishDraftWorkflowSchemeRequest<'a> {
        PublishDraftWorkflowSchemeRequest::new(self.client, id, publish_draft_workflow_scheme)
    }

    /// Returns the workflow-issue type mappings for a workflow scheme's draft.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_draft_workflow(&self, id: i64) -> GetDraftWorkflowRequest<'a> {
        GetDraftWorkflowRequest::new(self.client, id)
    }

    /// Sets the issue types for a workflow in a workflow scheme's draft. The workflow can also be set as the default workflow for the draft workflow scheme. Unmapped issues types are mapped to the default workflow.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_draft_workflow_mapping(
        &self,
        id: i64,
        workflow_name: impl Into<String>,
        issue_types_workflow_mapping: IssueTypesWorkflowMapping,
    ) -> UpdateDraftWorkflowMappingRequest<'a> {
        UpdateDraftWorkflowMappingRequest::new(self.client, id, workflow_name, issue_types_workflow_mapping)
    }

    /// Deletes the workflow-issue type mapping for a workflow in a workflow scheme's draft.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_draft_workflow_mapping(
        &self,
        id: i64,
        workflow_name: impl Into<String>,
    ) -> DeleteDraftWorkflowMappingRequest<'a> {
        DeleteDraftWorkflowMappingRequest::new(self.client, id, workflow_name)
    }
}

/// Create a draft workflow scheme from an active workflow scheme, by copying the active workflow scheme. Note that an active workflow scheme can only have one draft workflow scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct CreateWorkflowSchemeDraftFromParentRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
}

impl<'a> CreateWorkflowSchemeDraftFromParentRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/workflowscheme/{}/createdraft", self.id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<WorkflowScheme> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateWorkflowSchemeDraftFromParentRequest, WorkflowScheme);

/// Returns the draft workflow scheme for an active workflow scheme. Draft workflow schemes allow changes to be made to the active workflow schemes: When an active workflow scheme is updated, a draft copy is created. The draft is modified, then the changes in the draft are copied back to the active workflow scheme. See [Configuring workflow schemes](https://confluence.atlassian.com/x/tohKLg) for more information.
/// Note that:
///
///  *  Only active workflow schemes can have draft workflow schemes.
///  *  An active workflow scheme can only have one draft workflow scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetWorkflowSchemeDraftRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
}

impl<'a> GetWorkflowSchemeDraftRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/workflowscheme/{}/draft", self.id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<WorkflowScheme> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetWorkflowSchemeDraftRequest, WorkflowScheme);

/// Updates a draft workflow scheme. If a draft workflow scheme does not exist for the active workflow scheme, then a draft is created. Note that an active workflow scheme can only have one draft workflow scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct UpdateWorkflowSchemeDraftRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    body: WorkflowScheme,
}

impl<'a> UpdateWorkflowSchemeDraftRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64, body: WorkflowScheme) -> Self {
        Self { client, id, body }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/workflowscheme/{}/draft", self.id),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<WorkflowScheme> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateWorkflowSchemeDraftRequest, WorkflowScheme);

/// Deletes a draft workflow scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeleteWorkflowSchemeDraftRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
}

impl<'a> DeleteWorkflowSchemeDraftRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/workflowscheme/{}/draft", self.id),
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

await_request!(DeleteWorkflowSchemeDraftRequest, ());

/// Returns the default workflow for a workflow scheme's draft. The default workflow is the workflow that is assigned any issue types that have not been mapped to any other workflow. The default workflow has *All Unassigned Issue Types* listed in its issue types for the workflow scheme in Jira.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetDraftDefaultWorkflowRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
}

impl<'a> GetDraftDefaultWorkflowRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/workflowscheme/{}/draft/default", self.id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DefaultWorkflow> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetDraftDefaultWorkflowRequest, DefaultWorkflow);

/// Sets the default workflow for a workflow scheme's draft.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct UpdateDraftDefaultWorkflowRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    default_workflow: DefaultWorkflow,
}

impl<'a> UpdateDraftDefaultWorkflowRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64, default_workflow: DefaultWorkflow) -> Self {
        Self { client, id, default_workflow }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/workflowscheme/{}/draft/default", self.id),
        );

        let body = match serde_json::to_value(&self.default_workflow)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<WorkflowScheme> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateDraftDefaultWorkflowRequest, WorkflowScheme);

/// Resets the default workflow for a workflow scheme's draft. That is, the default workflow is set to Jira's system workflow (the *jira* workflow).
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeleteDraftDefaultWorkflowRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
}

impl<'a> DeleteDraftDefaultWorkflowRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/workflowscheme/{}/draft/default", self.id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<WorkflowScheme> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(DeleteDraftDefaultWorkflowRequest, WorkflowScheme);

/// Returns the issue type-workflow mapping for an issue type in a workflow scheme's draft.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetWorkflowSchemeDraftIssueTypeRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    issue_type: String,
}

impl<'a> GetWorkflowSchemeDraftIssueTypeRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64, issue_type: impl Into<String>) -> Self {
        Self { client, id, issue_type: issue_type.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/api/3/workflowscheme/{}/draft/issuetype/{}",
                self.id,
                crate::core::encode_path_segment(&self.issue_type)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<IssueTypeWorkflowMapping> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetWorkflowSchemeDraftIssueTypeRequest, IssueTypeWorkflowMapping);

/// Sets the workflow for an issue type in a workflow scheme's draft.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct SetWorkflowSchemeDraftIssueTypeRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    issue_type: String,
    body: IssueTypeWorkflowMapping,
}

impl<'a> SetWorkflowSchemeDraftIssueTypeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        id: i64,
        issue_type: impl Into<String>,
        body: IssueTypeWorkflowMapping,
    ) -> Self {
        Self { client, id, issue_type: issue_type.into(), body }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/api/3/workflowscheme/{}/draft/issuetype/{}",
                self.id,
                crate::core::encode_path_segment(&self.issue_type)
            ),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<WorkflowScheme> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SetWorkflowSchemeDraftIssueTypeRequest, WorkflowScheme);

/// Deletes the issue type-workflow mapping for an issue type in a workflow scheme's draft.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeleteWorkflowSchemeDraftIssueTypeRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    issue_type: String,
}

impl<'a> DeleteWorkflowSchemeDraftIssueTypeRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64, issue_type: impl Into<String>) -> Self {
        Self { client, id, issue_type: issue_type.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!(
                "/rest/api/3/workflowscheme/{}/draft/issuetype/{}",
                self.id,
                crate::core::encode_path_segment(&self.issue_type)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<WorkflowScheme> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(DeleteWorkflowSchemeDraftIssueTypeRequest, WorkflowScheme);

/// Publishes a draft workflow scheme.
///
/// Where the draft workflow includes new workflow statuses for an issue type, mappings are provided to update issues with the original workflow status to the new workflow status.
///
/// This operation is [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `location` link in the response to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain updates.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct PublishDraftWorkflowSchemeRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    validate_only: Option<bool>,
    publish_draft_workflow_scheme: PublishDraftWorkflowScheme,
}

impl<'a> PublishDraftWorkflowSchemeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        id: i64,
        publish_draft_workflow_scheme: PublishDraftWorkflowScheme,
    ) -> Self {
        Self { client, id, publish_draft_workflow_scheme, validate_only: None }
    }

    /// Whether the request only performs a validation.
    #[must_use]
    pub fn validate_only(mut self, value: bool) -> Self {
        self.validate_only = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/workflowscheme/{}/draft/publish", self.id),
        );

        if let Some(value) = &self.validate_only {
            config.query.push(("validateOnly".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        let body = match serde_json::to_value(&self.publish_draft_workflow_scheme)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Option<TaskProgressObject>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(PublishDraftWorkflowSchemeRequest, Option<TaskProgressObject>);

/// Returns the workflow-issue type mappings for a workflow scheme's draft.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetDraftWorkflowRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    workflow_name: Option<String>,
}

impl<'a> GetDraftWorkflowRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id, workflow_name: None }
    }

    /// The name of a workflow in the scheme. Limits the results to the workflow-issue type mapping for the specified workflow.
    #[must_use]
    pub fn workflow_name(mut self, value: impl Into<String>) -> Self {
        self.workflow_name = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/workflowscheme/{}/draft/workflow", self.id),
        );

        if let Some(value) = &self.workflow_name {
            config.query.push(("workflowName".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<IssueTypesWorkflowMapping> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetDraftWorkflowRequest, IssueTypesWorkflowMapping);

/// Sets the issue types for a workflow in a workflow scheme's draft. The workflow can also be set as the default workflow for the draft workflow scheme. Unmapped issues types are mapped to the default workflow.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct UpdateDraftWorkflowMappingRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    workflow_name: String,
    issue_types_workflow_mapping: IssueTypesWorkflowMapping,
}

impl<'a> UpdateDraftWorkflowMappingRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        id: i64,
        workflow_name: impl Into<String>,
        issue_types_workflow_mapping: IssueTypesWorkflowMapping,
    ) -> Self {
        Self { client, id, workflow_name: workflow_name.into(), issue_types_workflow_mapping }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/workflowscheme/{}/draft/workflow", self.id),
        );

        config.query.push(("workflowName".to_owned(), crate::core::QueryValue::Scalar(self.workflow_name.clone())));

        let body = match serde_json::to_value(&self.issue_types_workflow_mapping)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<WorkflowScheme> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateDraftWorkflowMappingRequest, WorkflowScheme);

/// Deletes the workflow-issue type mapping for a workflow in a workflow scheme's draft.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeleteDraftWorkflowMappingRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    workflow_name: String,
}

impl<'a> DeleteDraftWorkflowMappingRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64, workflow_name: impl Into<String>) -> Self {
        Self { client, id, workflow_name: workflow_name.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/workflowscheme/{}/draft/workflow", self.id),
        );

        config.query.push(("workflowName".to_owned(), crate::core::QueryValue::Scalar(self.workflow_name.clone())));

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

await_request!(DeleteDraftWorkflowMappingRequest, ());
