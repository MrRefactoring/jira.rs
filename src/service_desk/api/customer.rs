// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The Customer operations.
pub struct CustomerService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> CustomerService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// This method adds a customer to the Jira Service Management instance by passing a JSON file including an email address and display name. The display name does not need to be unique. The record's identifiers, `name` and `key`, are automatically generated from the request details.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/service-desk/rest/intro#permissions) required**: Jira Administrator Global permission
    pub fn create_customer(&self, customer_create: CustomerCreate) -> CreateCustomerRequest<'a> {
        CreateCustomerRequest::new(self.client, customer_create)
    }

    /// Creates a customer account on behalf of jsd-nutmeg.
    ///
    /// This endpoint is restricted to jsd-nutmeg via ASAP authentication. It provides the same capability as the public `POST /servicedeskapi/customer` endpoint, but does not require a User Context Token (UCT) or Connect app user — authorization is enforced entirely via the ASAP token.
    ///
    /// No user permission checks are performed; `null` is passed as the acting user to bypass the permission check in the underlying service.
    pub fn create_customer_skipping_permission_check(
        &self,
        customer_create: CustomerCreate,
    ) -> CreateCustomerSkippingPermissionCheckRequest<'a> {
        CreateCustomerSkippingPermissionCheckRequest::new(self.client, customer_create)
    }

    /// This method revokes portal-only access for a particular user, removing their ability to log in to the Jira Service Management customer portal as a portal-only user. After revocation, the user cannot submit or view requests through the portal.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/service-desk/rest/intro#permissions) required:** Site administration (that is, member of the *site-admin* [group](https://confluence.atlassian.com/x/24xjL)).
    pub fn revoke_portal_only_access_for_user(
        &self,
        account_id: impl Into<String>,
    ) -> RevokePortalOnlyAccessForUserRequest<'a> {
        RevokePortalOnlyAccessForUserRequest::new(self.client, account_id)
    }
}

/// This method adds a customer to the Jira Service Management instance by passing a JSON file including an email address and display name. The display name does not need to be unique. The record's identifiers, `name` and `key`, are automatically generated from the request details.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/service-desk/rest/intro#permissions) required**: Jira Administrator Global permission
#[derive(Clone)]
pub struct CreateCustomerRequest<'a> {
    client: &'a crate::core::Client,
    strict_conflict_status_code: Option<bool>,
    customer_create: CustomerCreate,
}

impl<'a> CreateCustomerRequest<'a> {
    fn new(client: &'a crate::core::Client, customer_create: CustomerCreate) -> Self {
        Self { client, customer_create, strict_conflict_status_code: None }
    }

    /// Optional boolean flag to return 409 Conflict status code for duplicate customer creation request
    #[must_use]
    pub fn strict_conflict_status_code(mut self, value: bool) -> Self {
        self.strict_conflict_status_code = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/servicedeskapi/customer".to_owned());

        if let Some(value) = &self.strict_conflict_status_code {
            config
                .query
                .push(("strictConflictStatusCode".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        let body = match serde_json::to_value(&self.customer_create)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<User> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateCustomerRequest, User);

/// Creates a customer account on behalf of jsd-nutmeg.
///
/// This endpoint is restricted to jsd-nutmeg via ASAP authentication. It provides the same capability as the public `POST /servicedeskapi/customer` endpoint, but does not require a User Context Token (UCT) or Connect app user — authorization is enforced entirely via the ASAP token.
///
/// No user permission checks are performed; `null` is passed as the acting user to bypass the permission check in the underlying service.
#[derive(Clone)]
pub struct CreateCustomerSkippingPermissionCheckRequest<'a> {
    client: &'a crate::core::Client,
    strict_conflict_status_code: Option<bool>,
    customer_create: CustomerCreate,
}

impl<'a> CreateCustomerSkippingPermissionCheckRequest<'a> {
    fn new(client: &'a crate::core::Client, customer_create: CustomerCreate) -> Self {
        Self { client, customer_create, strict_conflict_status_code: None }
    }

    /// Optional boolean flag; when `true`, returns 409 Conflict for duplicate email instead of the default 400.
    #[must_use]
    pub fn strict_conflict_status_code(mut self, value: bool) -> Self {
        self.strict_conflict_status_code = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            "/rest/servicedeskapi/customer/skip-permission-check".to_owned(),
        );

        if let Some(value) = &self.strict_conflict_status_code {
            config
                .query
                .push(("strictConflictStatusCode".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        let body = match serde_json::to_value(&self.customer_create)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<User> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(CreateCustomerSkippingPermissionCheckRequest, User);

/// This method revokes portal-only access for a particular user, removing their ability to log in to the Jira Service Management customer portal as a portal-only user. After revocation, the user cannot submit or view requests through the portal.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/service-desk/rest/intro#permissions) required:** Site administration (that is, member of the *site-admin* [group](https://confluence.atlassian.com/x/24xjL)).
#[derive(Clone)]
pub struct RevokePortalOnlyAccessForUserRequest<'a> {
    client: &'a crate::core::Client,
    account_id: String,
}

impl<'a> RevokePortalOnlyAccessForUserRequest<'a> {
    fn new(client: &'a crate::core::Client, account_id: impl Into<String>) -> Self {
        Self { client, account_id: account_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/rest/servicedeskapi/customer/user/{}/revoke-portal-only-access",
                crate::core::encode_path_segment(&self.account_id)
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

await_request!(RevokePortalOnlyAccessForUserRequest, ());
