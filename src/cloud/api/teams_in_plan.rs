// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The TeamsInPlan operations.
pub struct TeamsInPlanService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> TeamsInPlanService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of plan-only and Atlassian teams in a plan.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_teams(&self, plan_id: i64) -> GetTeamsRequest<'a> {
        GetTeamsRequest::new(self.client, plan_id)
    }

    /// **Experimental.** Adds an existing Atlassian team to a plan and configures their plannning settings.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn add_atlassian_team(
        &self,
        plan_id: i64,
        add_atlassian_team_request: AddAtlassianTeamRequest,
    ) -> TeamsInPlanAddAtlassianTeamRequest<'a> {
        TeamsInPlanAddAtlassianTeamRequest::new(self.client, plan_id, add_atlassian_team_request)
    }

    /// **Experimental.** Returns planning settings for an Atlassian team in a plan.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_atlassian_team(
        &self,
        plan_id: i64,
        atlassian_team_id: impl Into<String>,
    ) -> GetAtlassianTeamRequest<'a> {
        GetAtlassianTeamRequest::new(self.client, plan_id, atlassian_team_id)
    }

    /// **Experimental.** Updates any of the following planning settings of an Atlassian team in a plan using [JSON Patch](https://datatracker.ietf.org/doc/html/rfc6902).
    ///
    ///  *  planningStyle
    ///  *  issueSourceId
    ///  *  sprintLength
    ///  *  capacity
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    ///
    /// *Note that "add" operations do not respect array indexes in target locations. Call the "Get Atlassian team in plan" endpoint to find out the order of array elements.*
    pub fn update_atlassian_team(
        &self,
        plan_id: i64,
        atlassian_team_id: impl Into<String>,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> UpdateAtlassianTeamRequest<'a> {
        UpdateAtlassianTeamRequest::new(self.client, plan_id, atlassian_team_id, body)
    }

    /// **Experimental.** Removes an Atlassian team from a plan and deletes their planning settings.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn remove_atlassian_team(
        &self,
        plan_id: i64,
        atlassian_team_id: impl Into<String>,
    ) -> RemoveAtlassianTeamRequest<'a> {
        RemoveAtlassianTeamRequest::new(self.client, plan_id, atlassian_team_id)
    }

    /// **Experimental.** Creates a plan-only team and configures their planning settings.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_plan_only_team(
        &self,
        plan_id: i64,
        create_plan_only_team_request: CreatePlanOnlyTeamRequest,
    ) -> TeamsInPlanCreatePlanOnlyTeamRequest<'a> {
        TeamsInPlanCreatePlanOnlyTeamRequest::new(self.client, plan_id, create_plan_only_team_request)
    }

    /// **Experimental.** Returns planning settings for a plan-only team.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_plan_only_team(&self, plan_id: i64, plan_only_team_id: i64) -> GetPlanOnlyTeamRequest<'a> {
        GetPlanOnlyTeamRequest::new(self.client, plan_id, plan_only_team_id)
    }

    /// **Experimental.** Updates any of the following planning settings of a plan-only team using [JSON Patch](https://datatracker.ietf.org/doc/html/rfc6902).
    ///
    ///  *  name
    ///  *  planningStyle
    ///  *  issueSourceId
    ///  *  sprintLength
    ///  *  capacity
    ///  *  memberAccountIds
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    ///
    /// *Note that "add" operations do not respect array indexes in target locations. Call the "Get plan-only team" endpoint to find out the order of array elements.*
    pub fn update_plan_only_team(
        &self,
        plan_id: i64,
        plan_only_team_id: i64,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> UpdatePlanOnlyTeamRequest<'a> {
        UpdatePlanOnlyTeamRequest::new(self.client, plan_id, plan_only_team_id, body)
    }

    /// **Experimental.** Deletes a plan-only team and their planning settings.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_plan_only_team(&self, plan_id: i64, plan_only_team_id: i64) -> DeletePlanOnlyTeamRequest<'a> {
        DeletePlanOnlyTeamRequest::new(self.client, plan_id, plan_only_team_id)
    }
}

/// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of plan-only and Atlassian teams in a plan.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetTeamsRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    cursor: Option<String>,
    max_results: Option<i64>,
}

impl<'a> GetTeamsRequest<'a> {
    fn new(client: &'a crate::core::Client, plan_id: i64) -> Self {
        Self { client, plan_id, cursor: None, max_results: None }
    }

    /// The cursor to start from. If not provided, the first page will be returned.
    #[must_use]
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());

        self
    }

    /// The maximum number of plan teams to return per page. The maximum value is 50. The default value is 50.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/plans/plan/{}/team", self.plan_id),
        );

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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<GetTeamResponseForPage>> {
        let first = self.cursor.clone();

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.cursor = position.clone();
            let page = request.send().await?;
            let items = page.values.unwrap_or_default();
            Ok(crate::core::PageStep::cursor(items, &position, page.cursor.map(Some), page.last.unwrap_or(false)))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<PageWithCursorGetTeamResponseForPage> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetTeamsRequest, PageWithCursorGetTeamResponseForPage);

/// **Experimental.** Adds an existing Atlassian team to a plan and configures their plannning settings.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct TeamsInPlanAddAtlassianTeamRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    add_atlassian_team_request: AddAtlassianTeamRequest,
}

