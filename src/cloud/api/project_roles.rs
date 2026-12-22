// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The ProjectRoles operations.
pub struct ProjectRolesService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ProjectRolesService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns a list of [project roles](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-roles/) for the project returning the name and self URL for each role.
    ///
    /// Note that all project roles are shared with all projects in Jira Cloud. See [Get all project roles](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-role/#api-rest-api-3-role-get) for more information.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for any project on the site or *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_project_roles(&self, project_id_or_key: impl Into<String>) -> GetProjectRolesRequest<'a> {
        GetProjectRolesRequest::new(self.client, project_id_or_key)
    }

    /// Returns a project role's details and actors associated with the project. The list of actors is sorted by display name.
    ///
    /// To check whether a user belongs to a role based on their group memberships, use [Get user](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-user/#api-rest-api-3-user-get) with the `groups` expand parameter selected. Then check whether the user keys and groups match with the actors returned for the project.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project or *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_project_role(&self, project_id_or_key: impl Into<String>, id: i64) -> GetProjectRoleRequest<'a> {
        GetProjectRoleRequest::new(self.client, project_id_or_key, id)
    }

    /// Returns all [project roles](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-roles/) and the details for each role. Note that the list of project roles is common to all projects.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg) or *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    pub fn get_project_role_details(&self, project_id_or_key: impl Into<String>) -> GetProjectRoleDetailsRequest<'a> {
        GetProjectRoleDetailsRequest::new(self.client, project_id_or_key)
    }

    /// Gets a list of all project roles, complete with project role details and default actors.
    ///
    /// ### About project roles ###
    ///
    /// [Project roles](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-roles/) are a flexible way to to associate users and groups with projects. In Jira Cloud, the list of project roles is shared globally with all projects, but each project can have a different set of actors associated with it (unlike groups, which have the same membership throughout all Jira applications).
    ///
    /// Project roles are used in [permission schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-permission-schemes/#api-rest-api-3-permissionscheme-get), [email notification schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-notification-schemes/#api-rest-api-3-notificationscheme-get), [issue security levels](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-security-schemes/#api-rest-api-3-issuesecurityschemes-get), [comment visibility](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-comment/#api-rest-api-3-comment-list-post), and workflow conditions.
    ///
    /// #### Members and actors ####
    ///
    /// In the Jira REST API, a member of a project role is called an *actor*. An *actor* is a group or user associated with a project role.
    ///
    /// Actors may be set as [default members](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-roles/#Specifying-'default-members'-for-a-project-role) of the project role or set at the project level:
    ///
    ///  *  Default actors: Users and groups that are assigned to the project role for all newly created projects. The default actors can be removed at the project level later if desired.
    ///  *  Actors: Users and groups that are associated with a project role for a project, which may differ from the default actors. This enables you to assign a user to different roles in different projects.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_all_project_roles(&self) -> GetAllProjectRolesRequest<'a> {
        GetAllProjectRolesRequest::new(self.client)
    }

    /// Creates a new project role with no [default actors](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-resolution/#api-rest-api-3-resolution-get). You can use the [Add default actors to project role](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-role/#api-rest-api-3-role-id-actors-post) operation to add default actors to the project role after creating it.
    ///
    /// *Note that although a new project role is available to all projects upon creation, any default actors that are associated with the project role are not added to projects that existed prior to the role being created.*<
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_project_role(
        &self,
        create_update_role_request: CreateUpdateRoleRequest,
    ) -> CreateProjectRoleRequest<'a> {
        CreateProjectRoleRequest::new(self.client, create_update_role_request)
    }

    /// Gets the project role details and the default actors associated with the role. The list of default actors is sorted by display name.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_project_role_by_id(&self, id: i64) -> GetProjectRoleByIdRequest<'a> {
        GetProjectRoleByIdRequest::new(self.client, id)
    }

    /// Updates either the project role's name or its description.
    ///
    /// You cannot update both the name and description at the same time using this operation. If you send a request with a name and a description only the name is updated.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn partial_update_project_role(
        &self,
        id: i64,
        create_update_role_request: CreateUpdateRoleRequest,
    ) -> PartialUpdateProjectRoleRequest<'a> {
        PartialUpdateProjectRoleRequest::new(self.client, id, create_update_role_request)
    }

    /// Updates the project role's name and description. You must include both a name and a description in the request.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn fully_update_project_role(
        &self,
        id: i64,
        create_update_role_request: CreateUpdateRoleRequest,
    ) -> FullyUpdateProjectRoleRequest<'a> {
        FullyUpdateProjectRoleRequest::new(self.client, id, create_update_role_request)
    }

    /// Deletes a project role. You must specify a replacement project role if you wish to delete a project role that is in use.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_project_role(&self, id: i64) -> DeleteProjectRoleRequest<'a> {
        DeleteProjectRoleRequest::new(self.client, id)
    }
}

