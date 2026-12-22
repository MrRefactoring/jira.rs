// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The ProjectTemplates operations.
pub struct ProjectTemplatesService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ProjectTemplatesService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Creates a project based on a custom template provided in the request.
    ///
    /// The request body should contain the project details and the capabilities that comprise the project:
    ///
    ///  *  `details` \- represents the project details settings
    ///  *  `template` \- represents a list of capabilities responsible for creating specific parts of a project
    ///
    /// A capability is defined as a unit of configuration for the project you want to create.
    ///
    /// This operation is:
    ///
    ///  *  [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `Location` link in the response header to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain subsequent updates.
    ///
    /// ***Note: This API is only supported for Jira Enterprise edition.***
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_project_with_custom_template(
        &self,
        project_custom_template_create_request_dto: ProjectCustomTemplateCreateRequestDTO,
    ) -> CreateProjectWithCustomTemplateRequest<'a> {
        CreateProjectWithCustomTemplateRequest::new(self.client, project_custom_template_create_request_dto)
    }

    /// **Experimental.** Edit custom template
    ///
    /// This API endpoint allows you to edit an existing customised template.
    ///
    /// ***Note: Custom Templates are only supported for Jira Enterprise edition.***
    pub fn edit_template(&self, edit_template_request: EditTemplateRequest) -> ProjectTemplatesEditTemplateRequest<'a> {
        ProjectTemplatesEditTemplateRequest::new(self.client, edit_template_request)
    }

    /// **Experimental.** Get custom template
    ///
    /// This API endpoint allows you to get a live custom project template details by either templateKey or projectId
    ///
    /// ***Note: Custom Templates are only supported for Jira Enterprise edition.***
    pub fn live_template(&self) -> LiveTemplateRequest<'a> {
        LiveTemplateRequest::new(self.client)
    }

    /// **Experimental.** Remove custom template
    ///
    /// This API endpoint allows you to remove a specified customised template
    ///
    /// ***Note: Custom Templates are only supported for Jira Enterprise edition.***
    pub fn remove_template(&self, template_key: impl Into<String>) -> RemoveTemplateRequest<'a> {
        RemoveTemplateRequest::new(self.client, template_key)
    }

    /// **Experimental.** Save custom template
    ///
    /// This API endpoint allows you to save a customised template
    ///
    /// ***Note: Custom Templates are only supported for Jira Enterprise edition.***
    pub fn save_template(&self, save_template_request: SaveTemplateRequest) -> ProjectTemplatesSaveTemplateRequest<'a> {
        ProjectTemplatesSaveTemplateRequest::new(self.client, save_template_request)
    }
}

/// Creates a project based on a custom template provided in the request.
///
/// The request body should contain the project details and the capabilities that comprise the project:
///
///  *  `details` \- represents the project details settings
///  *  `template` \- represents a list of capabilities responsible for creating specific parts of a project
///
/// A capability is defined as a unit of configuration for the project you want to create.
///
/// This operation is:
///
///  *  [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `Location` link in the response header to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain subsequent updates.
///
/// ***Note: This API is only supported for Jira Enterprise edition.***
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct CreateProjectWithCustomTemplateRequest<'a> {
    client: &'a crate::core::Client,
    project_custom_template_create_request_dto: ProjectCustomTemplateCreateRequestDTO,
}

impl<'a> CreateProjectWithCustomTemplateRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        project_custom_template_create_request_dto: ProjectCustomTemplateCreateRequestDTO,
    ) -> Self {
        Self { client, project_custom_template_create_request_dto }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/3/project-template".to_owned());

        let body = match serde_json::to_value(&self.project_custom_template_create_request_dto)? {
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

await_request!(CreateProjectWithCustomTemplateRequest, ());

/// **Experimental.** Edit custom template
///
/// This API endpoint allows you to edit an existing customised template.
///
/// ***Note: Custom Templates are only supported for Jira Enterprise edition.***
#[derive(Clone)]
pub struct ProjectTemplatesEditTemplateRequest<'a> {
    client: &'a crate::core::Client,
    edit_template_request: EditTemplateRequest,
}

impl<'a> ProjectTemplatesEditTemplateRequest<'a> {
    fn new(client: &'a crate::core::Client, edit_template_request: EditTemplateRequest) -> Self {
        Self { client, edit_template_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            "/rest/api/3/project-template/edit-template".to_owned(),
        );

        let body = match serde_json::to_value(&self.edit_template_request)? {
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

await_request!(ProjectTemplatesEditTemplateRequest, ());

/// **Experimental.** Get custom template
///
/// This API endpoint allows you to get a live custom project template details by either templateKey or projectId
///
/// ***Note: Custom Templates are only supported for Jira Enterprise edition.***
#[derive(Clone)]
pub struct LiveTemplateRequest<'a> {
    client: &'a crate::core::Client,
    project_id: Option<String>,
    template_key: Option<String>,
}

impl<'a> LiveTemplateRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, project_id: None, template_key: None }
    }

    /// optional - The project key linked to the custom template to retrieve
    #[must_use]
    pub fn project_id(mut self, value: impl Into<String>) -> Self {
        self.project_id = Some(value.into());

        self
    }

    /// optional - The key of the custom template to retrieve
    #[must_use]
    pub fn template_key(mut self, value: impl Into<String>) -> Self {
        self.template_key = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/api/3/project-template/live-template".to_owned(),
        );

        if let Some(value) = &self.project_id {
            config.query.push(("projectId".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.template_key {
            config.query.push(("templateKey".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ProjectTemplateModel> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(LiveTemplateRequest, ProjectTemplateModel);

/// **Experimental.** Remove custom template
///
/// This API endpoint allows you to remove a specified customised template
///
/// ***Note: Custom Templates are only supported for Jira Enterprise edition.***
#[derive(Clone)]
pub struct RemoveTemplateRequest<'a> {
    client: &'a crate::core::Client,
    template_key: String,
}

impl<'a> RemoveTemplateRequest<'a> {
    fn new(client: &'a crate::core::Client, template_key: impl Into<String>) -> Self {
        Self { client, template_key: template_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            "/rest/api/3/project-template/remove-template".to_owned(),
        );

        config.query.push(("templateKey".to_owned(), crate::core::QueryValue::Scalar(self.template_key.clone())));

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

await_request!(RemoveTemplateRequest, ());

/// **Experimental.** Save custom template
///
/// This API endpoint allows you to save a customised template
///
/// ***Note: Custom Templates are only supported for Jira Enterprise edition.***
#[derive(Clone)]
pub struct ProjectTemplatesSaveTemplateRequest<'a> {
    client: &'a crate::core::Client,
    save_template_request: SaveTemplateRequest,
}

impl<'a> ProjectTemplatesSaveTemplateRequest<'a> {
    fn new(client: &'a crate::core::Client, save_template_request: SaveTemplateRequest) -> Self {
        Self { client, save_template_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            "/rest/api/3/project-template/save-template".to_owned(),
        );

        let body = match serde_json::to_value(&self.save_template_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<SaveTemplateResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(ProjectTemplatesSaveTemplateRequest, SaveTemplateResponse);
