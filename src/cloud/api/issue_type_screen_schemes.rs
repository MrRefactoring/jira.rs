// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

crate::open_enum! {
    /// [Order](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#ordering) the results by a field:
    ///
    ///  *  `name` Sorts by issue type screen scheme name.
    ///  *  `id` Sorts by issue type screen scheme ID.
    pub enum GetIssueTypeScreenSchemesRequestOrderBy {
        Name => "name",
        NameDescending => "-name",
        NameAscending => "+name",
        Id => "id",
        IdDescending => "-id",
        IdAscending => "+id",
    }
}

crate::open_enum! {
    pub enum GetIssueTypeScreenSchemesRequestExpandValue {
        Projects => "projects",
    }
}

/// The IssueTypeScreenSchemes operations.
pub struct IssueTypeScreenSchemesService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> IssueTypeScreenSchemesService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue type screen schemes.
    ///
    /// Only issue type screen schemes used in classic projects are returned.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_issue_type_screen_schemes(&self) -> GetIssueTypeScreenSchemesRequest<'a> {
        GetIssueTypeScreenSchemesRequest::new(self.client)
    }

    /// Creates an issue type screen scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_issue_type_screen_scheme(
        &self,
        issue_type_screen_scheme_details: IssueTypeScreenSchemeDetails,
    ) -> CreateIssueTypeScreenSchemeRequest<'a> {
        CreateIssueTypeScreenSchemeRequest::new(self.client, issue_type_screen_scheme_details)
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue type screen scheme items.
    ///
    /// Only issue type screen schemes used in classic projects are returned.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_issue_type_screen_scheme_mappings(&self) -> GetIssueTypeScreenSchemeMappingsRequest<'a> {
        GetIssueTypeScreenSchemeMappingsRequest::new(self.client)
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue type screen schemes and, for each issue type screen scheme, a list of the projects that use it.
    ///
    /// Only issue type screen schemes used in classic projects are returned.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_issue_type_screen_scheme_project_associations(
        &self,
        project_id: impl IntoIterator<Item = i64>,
    ) -> GetIssueTypeScreenSchemeProjectAssociationsRequest<'a> {
        GetIssueTypeScreenSchemeProjectAssociationsRequest::new(self.client, project_id)
    }

    /// Assigns an issue type screen scheme to a project.
    ///
    /// Issue type screen schemes can only be assigned to classic projects.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn assign_issue_type_screen_scheme_to_project(
        &self,
        issue_type_screen_scheme_project_association: IssueTypeScreenSchemeProjectAssociation,
    ) -> AssignIssueTypeScreenSchemeToProjectRequest<'a> {
        AssignIssueTypeScreenSchemeToProjectRequest::new(self.client, issue_type_screen_scheme_project_association)
    }

    /// Updates an issue type screen scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_issue_type_screen_scheme(
        &self,
        issue_type_screen_scheme_id: impl Into<String>,
        issue_type_screen_scheme_update_details: IssueTypeScreenSchemeUpdateDetails,
    ) -> UpdateIssueTypeScreenSchemeRequest<'a> {
        UpdateIssueTypeScreenSchemeRequest::new(
            self.client,
            issue_type_screen_scheme_id,
            issue_type_screen_scheme_update_details,
        )
    }

    /// Deletes an issue type screen scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_issue_type_screen_scheme(
        &self,
        issue_type_screen_scheme_id: impl Into<String>,
    ) -> DeleteIssueTypeScreenSchemeRequest<'a> {
        DeleteIssueTypeScreenSchemeRequest::new(self.client, issue_type_screen_scheme_id)
    }

    /// Appends issue type to screen scheme mappings to an issue type screen scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn append_mappings_for_issue_type_screen_scheme(
        &self,
        issue_type_screen_scheme_id: impl Into<String>,
        issue_type_screen_scheme_mapping_details: IssueTypeScreenSchemeMappingDetails,
    ) -> AppendMappingsForIssueTypeScreenSchemeRequest<'a> {
        AppendMappingsForIssueTypeScreenSchemeRequest::new(
            self.client,
            issue_type_screen_scheme_id,
            issue_type_screen_scheme_mapping_details,
        )
    }

    /// Updates the default screen scheme of an issue type screen scheme. The default screen scheme is used for all unmapped issue types.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_default_screen_scheme(
        &self,
        issue_type_screen_scheme_id: impl Into<String>,
        update_default_screen_scheme: UpdateDefaultScreenScheme,
    ) -> UpdateDefaultScreenSchemeRequest<'a> {
        UpdateDefaultScreenSchemeRequest::new(self.client, issue_type_screen_scheme_id, update_default_screen_scheme)
    }

    /// Removes issue type to screen scheme mappings from an issue type screen scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn remove_mappings_from_issue_type_screen_scheme(
        &self,
        issue_type_screen_scheme_id: impl Into<String>,
        issue_type_ids: IssueTypeIds,
    ) -> RemoveMappingsFromIssueTypeScreenSchemeRequest<'a> {
        RemoveMappingsFromIssueTypeScreenSchemeRequest::new(self.client, issue_type_screen_scheme_id, issue_type_ids)
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of projects associated with an issue type screen scheme.
    ///
    /// Only company-managed projects associated with an issue type screen scheme are returned.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_projects_for_issue_type_screen_scheme(
        &self,
        issue_type_screen_scheme_id: i64,
    ) -> GetProjectsForIssueTypeScreenSchemeRequest<'a> {
        GetProjectsForIssueTypeScreenSchemeRequest::new(self.client, issue_type_screen_scheme_id)
    }
}

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue type screen schemes.
///
/// Only issue type screen schemes used in classic projects are returned.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetIssueTypeScreenSchemesRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    id: Option<Vec<i64>>,
    query_string: Option<String>,
    order_by: Option<GetIssueTypeScreenSchemesRequestOrderBy>,
    expand: Option<Vec<GetIssueTypeScreenSchemesRequestExpandValue>>,
}