/// Returns a list of [project roles](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-roles/) for the project returning the name and self URL for each role.
///
/// Note that all project roles are shared with all projects in Jira Cloud. See [Get all project roles](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-role/#api-rest-api-3-role-get) for more information.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for any project on the site or *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetProjectRolesRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
}

impl<'a> GetProjectRolesRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/project/{}/role", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<GetProjectRoles> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetProjectRolesRequest, GetProjectRoles);

/// Returns a project role's details and actors associated with the project. The list of actors is sorted by display name.
///
/// To check whether a user belongs to a role based on their group memberships, use [Get user](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-user/#api-rest-api-3-user-get) with the `groups` expand parameter selected. Then check whether the user keys and groups match with the actors returned for the project.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project or *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetProjectRoleRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
    id: i64,
    exclude_inactive_users: Option<bool>,
}

impl<'a> GetProjectRoleRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>, id: i64) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into(), id, exclude_inactive_users: None }
    }

    /// Exclude inactive users.
    #[must_use]
    pub fn exclude_inactive_users(mut self, value: bool) -> Self {
        self.exclude_inactive_users = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/api/3/project/{}/role/{}",
                crate::core::encode_path_segment(&self.project_id_or_key),
                self.id
            ),
        );

        if let Some(value) = &self.exclude_inactive_users {
            config.query.push(("excludeInactiveUsers".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ProjectRole> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetProjectRoleRequest, ProjectRole);

/// Returns all [project roles](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-roles/) and the details for each role. Note that the list of project roles is common to all projects.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg) or *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
#[derive(Clone)]
pub struct GetProjectRoleDetailsRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
    current_member: Option<bool>,
    exclude_connect_addons: Option<bool>,
    exclude_other_service_roles: Option<bool>,
}

impl<'a> GetProjectRoleDetailsRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self {
            client,
            project_id_or_key: project_id_or_key.into(),
            current_member: None,
            exclude_connect_addons: None,
            exclude_other_service_roles: None,
        }
    }

    /// Whether the roles should be filtered to include only those the user is assigned to.
    #[must_use]
    pub fn current_member(mut self, value: bool) -> Self {
        self.current_member = Some(value);

        self
    }

    #[must_use]
    pub fn exclude_connect_addons(mut self, value: bool) -> Self {
        self.exclude_connect_addons = Some(value);

        self
    }

    /// Do not return the default JSM company-managed space from CSM spaces, or the default CSM roles from JSM spaces.
    #[must_use]
    pub fn exclude_other_service_roles(mut self, value: bool) -> Self {
        self.exclude_other_service_roles = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/project/{}/roledetails", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        if let Some(value) = &self.current_member {
            config.query.push(("currentMember".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.exclude_connect_addons {
            config.query.push(("excludeConnectAddons".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.exclude_other_service_roles {
            config
                .query
                .push(("excludeOtherServiceRoles".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<ProjectRoleDetails>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetProjectRoleDetailsRequest, Vec<ProjectRoleDetails>);

/// Gets a list of all project roles, complete with project role details and default actors.
///
/// ### About project roles ###
///
/// [Project roles](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-roles/) are a flexible way to to associate users and groups with projects. In Jira Cloud, the list of project roles is shared globally with all projects, but each project can have a different set of actors associated with it (unlike groups, which have the same membership throughout all Jira applications).
///
/// Project roles are used in [permission schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-permission-schemes/#api-rest-api-3-permissionscheme-get), [email notification schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-notification-schemes/#api-rest-api-3-notificationscheme-get), [issue security levels](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-security-schemes/#api-rest-api-3-issuesecurityschemes-get), [comment visibility](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-comment/#api-rest-api-3-comment-list-post), and workflow conditions.
///
/// #### Members and actors ####
///
/// In the Jira REST API, a member of a project role is called an *actor*. An *actor* is a group or user associated with a project role.
///
/// Actors may be set as [default members](https://support.atlassian.com/jira-cloud-administration/docs/manage-project-roles/#Specifying-'default-members'-for-a-project-role) of the project role or set at the project level:
///
///  *  Default actors: Users and groups that are assigned to the project role for all newly created projects. The default actors can be removed at the project level later if desired.
///  *  Actors: Users and groups that are associated with a project role for a project, which may differ from the default actors. This enables you to assign a user to different roles in different projects.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetAllProjectRolesRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetAllProjectRolesRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/role".to_owned());

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<ProjectRole>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAllProjectRolesRequest, Vec<ProjectRole>);

/// Creates a new project role with no [default actors](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-resolution/#api-rest-api-3-resolution-get). You can use the [Add default actors to project role](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-role/#api-rest-api-3-role-id-actors-post) operation to add default actors to the project role after creating it.
///
/// *Note that although a new project role is available to all projects upon creation, any default actors that are associated with the project role are not added to projects that existed prior to the role being created.*<
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct CreateProjectRoleRequest<'a> {
    client: &'a crate::core::Client,
    create_update_role_request: CreateUpdateRoleRequest,
}

impl<'a> CreateProjectRoleRequest<'a> {
    fn new(client: &'a crate::core::Client, create_update_role_request: CreateUpdateRoleRequest) -> Self {
        Self { client, create_update_role_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/3/role".to_owned());

        let body = match serde_json::to_value(&self.create_update_role_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ProjectRole> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateProjectRoleRequest, ProjectRole);

/// Gets the project role details and the default actors associated with the role. The list of default actors is sorted by display name.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetProjectRoleByIdRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
}

impl<'a> GetProjectRoleByIdRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(crate::core::Method::GET, format!("/rest/api/3/role/{}", self.id));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ProjectRole> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetProjectRoleByIdRequest, ProjectRole);

/// Updates either the project role's name or its description.
///
/// You cannot update both the name and description at the same time using this operation. If you send a request with a name and a description only the name is updated.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct PartialUpdateProjectRoleRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    create_update_role_request: CreateUpdateRoleRequest,
}

impl<'a> PartialUpdateProjectRoleRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64, create_update_role_request: CreateUpdateRoleRequest) -> Self {
        Self { client, id, create_update_role_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, format!("/rest/api/3/role/{}", self.id));

        let body = match serde_json::to_value(&self.create_update_role_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ProjectRole> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(PartialUpdateProjectRoleRequest, ProjectRole);

/// Updates the project role's name and description. You must include both a name and a description in the request.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct FullyUpdateProjectRoleRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    create_update_role_request: CreateUpdateRoleRequest,
}

impl<'a> FullyUpdateProjectRoleRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64, create_update_role_request: CreateUpdateRoleRequest) -> Self {
        Self { client, id, create_update_role_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::PUT, format!("/rest/api/3/role/{}", self.id));

        let body = match serde_json::to_value(&self.create_update_role_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ProjectRole> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(FullyUpdateProjectRoleRequest, ProjectRole);

/// Deletes a project role. You must specify a replacement project role if you wish to delete a project role that is in use.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeleteProjectRoleRequest<'a> {
    client: &'a crate::core::Client,
    id: i64,
    swap: Option<i64>,
}

impl<'a> DeleteProjectRoleRequest<'a> {
    fn new(client: &'a crate::core::Client, id: i64) -> Self {
        Self { client, id, swap: None }
    }

    /// The ID of the project role that will replace the one being deleted. The swap will attempt to swap the role in schemes (notifications, permissions, issue security), workflows, worklogs and comments.
    #[must_use]
    pub fn swap(mut self, value: i64) -> Self {
        self.swap = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::DELETE, format!("/rest/api/3/role/{}", self.id));

        if let Some(value) = &self.swap {
            config.query.push(("swap".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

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

await_request!(DeleteProjectRoleRequest, ());
