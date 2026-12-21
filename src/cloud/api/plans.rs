// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The Plans operations.
pub struct PlansService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> PlansService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of plans.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_plans(&self) -> GetPlansRequest<'a> {
        GetPlansRequest::new(self.client)
    }

    /// **Experimental.** Creates a plan.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_plan(&self, create_plan_request: CreatePlanRequest) -> PlansCreatePlanRequest<'a> {
        PlansCreatePlanRequest::new(self.client, create_plan_request)
    }

    /// **Experimental.** Returns a plan.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_plan(&self, plan_id: i64) -> GetPlanRequest<'a> {
        GetPlanRequest::new(self.client, plan_id)
    }

    /// **Experimental.** Updates any of the following details of a plan using [JSON Patch](https://datatracker.ietf.org/doc/html/rfc6902).
    ///
    ///  *  name
    ///  *  leadAccountId
    ///  *  scheduling
    ///
    ///      *  estimation with StoryPoints, Days or Hours as possible values
    ///      *  startDate
    ///
    ///          *  type with DueDate, TargetStartDate, TargetEndDate or DateCustomField as possible values
    ///          *  dateCustomFieldId
    ///      *  endDate
    ///
    ///          *  type with DueDate, TargetStartDate, TargetEndDate or DateCustomField as possible values
    ///          *  dateCustomFieldId
    ///      *  inferredDates with None, SprintDates or ReleaseDates as possible values
    ///      *  dependencies with Sequential or Concurrent as possible values
    ///  *  issueSources
    ///
    ///      *  type with Board, Project or Filter as possible values
    ///      *  value
    ///  *  exclusionRules
    ///
    ///      *  numberOfDaysToShowCompletedIssues
    ///      *  issueIds
    ///      *  workStatusIds
    ///      *  workStatusCategoryIds
    ///      *  issueTypeIds
    ///      *  releaseIds
    ///  *  crossProjectReleases
    ///
    ///      *  name
    ///      *  releaseIds
    ///  *  customFields
    ///
    ///      *  customFieldId
    ///      *  filter
    ///  *  permissions
    ///
    ///      *  type with View or Edit as possible values
    ///      *  holder
    ///
    ///          *  type with Group or AccountId as possible values
    ///          *  value
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    ///
    /// *Note that "add" operations do not respect array indexes in target locations. Call the "Get plan" endpoint to find out the order of array elements.*
    pub fn update_plan(
        &self,
        plan_id: i64,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> UpdatePlanRequest<'a> {
        UpdatePlanRequest::new(self.client, plan_id, body)
    }

    /// **Experimental.** Archives a plan.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn archive_plan(&self, plan_id: i64) -> ArchivePlanRequest<'a> {
        ArchivePlanRequest::new(self.client, plan_id)
    }

    /// **Experimental.** Duplicates a plan.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn duplicate_plan(
        &self,
        plan_id: i64,
        duplicate_plan_request: DuplicatePlanRequest,
    ) -> PlansDuplicatePlanRequest<'a> {
        PlansDuplicatePlanRequest::new(self.client, plan_id, duplicate_plan_request)
    }

    /// **Experimental.** Moves a plan to trash.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn trash_plan(&self, plan_id: i64) -> TrashPlanRequest<'a> {
        TrashPlanRequest::new(self.client, plan_id)
    }
}

/// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of plans.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetPlansRequest<'a> {
    client: &'a crate::core::Client,
    include_trashed: Option<bool>,
    include_archived: Option<bool>,
    cursor: Option<String>,
    max_results: Option<i64>,
}

