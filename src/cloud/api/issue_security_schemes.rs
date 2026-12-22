// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

crate::open_enum! {
    pub enum GetSecurityLevelMembersRequestExpandValue {
        All => "all",
        Field => "field",
        Group => "group",
        ProjectRole => "projectRole",
        User => "user",
    }
}

/// The IssueSecuritySchemes operations.
pub struct IssueSecuritySchemesService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> IssueSecuritySchemesService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns all [issue security schemes](https://confluence.atlassian.com/x/J4lKLg).
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_issue_security_schemes(&self) -> GetIssueSecuritySchemesRequest<'a> {
        GetIssueSecuritySchemesRequest::new(self.client)
    }

    /// **Experimental.** Creates a security scheme with security scheme levels and levels' members. You can create up to 100 security scheme levels and security scheme levels' members per request.
    ///
    /// For `groupCF` members, use Group Picker (single group) or Group Picker (multiple groups) custom fields. Requests referencing custom field types deprecated for group grants return `400 Bad Request`. See [Group custom field grants](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-permission-schemes/#group-custom-field-grants) for the deprecated field types.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_issue_security_scheme(
        &self,
        create_issue_security_scheme_details: CreateIssueSecuritySchemeDetails,
    ) -> CreateIssueSecuritySchemeRequest<'a> {
        CreateIssueSecuritySchemeRequest::new(self.client, create_issue_security_scheme_details)
    }

    /// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue security levels.
    ///
    /// Only issue security levels in the context of classic projects are returned.
    ///
    /// Filtering using IDs is inclusive: if you specify both security scheme IDs and level IDs, the result will include both specified issue security levels and all issue security levels from the specified schemes.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_security_levels(&self) -> GetSecurityLevelsRequest<'a> {
        GetSecurityLevelsRequest::new(self.client)
    }

    /// **Experimental.** Sets default issue security levels for schemes.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn set_default_levels(
        &self,
        set_default_levels_request: SetDefaultLevelsRequest,
    ) -> IssueSecuritySchemesSetDefaultLevelsRequest<'a> {
        IssueSecuritySchemesSetDefaultLevelsRequest::new(self.client, set_default_levels_request)
    }

    /// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue security level members.
    ///
    /// Only issue security level members in the context of classic projects are returned.
    ///
    /// Filtering using parameters is inclusive: if you specify both security scheme IDs and level IDs, the result will include all issue security level members from the specified schemes and levels.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_security_level_members(&self) -> GetSecurityLevelMembersRequest<'a> {
        GetSecurityLevelMembersRequest::new(self.client)
    }

    /// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) mapping of projects that are using security schemes. You can provide either one or multiple security scheme IDs or project IDs to filter by. If you don't provide any, this will return a list of all mappings. Only issue security schemes in the context of classic projects are supported. **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn search_projects_using_security_schemes(&self) -> SearchProjectsUsingSecuritySchemesRequest<'a> {
        SearchProjectsUsingSecuritySchemesRequest::new(self.client)
    }

    /// **Experimental.** Associates an issue security scheme with a project and remaps security levels of issues to the new levels, if provided.
    ///
    /// This operation is [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `location` link in the response to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain subsequent updates.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn associate_schemes_to_projects(
        &self,
        associate_security_scheme_with_project_details: AssociateSecuritySchemeWithProjectDetails,
    ) -> AssociateSchemesToProjectsRequest<'a> {
        AssociateSchemesToProjectsRequest::new(self.client, associate_security_scheme_with_project_details)
    }

    /// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue security schemes.
    /// If you specify the project ID parameter, the result will contain issue security schemes and related project IDs you filter by. Use [Get projects using issue security schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-security-schemes/#api-rest-api-3-issuesecurityschemes-project-get) to obtain all projects related to scheme.
    ///
    /// Only issue security schemes in the context of classic projects are returned.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn search_security_schemes(&self) -> SearchSecuritySchemesRequest<'a> {
        SearchSecuritySchemesRequest::new(self.client)
    }

    /// Returns an issue security scheme along with its security levels.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    ///  *  *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for a project that uses the requested issue security scheme.
    pub fn get_issue_security_scheme(&self, id: i64) -> GetIssueSecuritySchemeRequest<'a> {
        GetIssueSecuritySchemeRequest::new(self.client, id)
    }

    /// **Experimental.** Updates the issue security scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_issue_security_scheme(
        &self,
        id: impl Into<String>,
        update_issue_security_scheme_request: UpdateIssueSecuritySchemeRequest,
    ) -> IssueSecuritySchemesUpdateIssueSecuritySchemeRequest<'a> {
        IssueSecuritySchemesUpdateIssueSecuritySchemeRequest::new(self.client, id, update_issue_security_scheme_request)
    }

    /// **Experimental.** Deletes an issue security scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_security_scheme(&self, scheme_id: impl Into<String>) -> DeleteSecuritySchemeRequest<'a> {
        DeleteSecuritySchemeRequest::new(self.client, scheme_id)
    }

    /// **Experimental.** Adds levels and levels' members to the issue security scheme. You can add up to 100 levels per request.
    ///
    /// For `groupCF` members, use Group Picker (single group) or Group Picker (multiple groups) custom fields. Requests referencing custom field types deprecated for group grants return `400 Bad Request`. See [Group custom field grants](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-permission-schemes/#group-custom-field-grants) for the deprecated field types.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn add_security_level(
        &self,
        scheme_id: impl Into<String>,
        add_security_scheme_levels_request: AddSecuritySchemeLevelsRequest,
    ) -> AddSecurityLevelRequest<'a> {
        AddSecurityLevelRequest::new(self.client, scheme_id, add_security_scheme_levels_request)
    }

    /// **Experimental.** Updates the issue security level.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_security_level(
        &self,
        scheme_id: impl Into<String>,
        level_id: impl Into<String>,
        update_issue_security_level_details: UpdateIssueSecurityLevelDetails,
    ) -> UpdateSecurityLevelRequest<'a> {
        UpdateSecurityLevelRequest::new(self.client, scheme_id, level_id, update_issue_security_level_details)
    }

    /// **Experimental.** Deletes an issue security level.
    ///
    /// This operation is [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `location` link in the response to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain subsequent updates.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn remove_level(&self, scheme_id: impl Into<String>, level_id: impl Into<String>) -> RemoveLevelRequest<'a> {
        RemoveLevelRequest::new(self.client, scheme_id, level_id)
    }

    /// **Experimental.** Adds members to the issue security level. You can add up to 100 members per request.
    ///
    /// For a `groupCF` member, use a Group Picker (single group) or Group Picker (multiple groups) custom field. Requests referencing a custom field type deprecated for group grants return `400 Bad Request`. See [Group custom field grants](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-permission-schemes/#group-custom-field-grants) for the deprecated field types. This validation does not remove existing members or prevent their retrieval or removal.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn add_security_level_members(
        &self,
        scheme_id: impl Into<String>,
        level_id: impl Into<String>,
        security_scheme_members_request: SecuritySchemeMembersRequest,
    ) -> AddSecurityLevelMembersRequest<'a> {
        AddSecurityLevelMembersRequest::new(self.client, scheme_id, level_id, security_scheme_members_request)
    }

    /// **Experimental.** Removes an issue security level member from an issue security scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn remove_member_from_security_level(
        &self,
        scheme_id: impl Into<String>,
        level_id: impl Into<String>,
        member_id: impl Into<String>,
    ) -> RemoveMemberFromSecurityLevelRequest<'a> {
        RemoveMemberFromSecurityLevelRequest::new(self.client, scheme_id, level_id, member_id)
    }
}

