// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

crate::open_enum! {
    pub enum GetScreensForFieldRequestExpandValue {
        Tab => "tab",
    }
}

crate::open_enum! {
    pub enum GetScreensRequestScope {
        Global => "GLOBAL",
        Template => "TEMPLATE",
        Project => "PROJECT",
    }
}

crate::open_enum! {
    /// [Order](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#ordering) the results by a field:
    ///
    ///  *  `id` Sorts by screen ID.
    ///  *  `name` Sorts by screen name.
    pub enum GetScreensRequestOrderBy {
        Name => "name",
        NameDescending => "-name",
        NameAscending => "+name",
        Id => "id",
        IdDescending => "-id",
        IdAscending => "+id",
    }
}

/// The Screens operations.
pub struct ScreensService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ScreensService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of the screens a field is used in.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_screens_for_field(&self, field_id: impl Into<String>) -> GetScreensForFieldRequest<'a> {
        GetScreensForFieldRequest::new(self.client, field_id)
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of all screens or those specified by one or more screen IDs.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_screens(&self) -> GetScreensRequest<'a> {
        GetScreensRequest::new(self.client)
    }

    /// **Experimental.** Creates a screen with a default field tab.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_screen(&self, screen_details: ScreenDetails) -> CreateScreenRequest<'a> {
        CreateScreenRequest::new(self.client, screen_details)
    }

    /// Adds a field to the default tab of the default screen.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn add_field_to_default_screen(&self, field_id: impl Into<String>) -> AddFieldToDefaultScreenRequest<'a> {
        AddFieldToDefaultScreenRequest::new(self.client, field_id)
    }

    /// **Experimental.** Updates a screen. Only screens used in classic projects can be updated.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_screen(&self, screen_id: i64, update_screen_details: UpdateScreenDetails) -> UpdateScreenRequest<'a> {
        UpdateScreenRequest::new(self.client, screen_id, update_screen_details)
    }

    /// **Experimental.** Deletes a screen. A screen cannot be deleted if it is used in a screen scheme, workflow, or workflow draft.
    ///
    /// Only screens used in classic projects can be deleted.
    pub fn delete_screen(&self, screen_id: i64) -> DeleteScreenRequest<'a> {
        DeleteScreenRequest::new(self.client, screen_id)
    }

    /// Returns the fields that can be added to a tab on a screen.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_available_screen_fields(&self, screen_id: i64) -> GetAvailableScreenFieldsRequest<'a> {
        GetAvailableScreenFieldsRequest::new(self.client, screen_id)
    }
}

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of the screens a field is used in.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetScreensForFieldRequest<'a> {
    client: &'a crate::core::Client,
    field_id: String,
    start_at: Option<i64>,
    max_results: Option<i64>,
    expand: Option<Vec<GetScreensForFieldRequestExpandValue>>,
}

impl<'a> GetScreensForFieldRequest<'a> {
    fn new(client: &'a crate::core::Client, field_id: impl Into<String>) -> Self {
        Self { client, field_id: field_id.into(), start_at: None, max_results: None, expand: None }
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

    /// Use [expand](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#expansion) to include additional information about screens in the response. This parameter accepts `tab` which returns details about the screen tabs the field is used in.
    #[must_use]
    pub fn expand(mut self, value: impl IntoIterator<Item = impl Into<GetScreensForFieldRequestExpandValue>>) -> Self {
        self.expand = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/field/{}/screens", crate::core::encode_path_segment(&self.field_id)),
        );

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<ScreenWithTab>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<ScreenWithTab>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetScreensForFieldRequest, Page<ScreenWithTab>);

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of all screens or those specified by one or more screen IDs.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetScreensRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    id: Option<Vec<i64>>,
    query_string: Option<String>,
    scope: Option<Vec<GetScreensRequestScope>>,
    order_by: Option<GetScreensRequestOrderBy>,
}