impl<'a> GetPlansRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, include_trashed: None, include_archived: None, cursor: None, max_results: None }
    }

    /// Whether to include trashed plans in the results.
    #[must_use]
    pub fn include_trashed(mut self, value: bool) -> Self {
        self.include_trashed = Some(value);

        self
    }

    /// Whether to include archived plans in the results.
    #[must_use]
    pub fn include_archived(mut self, value: bool) -> Self {
        self.include_archived = Some(value);

        self
    }

    /// The cursor to start from. If not provided, the first page will be returned.
    #[must_use]
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());

        self
    }

    /// The maximum number of plans to return per page. The maximum value is 50. The default value is 50.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/plans/plan".to_owned());

        if let Some(value) = &self.include_trashed {
            config.query.push(("includeTrashed".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.include_archived {
            config.query.push(("includeArchived".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.cursor {
            config.query.push(("cursor".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages use the next cursor from the answer. The stream ends
    /// at the last page or when no next cursor remains.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<GetPlanResponseForPage>> {
        let first = self.cursor.clone();

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.cursor = position.clone();
            let page = request.send().await?;
            let items = page.values.unwrap_or_default();
            Ok(crate::core::PageStep::cursor(items, &position, page.cursor.map(Some), page.last.unwrap_or(false)))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<PageWithCursorGetPlanResponseForPage> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetPlansRequest, PageWithCursorGetPlanResponseForPage);

/// **Experimental.** Creates a plan.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct PlansCreatePlanRequest<'a> {
    client: &'a crate::core::Client,
    use_group_id: Option<bool>,
    create_plan_request: CreatePlanRequest,
}

impl<'a> PlansCreatePlanRequest<'a> {
    fn new(client: &'a crate::core::Client, create_plan_request: CreatePlanRequest) -> Self {
        Self { client, create_plan_request, use_group_id: None }
    }

    /// Whether to accept group IDs instead of group names. Group names are deprecated.
    #[must_use]
    pub fn use_group_id(mut self, value: bool) -> Self {
        self.use_group_id = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/3/plans/plan".to_owned());

        if let Some(value) = &self.use_group_id {
            config.query.push(("useGroupId".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        let body = match serde_json::to_value(&self.create_plan_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<f64> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(PlansCreatePlanRequest, f64);

/// **Experimental.** Returns a plan.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetPlanRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    use_group_id: Option<bool>,
}

impl<'a> GetPlanRequest<'a> {
    fn new(client: &'a crate::core::Client, plan_id: i64) -> Self {
        Self { client, plan_id, use_group_id: None }
    }

    /// Whether to return group IDs instead of group names. Group names are deprecated.
    #[must_use]
    pub fn use_group_id(mut self, value: bool) -> Self {
        self.use_group_id = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/plans/plan/{}", self.plan_id),
        );

        if let Some(value) = &self.use_group_id {
            config.query.push(("useGroupId".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<GetPlanResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetPlanRequest, GetPlanResponse);

/// **Experimental.** Updates any of the following details of a plan using [JSON Patch](https://datatracker.ietf.org/doc/html/rfc6902).
///
///  *  name
///  *  leadAccountId
///  *  scheduling
///
///      *  estimation with StoryPoints, Days or Hours as possible values
///      *  startDate
///
///          *  type with DueDate, TargetStartDate, TargetEndDate or DateCustomField as possible values
///          *  dateCustomFieldId
///      *  endDate
///
///          *  type with DueDate, TargetStartDate, TargetEndDate or DateCustomField as possible values
///          *  dateCustomFieldId
///      *  inferredDates with None, SprintDates or ReleaseDates as possible values
///      *  dependencies with Sequential or Concurrent as possible values
///  *  issueSources
///
///      *  type with Board, Project or Filter as possible values
///      *  value
///  *  exclusionRules
///
///      *  numberOfDaysToShowCompletedIssues
///      *  issueIds
///      *  workStatusIds
///      *  workStatusCategoryIds
///      *  issueTypeIds
///      *  releaseIds
///  *  crossProjectReleases
///
///      *  name
///      *  releaseIds
///  *  customFields
///
///      *  customFieldId
///      *  filter
///  *  permissions
///
///      *  type with View or Edit as possible values
///      *  holder
///
///          *  type with Group or AccountId as possible values
///          *  value
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
///
/// *Note that "add" operations do not respect array indexes in target locations. Call the "Get plan" endpoint to find out the order of array elements.*
#[derive(Clone)]
pub struct UpdatePlanRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    use_group_id: Option<bool>,
    body: std::collections::HashMap<String, serde_json::Value>,
}

impl<'a> UpdatePlanRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        plan_id: i64,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> Self {
        Self { client, plan_id, body, use_group_id: None }
    }

    /// Whether to accept group IDs instead of group names. Group names are deprecated.
    #[must_use]
    pub fn use_group_id(mut self, value: bool) -> Self {
        self.use_group_id = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/plans/plan/{}", self.plan_id),
        );

        if let Some(value) = &self.use_group_id {
            config.query.push(("useGroupId".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        config.content_type = Some("application/json-patch+json".to_owned());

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

await_request!(UpdatePlanRequest, ());

/// **Experimental.** Archives a plan.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct ArchivePlanRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
}

impl<'a> ArchivePlanRequest<'a> {
    fn new(client: &'a crate::core::Client, plan_id: i64) -> Self {
        Self { client, plan_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/plans/plan/{}/archive", self.plan_id),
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

await_request!(ArchivePlanRequest, ());

/// **Experimental.** Duplicates a plan.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct PlansDuplicatePlanRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    duplicate_plan_request: DuplicatePlanRequest,
}

impl<'a> PlansDuplicatePlanRequest<'a> {
    fn new(client: &'a crate::core::Client, plan_id: i64, duplicate_plan_request: DuplicatePlanRequest) -> Self {
        Self { client, plan_id, duplicate_plan_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/plans/plan/{}/duplicate", self.plan_id),
        );

        let body = match serde_json::to_value(&self.duplicate_plan_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<f64> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(PlansDuplicatePlanRequest, f64);

/// **Experimental.** Moves a plan to trash.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct TrashPlanRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
}

impl<'a> TrashPlanRequest<'a> {
    fn new(client: &'a crate::core::Client, plan_id: i64) -> Self {
        Self { client, plan_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/plans/plan/{}/trash", self.plan_id),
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

await_request!(TrashPlanRequest, ());
