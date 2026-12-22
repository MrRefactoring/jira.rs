// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The Sprint operations.
pub struct SprintService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> SprintService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Creates a future sprint. Sprint name and origin board id are required. Start date, end date, and goal are optional.
    ///
    /// Note that the sprint name is trimmed. Also, when starting sprints from the UI, the "endDate" set through this call is ignored and instead the last sprint's duration is used to fill the form.
    pub fn create_sprint(&self, name: impl Into<String>) -> CreateSprintRequest<'a> {
        CreateSprintRequest::new(self.client, name)
    }

    /// Returns the sprint for a given sprint ID. The sprint will only be returned if the user can view the board that the sprint was created on, or view at least one of the issues in the sprint.
    pub fn get_sprint(&self, sprint_id: i64) -> GetSprintRequest<'a> {
        GetSprintRequest::new(self.client, sprint_id)
    }

    /// Performs a partial update of a sprint. A partial update means that fields not present in the request JSON will not be updated.
    ///
    /// Notes:
    ///
    ///  *  For closed sprints, only the name and goal can be updated; changes to other fields will be ignored.
    ///  *  A sprint can be started by updating the state to 'active'. This requires the sprint to be in the 'future' state and have a startDate and endDate set.
    ///  *  A sprint can be completed by updating the state to 'closed'. This action requires the sprint to be in the 'active' state. This sets the completeDate to the time of the request.
    ///  *  Other changes to state are not allowed.
    ///  *  The completeDate field cannot be updated manually.
    pub fn partially_update_sprint(&self, sprint_id: i64) -> PartiallyUpdateSprintRequest<'a> {
        PartiallyUpdateSprintRequest::new(self.client, sprint_id)
    }

    /// Performs a full update of a sprint. A full update means that the result will be exactly the same as the request body. Any fields not present in the request JSON will be set to null.
    ///
    /// Notes:
    ///
    ///  *  For closed sprints, only the name and goal can be updated; changes to other fields will be ignored.
    ///  *  A sprint can be started by updating the state to 'active'. This requires the sprint to be in the 'future' state and have a startDate and endDate set.
    ///  *  A sprint can be completed by updating the state to 'closed'. This action requires the sprint to be in the 'active' state. This sets the completeDate to the time of the request.
    ///  *  Other changes to state are not allowed.
    ///  *  The completeDate field cannot be updated manually.
    pub fn update_sprint(
        &self,
        sprint_id: i64,
        name: impl Into<String>,
        state: impl Into<String>,
    ) -> UpdateSprintRequest<'a> {
        UpdateSprintRequest::new(self.client, sprint_id, name, state)
    }

    /// Deletes a sprint. Once a sprint is deleted, all open issues in the sprint will be moved to the backlog.
    pub fn delete_sprint(&self, sprint_id: i64) -> DeleteSprintRequest<'a> {
        DeleteSprintRequest::new(self.client, sprint_id)
    }

    /// Moves issues to a sprint, for a given sprint ID. Issues can only be moved to open or active sprints. The maximum number of issues that can be moved in one operation is 50.
    pub fn move_issues_to_sprint_and_rank(
        &self,
        sprint_id: i64,
        issue_rank_request: IssueRankRequest,
    ) -> MoveIssuesToSprintAndRankRequest<'a> {
        MoveIssuesToSprintAndRankRequest::new(self.client, sprint_id, issue_rank_request)
    }

    /// Returns all issues in a sprint, for a given sprint ID. Result pagination is token based, using `nextPageToken` and `maxResults`. This only includes issues that the user has permission to view. Issues returned from this resource include Software project fields, like sprint, closedSprints, flagged, and epic. By default, the returned issues are ordered by rank.
    pub fn get_issues_for_sprint(&self, sprint_id: i64) -> GetIssuesForSprintRequest<'a> {
        GetIssuesForSprintRequest::new(self.client, sprint_id)
    }

    /// Returns the keys of all properties for the sprint identified by the id. The user who retrieves the property keys is required to have permissions to view the sprint.
    pub fn get_properties_keys(&self, sprint_id: impl Into<String>) -> GetPropertiesKeysRequest<'a> {
        GetPropertiesKeysRequest::new(self.client, sprint_id)
    }

    /// Returns the value of the property with a given key from the sprint identified by the provided id. The user who retrieves the property is required to have permissions to view the sprint.
    pub fn get_property(
        &self,
        sprint_id: impl Into<String>,
        property_key: impl Into<String>,
    ) -> GetPropertyRequest<'a> {
        GetPropertyRequest::new(self.client, sprint_id, property_key)
    }

    /// Sets the value of the specified sprint's property.
    ///
    /// You can use this resource to store a custom data against the sprint identified by the id. The user who stores the data is required to have permissions to modify the sprint.
    pub fn set_property(
        &self,
        sprint_id: impl Into<String>,
        property_key: impl Into<String>,
        property_value: std::collections::HashMap<String, serde_json::Value>,
    ) -> SetPropertyRequest<'a> {
        SetPropertyRequest::new(self.client, sprint_id, property_key, property_value)
    }

    /// Removes the property from the sprint identified by the id. Ths user removing the property is required to have permissions to modify the sprint.
    pub fn delete_property(
        &self,
        sprint_id: impl Into<String>,
        property_key: impl Into<String>,
    ) -> DeletePropertyRequest<'a> {
        DeletePropertyRequest::new(self.client, sprint_id, property_key)
    }

    /// Swap the position of the sprint with the second sprint.
    pub fn swap_sprint(&self, sprint_id: i64) -> SwapSprintRequest<'a> {
        SwapSprintRequest::new(self.client, sprint_id)
    }
}