impl<'a> GetIssueTypeScreenSchemesRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, start_at: None, max_results: None, id: None, query_string: None, order_by: None, expand: None }
    }

    /// The index of the first item to return in a page of results (page offset).
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// The maximum number of items to return per page.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The list of issue type screen scheme IDs. To include multiple IDs, provide an ampersand-separated list. For example, `id=10000&id=10001`.
    #[must_use]
    pub fn id(mut self, value: impl IntoIterator<Item = i64>) -> Self {
        self.id = Some(value.into_iter().collect());

        self
    }

    /// String used to perform a case-insensitive partial match with issue type screen scheme name.
    #[must_use]
    pub fn query_string(mut self, value: impl Into<String>) -> Self {
        self.query_string = Some(value.into());

        self
    }

    /// [Order](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#ordering) the results by a field:
    ///
    ///  *  `name` Sorts by issue type screen scheme name.
    ///  *  `id` Sorts by issue type screen scheme ID.
    #[must_use]
    pub fn order_by(mut self, value: impl Into<GetIssueTypeScreenSchemesRequestOrderBy>) -> Self {
        self.order_by = Some(value.into());

        self
    }

    /// Use [expand](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#expansion) to include additional information in the response. This parameter accepts `projects` that, for each issue type screen schemes, returns information about the projects the issue type screen scheme is assigned to.
    #[must_use]
    pub fn expand(
        mut self,
        value: impl IntoIterator<Item = impl Into<GetIssueTypeScreenSchemesRequestExpandValue>>,
    ) -> Self {
        self.expand = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/issuetypescreenscheme".to_owned());

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.id {
            config.query.push(("id".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.query_string {
            config.query.push(("queryString".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.order_by {
            config.query.push(("orderBy".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.expand {
            config.query.push((
                "expand".to_owned(),
                crate::core::QueryValue::Scalar(value.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")),
            ));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<IssueTypeScreenScheme>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<IssueTypeScreenScheme>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetIssueTypeScreenSchemesRequest, Page<IssueTypeScreenScheme>);

/// Creates an issue type screen scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct CreateIssueTypeScreenSchemeRequest<'a> {
    client: &'a crate::core::Client,
    issue_type_screen_scheme_details: IssueTypeScreenSchemeDetails,
}

impl<'a> CreateIssueTypeScreenSchemeRequest<'a> {
    fn new(client: &'a crate::core::Client, issue_type_screen_scheme_details: IssueTypeScreenSchemeDetails) -> Self {
        Self { client, issue_type_screen_scheme_details }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/3/issuetypescreenscheme".to_owned());

        let body = match serde_json::to_value(&self.issue_type_screen_scheme_details)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<IssueTypeScreenSchemeId> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateIssueTypeScreenSchemeRequest, IssueTypeScreenSchemeId);

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue type screen scheme items.
///
/// Only issue type screen schemes used in classic projects are returned.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetIssueTypeScreenSchemeMappingsRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    issue_type_screen_scheme_id: Option<Vec<i64>>,
}

impl<'a> GetIssueTypeScreenSchemeMappingsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, start_at: None, max_results: None, issue_type_screen_scheme_id: None }
    }

    /// The index of the first item to return in a page of results (page offset).
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// The maximum number of items to return per page.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The list of issue type screen scheme IDs. To include multiple issue type screen schemes, separate IDs with ampersand: `issueTypeScreenSchemeId=10000&issueTypeScreenSchemeId=10001`.
    #[must_use]
    pub fn issue_type_screen_scheme_id(mut self, value: impl IntoIterator<Item = i64>) -> Self {
        self.issue_type_screen_scheme_id = Some(value.into_iter().collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/api/3/issuetypescreenscheme/mapping".to_owned(),
        );

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.issue_type_screen_scheme_id {
            config
                .query
                .push(("issueTypeScreenSchemeId".to_owned(), crate::core::QueryValue::from_serializable(value)?));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<IssueTypeScreenSchemeItem>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<IssueTypeScreenSchemeItem>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetIssueTypeScreenSchemeMappingsRequest, Page<IssueTypeScreenSchemeItem>);

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue type screen schemes and, for each issue type screen scheme, a list of the projects that use it.
///
/// Only issue type screen schemes used in classic projects are returned.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetIssueTypeScreenSchemeProjectAssociationsRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    project_id: Vec<i64>,
}

impl<'a> GetIssueTypeScreenSchemeProjectAssociationsRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id: impl IntoIterator<Item = i64>) -> Self {
        Self { client, project_id: project_id.into_iter().collect(), start_at: None, max_results: None }
    }

    /// The index of the first item to return in a page of results (page offset).
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// The maximum number of items to return per page.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/api/3/issuetypescreenscheme/project".to_owned(),
        );

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        config.query.push(("projectId".to_owned(), crate::core::QueryValue::from_serializable(&self.project_id)?));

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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<IssueTypeScreenSchemesProjects>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<IssueTypeScreenSchemesProjects>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetIssueTypeScreenSchemeProjectAssociationsRequest, Page<IssueTypeScreenSchemesProjects>);

/// Assigns an issue type screen scheme to a project.
///
/// Issue type screen schemes can only be assigned to classic projects.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct AssignIssueTypeScreenSchemeToProjectRequest<'a> {
    client: &'a crate::core::Client,
    issue_type_screen_scheme_project_association: IssueTypeScreenSchemeProjectAssociation,
}

impl<'a> AssignIssueTypeScreenSchemeToProjectRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        issue_type_screen_scheme_project_association: IssueTypeScreenSchemeProjectAssociation,
    ) -> Self {
        Self { client, issue_type_screen_scheme_project_association }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            "/rest/api/3/issuetypescreenscheme/project".to_owned(),
        );

        let body = match serde_json::to_value(&self.issue_type_screen_scheme_project_association)? {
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

await_request!(AssignIssueTypeScreenSchemeToProjectRequest, ());

/// Updates an issue type screen scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct UpdateIssueTypeScreenSchemeRequest<'a> {
    client: &'a crate::core::Client,
    issue_type_screen_scheme_id: String,
    issue_type_screen_scheme_update_details: IssueTypeScreenSchemeUpdateDetails,
}

impl<'a> UpdateIssueTypeScreenSchemeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        issue_type_screen_scheme_id: impl Into<String>,
        issue_type_screen_scheme_update_details: IssueTypeScreenSchemeUpdateDetails,
    ) -> Self {
        Self {
            client,
            issue_type_screen_scheme_id: issue_type_screen_scheme_id.into(),
            issue_type_screen_scheme_update_details,
        }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/api/3/issuetypescreenscheme/{}",
                crate::core::encode_path_segment(&self.issue_type_screen_scheme_id)
            ),
        );

        let body = match serde_json::to_value(&self.issue_type_screen_scheme_update_details)? {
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

await_request!(UpdateIssueTypeScreenSchemeRequest, ());

/// Deletes an issue type screen scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeleteIssueTypeScreenSchemeRequest<'a> {
    client: &'a crate::core::Client,
    issue_type_screen_scheme_id: String,
}

impl<'a> DeleteIssueTypeScreenSchemeRequest<'a> {
    fn new(client: &'a crate::core::Client, issue_type_screen_scheme_id: impl Into<String>) -> Self {
        Self { client, issue_type_screen_scheme_id: issue_type_screen_scheme_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!(
                "/rest/api/3/issuetypescreenscheme/{}",
                crate::core::encode_path_segment(&self.issue_type_screen_scheme_id)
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

await_request!(DeleteIssueTypeScreenSchemeRequest, ());

/// Appends issue type to screen scheme mappings to an issue type screen scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct AppendMappingsForIssueTypeScreenSchemeRequest<'a> {
    client: &'a crate::core::Client,
    issue_type_screen_scheme_id: String,
    issue_type_screen_scheme_mapping_details: IssueTypeScreenSchemeMappingDetails,
}

impl<'a> AppendMappingsForIssueTypeScreenSchemeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        issue_type_screen_scheme_id: impl Into<String>,
        issue_type_screen_scheme_mapping_details: IssueTypeScreenSchemeMappingDetails,
    ) -> Self {
        Self {
            client,
            issue_type_screen_scheme_id: issue_type_screen_scheme_id.into(),
            issue_type_screen_scheme_mapping_details,
        }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/api/3/issuetypescreenscheme/{}/mapping",
                crate::core::encode_path_segment(&self.issue_type_screen_scheme_id)
            ),
        );

        let body = match serde_json::to_value(&self.issue_type_screen_scheme_mapping_details)? {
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

await_request!(AppendMappingsForIssueTypeScreenSchemeRequest, ());

/// Updates the default screen scheme of an issue type screen scheme. The default screen scheme is used for all unmapped issue types.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct UpdateDefaultScreenSchemeRequest<'a> {
    client: &'a crate::core::Client,
    issue_type_screen_scheme_id: String,
    update_default_screen_scheme: UpdateDefaultScreenScheme,
}

impl<'a> UpdateDefaultScreenSchemeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        issue_type_screen_scheme_id: impl Into<String>,
        update_default_screen_scheme: UpdateDefaultScreenScheme,
    ) -> Self {
        Self { client, issue_type_screen_scheme_id: issue_type_screen_scheme_id.into(), update_default_screen_scheme }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/api/3/issuetypescreenscheme/{}/mapping/default",
                crate::core::encode_path_segment(&self.issue_type_screen_scheme_id)
            ),
        );

        let body = match serde_json::to_value(&self.update_default_screen_scheme)? {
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

await_request!(UpdateDefaultScreenSchemeRequest, ());

/// Removes issue type to screen scheme mappings from an issue type screen scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct RemoveMappingsFromIssueTypeScreenSchemeRequest<'a> {
    client: &'a crate::core::Client,
    issue_type_screen_scheme_id: String,
    issue_type_ids: IssueTypeIds,
}

impl<'a> RemoveMappingsFromIssueTypeScreenSchemeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        issue_type_screen_scheme_id: impl Into<String>,
        issue_type_ids: IssueTypeIds,
    ) -> Self {
        Self { client, issue_type_screen_scheme_id: issue_type_screen_scheme_id.into(), issue_type_ids }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!(
                "/rest/api/3/issuetypescreenscheme/{}/mapping/remove",
                crate::core::encode_path_segment(&self.issue_type_screen_scheme_id)
            ),
        );

        let body = match serde_json::to_value(&self.issue_type_ids)? {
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

await_request!(RemoveMappingsFromIssueTypeScreenSchemeRequest, ());

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of projects associated with an issue type screen scheme.
///
/// Only company-managed projects associated with an issue type screen scheme are returned.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetProjectsForIssueTypeScreenSchemeRequest<'a> {
    client: &'a crate::core::Client,
    issue_type_screen_scheme_id: i64,
    start_at: Option<i64>,
    max_results: Option<i64>,
    query: Option<String>,
}

impl<'a> GetProjectsForIssueTypeScreenSchemeRequest<'a> {
    fn new(client: &'a crate::core::Client, issue_type_screen_scheme_id: i64) -> Self {
        Self { client, issue_type_screen_scheme_id, start_at: None, max_results: None, query: None }
    }

    /// The index of the first item to return in a page of results (page offset).
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// The maximum number of items to return per page.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    #[must_use]
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/issuetypescreenscheme/{}/project", self.issue_type_screen_scheme_id),
        );

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.query {
            config.query.push(("query".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<ProjectDetails>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<ProjectDetails>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetProjectsForIssueTypeScreenSchemeRequest, Page<ProjectDetails>);
