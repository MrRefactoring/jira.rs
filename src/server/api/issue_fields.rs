// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The IssueFields operations.
pub struct IssueFieldsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> IssueFieldsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns a list of Custom Fields in the given range.
    pub fn get_custom_fields(&self) -> GetCustomFieldsRequest<'a> {
        GetCustomFieldsRequest::new(self.client)
    }

    /// Deletes custom fields in bulk.
    pub fn bulk_delete_custom_fields(&self, ids: impl Into<String>) -> BulkDeleteCustomFieldsRequest<'a> {
        BulkDeleteCustomFieldsRequest::new(self.client, ids)
    }

    /// **Experimental.** Returns custom field's options defined in a given context composed of projects and issue types.
    pub fn get_custom_field_options(&self, custom_field_id: impl Into<String>) -> GetCustomFieldOptionsRequest<'a> {
        GetCustomFieldOptionsRequest::new(self.client, custom_field_id)
    }

    /// Returns a list of all fields, both System and Custom
    pub fn get_fields(&self) -> GetFieldsRequest<'a> {
        GetFieldsRequest::new(self.client)
    }

    /// Creates a custom field using a definition
    pub fn create_custom_field(
        &self,
        custom_field_definition: CustomFieldDefinitionJson,
    ) -> CreateCustomFieldRequest<'a> {
        CreateCustomFieldRequest::new(self.client, custom_field_definition)
    }
}

/// Returns a list of Custom Fields in the given range.
#[derive(Clone)]
pub struct GetCustomFieldsRequest<'a> {
    client: &'a crate::core::Client,
    sort_column: Option<String>,
    types: Option<String>,
    search: Option<String>,
    max_results: Option<i64>,
    sort_order: Option<String>,
    screen_ids: Option<String>,
    last_value_update: Option<String>,
    project_ids: Option<String>,
    start_at: Option<i64>,
}