impl<'a> TeamsInPlanAddAtlassianTeamRequest<'a> {
    fn new(client: &'a crate::core::Client, plan_id: i64, add_atlassian_team_request: AddAtlassianTeamRequest) -> Self {
        Self { client, plan_id, add_atlassian_team_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/plans/plan/{}/team/atlassian", self.plan_id),
        );

        let body = match serde_json::to_value(&self.add_atlassian_team_request)? {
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

await_request!(TeamsInPlanAddAtlassianTeamRequest, ());

/// **Experimental.** Returns planning settings for an Atlassian team in a plan.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetAtlassianTeamRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    atlassian_team_id: String,
}

impl<'a> GetAtlassianTeamRequest<'a> {
    fn new(client: &'a crate::core::Client, plan_id: i64, atlassian_team_id: impl Into<String>) -> Self {
        Self { client, plan_id, atlassian_team_id: atlassian_team_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/api/3/plans/plan/{}/team/atlassian/{}",
                self.plan_id,
                crate::core::encode_path_segment(&self.atlassian_team_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<GetAtlassianTeamResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAtlassianTeamRequest, GetAtlassianTeamResponse);

/// **Experimental.** Updates any of the following planning settings of an Atlassian team in a plan using [JSON Patch](https://datatracker.ietf.org/doc/html/rfc6902).
///
///  *  planningStyle
///  *  issueSourceId
///  *  sprintLength
///  *  capacity
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
///
/// *Note that "add" operations do not respect array indexes in target locations. Call the "Get Atlassian team in plan" endpoint to find out the order of array elements.*
#[derive(Clone)]
pub struct UpdateAtlassianTeamRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    atlassian_team_id: String,
    body: std::collections::HashMap<String, serde_json::Value>,
}

impl<'a> UpdateAtlassianTeamRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        plan_id: i64,
        atlassian_team_id: impl Into<String>,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> Self {
        Self { client, plan_id, atlassian_team_id: atlassian_team_id.into(), body }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/api/3/plans/plan/{}/team/atlassian/{}",
                self.plan_id,
                crate::core::encode_path_segment(&self.atlassian_team_id)
            ),
        );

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

await_request!(UpdateAtlassianTeamRequest, ());

/// **Experimental.** Removes an Atlassian team from a plan and deletes their planning settings.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct RemoveAtlassianTeamRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    atlassian_team_id: String,
}

impl<'a> RemoveAtlassianTeamRequest<'a> {
    fn new(client: &'a crate::core::Client, plan_id: i64, atlassian_team_id: impl Into<String>) -> Self {
        Self { client, plan_id, atlassian_team_id: atlassian_team_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!(
                "/rest/api/3/plans/plan/{}/team/atlassian/{}",
                self.plan_id,
                crate::core::encode_path_segment(&self.atlassian_team_id)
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

await_request!(RemoveAtlassianTeamRequest, ());

/// **Experimental.** Creates a plan-only team and configures their planning settings.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct TeamsInPlanCreatePlanOnlyTeamRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    create_plan_only_team_request: CreatePlanOnlyTeamRequest,
}

impl<'a> TeamsInPlanCreatePlanOnlyTeamRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        plan_id: i64,
        create_plan_only_team_request: CreatePlanOnlyTeamRequest,
    ) -> Self {
        Self { client, plan_id, create_plan_only_team_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/plans/plan/{}/team/planonly", self.plan_id),
        );

        let body = match serde_json::to_value(&self.create_plan_only_team_request)? {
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

await_request!(TeamsInPlanCreatePlanOnlyTeamRequest, f64);

/// **Experimental.** Returns planning settings for a plan-only team.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetPlanOnlyTeamRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    plan_only_team_id: i64,
}

impl<'a> GetPlanOnlyTeamRequest<'a> {
    fn new(client: &'a crate::core::Client, plan_id: i64, plan_only_team_id: i64) -> Self {
        Self { client, plan_id, plan_only_team_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/plans/plan/{}/team/planonly/{}", self.plan_id, self.plan_only_team_id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<GetPlanOnlyTeamResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetPlanOnlyTeamRequest, GetPlanOnlyTeamResponse);

/// **Experimental.** Updates any of the following planning settings of a plan-only team using [JSON Patch](https://datatracker.ietf.org/doc/html/rfc6902).
///
///  *  name
///  *  planningStyle
///  *  issueSourceId
///  *  sprintLength
///  *  capacity
///  *  memberAccountIds
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
///
/// *Note that "add" operations do not respect array indexes in target locations. Call the "Get plan-only team" endpoint to find out the order of array elements.*
#[derive(Clone)]
pub struct UpdatePlanOnlyTeamRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    plan_only_team_id: i64,
    body: std::collections::HashMap<String, serde_json::Value>,
}

impl<'a> UpdatePlanOnlyTeamRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        plan_id: i64,
        plan_only_team_id: i64,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> Self {
        Self { client, plan_id, plan_only_team_id, body }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/plans/plan/{}/team/planonly/{}", self.plan_id, self.plan_only_team_id),
        );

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

await_request!(UpdatePlanOnlyTeamRequest, ());

/// **Experimental.** Deletes a plan-only team and their planning settings.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeletePlanOnlyTeamRequest<'a> {
    client: &'a crate::core::Client,
    plan_id: i64,
    plan_only_team_id: i64,
}

impl<'a> DeletePlanOnlyTeamRequest<'a> {
    fn new(client: &'a crate::core::Client, plan_id: i64, plan_only_team_id: i64) -> Self {
        Self { client, plan_id, plan_only_team_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/plans/plan/{}/team/planonly/{}", self.plan_id, self.plan_only_team_id),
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

await_request!(DeletePlanOnlyTeamRequest, ());
