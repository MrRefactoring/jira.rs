// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The Policies operations.
pub struct PoliciesService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> PoliciesService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** Returns a paginated summary of all known policies, including their names, descriptions, and which projects each policy is assigned to.
    ///
    /// Omit cursor for the first page and pass the returned `nextPageCursor` for subsequent pages. The legacy `startAt` and `total` fields are null because an offset and total are not available in cursor mode.
    pub fn list_policies(&self) -> ListPoliciesRequest<'a> {
        ListPoliciesRequest::new(self.client)
    }

    /// **Experimental.** Returns the policies applied to a project.
    pub fn get_policy_state(&self, project_id_or_key: impl Into<String>) -> GetPolicyStateRequest<'a> {
        GetPolicyStateRequest::new(self.client, project_id_or_key)
    }

    /// **Experimental.** Sets the complete set of policies on a project (full replacement).
    ///
    /// A project may have at most one policy assigned. Jira Admin only.
    pub fn set_project_policies(
        &self,
        project_id_or_key: impl Into<String>,
        set_project_policies_request: SetProjectPoliciesRequest,
    ) -> PoliciesSetProjectPoliciesRequest<'a> {
        PoliciesSetProjectPoliciesRequest::new(self.client, project_id_or_key, set_project_policies_request)
    }

    /// **Experimental.** Returns the configuration of the queried rule type IDs for a given project.
    ///
    /// Use this to check whether specific rules are active on a project, and if so, how they are configured.
    ///
    /// Only rules that are actually active on the project are returned. Rules that are not active are omitted from the response.
    pub fn get_project_rules(&self, project_id_or_key: impl Into<String>) -> GetProjectRulesRequest<'a> {
        GetProjectRulesRequest::new(self.client, project_id_or_key)
    }

    /// **Experimental.** Validates whether a set of policies can be applied to a project without actually applying them.
    ///
    /// Runs the compliance checks for each specified policy against the project's current configuration. This can be called before applying policies to preview potential issues. Jira Admin only.
    pub fn validate_policy_application(
        &self,
        project_id_or_key: impl Into<String>,
        validate_policy_request: ValidatePolicyRequest,
    ) -> ValidatePolicyApplicationRequest<'a> {
        ValidatePolicyApplicationRequest::new(self.client, project_id_or_key, validate_policy_request)
    }

    /// **Experimental.** Adds a policy to a set of projects. Handles partial results: each project is processed independently, and failures on individual projects do not prevent the operation from proceeding on the remaining projects.
    ///
    /// Jira Admin only. Returns 200 with the successful and failed project results if at least one project succeeds, or 409 if none do.
    pub fn add_policy_to_projects(
        &self,
        policy_id: impl Into<String>,
        bulk_project_policy_request: BulkProjectPolicyRequest,
    ) -> AddPolicyToProjectsRequest<'a> {
        AddPolicyToProjectsRequest::new(self.client, policy_id, bulk_project_policy_request)
    }

    /// **Experimental.** Removes a policy from a set of projects. Handles partial results: each project is processed independently, and failures on individual projects do not prevent the operation from proceeding on the remaining projects.
    ///
    /// Jira Admin only. Returns 200 with the successful and failed project results if at least one project succeeds, or 409 if none do.
    pub fn remove_policy_from_projects(
        &self,
        policy_id: impl Into<String>,
        bulk_project_policy_request: BulkProjectPolicyRequest,
    ) -> RemovePolicyFromProjectsRequest<'a> {
        RemovePolicyFromProjectsRequest::new(self.client, policy_id, bulk_project_policy_request)
    }
}

/// **Experimental.** Returns a paginated summary of all known policies, including their names, descriptions, and which projects each policy is assigned to.
///
/// Omit cursor for the first page and pass the returned `nextPageCursor` for subsequent pages. The legacy `startAt` and `total` fields are null because an offset and total are not available in cursor mode.
#[derive(Clone)]
pub struct ListPoliciesRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    cursor: Option<String>,
}