/// Creates a future sprint. Sprint name and origin board id are required. Start date, end date, and goal are optional.
///
/// Note that the sprint name is trimmed. Also, when starting sprints from the UI, the "endDate" set through this call is ignored and instead the last sprint's duration is used to fill the form.
#[derive(Clone)]
pub struct CreateSprintRequest<'a> {
    client: &'a crate::core::Client,
    end_date: Option<String>,
    goal: Option<String>,
    name: String,
    origin_board_id: Option<i64>,
    start_date: Option<String>,
}

impl<'a> CreateSprintRequest<'a> {
    fn new(client: &'a crate::core::Client, name: impl Into<String>) -> Self {
        Self { client, name: name.into(), end_date: None, goal: None, origin_board_id: None, start_date: None }
    }

    #[must_use]
    pub fn end_date(mut self, value: impl Into<String>) -> Self {
        self.end_date = Some(value.into());

        self
    }

    #[must_use]
    pub fn goal(mut self, value: impl Into<String>) -> Self {
        self.goal = Some(value.into());

        self
    }

    #[must_use]
    pub fn origin_board_id(mut self, value: i64) -> Self {
        self.origin_board_id = Some(value);

        self
    }

    #[must_use]
    pub fn start_date(mut self, value: impl Into<String>) -> Self {
        self.start_date = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/agile/1.0/sprint".to_owned());

        let mut body = serde_json::Map::new();

        if let Some(value) = &self.end_date {
            body.insert("endDate".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.goal {
            body.insert("goal".to_owned(), serde_json::to_value(value)?);
        }

        body.insert("name".to_owned(), serde_json::to_value(&self.name)?);

        if let Some(value) = &self.origin_board_id {
            body.insert("originBoardId".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.start_date {
            body.insert("startDate".to_owned(), serde_json::to_value(value)?);
        }

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Sprint> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateSprintRequest, Sprint);

/// Returns the sprint for a given sprint ID. The sprint will only be returned if the user can view the board that the sprint was created on, or view at least one of the issues in the sprint.
#[derive(Clone)]
pub struct GetSprintRequest<'a> {
    client: &'a crate::core::Client,
    sprint_id: i64,
}

impl<'a> GetSprintRequest<'a> {
    fn new(client: &'a crate::core::Client, sprint_id: i64) -> Self {
        Self { client, sprint_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/agile/1.0/sprint/{}", self.sprint_id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Sprint> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetSprintRequest, Sprint);

/// Performs a partial update of a sprint. A partial update means that fields not present in the request JSON will not be updated.
///
/// Notes:
///
///  *  For closed sprints, only the name and goal can be updated; changes to other fields will be ignored.
///  *  A sprint can be started by updating the state to 'active'. This requires the sprint to be in the 'future' state and have a startDate and endDate set.
///  *  A sprint can be completed by updating the state to 'closed'. This action requires the sprint to be in the 'active' state. This sets the completeDate to the time of the request.
///  *  Other changes to state are not allowed.
///  *  The completeDate field cannot be updated manually.
#[derive(Clone)]
pub struct PartiallyUpdateSprintRequest<'a> {
    client: &'a crate::core::Client,
    sprint_id: i64,
    complete_date: Option<String>,
    created_date: Option<String>,
    end_date: Option<String>,
    goal: Option<String>,
    id: Option<i64>,
    name: Option<String>,
    origin_board_id: Option<i64>,
    start_date: Option<String>,
    state: Option<String>,
}

impl<'a> PartiallyUpdateSprintRequest<'a> {
    fn new(client: &'a crate::core::Client, sprint_id: i64) -> Self {
        Self {
            client,
            sprint_id,
            complete_date: None,
            created_date: None,
            end_date: None,
            goal: None,
            id: None,
            name: None,
            origin_board_id: None,
            start_date: None,
            state: None,
        }
    }

    #[must_use]
    pub fn complete_date(mut self, value: impl Into<String>) -> Self {
        self.complete_date = Some(value.into());

        self
    }

    #[must_use]
    pub fn created_date(mut self, value: impl Into<String>) -> Self {
        self.created_date = Some(value.into());

        self
    }

    #[must_use]
    pub fn end_date(mut self, value: impl Into<String>) -> Self {
        self.end_date = Some(value.into());

        self
    }

    #[must_use]
    pub fn goal(mut self, value: impl Into<String>) -> Self {
        self.goal = Some(value.into());

        self
    }

    #[must_use]
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);

        self
    }

    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());

        self
    }

    #[must_use]
    pub fn origin_board_id(mut self, value: i64) -> Self {
        self.origin_board_id = Some(value);

        self
    }

    #[must_use]
    pub fn start_date(mut self, value: impl Into<String>) -> Self {
        self.start_date = Some(value.into());

        self
    }

    #[must_use]
    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/agile/1.0/sprint/{}", self.sprint_id),
        );

        let mut body = serde_json::Map::new();

        if let Some(value) = &self.complete_date {
            body.insert("completeDate".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.created_date {
            body.insert("createdDate".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.end_date {
            body.insert("endDate".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.goal {
            body.insert("goal".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.id {
            body.insert("id".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.name {
            body.insert("name".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.origin_board_id {
            body.insert("originBoardId".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.start_date {
            body.insert("startDate".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.state {
            body.insert("state".to_owned(), serde_json::to_value(value)?);
        }

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Sprint> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(PartiallyUpdateSprintRequest, Sprint);

/// Performs a full update of a sprint. A full update means that the result will be exactly the same as the request body. Any fields not present in the request JSON will be set to null.
///
/// Notes:
///
///  *  For closed sprints, only the name and goal can be updated; changes to other fields will be ignored.
///  *  A sprint can be started by updating the state to 'active'. This requires the sprint to be in the 'future' state and have a startDate and endDate set.
///  *  A sprint can be completed by updating the state to 'closed'. This action requires the sprint to be in the 'active' state. This sets the completeDate to the time of the request.
///  *  Other changes to state are not allowed.
///  *  The completeDate field cannot be updated manually.
#[derive(Clone)]
pub struct UpdateSprintRequest<'a> {
    client: &'a crate::core::Client,
    sprint_id: i64,
    complete_date: Option<String>,
    created_date: Option<String>,
    end_date: Option<String>,
    goal: Option<String>,
    id: Option<i64>,
    name: String,
    origin_board_id: Option<i64>,
    start_date: Option<String>,
    state: String,
}

impl<'a> UpdateSprintRequest<'a> {
    fn new(client: &'a crate::core::Client, sprint_id: i64, name: impl Into<String>, state: impl Into<String>) -> Self {
        Self {
            client,
            sprint_id,
            name: name.into(),
            state: state.into(),
            complete_date: None,
            created_date: None,
            end_date: None,
            goal: None,
            id: None,
            origin_board_id: None,
            start_date: None,
        }
    }

    #[must_use]
    pub fn complete_date(mut self, value: impl Into<String>) -> Self {
        self.complete_date = Some(value.into());

        self
    }

    #[must_use]
    pub fn created_date(mut self, value: impl Into<String>) -> Self {
        self.created_date = Some(value.into());

        self
    }

    #[must_use]
    pub fn end_date(mut self, value: impl Into<String>) -> Self {
        self.end_date = Some(value.into());

        self
    }

    #[must_use]
    pub fn goal(mut self, value: impl Into<String>) -> Self {
        self.goal = Some(value.into());

        self
    }

    #[must_use]
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);

        self
    }

    #[must_use]
    pub fn origin_board_id(mut self, value: i64) -> Self {
        self.origin_board_id = Some(value);

        self
    }

    #[must_use]
    pub fn start_date(mut self, value: impl Into<String>) -> Self {
        self.start_date = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/agile/1.0/sprint/{}", self.sprint_id),
        );

        let mut body = serde_json::Map::new();

        if let Some(value) = &self.complete_date {
            body.insert("completeDate".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.created_date {
            body.insert("createdDate".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.end_date {
            body.insert("endDate".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.goal {
            body.insert("goal".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.id {
            body.insert("id".to_owned(), serde_json::to_value(value)?);
        }

        body.insert("name".to_owned(), serde_json::to_value(&self.name)?);

        if let Some(value) = &self.origin_board_id {
            body.insert("originBoardId".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.start_date {
            body.insert("startDate".to_owned(), serde_json::to_value(value)?);
        }

        body.insert("state".to_owned(), serde_json::to_value(&self.state)?);

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Sprint> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateSprintRequest, Sprint);

/// Deletes a sprint. Once a sprint is deleted, all open issues in the sprint will be moved to the backlog.
#[derive(Clone)]
pub struct DeleteSprintRequest<'a> {
    client: &'a crate::core::Client,
    sprint_id: i64,
}

impl<'a> DeleteSprintRequest<'a> {
    fn new(client: &'a crate::core::Client, sprint_id: i64) -> Self {
        Self { client, sprint_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/agile/1.0/sprint/{}", self.sprint_id),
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

await_request!(DeleteSprintRequest, ());

/// Moves issues to a sprint, for a given sprint ID. Issues can only be moved to open or active sprints. The maximum number of issues that can be moved in one operation is 50.
#[derive(Clone)]
pub struct MoveIssuesToSprintAndRankRequest<'a> {
    client: &'a crate::core::Client,
    sprint_id: i64,
    issue_rank_request: IssueRankRequest,
}

impl<'a> MoveIssuesToSprintAndRankRequest<'a> {
    fn new(client: &'a crate::core::Client, sprint_id: i64, issue_rank_request: IssueRankRequest) -> Self {
        Self { client, sprint_id, issue_rank_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/agile/1.0/sprint/{}/issue", self.sprint_id),
        );

        let body = match serde_json::to_value(&self.issue_rank_request)? {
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

await_request!(MoveIssuesToSprintAndRankRequest, ());

/// Returns all issues in a sprint, for a given sprint ID. Result pagination is token based, using `nextPageToken` and `maxResults`. This only includes issues that the user has permission to view. Issues returned from this resource include Software project fields, like sprint, closedSprints, flagged, and epic. By default, the returned issues are ordered by rank.
#[derive(Clone)]
pub struct GetIssuesForSprintRequest<'a> {
    client: &'a crate::core::Client,
    sprint_id: i64,
    next_page_token: Option<String>,
    max_results: Option<i64>,
    reconcile_issues: Option<Vec<i64>>,
    jql: Option<String>,
    validate_query: Option<bool>,
    fields: Option<Vec<String>>,
    expand: Option<Vec<String>>,
}

impl<'a> GetIssuesForSprintRequest<'a> {
    fn new(client: &'a crate::core::Client, sprint_id: i64) -> Self {
        Self {
            client,
            sprint_id,
            next_page_token: None,
            max_results: None,
            reconcile_issues: None,
            jql: None,
            validate_query: None,
            fields: None,
            expand: None,
        }
    }

    /// The token for a page to fetch that is not the first page. The first page has a `nextPageToken` of `null`. Use the `nextPageToken` to fetch the next page of issues.
    ///
    /// Note: The `nextPageToken` field is **not included** in the response for the last page, indicating there is no next page.
    #[must_use]
    pub fn next_page_token(mut self, value: impl Into<String>) -> Self {
        self.next_page_token = Some(value.into());

        self
    }

    /// The maximum number of items to return per page. To manage page size, the API may return fewer items per page where there is a large number of fields or properties returned. It returns max 5000 issues.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// Strong consistency issue IDs to be reconciled with search results. Accepts max 50 IDs. This list of IDs should be consistent with each paginated request across different pages.
    #[must_use]
    pub fn reconcile_issues(mut self, value: impl IntoIterator<Item = i64>) -> Self {
        self.reconcile_issues = Some(value.into_iter().collect());

        self
    }

    /// Filters results using a JQL query. If you define an order in your JQL query, it will override the default order of the returned issues.
    /// Note that `username` and `userkey` can't be used as search terms for this parameter due to privacy reasons. Use `accountId` instead.
    #[must_use]
    pub fn jql(mut self, value: impl Into<String>) -> Self {
        self.jql = Some(value.into());

        self
    }

    /// Specifies whether to validate the JQL query or not. Default: true.
    #[must_use]
    pub fn validate_query(mut self, value: bool) -> Self {
        self.validate_query = Some(value);

        self
    }

    /// The list of fields to return for each issue. By default, all navigable and Software project fields are returned.
    #[must_use]
    pub fn fields(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.fields = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// A comma-separated list of the parameters to expand.
    #[must_use]
    pub fn expand(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.expand = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/software/1.0/sprint/{}/issue", self.sprint_id),
        );

        if let Some(value) = &self.next_page_token {
            config.query.push(("nextPageToken".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.reconcile_issues {
            config.query.push(("reconcileIssues".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.jql {
            config.query.push(("jql".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.validate_query {
            config.query.push(("validateQuery".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.fields {
            config.query.push(("fields".to_owned(), crate::core::QueryValue::Scalar(value.join(","))));
        }

        if let Some(value) = &self.expand {
            config.query.push(("expand".to_owned(), crate::core::QueryValue::Scalar(value.join(","))));
        }

        Ok(config)
    }

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages use the next cursor from the answer. The stream ends
    /// at the last page or when no next cursor remains.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<Issue>> {
        let first = self.next_page_token.clone();

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.next_page_token = position.clone();
            let page = request.send().await?;
            let items = page.issues;
            Ok(crate::core::PageStep::cursor(items, &position, page.next_page_token.map(Some), page.is_last))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<SoftwareIssueResults> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetIssuesForSprintRequest, SoftwareIssueResults);

/// Returns the keys of all properties for the sprint identified by the id. The user who retrieves the property keys is required to have permissions to view the sprint.
#[derive(Clone)]
pub struct GetPropertiesKeysRequest<'a> {
    client: &'a crate::core::Client,
    sprint_id: String,
}

impl<'a> GetPropertiesKeysRequest<'a> {
    fn new(client: &'a crate::core::Client, sprint_id: impl Into<String>) -> Self {
        Self { client, sprint_id: sprint_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/agile/1.0/sprint/{}/properties", crate::core::encode_path_segment(&self.sprint_id)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<PropertyKeys> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetPropertiesKeysRequest, PropertyKeys);

/// Returns the value of the property with a given key from the sprint identified by the provided id. The user who retrieves the property is required to have permissions to view the sprint.
#[derive(Clone)]
pub struct GetPropertyRequest<'a> {
    client: &'a crate::core::Client,
    sprint_id: String,
    property_key: String,
}

impl<'a> GetPropertyRequest<'a> {
    fn new(client: &'a crate::core::Client, sprint_id: impl Into<String>, property_key: impl Into<String>) -> Self {
        Self { client, sprint_id: sprint_id.into(), property_key: property_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/agile/1.0/sprint/{}/properties/{}",
                crate::core::encode_path_segment(&self.sprint_id),
                crate::core::encode_path_segment(&self.property_key)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<EntityProperty> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetPropertyRequest, EntityProperty);

/// Sets the value of the specified sprint's property.
///
/// You can use this resource to store a custom data against the sprint identified by the id. The user who stores the data is required to have permissions to modify the sprint.
#[derive(Clone)]
pub struct SetPropertyRequest<'a> {
    client: &'a crate::core::Client,
    sprint_id: String,
    property_key: String,
    property_value: std::collections::HashMap<String, serde_json::Value>,
}

impl<'a> SetPropertyRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        sprint_id: impl Into<String>,
        property_key: impl Into<String>,
        property_value: std::collections::HashMap<String, serde_json::Value>,
    ) -> Self {
        Self { client, sprint_id: sprint_id.into(), property_key: property_key.into(), property_value }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/agile/1.0/sprint/{}/properties/{}",
                crate::core::encode_path_segment(&self.sprint_id),
                crate::core::encode_path_segment(&self.property_key)
            ),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.property_value)?));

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

await_request!(SetPropertyRequest, ());

/// Removes the property from the sprint identified by the id. Ths user removing the property is required to have permissions to modify the sprint.
#[derive(Clone)]
pub struct DeletePropertyRequest<'a> {
    client: &'a crate::core::Client,
    sprint_id: String,
    property_key: String,
}

impl<'a> DeletePropertyRequest<'a> {
    fn new(client: &'a crate::core::Client, sprint_id: impl Into<String>, property_key: impl Into<String>) -> Self {
        Self { client, sprint_id: sprint_id.into(), property_key: property_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!(
                "/rest/agile/1.0/sprint/{}/properties/{}",
                crate::core::encode_path_segment(&self.sprint_id),
                crate::core::encode_path_segment(&self.property_key)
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

await_request!(DeletePropertyRequest, ());

/// Swap the position of the sprint with the second sprint.
#[derive(Clone)]
pub struct SwapSprintRequest<'a> {
    client: &'a crate::core::Client,
    sprint_id: i64,
    sprint_to_swap_with: Option<i64>,
}

impl<'a> SwapSprintRequest<'a> {
    fn new(client: &'a crate::core::Client, sprint_id: i64) -> Self {
        Self { client, sprint_id, sprint_to_swap_with: None }
    }

    #[must_use]
    pub fn sprint_to_swap_with(mut self, value: i64) -> Self {
        self.sprint_to_swap_with = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/agile/1.0/sprint/{}/swap", self.sprint_id),
        );

        let mut body = serde_json::Map::new();

        if let Some(value) = &self.sprint_to_swap_with {
            body.insert("sprintToSwapWith".to_owned(), serde_json::to_value(value)?);
        }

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

await_request!(SwapSprintRequest, ());
