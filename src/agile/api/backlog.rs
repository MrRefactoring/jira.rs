// @generated. Do not edit: change the generator or the specification.

/// The Backlog operations.
pub struct BacklogService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> BacklogService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Move issues to the backlog.
    /// This operation is equivalent to remove future and active sprints from a given set of issues. At most 50 issues may be moved at once.
    pub fn move_issues_to_backlog(
        &self,
        issues: impl IntoIterator<Item = impl Into<String>>,
    ) -> MoveIssuesToBacklogRequest<'a> {
        MoveIssuesToBacklogRequest::new(self.client, issues)
    }

    /// Move issues to the backlog of a particular board (if they are already on that board).
    /// This operation is equivalent to remove future and active sprints from a given set of issues if the board has sprints If the board does not have sprints this will put the issues back into the backlog from the board. At most 50 issues may be moved at once.
    pub fn move_issues_to_backlog_for_board(
        &self,
        board_id: i64,
        issues: impl IntoIterator<Item = impl Into<String>>,
    ) -> MoveIssuesToBacklogForBoardRequest<'a> {
        MoveIssuesToBacklogForBoardRequest::new(self.client, board_id, issues)
    }
}

/// Move issues to the backlog.
/// This operation is equivalent to remove future and active sprints from a given set of issues. At most 50 issues may be moved at once.
#[derive(Clone)]
pub struct MoveIssuesToBacklogRequest<'a> {
    client: &'a crate::core::Client,
    issues: Vec<String>,
}

impl<'a> MoveIssuesToBacklogRequest<'a> {
    fn new(client: &'a crate::core::Client, issues: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { client, issues: issues.into_iter().map(Into::into).collect() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/agile/1.0/backlog/issue".to_owned());

        let mut body = serde_json::Map::new();

        body.insert("issues".to_owned(), serde_json::to_value(&self.issues)?);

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

await_request!(MoveIssuesToBacklogRequest, ());

/// Move issues to the backlog of a particular board (if they are already on that board).
/// This operation is equivalent to remove future and active sprints from a given set of issues if the board has sprints If the board does not have sprints this will put the issues back into the backlog from the board. At most 50 issues may be moved at once.
#[derive(Clone)]
pub struct MoveIssuesToBacklogForBoardRequest<'a> {
    client: &'a crate::core::Client,
    board_id: i64,
    issues: Vec<String>,
    rank_after_issue: Option<String>,
    rank_before_issue: Option<String>,
    rank_custom_field_id: Option<i64>,
}

impl<'a> MoveIssuesToBacklogForBoardRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        board_id: i64,
        issues: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            client,
            board_id,
            issues: issues.into_iter().map(Into::into).collect(),
            rank_after_issue: None,
            rank_before_issue: None,
            rank_custom_field_id: None,
        }
    }

    #[must_use]
    pub fn rank_after_issue(mut self, value: impl Into<String>) -> Self {
        self.rank_after_issue = Some(value.into());

        self
    }

    #[must_use]
    pub fn rank_before_issue(mut self, value: impl Into<String>) -> Self {
        self.rank_before_issue = Some(value.into());

        self
    }

    #[must_use]
    pub fn rank_custom_field_id(mut self, value: i64) -> Self {
        self.rank_custom_field_id = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/agile/1.0/backlog/{}/issue", self.board_id),
        );

        let mut body = serde_json::Map::new();

        body.insert("issues".to_owned(), serde_json::to_value(&self.issues)?);

        if let Some(value) = &self.rank_after_issue {
            body.insert("rankAfterIssue".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.rank_before_issue {
            body.insert("rankBeforeIssue".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.rank_custom_field_id {
            body.insert("rankCustomFieldId".to_owned(), serde_json::to_value(value)?);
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

await_request!(MoveIssuesToBacklogForBoardRequest, ());