impl<'a> GetCustomFieldsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self {
            client,
            sort_column: None,
            types: None,
            search: None,
            max_results: None,
            sort_order: None,
            screen_ids: None,
            last_value_update: None,
            project_ids: None,
            start_at: None,
        }
    }

    /// The column by which to sort the returned custom fields.
    #[must_use]
    pub fn sort_column(mut self, value: impl Into<String>) -> Self {
        self.sort_column = Some(value.into());

        self
    }

    /// A list of custom field types to filter the custom fields.
    #[must_use]
    pub fn types(mut self, value: impl Into<String>) -> Self {
        self.types = Some(value.into());

        self
    }

    /// A query string used to search custom fields.
    #[must_use]
    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());

        self
    }

    /// The maximum number of custom fields to return.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// The order in which to sort the returned custom fields.
    #[must_use]
    pub fn sort_order(mut self, value: impl Into<String>) -> Self {
        self.sort_order = Some(value.into());

        self
    }

    /// A list of screen IDs to filter the custom fields.
    #[must_use]
    pub fn screen_ids(mut self, value: impl Into<String>) -> Self {
        self.screen_ids = Some(value.into());

        self
    }

    /// The last value update to filter the custom fields.
    #[must_use]
    pub fn last_value_update(mut self, value: impl Into<String>) -> Self {
        self.last_value_update = Some(value.into());

        self
    }

    /// A list of project IDs to filter the custom fields.
    #[must_use]
    pub fn project_ids(mut self, value: impl Into<String>) -> Self {
        self.project_ids = Some(value.into());

        self
    }

    /// The starting index of the returned custom fields.
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/2/customFields".to_owned());

        if let Some(value) = &self.sort_column {
            config.query.push(("sortColumn".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.types {
            config.query.push(("types".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.search {
            config.query.push(("search".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.sort_order {
            config.query.push(("sortOrder".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.screen_ids {
            config.query.push(("screenIds".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.last_value_update {
            config.query.push(("lastValueUpdate".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.project_ids {
            config.query.push(("projectIds".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<CustomField>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, page.total, None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<CustomField>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetCustomFieldsRequest, Page<CustomField>);

/// Deletes custom fields in bulk.
#[derive(Clone)]
pub struct BulkDeleteCustomFieldsRequest<'a> {
    client: &'a crate::core::Client,
    ids: String,
}

impl<'a> BulkDeleteCustomFieldsRequest<'a> {
    fn new(client: &'a crate::core::Client, ids: impl Into<String>) -> Self {
        Self { client, ids: ids.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::DELETE, "/rest/api/2/customFields".to_owned());

        config.query.push(("ids".to_owned(), crate::core::QueryValue::Scalar(self.ids.clone())));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<BulkDeleteResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(BulkDeleteCustomFieldsRequest, BulkDeleteResponse);

/// **Experimental.** Returns custom field's options defined in a given context composed of projects and issue types.
#[derive(Clone)]
pub struct GetCustomFieldOptionsRequest<'a> {
    client: &'a crate::core::Client,
    max_results: Option<i64>,
    issue_type_ids: Option<String>,
    query: Option<String>,
    sort_by_option_name: Option<String>,
    custom_field_id: String,
    use_all_contexts: Option<String>,
    page: Option<i64>,
    project_ids: Option<String>,
}

impl<'a> GetCustomFieldOptionsRequest<'a> {
    fn new(client: &'a crate::core::Client, custom_field_id: impl Into<String>) -> Self {
        Self {
            client,
            custom_field_id: custom_field_id.into(),
            max_results: None,
            issue_type_ids: None,
            query: None,
            sort_by_option_name: None,
            use_all_contexts: None,
            page: None,
            project_ids: None,
        }
    }

    /// The maximum number of results to return.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// A list of issue type IDs in a context.
    #[must_use]
    pub fn issue_type_ids(mut self, value: impl Into<String>) -> Self {
        self.issue_type_ids = Some(value.into());

        self
    }

    /// A string used to filter options.
    #[must_use]
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());

        self
    }

    /// Flag to sort options by their names.
    #[must_use]
    pub fn sort_by_option_name(mut self, value: impl Into<String>) -> Self {
        self.sort_by_option_name = Some(value.into());

        self
    }

    /// Flag to fetch all options regardless of context, project IDs, or issue type IDs.
    #[must_use]
    pub fn use_all_contexts(mut self, value: impl Into<String>) -> Self {
        self.use_all_contexts = Some(value.into());

        self
    }

    /// The page of options to return.
    #[must_use]
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);

        self
    }

    /// A list of project IDs in a context.
    #[must_use]
    pub fn project_ids(mut self, value: impl Into<String>) -> Self {
        self.project_ids = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/2/customFields/{}/options", crate::core::encode_path_segment(&self.custom_field_id)),
        );

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.issue_type_ids {
            config.query.push(("issueTypeIds".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.query {
            config.query.push(("query".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.sort_by_option_name {
            config.query.push(("sortByOptionName".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.use_all_contexts {
            config.query.push(("useAllContexts".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.page {
            config.query.push(("page".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.project_ids {
            config.query.push(("projectIds".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages advance the page number. The stream ends at the last
    /// page, a known total, or an empty page.
    /// The stream also ends without an error at an empty page even if `total` promised more, since the
    /// listing can change while it is read.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<CustomFieldOption>> {
        let first = (self.page.unwrap_or(1), None::<i64>);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.page = Some(position.0);
            let requested = request.max_results;
            let page = request.send().await?;
            let skipped = position.1.unwrap_or_else(|| {
                let size = requested.unwrap_or_default().max(0);
                position.0.saturating_sub(1).max(0).saturating_mul(size)
            });
            let items = page.options.unwrap_or_default();
            let count = items.len() as i64;
            Ok(crate::core::PageStep::new(
                items,
                (count > 0 && page.total.is_none_or(|total| skipped.saturating_add(count) < total))
                    .then_some((position.0.saturating_add(1), Some(skipped.saturating_add(count)))),
            ))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<CustomFieldOptions> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetCustomFieldOptionsRequest, CustomFieldOptions);

/// Returns a list of all fields, both System and Custom
#[derive(Clone)]
pub struct GetFieldsRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetFieldsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/2/field".to_owned());

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<FieldDetails>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetFieldsRequest, Vec<FieldDetails>);

/// Creates a custom field using a definition
#[derive(Clone)]
pub struct CreateCustomFieldRequest<'a> {
    client: &'a crate::core::Client,
    custom_field_definition: CustomFieldDefinitionJson,
}

impl<'a> CreateCustomFieldRequest<'a> {
    fn new(client: &'a crate::core::Client, custom_field_definition: CustomFieldDefinitionJson) -> Self {
        Self { client, custom_field_definition }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/2/field".to_owned());

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.custom_field_definition)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<FieldDetails> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateCustomFieldRequest, FieldDetails);