/// Returns all [issue security schemes](https://confluence.atlassian.com/x/J4lKLg).
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetIssueSecuritySchemesRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetIssueSecuritySchemesRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/issuesecurityschemes".to_owned());

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<SecuritySchemes> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetIssueSecuritySchemesRequest, SecuritySchemes);

/// **Experimental.** Creates a security scheme with security scheme levels and levels' members. You can create up to 100 security scheme levels and security scheme levels' members per request.
///
/// For `groupCF` members, use Group Picker (single group) or Group Picker (multiple groups) custom fields. Requests referencing custom field types deprecated for group grants return `400 Bad Request`. See [Group custom field grants](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-permission-schemes/#group-custom-field-grants) for the deprecated field types.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct CreateIssueSecuritySchemeRequest<'a> {
    client: &'a crate::core::Client,
    create_issue_security_scheme_details: CreateIssueSecuritySchemeDetails,
}

impl<'a> CreateIssueSecuritySchemeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        create_issue_security_scheme_details: CreateIssueSecuritySchemeDetails,
    ) -> Self {
        Self { client, create_issue_security_scheme_details }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/3/issuesecurityschemes".to_owned());

        let body = match serde_json::to_value(&self.create_issue_security_scheme_details)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<SecuritySchemeId> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateIssueSecuritySchemeRequest, SecuritySchemeId);

/// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue security levels.
///
/// Only issue security levels in the context of classic projects are returned.
///
/// Filtering using IDs is inclusive: if you specify both security scheme IDs and level IDs, the result will include both specified issue security levels and all issue security levels from the specified schemes.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetSecurityLevelsRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    id: Option<Vec<String>>,
    scheme_id: Option<Vec<String>>,
    only_default: Option<bool>,
}

impl<'a> GetSecurityLevelsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, start_at: None, max_results: None, id: None, scheme_id: None, only_default: None }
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

    /// The list of issue security scheme level IDs. To include multiple issue security levels, separate IDs with an ampersand: `id=10000&id=10001`.
    #[must_use]
    pub fn id(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.id = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The list of issue security scheme IDs. To include multiple issue security schemes, separate IDs with an ampersand: `schemeId=10000&schemeId=10001`.
    #[must_use]
    pub fn scheme_id(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.scheme_id = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// When set to true, returns multiple default levels for each security scheme containing a default. If you provide scheme and level IDs not associated with the default, returns an empty page. The default value is false.
    #[must_use]
    pub fn only_default(mut self, value: bool) -> Self {
        self.only_default = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/api/3/issuesecurityschemes/level".to_owned(),
        );

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.id {
            config.query.push(("id".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        if let Some(value) = &self.scheme_id {
            config.query.push(("schemeId".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        if let Some(value) = &self.only_default {
            config.query.push(("onlyDefault".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<SecurityLevel>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<SecurityLevel>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetSecurityLevelsRequest, Page<SecurityLevel>);

/// **Experimental.** Sets default issue security levels for schemes.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct IssueSecuritySchemesSetDefaultLevelsRequest<'a> {
    client: &'a crate::core::Client,
    set_default_levels_request: SetDefaultLevelsRequest,
}

impl<'a> IssueSecuritySchemesSetDefaultLevelsRequest<'a> {
    fn new(client: &'a crate::core::Client, set_default_levels_request: SetDefaultLevelsRequest) -> Self {
        Self { client, set_default_levels_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            "/rest/api/3/issuesecurityschemes/level/default".to_owned(),
        );

        let body = match serde_json::to_value(&self.set_default_levels_request)? {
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

await_request!(IssueSecuritySchemesSetDefaultLevelsRequest, ());

/// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue security level members.
///
/// Only issue security level members in the context of classic projects are returned.
///
/// Filtering using parameters is inclusive: if you specify both security scheme IDs and level IDs, the result will include all issue security level members from the specified schemes and levels.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetSecurityLevelMembersRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    id: Option<Vec<String>>,
    scheme_id: Option<Vec<String>>,
    level_id: Option<Vec<String>>,
    expand: Option<Vec<GetSecurityLevelMembersRequestExpandValue>>,
}

impl<'a> GetSecurityLevelMembersRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, start_at: None, max_results: None, id: None, scheme_id: None, level_id: None, expand: None }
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

    /// The list of issue security level member IDs. To include multiple issue security level members separate IDs with an ampersand: `id=10000&id=10001`.
    #[must_use]
    pub fn id(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.id = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The list of issue security scheme IDs. To include multiple issue security schemes separate IDs with an ampersand: `schemeId=10000&schemeId=10001`.
    #[must_use]
    pub fn scheme_id(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.scheme_id = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The list of issue security level IDs. To include multiple issue security levels separate IDs with an ampersand: `levelId=10000&levelId=10001`.
    #[must_use]
    pub fn level_id(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.level_id = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// Use expand to include additional information in the response. This parameter accepts a comma-separated list. Expand options include:
    ///
    ///  *  `all` Returns all expandable information
    ///  *  `field` Returns information about the custom field granted the permission
    ///  *  `group` Returns information about the group that is granted the permission
    ///  *  `projectRole` Returns information about the project role granted the permission
    ///  *  `user` Returns information about the user who is granted the permission
    #[must_use]
    pub fn expand(
        mut self,
        value: impl IntoIterator<Item = impl Into<GetSecurityLevelMembersRequestExpandValue>>,
    ) -> Self {
        self.expand = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/api/3/issuesecurityschemes/level/member".to_owned(),
        );

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.id {
            config.query.push(("id".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        if let Some(value) = &self.scheme_id {
            config.query.push(("schemeId".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        if let Some(value) = &self.level_id {
            config.query.push(("levelId".to_owned(), crate::core::QueryValue::List(value.clone())));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<SecurityLevelMember>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<SecurityLevelMember>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetSecurityLevelMembersRequest, Page<SecurityLevelMember>);

/// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) mapping of projects that are using security schemes. You can provide either one or multiple security scheme IDs or project IDs to filter by. If you don't provide any, this will return a list of all mappings. Only issue security schemes in the context of classic projects are supported. **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct SearchProjectsUsingSecuritySchemesRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    issue_security_scheme_id: Option<Vec<String>>,
    project_id: Option<Vec<String>>,
}

impl<'a> SearchProjectsUsingSecuritySchemesRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, start_at: None, max_results: None, issue_security_scheme_id: None, project_id: None }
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

    /// The list of security scheme IDs to be filtered out.
    #[must_use]
    pub fn issue_security_scheme_id(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.issue_security_scheme_id = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The list of project IDs to be filtered out.
    #[must_use]
    pub fn project_id(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.project_id = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/api/3/issuesecurityschemes/project".to_owned(),
        );

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.issue_security_scheme_id {
            config.query.push(("issueSecuritySchemeId".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        if let Some(value) = &self.project_id {
            config.query.push(("projectId".to_owned(), crate::core::QueryValue::List(value.clone())));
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
    pub fn stream(
        self,
    ) -> futures_util::stream::BoxStream<'a, crate::core::Result<IssueSecuritySchemeToProjectMapping>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<IssueSecuritySchemeToProjectMapping>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SearchProjectsUsingSecuritySchemesRequest, Page<IssueSecuritySchemeToProjectMapping>);

/// **Experimental.** Associates an issue security scheme with a project and remaps security levels of issues to the new levels, if provided.
///
/// This operation is [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `location` link in the response to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain subsequent updates.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct AssociateSchemesToProjectsRequest<'a> {
    client: &'a crate::core::Client,
    associate_security_scheme_with_project_details: AssociateSecuritySchemeWithProjectDetails,
}

impl<'a> AssociateSchemesToProjectsRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        associate_security_scheme_with_project_details: AssociateSecuritySchemeWithProjectDetails,
    ) -> Self {
        Self { client, associate_security_scheme_with_project_details }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            "/rest/api/3/issuesecurityschemes/project".to_owned(),
        );

        let body = match serde_json::to_value(&self.associate_security_scheme_with_project_details)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<TaskProgressObject> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(AssociateSchemesToProjectsRequest, TaskProgressObject);

/// **Experimental.** Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of issue security schemes.
/// If you specify the project ID parameter, the result will contain issue security schemes and related project IDs you filter by. Use [Get projects using issue security schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-security-schemes/#api-rest-api-3-issuesecurityschemes-project-get) to obtain all projects related to scheme.
///
/// Only issue security schemes in the context of classic projects are returned.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct SearchSecuritySchemesRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    id: Option<Vec<String>>,
    project_id: Option<Vec<String>>,
}

impl<'a> SearchSecuritySchemesRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, start_at: None, max_results: None, id: None, project_id: None }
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

    /// The list of issue security scheme IDs. To include multiple issue security scheme IDs, separate IDs with an ampersand: `id=10000&id=10001`.
    #[must_use]
    pub fn id(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.id = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The list of project IDs. To include multiple project IDs, separate IDs with an ampersand: `projectId=10000&projectId=10001`.
    #[must_use]
    pub fn project_id(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.project_id = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/api/3/issuesecurityschemes/search".to_owned(),
        );

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.id {
            config.query.push(("id".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        if let Some(value) = &self.project_id {
            config.query.push(("projectId".to_owned(), crate::core::QueryValue::List(value.clone())));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<SecuritySchemeWithProjects>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<SecuritySchemeWithProjects>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SearchSecuritySchemesRequest, Page<SecuritySchemeWithProjects>);

/// Returns an issue security scheme along with its security levels.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
///  *  *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for a project that uses the requested issue security scheme.
#[derive(Clone)]
pub struct GetIssueSecuritySchemeRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
}

impl<'a> GetIssueSecuritySchemeRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/issuesecurityschemes/{}", self.id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<SecurityScheme> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetIssueSecuritySchemeRequest, SecurityScheme);

/// **Experimental.** Updates the issue security scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct IssueSecuritySchemesUpdateIssueSecuritySchemeRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
    update_issue_security_scheme_request: UpdateIssueSecuritySchemeRequest,
}

impl<'a> IssueSecuritySchemesUpdateIssueSecuritySchemeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        id: impl Into<String>,
        update_issue_security_scheme_request: UpdateIssueSecuritySchemeRequest,
    ) -> Self {
        Self { client, id: id.into(), update_issue_security_scheme_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/issuesecurityschemes/{}", crate::core::encode_path_segment(&self.id)),
        );

        let body = match serde_json::to_value(&self.update_issue_security_scheme_request)? {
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

await_request!(IssueSecuritySchemesUpdateIssueSecuritySchemeRequest, ());

/// **Experimental.** Deletes an issue security scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeleteSecuritySchemeRequest<'a> {
    client: &'a crate::core::Client,
    scheme_id: String,
}

impl<'a> DeleteSecuritySchemeRequest<'a> {
    fn new(client: &'a crate::core::Client, scheme_id: impl Into<String>) -> Self {
        Self { client, scheme_id: scheme_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/issuesecurityschemes/{}", crate::core::encode_path_segment(&self.scheme_id)),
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

await_request!(DeleteSecuritySchemeRequest, ());

/// **Experimental.** Adds levels and levels' members to the issue security scheme. You can add up to 100 levels per request.
///
/// For `groupCF` members, use Group Picker (single group) or Group Picker (multiple groups) custom fields. Requests referencing custom field types deprecated for group grants return `400 Bad Request`. See [Group custom field grants](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-permission-schemes/#group-custom-field-grants) for the deprecated field types.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct AddSecurityLevelRequest<'a> {
    client: &'a crate::core::Client,
    scheme_id: String,
    add_security_scheme_levels_request: AddSecuritySchemeLevelsRequest,
}

impl<'a> AddSecurityLevelRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        scheme_id: impl Into<String>,
        add_security_scheme_levels_request: AddSecuritySchemeLevelsRequest,
    ) -> Self {
        Self { client, scheme_id: scheme_id.into(), add_security_scheme_levels_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/issuesecurityschemes/{}/level", crate::core::encode_path_segment(&self.scheme_id)),
        );

        let body = match serde_json::to_value(&self.add_security_scheme_levels_request)? {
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

await_request!(AddSecurityLevelRequest, ());

/// **Experimental.** Updates the issue security level.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct UpdateSecurityLevelRequest<'a> {
    client: &'a crate::core::Client,
    scheme_id: String,
    level_id: String,
    update_issue_security_level_details: UpdateIssueSecurityLevelDetails,
}

impl<'a> UpdateSecurityLevelRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        scheme_id: impl Into<String>,
        level_id: impl Into<String>,
        update_issue_security_level_details: UpdateIssueSecurityLevelDetails,
    ) -> Self {
        Self { client, scheme_id: scheme_id.into(), level_id: level_id.into(), update_issue_security_level_details }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/api/3/issuesecurityschemes/{}/level/{}",
                crate::core::encode_path_segment(&self.scheme_id),
                crate::core::encode_path_segment(&self.level_id)
            ),
        );

        let body = match serde_json::to_value(&self.update_issue_security_level_details)? {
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

await_request!(UpdateSecurityLevelRequest, ());

/// **Experimental.** Deletes an issue security level.
///
/// This operation is [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `location` link in the response to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain subsequent updates.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct RemoveLevelRequest<'a> {
    client: &'a crate::core::Client,
    scheme_id: String,
    level_id: String,
    replace_with: Option<String>,
}

impl<'a> RemoveLevelRequest<'a> {
    fn new(client: &'a crate::core::Client, scheme_id: impl Into<String>, level_id: impl Into<String>) -> Self {
        Self { client, scheme_id: scheme_id.into(), level_id: level_id.into(), replace_with: None }
    }

    /// The ID of the issue security level that will replace the currently selected level.
    #[must_use]
    pub fn replace_with(mut self, value: impl Into<String>) -> Self {
        self.replace_with = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!(
                "/rest/api/3/issuesecurityschemes/{}/level/{}",
                crate::core::encode_path_segment(&self.scheme_id),
                crate::core::encode_path_segment(&self.level_id)
            ),
        );

        if let Some(value) = &self.replace_with {
            config.query.push(("replaceWith".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<TaskProgressObject> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(RemoveLevelRequest, TaskProgressObject);

/// **Experimental.** Adds members to the issue security level. You can add up to 100 members per request.
///
/// For a `groupCF` member, use a Group Picker (single group) or Group Picker (multiple groups) custom field. Requests referencing a custom field type deprecated for group grants return `400 Bad Request`. See [Group custom field grants](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-permission-schemes/#group-custom-field-grants) for the deprecated field types. This validation does not remove existing members or prevent their retrieval or removal.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct AddSecurityLevelMembersRequest<'a> {
    client: &'a crate::core::Client,
    scheme_id: String,
    level_id: String,
    security_scheme_members_request: SecuritySchemeMembersRequest,
}

impl<'a> AddSecurityLevelMembersRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        scheme_id: impl Into<String>,
        level_id: impl Into<String>,
        security_scheme_members_request: SecuritySchemeMembersRequest,
    ) -> Self {
        Self { client, scheme_id: scheme_id.into(), level_id: level_id.into(), security_scheme_members_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/api/3/issuesecurityschemes/{}/level/{}/member",
                crate::core::encode_path_segment(&self.scheme_id),
                crate::core::encode_path_segment(&self.level_id)
            ),
        );

        let body = match serde_json::to_value(&self.security_scheme_members_request)? {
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

await_request!(AddSecurityLevelMembersRequest, ());

/// **Experimental.** Removes an issue security level member from an issue security scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct RemoveMemberFromSecurityLevelRequest<'a> {
    client: &'a crate::core::Client,
    scheme_id: String,
    level_id: String,
    member_id: String,
}

impl<'a> RemoveMemberFromSecurityLevelRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        scheme_id: impl Into<String>,
        level_id: impl Into<String>,
        member_id: impl Into<String>,
    ) -> Self {
        Self { client, scheme_id: scheme_id.into(), level_id: level_id.into(), member_id: member_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!(
                "/rest/api/3/issuesecurityschemes/{}/level/{}/member/{}",
                crate::core::encode_path_segment(&self.scheme_id),
                crate::core::encode_path_segment(&self.level_id),
                crate::core::encode_path_segment(&self.member_id)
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

await_request!(RemoveMemberFromSecurityLevelRequest, ());