impl<'a> GetScreensRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, start_at: None, max_results: None, id: None, query_string: None, scope: None, order_by: None }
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

    /// The list of screen IDs. To include multiple IDs, provide an ampersand-separated list. For example, `id=10000&id=10001`.
    #[must_use]
    pub fn id(mut self, value: impl IntoIterator<Item = i64>) -> Self {
        self.id = Some(value.into_iter().collect());

        self
    }

    /// String used to perform a case-insensitive partial match with screen name.
    #[must_use]
    pub fn query_string(mut self, value: impl Into<String>) -> Self {
        self.query_string = Some(value.into());

        self
    }

    /// The scope filter string. To filter by multiple scope, provide an ampersand-separated list. For example, `scope=GLOBAL&scope=PROJECT`.
    #[must_use]
    pub fn scope(mut self, value: impl IntoIterator<Item = impl Into<GetScreensRequestScope>>) -> Self {
        self.scope = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// [Order](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#ordering) the results by a field:
    ///
    ///  *  `id` Sorts by screen ID.
    ///  *  `name` Sorts by screen name.
    #[must_use]
    pub fn order_by(mut self, value: impl Into<GetScreensRequestOrderBy>) -> Self {
        self.order_by = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/screens".to_owned());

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

        if let Some(value) = &self.scope {
            config.query.push(("scope".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.order_by {
            config.query.push(("orderBy".to_owned(), crate::core::QueryValue::from_serializable(value)?));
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
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<Screen>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<Screen>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetScreensRequest, Page<Screen>);

/// **Experimental.** Creates a screen with a default field tab.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct CreateScreenRequest<'a> {
    client: &'a crate::core::Client,
    screen_details: ScreenDetails,
}

impl<'a> CreateScreenRequest<'a> {
    fn new(client: &'a crate::core::Client, screen_details: ScreenDetails) -> Self {
        Self { client, screen_details }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/3/screens".to_owned());

        let body = match serde_json::to_value(&self.screen_details)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Screen> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateScreenRequest, Screen);

/// Adds a field to the default tab of the default screen.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct AddFieldToDefaultScreenRequest<'a> {
    client: &'a crate::core::Client,
    field_id: String,
}

impl<'a> AddFieldToDefaultScreenRequest<'a> {
    fn new(client: &'a crate::core::Client, field_id: impl Into<String>) -> Self {
        Self { client, field_id: field_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/screens/addToDefault/{}", crate::core::encode_path_segment(&self.field_id)),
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

await_request!(AddFieldToDefaultScreenRequest, ());

/// **Experimental.** Updates a screen. Only screens used in classic projects can be updated.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct UpdateScreenRequest<'a> {
    client: &'a crate::core::Client,
    screen_id: i64,
    update_screen_details: UpdateScreenDetails,
}

impl<'a> UpdateScreenRequest<'a> {
    fn new(client: &'a crate::core::Client, screen_id: i64, update_screen_details: UpdateScreenDetails) -> Self {
        Self { client, screen_id, update_screen_details }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/screens/{}", self.screen_id),
        );

        let body = match serde_json::to_value(&self.update_screen_details)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Screen> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateScreenRequest, Screen);

/// **Experimental.** Deletes a screen. A screen cannot be deleted if it is used in a screen scheme, workflow, or workflow draft.
///
/// Only screens used in classic projects can be deleted.
#[derive(Clone)]
pub struct DeleteScreenRequest<'a> {
    client: &'a crate::core::Client,
    screen_id: i64,
}

impl<'a> DeleteScreenRequest<'a> {
    fn new(client: &'a crate::core::Client, screen_id: i64) -> Self {
        Self { client, screen_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/screens/{}", self.screen_id),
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

await_request!(DeleteScreenRequest, ());

/// Returns the fields that can be added to a tab on a screen.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetAvailableScreenFieldsRequest<'a> {
    client: &'a crate::core::Client,
    screen_id: i64,
}

impl<'a> GetAvailableScreenFieldsRequest<'a> {
    fn new(client: &'a crate::core::Client, screen_id: i64) -> Self {
        Self { client, screen_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/screens/{}/availableFields", self.screen_id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<ScreenableField>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAvailableScreenFieldsRequest, Vec<ScreenableField>);
