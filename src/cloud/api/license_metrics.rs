// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

crate::open_enum! {
    /// The ID of the application, represents a specific version of Jira.
    pub enum GetApproximateApplicationLicenseCountRequestApplicationKey {
        JiraCore => "jira-core",
        JiraProductDiscovery => "jira-product-discovery",
        JiraSoftware => "jira-software",
        JiraServicedesk => "jira-servicedesk",
    }
}

/// The LicenseMetrics operations.
pub struct LicenseMetricsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> LicenseMetricsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** Returns licensing information about the Jira instance.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** None.
    pub fn get_license(&self) -> GetLicenseRequest<'a> {
        GetLicenseRequest::new(self.client)
    }

    /// **Experimental.** Returns the approximate number of user accounts across all Jira licenses. Note that this information is cached with a 7-day lifecycle and could be stale at the time of call.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_approximate_license_count(&self) -> GetApproximateLicenseCountRequest<'a> {
        GetApproximateLicenseCountRequest::new(self.client)
    }

    /// **Experimental.** Returns the total approximate number of user accounts for a single Jira license. Note that this information is cached with a 7-day lifecycle and could be stale at the time of call.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_approximate_application_license_count(
        &self,
        application_key: impl Into<GetApproximateApplicationLicenseCountRequestApplicationKey>,
    ) -> GetApproximateApplicationLicenseCountRequest<'a> {
        GetApproximateApplicationLicenseCountRequest::new(self.client, application_key)
    }
}

/// **Experimental.** Returns licensing information about the Jira instance.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** None.
#[derive(Clone)]
pub struct GetLicenseRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetLicenseRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/instance/license".to_owned());

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<License> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetLicenseRequest, License);

/// **Experimental.** Returns the approximate number of user accounts across all Jira licenses. Note that this information is cached with a 7-day lifecycle and could be stale at the time of call.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetApproximateLicenseCountRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetApproximateLicenseCountRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/api/3/license/approximateLicenseCount".to_owned(),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<LicenseMetric> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetApproximateLicenseCountRequest, LicenseMetric);

/// **Experimental.** Returns the total approximate number of user accounts for a single Jira license. Note that this information is cached with a 7-day lifecycle and could be stale at the time of call.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetApproximateApplicationLicenseCountRequest<'a> {
    client: &'a crate::core::Client,
    application_key: GetApproximateApplicationLicenseCountRequestApplicationKey,
}

impl<'a> GetApproximateApplicationLicenseCountRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        application_key: impl Into<GetApproximateApplicationLicenseCountRequestApplicationKey>,
    ) -> Self {
        Self { client, application_key: application_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/api/3/license/approximateLicenseCount/product/{}",
                crate::core::encode_path_segment(self.application_key.as_str())
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<LicenseMetric> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetApproximateApplicationLicenseCountRequest, LicenseMetric);
