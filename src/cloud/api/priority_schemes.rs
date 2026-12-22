// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

crate::open_enum! {
    /// The ordering to return the priority schemes by.
    pub enum GetPrioritySchemesRequestOrderBy {
        Name => "name",
        NameAscending => "+name",
        NameDescending => "-name",
    }
}

/// The PrioritySchemes operations.
pub struct PrioritySchemesService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> PrioritySchemesService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of priority schemes.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_priority_schemes(&self) -> GetPrioritySchemesRequest<'a> {
        GetPrioritySchemesRequest::new(self.client)
    }

    /// Creates a new priority scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_priority_scheme(
        &self,
        create_priority_scheme_details: CreatePrioritySchemeDetails,
    ) -> CreatePrioritySchemeRequest<'a> {
        CreatePrioritySchemeRequest::new(self.client, create_priority_scheme_details)
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of priorities that would require mapping, given a change in priorities or projects associated with a priority scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn suggested_priorities_for_mappings(
        &self,
        suggested_mappings_request: SuggestedMappingsRequest,
    ) -> SuggestedPrioritiesForMappingsRequest<'a> {
        SuggestedPrioritiesForMappingsRequest::new(self.client, suggested_mappings_request)
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of priorities available for adding to a priority scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_available_priorities_by_priority_scheme(
        &self,
        scheme_id: impl Into<String>,
    ) -> GetAvailablePrioritiesByPrioritySchemeRequest<'a> {
        GetAvailablePrioritiesByPrioritySchemeRequest::new(self.client, scheme_id)
    }

    /// Updates a priority scheme. This includes its details, the lists of priorities and projects in it
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_priority_scheme(
        &self,
        scheme_id: i64,
        update_priority_scheme_request: UpdatePrioritySchemeRequest,
    ) -> PrioritySchemesUpdatePrioritySchemeRequest<'a> {
        PrioritySchemesUpdatePrioritySchemeRequest::new(self.client, scheme_id, update_priority_scheme_request)
    }

    /// Deletes a priority scheme.
    ///
    /// This operation is only available for priority schemes without any associated projects. Any associated projects must be removed from the priority scheme before this operation can be performed.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_priority_scheme(&self, scheme_id: i64) -> DeletePrioritySchemeRequest<'a> {
        DeletePrioritySchemeRequest::new(self.client, scheme_id)
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of priorities by scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_priorities_by_priority_scheme(
        &self,
        scheme_id: impl Into<String>,
    ) -> GetPrioritiesByPrioritySchemeRequest<'a> {
        GetPrioritiesByPrioritySchemeRequest::new(self.client, scheme_id)
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of projects by scheme.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_projects_by_priority_scheme(
        &self,
        scheme_id: impl Into<String>,
    ) -> GetProjectsByPrioritySchemeRequest<'a> {
        GetProjectsByPrioritySchemeRequest::new(self.client, scheme_id)
    }
}

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of priority schemes.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetPrioritySchemesRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    priority_id: Option<Vec<i64>>,
    scheme_id: Option<Vec<i64>>,
    scheme_name: Option<String>,
    only_default: Option<bool>,
    order_by: Option<GetPrioritySchemesRequestOrderBy>,
    expand: Option<String>,
}