impl<'a> ListPoliciesRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, start_at: None, max_results: None, cursor: None }
    }

    /// legacy 0-based offset (default 0); only 0 is accepted in cursor mode
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// the maximum number of items to return per page (default 50; cursor max 50)
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// opaque cursor returned by the previous page, absent for the first page
    #[must_use]
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/policies".to_owned());

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.cursor {
            config.query.push(("cursor".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<PolicySummary>> {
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
    pub async fn send(self) -> crate::core::Result<PolicySummaryResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(ListPoliciesRequest, PolicySummaryResponse);

/// **Experimental.** Returns the policies applied to a project.
#[derive(Clone)]
pub struct GetPolicyStateRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
}

impl<'a> GetPolicyStateRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/policies/project/{}", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<StatePolicyDocument>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetPolicyStateRequest, Vec<StatePolicyDocument>);

/// **Experimental.** Sets the complete set of policies on a project (full replacement).
///
/// A project may have at most one policy assigned. Jira Admin only.
#[derive(Clone)]
pub struct PoliciesSetProjectPoliciesRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
    set_project_policies_request: SetProjectPoliciesRequest,
}

impl<'a> PoliciesSetProjectPoliciesRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        project_id_or_key: impl Into<String>,
        set_project_policies_request: SetProjectPoliciesRequest,
    ) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into(), set_project_policies_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/api/3/policies/project/{}/policies",
                crate::core::encode_path_segment(&self.project_id_or_key)
            ),
        );

        let body = match serde_json::to_value(&self.set_project_policies_request)? {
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

await_request!(PoliciesSetProjectPoliciesRequest, ());

/// **Experimental.** Returns the configuration of the queried rule type IDs for a given project.
///
/// Use this to check whether specific rules are active on a project, and if so, how they are configured.
///
/// Only rules that are actually active on the project are returned. Rules that are not active are omitted from the response.
#[derive(Clone)]
pub struct GetProjectRulesRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
    rule_type_ids: Option<Vec<String>>,
}

impl<'a> GetProjectRulesRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into(), rule_type_ids: None }
    }

    /// the set of rule type IDs to query
    #[must_use]
    pub fn rule_type_ids(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.rule_type_ids = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/policies/project/{}/rules", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        if let Some(value) = &self.rule_type_ids {
            config.query.push(("ruleTypeIds".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<StatePolicyRule>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetProjectRulesRequest, Vec<StatePolicyRule>);

/// **Experimental.** Validates whether a set of policies can be applied to a project without actually applying them.
///
/// Runs the compliance checks for each specified policy against the project's current configuration. This can be called before applying policies to preview potential issues. Jira Admin only.
#[derive(Clone)]
pub struct ValidatePolicyApplicationRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
    validate_policy_request: ValidatePolicyRequest,
}

impl<'a> ValidatePolicyApplicationRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        project_id_or_key: impl Into<String>,
        validate_policy_request: ValidatePolicyRequest,
    ) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into(), validate_policy_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!(
                "/rest/api/3/policies/project/{}/validate",
                crate::core::encode_path_segment(&self.project_id_or_key)
            ),
        );

        let body = match serde_json::to_value(&self.validate_policy_request)? {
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

await_request!(ValidatePolicyApplicationRequest, ());

/// **Experimental.** Adds a policy to a set of projects. Handles partial results: each project is processed independently, and failures on individual projects do not prevent the operation from proceeding on the remaining projects.
///
/// Jira Admin only. Returns 200 with the successful and failed project results if at least one project succeeds, or 409 if none do.
#[derive(Clone)]
pub struct AddPolicyToProjectsRequest<'a> {
    client: &'a crate::core::Client,
    policy_id: String,
    bulk_project_policy_request: BulkProjectPolicyRequest,
}

impl<'a> AddPolicyToProjectsRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        policy_id: impl Into<String>,
        bulk_project_policy_request: BulkProjectPolicyRequest,
    ) -> Self {
        Self { client, policy_id: policy_id.into(), bulk_project_policy_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/policies/{}/apply", crate::core::encode_path_segment(&self.policy_id)),
        );

        let body = match serde_json::to_value(&self.bulk_project_policy_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<BulkPolicyOperationResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(AddPolicyToProjectsRequest, BulkPolicyOperationResponse);

/// **Experimental.** Removes a policy from a set of projects. Handles partial results: each project is processed independently, and failures on individual projects do not prevent the operation from proceeding on the remaining projects.
///
/// Jira Admin only. Returns 200 with the successful and failed project results if at least one project succeeds, or 409 if none do.
#[derive(Clone)]
pub struct RemovePolicyFromProjectsRequest<'a> {
    client: &'a crate::core::Client,
    policy_id: String,
    bulk_project_policy_request: BulkProjectPolicyRequest,
}

impl<'a> RemovePolicyFromProjectsRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        policy_id: impl Into<String>,
        bulk_project_policy_request: BulkProjectPolicyRequest,
    ) -> Self {
        Self { client, policy_id: policy_id.into(), bulk_project_policy_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/policies/{}/remove", crate::core::encode_path_segment(&self.policy_id)),
        );

        let body = match serde_json::to_value(&self.bulk_project_policy_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<BulkPolicyOperationResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(RemovePolicyFromProjectsRequest, BulkPolicyOperationResponse);
