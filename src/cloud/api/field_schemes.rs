// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The FieldSchemes operations.
pub struct FieldSchemesService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> FieldSchemesService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** REST endpoint for retrieving a paginated list of field association schemes with optional filtering.
    ///
    /// This endpoint allows clients to fetch field association schemes with optional filtering by project IDs and text queries. The response includes scheme details with navigation links and filter metadata when applicable.
    ///
    /// Filtering Behavior:
    ///
    ///  *  When projectId or query parameters are provided, the response includes matchedFilters metadata showing which filters were applied.
    ///  *  When no filters are applied, matchedFilters is omitted from individual scheme objects
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_field_association_schemes(&self) -> GetFieldAssociationSchemesRequest<'a> {
        GetFieldAssociationSchemesRequest::new(self.client)
    }

    /// **Experimental.** Endpoint for creating a new field association scheme.
    ///
    /// A new scheme is **not** copied from, or based on, any existing field association scheme. Instead, it is initialised with a minimal default set of critical fields sourced from the instance's own *system* and *product* fields (the fields returned by the product's field API), rather than from a scheme you specify.
    ///
    /// To create a scheme that is based on an existing one, use the *Clone field scheme* endpoint instead.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_field_association_scheme(
        &self,
        create_field_association_scheme_request: CreateFieldAssociationSchemeRequest,
    ) -> FieldSchemesCreateFieldAssociationSchemeRequest<'a> {
        FieldSchemesCreateFieldAssociationSchemeRequest::new(self.client, create_field_association_scheme_request)
    }

    /// **Experimental.** Update fields associated with field association schemes.
    ///
    /// **Request body limits:** a single request can update associations for at most **100 fields** (the top-level field ID keys of the request body), and each field association item may reference at most 50 field schemes. Exceeding a limit returns a 400 response with an error such as "The fieldIds must contain no more than 100 items."
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_fields_associated_with_schemes(
        &self,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> UpdateFieldsAssociatedWithSchemesRequest<'a> {
        UpdateFieldsAssociatedWithSchemesRequest::new(self.client, body)
    }

    /// **Experimental.** Remove fields associated with field association schemes.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn remove_fields_associated_with_schemes(
        &self,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> RemoveFieldsAssociatedWithSchemesRequest<'a> {
        RemoveFieldsAssociatedWithSchemesRequest::new(self.client, body)
    }

    /// **Experimental.** Update field association item parameters in field association schemes.
    ///
    /// **Request body limits:** a single request can update parameters for at most **100 fields** (the top-level field ID keys of the request body). In addition, each field may include at most 50 update items, and each update item may reference at most 50 field schemes. Exceeding any of these limits returns a 400 response with an error such as "The fieldIds must contain no more than 100 items."
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_field_association_scheme_item_parameters(
        &self,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> UpdateFieldAssociationSchemeItemParametersRequest<'a> {
        UpdateFieldAssociationSchemeItemParametersRequest::new(self.client, body)
    }

    /// **Experimental.** Remove field association parameters overrides for work types.
    ///
    /// **Request body limits:** a single request can remove at most **100 parameters**. The number of removals is counted as the sum, across every removal entry, of the number of work types multiplied by the number of parameter names in that entry. Exceeding this limit returns a 400 response with the error "Request exceeds maximum number of parameters that can be removed 100".
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn remove_field_association_scheme_item_parameters(
        &self,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> RemoveFieldAssociationSchemeItemParametersRequest<'a> {
        RemoveFieldAssociationSchemeItemParametersRequest::new(self.client, body)
    }

    /// **Experimental.** Get projects with field association schemes. This will be a temporary API but useful when transitioning from the legacy field configuration APIs to the new ones.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_projects_with_field_schemes(
        &self,
        project_id: impl IntoIterator<Item = i64>,
    ) -> GetProjectsWithFieldSchemesRequest<'a> {
        GetProjectsWithFieldSchemesRequest::new(self.client, project_id)
    }

    /// **Experimental.** Associate projects to field association schemes.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn associate_projects_to_field_association_schemes(
        &self,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> AssociateProjectsToFieldAssociationSchemesRequest<'a> {
        AssociateProjectsToFieldAssociationSchemesRequest::new(self.client, body)
    }

    /// **Experimental.** Endpoint for fetching a field association scheme by its ID
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_field_association_scheme_by_id(&self, id: i64) -> GetFieldAssociationSchemeByIdRequest<'a> {
        GetFieldAssociationSchemeByIdRequest::new(self.client, id)
    }

    /// **Experimental.** Endpoint for updating an existing field association scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_field_association_scheme(
        &self,
        id: i64,
        update_field_association_scheme_request: UpdateFieldAssociationSchemeRequest,
    ) -> FieldSchemesUpdateFieldAssociationSchemeRequest<'a> {
        FieldSchemesUpdateFieldAssociationSchemeRequest::new(self.client, id, update_field_association_scheme_request)
    }

    /// **Experimental.** Delete a specified field association scheme
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_field_association_scheme(&self, id: i64) -> DeleteFieldAssociationSchemeRequest<'a> {
        DeleteFieldAssociationSchemeRequest::new(self.client, id)
    }

    /// **Experimental.** Endpoint for cloning an existing field association scheme into a new one.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn clone_field_association_scheme(
        &self,
        id: i64,
        create_field_association_scheme_request: CreateFieldAssociationSchemeRequest,
    ) -> CloneFieldAssociationSchemeRequest<'a> {
        CloneFieldAssociationSchemeRequest::new(self.client, id, create_field_association_scheme_request)
    }

    /// **Experimental.** Search for fields belonging to a given field association scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn search_field_association_scheme_fields(&self, id: i64) -> SearchFieldAssociationSchemeFieldsRequest<'a> {
        SearchFieldAssociationSchemeFieldsRequest::new(self.client, id)
    }

    /// **Experimental.** Retrieve field association parameters on a field association scheme
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_field_association_scheme_item_parameters(
        &self,
        id: i64,
        field_id: impl Into<String>,
    ) -> GetFieldAssociationSchemeItemParametersRequest<'a> {
        GetFieldAssociationSchemeItemParametersRequest::new(self.client, id, field_id)
    }

    /// **Experimental.** REST Endpoint for searching for projects belonging to a given field association scheme
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn search_field_association_scheme_projects(&self, id: i64) -> SearchFieldAssociationSchemeProjectsRequest<'a> {
        SearchFieldAssociationSchemeProjectsRequest::new(self.client, id)
    }
}