impl<'a> GetPrioritySchemesRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self {
            client,
            start_at: None,
            max_results: None,
            priority_id: None,
            scheme_id: None,
            scheme_name: None,
            only_default: None,
            order_by: None,
            expand: None,
        }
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

    /// A set of priority IDs to filter by. To include multiple IDs, provide an ampersand-separated list. For example, `priorityId=10000&priorityId=10001`.
    #[must_use]
    pub fn priority_id(mut self, value: impl IntoIterator<Item = i64>) -> Self {
        self.priority_id = Some(value.into_iter().collect());

        self
    }

    /// A set of priority scheme IDs. To include multiple IDs, provide an ampersand-separated list. For example, `schemeId=10000&schemeId=10001`.
    #[must_use]
    pub fn scheme_id(mut self, value: impl IntoIterator<Item = i64>) -> Self {
        self.scheme_id = Some(value.into_iter().collect());

        self
    }

    /// The name of scheme to search for.
    #[must_use]
    pub fn scheme_name(mut self, value: impl Into<String>) -> Self {
        self.scheme_name = Some(value.into());

        self
    }

    /// Whether only the default priority is returned.
    #[must_use]
    pub fn only_default(mut self, value: bool) -> Self {
        self.only_default = Some(value);

        self
    }

    /// The ordering to return the priority schemes by.
    #[must_use]
    pub fn order_by(mut self, value: impl Into<GetPrioritySchemesRequestOrderBy>) -> Self {
        self.order_by = Some(value.into());

        self
    }

    /// A comma separated list of additional information to return. "priorities" will return priorities associated with the priority scheme. "projects" will return projects associated with the priority scheme. `expand=priorities,projects`.
    #[must_use]
    pub fn expand(mut self, value: impl Into<String>) -> Self {
        self.expand = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/priorityscheme".to_owned());

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.priority_id {
            config.query.push(("priorityId".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.scheme_id {
            config.query.push(("schemeId".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.scheme_name {
            config.query.push(("schemeName".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.only_default {
            config.query.push(("onlyDefault".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.order_by {
            config.query.push(("orderBy".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.expand {
            config.query.push(("expand".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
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
    ) -> futures_util::stream::BoxStream<'a, crate::core::Result<PrioritySchemeWithPaginatedPrioritiesAndProjects>>
    {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<PrioritySchemeWithPaginatedPrioritiesAndProjects>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetPrioritySchemesRequest, Page<PrioritySchemeWithPaginatedPrioritiesAndProjects>);

/// Creates a new priority scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct CreatePrioritySchemeRequest<'a> {
    client: &'a crate::core::Client,
    create_priority_scheme_details: CreatePrioritySchemeDetails,
}

impl<'a> CreatePrioritySchemeRequest<'a> {
    fn new(client: &'a crate::core::Client, create_priority_scheme_details: CreatePrioritySchemeDetails) -> Self {
        Self { client, create_priority_scheme_details }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/3/priorityscheme".to_owned());

        let body = match serde_json::to_value(&self.create_priority_scheme_details)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<PrioritySchemeId> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreatePrioritySchemeRequest, PrioritySchemeId);

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of priorities that would require mapping, given a change in priorities or projects associated with a priority scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct SuggestedPrioritiesForMappingsRequest<'a> {
    client: &'a crate::core::Client,
    suggested_mappings_request: SuggestedMappingsRequest,
}

impl<'a> SuggestedPrioritiesForMappingsRequest<'a> {
    fn new(client: &'a crate::core::Client, suggested_mappings_request: SuggestedMappingsRequest) -> Self {
        Self { client, suggested_mappings_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            "/rest/api/3/priorityscheme/mappings".to_owned(),
        );

        let body = match serde_json::to_value(&self.suggested_mappings_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<PriorityWithSequence>> {
        let first = self.suggested_mappings_request.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.suggested_mappings_request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<PriorityWithSequence>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SuggestedPrioritiesForMappingsRequest, Page<PriorityWithSequence>);

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of priorities available for adding to a priority scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetAvailablePrioritiesByPrioritySchemeRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    query: Option<String>,
    scheme_id: String,
    exclude: Option<Vec<String>>,
}

impl<'a> GetAvailablePrioritiesByPrioritySchemeRequest<'a> {
    fn new(client: &'a crate::core::Client, scheme_id: impl Into<String>) -> Self {
        Self { client, scheme_id: scheme_id.into(), start_at: None, max_results: None, query: None, exclude: None }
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

    /// The string to query priorities on by name.
    #[must_use]
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());

        self
    }

    /// A list of priority IDs to exclude from the results.
    #[must_use]
    pub fn exclude(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.exclude = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/api/3/priorityscheme/priorities/available".to_owned(),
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

        config.query.push(("schemeId".to_owned(), crate::core::QueryValue::Scalar(self.scheme_id.clone())));

        if let Some(value) = &self.exclude {
            config.query.push(("exclude".to_owned(), crate::core::QueryValue::List(value.clone())));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<PriorityWithSequence>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<PriorityWithSequence>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAvailablePrioritiesByPrioritySchemeRequest, Page<PriorityWithSequence>);

/// Updates a priority scheme. This includes its details, the lists of priorities and projects in it
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct PrioritySchemesUpdatePrioritySchemeRequest<'a> {
    client: &'a crate::core::Client,
    scheme_id: i64,
    update_priority_scheme_request: UpdatePrioritySchemeRequest,
}

impl<'a> PrioritySchemesUpdatePrioritySchemeRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        scheme_id: i64,
        update_priority_scheme_request: UpdatePrioritySchemeRequest,
    ) -> Self {
        Self { client, scheme_id, update_priority_scheme_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/priorityscheme/{}", self.scheme_id),
        );

        let body = match serde_json::to_value(&self.update_priority_scheme_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UpdatePrioritySchemeResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(PrioritySchemesUpdatePrioritySchemeRequest, UpdatePrioritySchemeResponse);

/// Deletes a priority scheme.
///
/// This operation is only available for priority schemes without any associated projects. Any associated projects must be removed from the priority scheme before this operation can be performed.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeletePrioritySchemeRequest<'a> {
    client: &'a crate::core::Client,
    scheme_id: i64,
}

impl<'a> DeletePrioritySchemeRequest<'a> {
    fn new(client: &'a crate::core::Client, scheme_id: i64) -> Self {
        Self { client, scheme_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/priorityscheme/{}", self.scheme_id),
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

await_request!(DeletePrioritySchemeRequest, ());

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of priorities by scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetPrioritiesByPrioritySchemeRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    scheme_id: String,
}

impl<'a> GetPrioritiesByPrioritySchemeRequest<'a> {
    fn new(client: &'a crate::core::Client, scheme_id: impl Into<String>) -> Self {
        Self { client, scheme_id: scheme_id.into(), start_at: None, max_results: None }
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
            format!("/rest/api/3/priorityscheme/{}/priorities", crate::core::encode_path_segment(&self.scheme_id)),
        );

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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<PriorityWithSequence>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<PriorityWithSequence>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetPrioritiesByPrioritySchemeRequest, Page<PriorityWithSequence>);

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of projects by scheme.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetProjectsByPrioritySchemeRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    project_id: Option<Vec<i64>>,
    scheme_id: String,
    query: Option<String>,
}

impl<'a> GetProjectsByPrioritySchemeRequest<'a> {
    fn new(client: &'a crate::core::Client, scheme_id: impl Into<String>) -> Self {
        Self { client, scheme_id: scheme_id.into(), start_at: None, max_results: None, project_id: None, query: None }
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

    /// The project IDs to filter by. For example, `projectId=10000&projectId=10001`.
    #[must_use]
    pub fn project_id(mut self, value: impl IntoIterator<Item = i64>) -> Self {
        self.project_id = Some(value.into_iter().collect());

        self
    }

    /// The string to query projects on by name.
    #[must_use]
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/priorityscheme/{}/projects", crate::core::encode_path_segment(&self.scheme_id)),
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<Project>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<Project>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetProjectsByPrioritySchemeRequest, Page<Project>);
