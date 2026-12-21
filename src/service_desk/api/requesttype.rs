// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The Requesttype operations.
pub struct RequesttypeService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> RequesttypeService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** This method returns all customer request types used in the Jira Service Management instance, optionally filtered by a query string.
    ///
    /// Use [servicedeskapi/servicedesk/{serviceDeskId}/requesttype](https://developer.atlassian.com/cloud/jira/service-desk/rest/intro#api-servicedesk-serviceDeskId-requesttype-get) to find the customer request types supported by a specific service desk.
    ///
    /// The returned list of customer request types can be filtered using the `searchQuery` parameter. The parameter is matched against the customer request types' `name` or `description`. For example, searching for "Install", "Inst", "Equi", or "Equipment" will match a customer request type with the *name* "Equipment Installation Request".
    ///
    /// **Note:** This API by default will filter out request types hidden in the portal (i.e. request types without groups and request types where a user doesn't have permission) when `searchQuery` is provided, unless `includeHiddenRequestTypesInSearch` is set to true. Restricted request types will not be returned for those who aren't admins.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/service-desk/rest/intro#permissions) required**: Any
    pub fn get_all_request_types(&self) -> GetAllRequestTypesRequest<'a> {
        GetAllRequestTypesRequest::new(self.client)
    }
}

/// **Experimental.** This method returns all customer request types used in the Jira Service Management instance, optionally filtered by a query string.
///
/// Use [servicedeskapi/servicedesk/{serviceDeskId}/requesttype](https://developer.atlassian.com/cloud/jira/service-desk/rest/intro#api-servicedesk-serviceDeskId-requesttype-get) to find the customer request types supported by a specific service desk.
///
/// The returned list of customer request types can be filtered using the `searchQuery` parameter. The parameter is matched against the customer request types' `name` or `description`. For example, searching for "Install", "Inst", "Equi", or "Equipment" will match a customer request type with the *name* "Equipment Installation Request".
///
/// **Note:** This API by default will filter out request types hidden in the portal (i.e. request types without groups and request types where a user doesn't have permission) when `searchQuery` is provided, unless `includeHiddenRequestTypesInSearch` is set to true. Restricted request types will not be returned for those who aren't admins.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/service-desk/rest/intro#permissions) required**: Any
#[derive(Clone)]
pub struct GetAllRequestTypesRequest<'a> {
    client: &'a crate::core::Client,
    search_query: Option<String>,
    service_desk_id: Option<Vec<i64>>,
    start: Option<i64>,
    limit: Option<i64>,
    expand: Option<Vec<String>>,
    include_hidden_request_types_in_search: Option<bool>,
    restriction_status: Option<String>,
}

impl<'a> GetAllRequestTypesRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self {
            client,
            search_query: None,
            service_desk_id: None,
            start: None,
            limit: None,
            expand: None,
            include_hidden_request_types_in_search: None,
            restriction_status: None,
        }
    }

    /// String to be used to filter the results.
    #[must_use]
    pub fn search_query(mut self, value: impl Into<String>) -> Self {
        self.search_query = Some(value.into());

        self
    }

    /// Filter the request types by service desk Ids provided. Multiple values of the query parameter are supported. For example, `serviceDeskId=1&serviceDeskId=2` will return request types only for service desks 1 and 2.
    #[must_use]
    pub fn service_desk_id(mut self, value: impl IntoIterator<Item = i64>) -> Self {
        self.service_desk_id = Some(value.into_iter().collect());

        self
    }

    /// The starting index of the returned objects. Base index: 0. See the [Pagination](https://developer.atlassian.com/cloud/jira/service-desk/rest/intro#pagination) section for more details.
    #[must_use]
    pub fn start(mut self, value: i64) -> Self {
        self.start = Some(value);

        self
    }

    /// The maximum number of items to return per page. Default: 50. See the [Pagination](https://developer.atlassian.com/cloud/jira/service-desk/rest/intro#pagination) section for more details.
    #[must_use]
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);

        self
    }

    #[must_use]
    pub fn expand(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.expand = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// Whether to include hidden request types when searching with `searchQuery`.
    #[must_use]
    pub fn include_hidden_request_types_in_search(mut self, value: bool) -> Self {
        self.include_hidden_request_types_in_search = Some(value);

        self
    }

    /// Request type restriction status (`open` or `restricted`) used to filter the results.
    #[must_use]
    pub fn restriction_status(mut self, value: impl Into<String>) -> Self {
        self.restriction_status = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/servicedeskapi/requesttype".to_owned());

        if let Some(value) = &self.search_query {
            config.query.push(("searchQuery".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.service_desk_id {
            config.query.push(("serviceDeskId".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.start {
            config.query.push(("start".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.limit {
            config.query.push(("limit".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.expand {
            config.query.push(("expand".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        if let Some(value) = &self.include_hidden_request_types_in_search {
            config.query.push((
                "includeHiddenRequestTypesInSearch".to_owned(),
                crate::core::QueryValue::Scalar(value.to_string()),
            ));
        }

        if let Some(value) = &self.restriction_status {
            config.query.push(("restrictionStatus".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        config.headers.push(("X-ExperimentalApi".to_owned(), "opt-in".to_owned()));

        Ok(config)
    }

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages advance the offset. The stream ends at the last page,
    /// a known total, or an empty page.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<RequestType>> {
        let first = self.start.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(
                items,
                page.start.unwrap_or(position),
                page.is_last_page.unwrap_or(false),
                None,
                None,
            ))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<RequestType>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAllRequestTypesRequest, Page<RequestType>);