/// **Experimental.** REST endpoint for retrieving a paginated list of field association schemes with optional filtering.
///
/// This endpoint allows clients to fetch field association schemes with optional filtering by project IDs and text queries. The response includes scheme details with navigation links and filter metadata when applicable.
///
/// Filtering Behavior:
///
///  *  When projectId or query parameters are provided, the response includes matchedFilters metadata showing which filters were applied.
///  *  When no filters are applied, matchedFilters is omitted from individual scheme objects
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetFieldAssociationSchemesRequest<'a> {
    client: &'a crate::core::Client,
    project_id: Option<Vec<i64>>,
    query: Option<String>,
    start_at: Option<i64>,
    max_results: Option<i64>,
}

impl<'a> GetFieldAssociationSchemesRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, project_id: None, query: None, start_at: None, max_results: None }
    }

    /// (optional) List of project IDs to filter schemes by. If not provided, schemes from all projects are returned.
    #[must_use]
    pub fn project_id(mut self, value: impl IntoIterator<Item = i64>) -> Self {
        self.project_id = Some(value.into_iter().collect());

        self
    }

    /// (optional) Text filter for scheme name or description matching (case-insensitive). If not provided, no text filtering is applied.
    #[must_use]
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());

        self
    }

    /// Zero-based index of the first item to return (default: 0)
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// Maximum number of items to return per page (default: 50, max: 100)
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/config/fieldschemes".to_owned());

        if let Some(value) = &self.project_id {
            config.query.push(("projectId".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.query {
            config.query.push(("query".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<GetFieldAssociationSchemeResponse>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<GetFieldAssociationSchemeResponse>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetFieldAssociationSchemesRequest, Page<GetFieldAssociationSchemeResponse>);

/// **Experimental.** Endpoint for creating a new field association scheme.
///
/// A new scheme is **not** copied from, or based on, any existing field association scheme. Instead, it is initialised with a minimal default set of critical fields sourced from the instance's own *system* and *product* fields (the fields returned by the product's field API), rather than from a scheme you specify.
///
/// To create a scheme that is based on an existing one, use the *Clone field scheme* endpoint instead.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct FieldSchemesCreateFieldAssociationSchemeRequest<'a> {
    client: &'a crate::core::Client,
    create_field_association_scheme_request: CreateFieldAssociationSchemeRequest,
}

impl<'a> FieldSchemesCreateFieldAssociationSchemeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        create_field_association_scheme_request: CreateFieldAssociationSchemeRequest,
    ) -> Self {
        Self { client, create_field_association_scheme_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/3/config/fieldschemes".to_owned());

        let body = match serde_json::to_value(&self.create_field_association_scheme_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<CreateFieldAssociationSchemeResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(FieldSchemesCreateFieldAssociationSchemeRequest, CreateFieldAssociationSchemeResponse);

/// **Experimental.** Update fields associated with field association schemes.
///
/// **Request body limits:** a single request can update associations for at most **100 fields** (the top-level field ID keys of the request body), and each field association item may reference at most 50 field schemes. Exceeding a limit returns a 400 response with an error such as "The fieldIds must contain no more than 100 items."
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct UpdateFieldsAssociatedWithSchemesRequest<'a> {
    client: &'a crate::core::Client,
    body: std::collections::HashMap<String, serde_json::Value>,
}

impl<'a> UpdateFieldsAssociatedWithSchemesRequest<'a> {
    fn new(client: &'a crate::core::Client, body: std::collections::HashMap<String, serde_json::Value>) -> Self {
        Self { client, body }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            "/rest/api/3/config/fieldschemes/fields".to_owned(),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Option<FieldSchemeToFieldsResponse>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateFieldsAssociatedWithSchemesRequest, Option<FieldSchemeToFieldsResponse>);

/// **Experimental.** Remove fields associated with field association schemes.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct RemoveFieldsAssociatedWithSchemesRequest<'a> {
    client: &'a crate::core::Client,
    body: std::collections::HashMap<String, serde_json::Value>,
}

impl<'a> RemoveFieldsAssociatedWithSchemesRequest<'a> {
    fn new(client: &'a crate::core::Client, body: std::collections::HashMap<String, serde_json::Value>) -> Self {
        Self { client, body }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            "/rest/api/3/config/fieldschemes/fields".to_owned(),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Option<MinimalFieldSchemeToFieldsResponse>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(RemoveFieldsAssociatedWithSchemesRequest, Option<MinimalFieldSchemeToFieldsResponse>);

/// **Experimental.** Update field association item parameters in field association schemes.
///
/// **Request body limits:** a single request can update parameters for at most **100 fields** (the top-level field ID keys of the request body). In addition, each field may include at most 50 update items, and each update item may reference at most 50 field schemes. Exceeding any of these limits returns a 400 response with an error such as "The fieldIds must contain no more than 100 items."
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct UpdateFieldAssociationSchemeItemParametersRequest<'a> {
    client: &'a crate::core::Client,
    body: std::collections::HashMap<String, serde_json::Value>,
}

impl<'a> UpdateFieldAssociationSchemeItemParametersRequest<'a> {
    fn new(client: &'a crate::core::Client, body: std::collections::HashMap<String, serde_json::Value>) -> Self {
        Self { client, body }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            "/rest/api/3/config/fieldschemes/fields/parameters".to_owned(),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Option<UpdateFieldSchemeParametersResponse>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateFieldAssociationSchemeItemParametersRequest, Option<UpdateFieldSchemeParametersResponse>);

/// **Experimental.** Remove field association parameters overrides for work types.
///
/// **Request body limits:** a single request can remove at most **100 parameters**. The number of removals is counted as the sum, across every removal entry, of the number of work types multiplied by the number of parameter names in that entry. Exceeding this limit returns a 400 response with the error "Request exceeds maximum number of parameters that can be removed 100".
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct RemoveFieldAssociationSchemeItemParametersRequest<'a> {
    client: &'a crate::core::Client,
    body: std::collections::HashMap<String, serde_json::Value>,
}

impl<'a> RemoveFieldAssociationSchemeItemParametersRequest<'a> {
    fn new(client: &'a crate::core::Client, body: std::collections::HashMap<String, serde_json::Value>) -> Self {
        Self { client, body }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            "/rest/api/3/config/fieldschemes/fields/parameters".to_owned(),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Option<RemoveFieldParametersResult>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(RemoveFieldAssociationSchemeItemParametersRequest, Option<RemoveFieldParametersResult>);

/// **Experimental.** Get projects with field association schemes. This will be a temporary API but useful when transitioning from the legacy field configuration APIs to the new ones.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetProjectsWithFieldSchemesRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    project_id: Vec<i64>,
}

impl<'a> GetProjectsWithFieldSchemesRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id: impl IntoIterator<Item = i64>) -> Self {
        Self { client, project_id: project_id.into_iter().collect(), start_at: None, max_results: None }
    }

    /// The starting index of the returned projects. Base index: 0.
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// The maximum number of projects to return per page, maximum allowed value is 100.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/api/3/config/fieldschemes/projects".to_owned(),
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
    pub fn stream(
        self,
    ) -> futures_util::stream::BoxStream<'a, crate::core::Result<GetProjectsWithFieldSchemesResponse>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<GetProjectsWithFieldSchemesResponse>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetProjectsWithFieldSchemesRequest, Page<GetProjectsWithFieldSchemesResponse>);

/// **Experimental.** Associate projects to field association schemes.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct AssociateProjectsToFieldAssociationSchemesRequest<'a> {
    client: &'a crate::core::Client,
    body: std::collections::HashMap<String, serde_json::Value>,
}

impl<'a> AssociateProjectsToFieldAssociationSchemesRequest<'a> {
    fn new(client: &'a crate::core::Client, body: std::collections::HashMap<String, serde_json::Value>) -> Self {
        Self { client, body }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            "/rest/api/3/config/fieldschemes/projects".to_owned(),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Option<FieldSchemeToProjectsResponse>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(AssociateProjectsToFieldAssociationSchemesRequest, Option<FieldSchemeToProjectsResponse>);

/// **Experimental.** Endpoint for fetching a field association scheme by its ID
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetFieldAssociationSchemeByIdRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
}

impl<'a> GetFieldAssociationSchemeByIdRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/config/fieldschemes/{}", self.id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<GetFieldAssociationSchemeByIdResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetFieldAssociationSchemeByIdRequest, GetFieldAssociationSchemeByIdResponse);

/// **Experimental.** Endpoint for updating an existing field association scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct FieldSchemesUpdateFieldAssociationSchemeRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    update_field_association_scheme_request: UpdateFieldAssociationSchemeRequest,
}

impl<'a> FieldSchemesUpdateFieldAssociationSchemeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        id: i64,
        update_field_association_scheme_request: UpdateFieldAssociationSchemeRequest,
    ) -> Self {
        Self { client, id, update_field_association_scheme_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/config/fieldschemes/{}", self.id),
        );

        let body = match serde_json::to_value(&self.update_field_association_scheme_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UpdateFieldAssociationSchemeResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(FieldSchemesUpdateFieldAssociationSchemeRequest, UpdateFieldAssociationSchemeResponse);

/// **Experimental.** Delete a specified field association scheme
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeleteFieldAssociationSchemeRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
}

impl<'a> DeleteFieldAssociationSchemeRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/config/fieldschemes/{}", self.id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DeleteFieldAssociationSchemeResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(DeleteFieldAssociationSchemeRequest, DeleteFieldAssociationSchemeResponse);

/// **Experimental.** Endpoint for cloning an existing field association scheme into a new one.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct CloneFieldAssociationSchemeRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    create_field_association_scheme_request: CreateFieldAssociationSchemeRequest,
}

impl<'a> CloneFieldAssociationSchemeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        id: i64,
        create_field_association_scheme_request: CreateFieldAssociationSchemeRequest,
    ) -> Self {
        Self { client, id, create_field_association_scheme_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/config/fieldschemes/{}/clone", self.id),
        );

        let body = match serde_json::to_value(&self.create_field_association_scheme_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<CreateFieldAssociationSchemeResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CloneFieldAssociationSchemeRequest, CreateFieldAssociationSchemeResponse);

/// **Experimental.** Search for fields belonging to a given field association scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct SearchFieldAssociationSchemeFieldsRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    field_id: Option<Vec<String>>,
    id: i64,
}

impl<'a> SearchFieldAssociationSchemeFieldsRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id, start_at: None, max_results: None, field_id: None }
    }

    /// The starting index of the returned fields. Base index: 0.
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// The maximum number of fields to return per page, maximum allowed value is 100.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The field IDs to filter by, if empty then all fields belonging to a field association scheme will be returned
    #[must_use]
    pub fn field_id(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.field_id = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/config/fieldschemes/{}/fields", self.id),
        );

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.field_id {
            config.query.push(("fieldId".to_owned(), crate::core::QueryValue::List(value.clone())));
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
    ) -> futures_util::stream::BoxStream<'a, crate::core::Result<FieldAssociationSchemeFieldSearchResult>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<FieldAssociationSchemeFieldSearchResult>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SearchFieldAssociationSchemeFieldsRequest, Page<FieldAssociationSchemeFieldSearchResult>);

/// **Experimental.** Retrieve field association parameters on a field association scheme
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetFieldAssociationSchemeItemParametersRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    field_id: String,
}

impl<'a> GetFieldAssociationSchemeItemParametersRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64, field_id: impl Into<String>) -> Self {
        Self { client, id, field_id: field_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/api/3/config/fieldschemes/{}/fields/{}/parameters",
                self.id,
                crate::core::encode_path_segment(&self.field_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<GetFieldAssociationParametersResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetFieldAssociationSchemeItemParametersRequest, GetFieldAssociationParametersResponse);

/// **Experimental.** REST Endpoint for searching for projects belonging to a given field association scheme
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct SearchFieldAssociationSchemeProjectsRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    project_id: Option<Vec<i64>>,
    query: Option<String>,
    id: i64,
}

impl<'a> SearchFieldAssociationSchemeProjectsRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id, start_at: None, max_results: None, project_id: None, query: None }
    }

    /// The starting index of the returned projects. Base index: 0.
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// The maximum number of projects to return per page, maximum allowed value is 100.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The project Ids to filter by, if empty then all projects belonging to a field association scheme will be returned
    #[must_use]
    pub fn project_id(mut self, value: impl IntoIterator<Item = i64>) -> Self {
        self.project_id = Some(value.into_iter().collect());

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
            format!("/rest/api/3/config/fieldschemes/{}/projects", self.id),
        );

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.project_id {
            config.query.push(("projectId".to_owned(), crate::core::QueryValue::from_serializable(value)?));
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
    pub fn stream(
        self,
    ) -> futures_util::stream::BoxStream<'a, crate::core::Result<FieldAssociationSchemeProjectSearchResult>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<FieldAssociationSchemeProjectSearchResult>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SearchFieldAssociationSchemeProjectsRequest, Page<FieldAssociationSchemeProjectSearchResult>);
