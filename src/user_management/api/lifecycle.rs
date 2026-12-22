// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The Lifecycle operations.
pub struct LifecycleService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> LifecycleService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Deactivate (block) the specified user account from logging into Atlassian. The permission to make use of this resource is exposed by the `lifecycle.enablement` privilege.
    /// You can optionally set a message associated with the block. If none is supplied, a default message will be used.
    pub fn deactivate_user(&self, account_id: AccountId) -> DeactivateUserRequest<'a> {
        DeactivateUserRequest::new(self.client, account_id)
    }

    /// Activates the specified user account. The permission to make use of this resource is exposed by the
    /// `lifecycle.enablement` privilege.
    ///
    /// User accounts that were deactivated due to US export controls cannot be reactivated using this API. If you believe
    /// the account was incorrectly blocked, please contact [Atlassian Support](https://support.atlassian.com/contact).
    ///
    /// User accounts that have been deleted need the deletion to be canceled before reactivating.
    pub fn activate_user(&self, account_id: AccountId) -> ActivateUserRequest<'a> {
        ActivateUserRequest::new(self.client, account_id)
    }

    /// This API will:
    /// - Delete a managed account from Atlassian Administration.
    /// - Withdraw complete access to all products and services listed in Atlassian Administration.
    /// - Remove reference to the account from all lists under Directory in Atlassian Administration.
    ///
    /// Specifications:
    /// - Deleting an account is permanent. If you think you’ll need the account again, we recommend you [deactivate](https://support.atlassian.com/user-management/docs/deactivate-a-managed-account/) it instead.
    /// - Before you permanently delete the account, you’ll have a 14-day grace period, during which the account will appear as temporarily deactivated.
    ///
    /// Learn more about [deleting a managed account](https://support.atlassian.com/user-management/docs/delete-a-managed-account/).
    ///
    /// Learn the fastest way to get the paramaters and delete account with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/user-management/delete-managed-account/#delete-account).
    ///
    /// The permission to make use of this resource is exposed by the `lifecycle.delete` privilege. Learn more about [Get user management permissions API](https://developer.atlassian.com/cloud/admin/user-management/rest/api-group-manage/#api-users-account-id-manage-get) to manage the specified user.
    pub fn delete_account(&self, account_id: AccountId) -> DeleteAccountRequest<'a> {
        DeleteAccountRequest::new(self.client, account_id)
    }

    /// This API will:
    ///  - Cancel the scheduled deletion of the specified managed account.
    ///  - Restore and activate the user’s account.
    ///
    ///  Specifications:
    ///  - You can cancel the deletion within the 14-day grace period of deleting a managed account. After that the account is permanently deleted.
    ///
    ///  The permission to make use of this resource is exposed by the `lifecycle.delete` privilege. Learn more about [Get user management permissions API](https://developer.atlassian.com/cloud/admin/user-management/rest/api-group-manage/#api-users-account-id-manage-get) to manage the specified user.
    pub fn cancel_account_deletion(&self, account_id: AccountId) -> CancelAccountDeletionRequest<'a> {
        CancelAccountDeletionRequest::new(self.client, account_id)
    }
}

/// Deactivate (block) the specified user account from logging into Atlassian. The permission to make use of this resource is exposed by the `lifecycle.enablement` privilege.
/// You can optionally set a message associated with the block. If none is supplied, a default message will be used.
#[derive(Clone)]
pub struct DeactivateUserRequest<'a> {
    client: &'a crate::core::Client,
    account_id: AccountId,
    message: Option<String>,
}

impl<'a> DeactivateUserRequest<'a> {
    fn new(client: &'a crate::core::Client, account_id: AccountId) -> Self {
        Self { client, account_id, message: None }
    }

    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/users/{}/manage/lifecycle/disable", crate::core::encode_path_segment(&self.account_id)),
        );

        let mut body = serde_json::Map::new();

        if let Some(value) = &self.message {
            body.insert("message".to_owned(), serde_json::to_value(value)?);
        }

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

await_request!(DeactivateUserRequest, ());

/// Activates the specified user account. The permission to make use of this resource is exposed by the
/// `lifecycle.enablement` privilege.
///
/// User accounts that were deactivated due to US export controls cannot be reactivated using this API. If you believe
/// the account was incorrectly blocked, please contact [Atlassian Support](https://support.atlassian.com/contact).
///
/// User accounts that have been deleted need the deletion to be canceled before reactivating.
#[derive(Clone)]
pub struct ActivateUserRequest<'a> {
    client: &'a crate::core::Client,
    account_id: AccountId,
}

impl<'a> ActivateUserRequest<'a> {
    fn new(client: &'a crate::core::Client, account_id: AccountId) -> Self {
        Self { client, account_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/users/{}/manage/lifecycle/enable", crate::core::encode_path_segment(&self.account_id)),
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

await_request!(ActivateUserRequest, ());

/// This API will:
/// - Delete a managed account from Atlassian Administration.
/// - Withdraw complete access to all products and services listed in Atlassian Administration.
/// - Remove reference to the account from all lists under Directory in Atlassian Administration.
///
/// Specifications:
/// - Deleting an account is permanent. If you think you’ll need the account again, we recommend you [deactivate](https://support.atlassian.com/user-management/docs/deactivate-a-managed-account/) it instead.
/// - Before you permanently delete the account, you’ll have a 14-day grace period, during which the account will appear as temporarily deactivated.
///
/// Learn more about [deleting a managed account](https://support.atlassian.com/user-management/docs/delete-a-managed-account/).
///
/// Learn the fastest way to get the paramaters and delete account with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/user-management/delete-managed-account/#delete-account).
///
/// The permission to make use of this resource is exposed by the `lifecycle.delete` privilege. Learn more about [Get user management permissions API](https://developer.atlassian.com/cloud/admin/user-management/rest/api-group-manage/#api-users-account-id-manage-get) to manage the specified user.
#[derive(Clone)]
pub struct DeleteAccountRequest<'a> {
    client: &'a crate::core::Client,
    account_id: AccountId,
}

impl<'a> DeleteAccountRequest<'a> {
    fn new(client: &'a crate::core::Client, account_id: AccountId) -> Self {
        Self { client, account_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/users/{}/manage/lifecycle/delete", crate::core::encode_path_segment(&self.account_id)),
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

await_request!(DeleteAccountRequest, ());

/// This API will:
///  - Cancel the scheduled deletion of the specified managed account.
///  - Restore and activate the user’s account.
///
///  Specifications:
///  - You can cancel the deletion within the 14-day grace period of deleting a managed account. After that the account is permanently deleted.
///
///  The permission to make use of this resource is exposed by the `lifecycle.delete` privilege. Learn more about [Get user management permissions API](https://developer.atlassian.com/cloud/admin/user-management/rest/api-group-manage/#api-users-account-id-manage-get) to manage the specified user.
#[derive(Clone)]
pub struct CancelAccountDeletionRequest<'a> {
    client: &'a crate::core::Client,
    account_id: AccountId,
}

impl<'a> CancelAccountDeletionRequest<'a> {
    fn new(client: &'a crate::core::Client, account_id: AccountId) -> Self {
        Self { client, account_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/users/{}/manage/lifecycle/cancel-delete", crate::core::encode_path_segment(&self.account_id)),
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

await_request!(CancelAccountDeletionRequest, ());
