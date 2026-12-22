// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The ProjectClassificationLevels operations.
pub struct ProjectClassificationLevelsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ProjectClassificationLevelsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** Returns the consolidated classification configuration for a project's admin settings page.
    ///
    /// This includes permitted classification levels (with status), the project's default classification level, the organization's default classification level, and the container override setting.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** any **one** of the following is sufficient.
    ///
    ///  *  *Browse Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  *Administer jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_project_classification_config(
        &self,
        project_id_or_key: impl Into<String>,
    ) -> GetProjectClassificationConfigRequest<'a> {
        GetProjectClassificationConfigRequest::new(self.client, project_id_or_key)
    }

    /// **Experimental.** Returns the default data classification for a project.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** any **one** of the following is sufficient.
    ///
    ///  *  *Browse Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  *Administer jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_default_project_classification(
        &self,
        project_id_or_key: impl Into<String>,
    ) -> GetDefaultProjectClassificationRequest<'a> {
        GetDefaultProjectClassificationRequest::new(self.client, project_id_or_key)
    }

    /// **Experimental.** Updates the default data classification level for a project.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** any **one** of the following is sufficient.
    ///
    ///  *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  *Administer jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn update_default_project_classification(
        &self,
        project_id_or_key: impl Into<String>,
        update_default_project_classification: UpdateDefaultProjectClassification,
    ) -> UpdateDefaultProjectClassificationRequest<'a> {
        UpdateDefaultProjectClassificationRequest::new(
            self.client,
            project_id_or_key,
            update_default_project_classification,
        )
    }

    /// **Experimental.** Remove the default data classification level for a project.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** any **one** of the following is sufficient.
    ///
    ///  *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  *Administer jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn remove_default_project_classification(
        &self,
        project_id_or_key: impl Into<String>,
    ) -> RemoveDefaultProjectClassificationRequest<'a> {
        RemoveDefaultProjectClassificationRequest::new(self.client, project_id_or_key)
    }
}

/// **Experimental.** Returns the consolidated classification configuration for a project's admin settings page.
///
/// This includes permitted classification levels (with status), the project's default classification level, the organization's default classification level, and the container override setting.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** any **one** of the following is sufficient.
///
///  *  *Browse Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
///  *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
///  *  *Administer jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetProjectClassificationConfigRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
}

impl<'a> GetProjectClassificationConfigRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/api/3/project/{}/classification-config",
                crate::core::encode_path_segment(&self.project_id_or_key)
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

await_request!(GetProjectClassificationConfigRequest, ());

/// **Experimental.** Returns the default data classification for a project.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** any **one** of the following is sufficient.
///
///  *  *Browse Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
///  *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
///  *  *Administer jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetDefaultProjectClassificationRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
}

impl<'a> GetDefaultProjectClassificationRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/api/3/project/{}/classification-level/default",
                crate::core::encode_path_segment(&self.project_id_or_key)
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

await_request!(GetDefaultProjectClassificationRequest, ());

/// **Experimental.** Updates the default data classification level for a project.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** any **one** of the following is sufficient.
///
///  *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
///  *  *Administer jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct UpdateDefaultProjectClassificationRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
    update_default_project_classification: UpdateDefaultProjectClassification,
}

impl<'a> UpdateDefaultProjectClassificationRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        project_id_or_key: impl Into<String>,
        update_default_project_classification: UpdateDefaultProjectClassification,
    ) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into(), update_default_project_classification }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/api/3/project/{}/classification-level/default",
                crate::core::encode_path_segment(&self.project_id_or_key)
            ),
        );

        let body = match serde_json::to_value(&self.update_default_project_classification)? {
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

await_request!(UpdateDefaultProjectClassificationRequest, ());

/// **Experimental.** Remove the default data classification level for a project.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** any **one** of the following is sufficient.
///
///  *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
///  *  *Administer jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct RemoveDefaultProjectClassificationRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
}

impl<'a> RemoveDefaultProjectClassificationRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!(
                "/rest/api/3/project/{}/classification-level/default",
                crate::core::encode_path_segment(&self.project_id_or_key)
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

await_request!(RemoveDefaultProjectClassificationRequest, ());
