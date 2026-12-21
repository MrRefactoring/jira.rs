// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The ScreenTabFields operations.
pub struct ScreenTabFieldsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ScreenTabFieldsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns all fields for a screen tab.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    ///  *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) when the project key is specified, providing that the screen is associated with the project through a Screen Scheme and Issue Type Screen Scheme.
    pub fn get_all_screen_tab_fields(&self, screen_id: i64, tab_id: i64) -> GetAllScreenTabFieldsRequest<'a> {
        GetAllScreenTabFieldsRequest::new(self.client, screen_id, tab_id)
    }

    /// Adds a field to a screen tab.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn add_screen_tab_field(
        &self,
        screen_id: i64,
        tab_id: i64,
        add_field: AddField,
    ) -> AddScreenTabFieldRequest<'a> {
        AddScreenTabFieldRequest::new(self.client, screen_id, tab_id, add_field)
    }

    /// Removes a field from a screen tab.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn remove_screen_tab_field(
        &self,
        screen_id: i64,
        tab_id: i64,
        id: impl Into<String>,
    ) -> RemoveScreenTabFieldRequest<'a> {
        RemoveScreenTabFieldRequest::new(self.client, screen_id, tab_id, id)
    }

    /// Moves a screen tab field.
    ///
    /// If `after` and `position` are provided in the request, `position` is ignored.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn move_screen_tab_field(
        &self,
        screen_id: i64,
        tab_id: i64,
        id: impl Into<String>,
        move_field: MoveField,
    ) -> MoveScreenTabFieldRequest<'a> {
        MoveScreenTabFieldRequest::new(self.client, screen_id, tab_id, id, move_field)
    }
}

/// Returns all fields for a screen tab.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
///  *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) when the project key is specified, providing that the screen is associated with the project through a Screen Scheme and Issue Type Screen Scheme.
#[derive(Clone)]
pub struct GetAllScreenTabFieldsRequest<'a> {
    client: &'a crate::core::Client,
    screen_id: i64,
    tab_id: i64,
    project_key: Option<String>,
}

impl<'a> GetAllScreenTabFieldsRequest<'a> {
    fn new(client: &'a crate::core::Client, screen_id: i64, tab_id: i64) -> Self {
        Self { client, screen_id, tab_id, project_key: None }
    }

    /// The key of the project.
    #[must_use]
    pub fn project_key(mut self, value: impl Into<String>) -> Self {
        self.project_key = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/screens/{}/tabs/{}/fields", self.screen_id, self.tab_id),
        );

        if let Some(value) = &self.project_key {
            config.query.push(("projectKey".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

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

await_request!(GetAllScreenTabFieldsRequest, Vec<ScreenableField>);

/// Adds a field to a screen tab.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct AddScreenTabFieldRequest<'a> {
    client: &'a crate::core::Client,
    screen_id: i64,
    tab_id: i64,
    skip_field_association: Option<bool>,
    add_field: AddField,
}

impl<'a> AddScreenTabFieldRequest<'a> {
    fn new(client: &'a crate::core::Client, screen_id: i64, tab_id: i64, add_field: AddField) -> Self {
        Self { client, screen_id, tab_id, add_field, skip_field_association: None }
    }

    #[must_use]
    pub fn skip_field_association(mut self, value: bool) -> Self {
        self.skip_field_association = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/screens/{}/tabs/{}/fields", self.screen_id, self.tab_id),
        );

        if let Some(value) = &self.skip_field_association {
            config.query.push(("skipFieldAssociation".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        let body = match serde_json::to_value(&self.add_field)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ScreenableField> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(AddScreenTabFieldRequest, ScreenableField);

/// Removes a field from a screen tab.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct RemoveScreenTabFieldRequest<'a> {
    client: &'a crate::core::Client,
    screen_id: i64,
    tab_id: i64,
    id: String,
}

impl<'a> RemoveScreenTabFieldRequest<'a> {
    fn new(client: &'a crate::core::Client, screen_id: i64, tab_id: i64, id: impl Into<String>) -> Self {
        Self { client, screen_id, tab_id, id: id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!(
                "/rest/api/3/screens/{}/tabs/{}/fields/{}",
                self.screen_id,
                self.tab_id,
                crate::core::encode_path_segment(&self.id)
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

await_request!(RemoveScreenTabFieldRequest, ());

/// Moves a screen tab field.
///
/// If `after` and `position` are provided in the request, `position` is ignored.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct MoveScreenTabFieldRequest<'a> {
    client: &'a crate::core::Client,
    screen_id: i64,
    tab_id: i64,
    id: String,
    move_field: MoveField,
}

impl<'a> MoveScreenTabFieldRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        screen_id: i64,
        tab_id: i64,
        id: impl Into<String>,
        move_field: MoveField,
    ) -> Self {
        Self { client, screen_id, tab_id, id: id.into(), move_field }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!(
                "/rest/api/3/screens/{}/tabs/{}/fields/{}/move",
                self.screen_id,
                self.tab_id,
                crate::core::encode_path_segment(&self.id)
            ),
        );

        let body = match serde_json::to_value(&self.move_field)? {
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

await_request!(MoveScreenTabFieldRequest, ());
