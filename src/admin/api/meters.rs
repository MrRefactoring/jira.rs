// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The Meters operations.
pub struct MetersService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> MetersService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Lists active meters provisioned for the organization.
    ///
    /// - The optional `key` filter selects a specific meter, such as `rovo-credits`.
    /// - Results are not paginated; the `links` object contains only `self`.
    ///
    /// Learn how to find the Rovo credits meter with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/find-the-rovo-credits-meter/).
    ///
    /// **Note:** This API currently returns only the `rovo-credits` meter.
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
    pub fn list_meters(&self, org_id: impl Into<String>) -> ListMetersRequest<'a> {
        ListMetersRequest::new(self.client, org_id)
    }

    /// Returns the meter by ID.
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
    pub fn get_meter(&self, org_id: impl Into<String>, meter_id: impl Into<String>) -> GetMeterRequest<'a> {
        GetMeterRequest::new(self.client, org_id, meter_id)
    }

    /// Returns allowance and usage for the current billing period.
    ///
    /// Learn how to check your organization's allowance and usage with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/check-organization-allowance-and-usage/).
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
    pub fn get_meter_summary(
        &self,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
    ) -> GetMeterSummaryRequest<'a> {
        GetMeterSummaryRequest::new(self.client, org_id, meter_id)
    }

    /// Returns one usage record for every well-formed ID, in request order, preserving duplicates.
    ///
    /// - An account with no recorded usage returns `usage` as `0`. If it also has no configured limit,
    ///   `limit` and `balance` are `null`, and `usageState` is `WITHIN_LIMIT`.
    /// - The request doesn’t check that an account exists, or whether a meter supports limits.
    /// - If any account ID is malformed, the entire request is rejected.
    /// - If the results can’t be retrieved right now, the request returns `service-unavailable` and no results.
    ///
    /// Learn how to check usage and limits in batches with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/check-usage-and-limits-in-batches/).
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
    pub fn search_account_meter_usage(
        &self,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_meter_usage_search_request: AccountMeterUsageSearchRequest,
    ) -> SearchAccountMeterUsageRequest<'a> {
        SearchAccountMeterUsageRequest::new(self.client, org_id, meter_id, account_meter_usage_search_request)
    }

    /// Returns configured limits for the requested account IDs in request order, including one
    /// item per duplicate ID.
    ///
    /// - Accounts without a limit are omitted from the response.
    /// - If any account ID is malformed, the entire request is rejected with `invalid-account`.
    /// - If the results can’t be retrieved right now, the request returns `service-unavailable` and no results.
    ///
    /// Learn how to check usage and limits in batches with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/check-usage-and-limits-in-batches/).
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
    pub fn search_account_meter_limits(
        &self,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_meter_usage_search_request: AccountMeterUsageSearchRequest,
    ) -> SearchAccountMeterLimitsRequest<'a> {
        SearchAccountMeterLimitsRequest::new(self.client, org_id, meter_id, account_meter_usage_search_request)
    }

    /// Lists configured account limits.
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
    pub fn list_account_meter_limits(
        &self,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
    ) -> ListAccountMeterLimitsRequest<'a> {
        ListAccountMeterLimitsRequest::new(self.client, org_id, meter_id)
    }

    /// Sets limits for multiple accounts in a single batch (between 1 and 50 rows).
    ///
    /// - Duplicate account IDs cause the entire request to be rejected before any writes occur.
    /// - Rows apply independently, and processed batches always return `207`, even when all rows succeed.
    /// - Results preserve the request order. Each item returns a `status` of `SUCCESS` (with `result`)
    ///   or `FAILURE` (with `error`). The `status` field represents the row outcome. It isn’t an HTTP status code.
    /// - Accounts that don't exist fail their respective rows with `404` (`account-not-found`).
    /// - If a request returns `503`, partial writes may have occurred; retrying the batch with the same
    ///   absolute limits is safe (idempotent).
    ///
    /// Learn how to set limits for multiple accounts in one request with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/set-limits-for-multiple-accounts/).
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `write:meters:admin`
    pub fn set_account_meter_limits(
        &self,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        ubp_set_limits_request: UbpSetLimitsRequest,
    ) -> SetAccountMeterLimitsRequest<'a> {
        SetAccountMeterLimitsRequest::new(self.client, org_id, meter_id, ubp_set_limits_request)
    }

    /// Removes limits for multiple accounts in a single batch (between 1 and 50 rows), without deleting usage.
    ///
    /// - Duplicate account IDs cause the entire request to be rejected before any limits are removed.
    /// - Rows apply independently, and processed batches always return `207`, even when all rows succeed.
    /// - Results preserve the request order. Each item returns a `status` of `SUCCESS` or `FAILURE` (with `error`).
    ///   The `status` field represents the row outcome. It isn’t an HTTP status code.
    /// - A row fails with `404` (`limit-not-found`) if the account has no configured limit or doesn’t exist.
    ///   A malformed account ID fails only its row with `400` (`invalid-account`).
    /// - If the whole request returns `503`, some limits may already have been removed. You can safely retry
    ///   the batch. A row whose limit was removed on the first attempt can return `FAILURE` with `404`
    ///   (`limit-not-found`) on retry. Treat that limit as already removed and omit the row from further retries.
    /// - Removing a usage limit does not bypass organization-level or system limits.
    ///
    /// Learn how to delete limits for multiple accounts in one request with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/delete-limits-for-multiple-accounts/).
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `delete:meters:admin`
    pub fn delete_account_meter_limits(
        &self,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        ubp_delete_limits_request: UbpDeleteLimitsRequest,
    ) -> DeleteAccountMeterLimitsRequest<'a> {
        DeleteAccountMeterLimitsRequest::new(self.client, org_id, meter_id, ubp_delete_limits_request)
    }

    /// Returns the configured limit, or `limit-not-found` if the account has no usage limit.
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
    pub fn get_account_meter_limit(
        &self,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_id: impl Into<String>,
    ) -> GetAccountMeterLimitRequest<'a> {
        GetAccountMeterLimitRequest::new(self.client, org_id, meter_id, account_id)
    }

    /// Creates or replaces an absolute integer limit of at least 25 for an existing account.
    ///
    /// - Accounts that don't exist return a `404` (`account-not-found`); malformed IDs return a `400`
    ///   (`invalid-account`).
    /// - The request doesn't check if an account has organization membership or Atlassian app access.
    /// - Setting a limit higher than the organization limit won't cause the request to fail.
    /// - Repeating the same value is safe.
    ///
    /// Learn how to check an account's usage and raise its limit with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/check-account-usage-and-raise-limit/).
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `write:meters:admin`
    pub fn set_account_meter_limit(
        &self,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_id: impl Into<String>,
        ubp_set_limit_request: UbpSetLimitRequest,
    ) -> SetAccountMeterLimitRequest<'a> {
        SetAccountMeterLimitRequest::new(self.client, org_id, meter_id, account_id, ubp_set_limit_request)
    }

    /// Removes the account's usage limit without deleting usage.
    ///
    /// - An account with no usage limit, including one already removed, returns `limit-not-found`.
    /// - Removing a usage limit does not bypass organization-level or system limits.
    ///
    /// Learn how to delete an account's limit with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/delete-account-limit/).
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `delete:meters:admin`
    pub fn delete_account_meter_limit(
        &self,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_id: impl Into<String>,
    ) -> DeleteAccountMeterLimitRequest<'a> {
        DeleteAccountMeterLimitRequest::new(self.client, org_id, meter_id, account_id)
    }

    /// Lists accounts in the current billing period with a usage above zero. The request doesn’t check that a meter supports limits.
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
    pub fn list_account_meter_usage(
        &self,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
    ) -> ListAccountMeterUsageRequest<'a> {
        ListAccountMeterUsageRequest::new(self.client, org_id, meter_id)
    }

    /// Returns an account’s details for the current billing period, including recorded usage and
    /// any configured limit.
    ///
    /// - An account with no recorded usage or configured limit returns `usage` as `0`, and both `limit`
    ///   and `balance` as `null`.
    /// - The request doesn’t check that an account is active, or whether a meter supports limits.
    ///
    /// Learn how to check an account's usage and raise its limit with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/check-account-usage-and-raise-limit/).
    ///
    /// #### Scopes
    /// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
    pub fn get_account_meter_usage(
        &self,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_id: impl Into<String>,
    ) -> GetAccountMeterUsageRequest<'a> {
        GetAccountMeterUsageRequest::new(self.client, org_id, meter_id, account_id)
    }
}

/// Lists active meters provisioned for the organization.
///
/// - The optional `key` filter selects a specific meter, such as `rovo-credits`.
/// - Results are not paginated; the `links` object contains only `self`.
///
/// Learn how to find the Rovo credits meter with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/find-the-rovo-credits-meter/).
///
/// **Note:** This API currently returns only the `rovo-credits` meter.
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
#[derive(Clone)]
pub struct ListMetersRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    key: Option<String>,
}

impl<'a> ListMetersRequest<'a> {
    fn new(client: &'a crate::core::Client, org_id: impl Into<String>) -> Self {
        Self { client, org_id: org_id.into(), key: None }
    }

    /// Filter by public meter key. Must be a single nonblank value.
    #[must_use]
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/admin/v1/orgs/{}/meters", crate::core::encode_path_segment(&self.org_id)),
        );

        if let Some(value) = &self.key {
            config.query.push(("key".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<MeterListResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(ListMetersRequest, MeterListResponse);

/// Returns the meter by ID.
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
#[derive(Clone)]
pub struct GetMeterRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
}

impl<'a> GetMeterRequest<'a> {
    fn new(client: &'a crate::core::Client, org_id: impl Into<String>, meter_id: impl Into<String>) -> Self {
        Self { client, org_id: org_id.into(), meter_id: meter_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/admin/v1/orgs/{}/meters/{}",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UbpMeterResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetMeterRequest, UbpMeterResponse);

/// Returns allowance and usage for the current billing period.
///
/// Learn how to check your organization's allowance and usage with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/check-organization-allowance-and-usage/).
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
#[derive(Clone)]
pub struct GetMeterSummaryRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
}

impl<'a> GetMeterSummaryRequest<'a> {
    fn new(client: &'a crate::core::Client, org_id: impl Into<String>, meter_id: impl Into<String>) -> Self {
        Self { client, org_id: org_id.into(), meter_id: meter_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/admin/v1/orgs/{}/meters/{}/summary",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UbpMeterSummaryResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetMeterSummaryRequest, UbpMeterSummaryResponse);

/// Returns one usage record for every well-formed ID, in request order, preserving duplicates.
///
/// - An account with no recorded usage returns `usage` as `0`. If it also has no configured limit,
///   `limit` and `balance` are `null`, and `usageState` is `WITHIN_LIMIT`.
/// - The request doesn’t check that an account exists, or whether a meter supports limits.
/// - If any account ID is malformed, the entire request is rejected.
/// - If the results can’t be retrieved right now, the request returns `service-unavailable` and no results.
///
/// Learn how to check usage and limits in batches with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/check-usage-and-limits-in-batches/).
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
#[derive(Clone)]
pub struct SearchAccountMeterUsageRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
    account_meter_usage_search_request: AccountMeterUsageSearchRequest,
}

impl<'a> SearchAccountMeterUsageRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_meter_usage_search_request: AccountMeterUsageSearchRequest,
    ) -> Self {
        Self { client, org_id: org_id.into(), meter_id: meter_id.into(), account_meter_usage_search_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!(
                "/admin/v1/orgs/{}/meters/{}/usage/search",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id)
            ),
        );

        let body = match serde_json::to_value(&self.account_meter_usage_search_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<AccountMeterUsageSearchResults> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SearchAccountMeterUsageRequest, AccountMeterUsageSearchResults);

/// Returns configured limits for the requested account IDs in request order, including one
/// item per duplicate ID.
///
/// - Accounts without a limit are omitted from the response.
/// - If any account ID is malformed, the entire request is rejected with `invalid-account`.
/// - If the results can’t be retrieved right now, the request returns `service-unavailable` and no results.
///
/// Learn how to check usage and limits in batches with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/check-usage-and-limits-in-batches/).
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
#[derive(Clone)]
pub struct SearchAccountMeterLimitsRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
    account_meter_usage_search_request: AccountMeterUsageSearchRequest,
}

impl<'a> SearchAccountMeterLimitsRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_meter_usage_search_request: AccountMeterUsageSearchRequest,
    ) -> Self {
        Self { client, org_id: org_id.into(), meter_id: meter_id.into(), account_meter_usage_search_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!(
                "/admin/v1/orgs/{}/meters/{}/limits/search",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id)
            ),
        );

        let body = match serde_json::to_value(&self.account_meter_usage_search_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<AccountMeterLimitSearchResults> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SearchAccountMeterLimitsRequest, AccountMeterLimitSearchResults);

/// Lists configured account limits.
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
#[derive(Clone)]
pub struct ListAccountMeterLimitsRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
    limit: Option<i64>,
    cursor: Option<String>,
}

impl<'a> ListAccountMeterLimitsRequest<'a> {
    fn new(client: &'a crate::core::Client, org_id: impl Into<String>, meter_id: impl Into<String>) -> Self {
        Self { client, org_id: org_id.into(), meter_id: meter_id.into(), limit: None, cursor: None }
    }

    /// Page size for the first page. Accepts 1–100 and defaults to 50. The cursor carries the page size to later pages, so don't send `limit` with `cursor`; it's ignored.
    #[must_use]
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);

        self
    }

    /// Opaque cursor carrying the original path, filters, sort and page size. Use it only on the path that issued it. Repeated filters or sort must match. Don't send `limit` with a cursor; it's ignored.
    #[must_use]
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/admin/v1/orgs/{}/meters/{}/limits",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id)
            ),
        );

        if let Some(value) = &self.limit {
            config.query.push(("limit".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.cursor {
            config.query.push(("cursor".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages follow the next cursor under `links`. The stream ends
    /// at the last page or when no next cursor remains.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<AccountMeterLimit>> {
        let first = self.cursor.clone();

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.cursor = position.clone();
            let page = request.send().await?;
            let items = page.data;
            Ok(crate::core::PageStep::cursor(
                items,
                &position,
                crate::core::cursor_from_url(page.links.next.clone())?.map(Some),
                false,
            ))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UbpLimitPage> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(ListAccountMeterLimitsRequest, UbpLimitPage);

/// Sets limits for multiple accounts in a single batch (between 1 and 50 rows).
///
/// - Duplicate account IDs cause the entire request to be rejected before any writes occur.
/// - Rows apply independently, and processed batches always return `207`, even when all rows succeed.
/// - Results preserve the request order. Each item returns a `status` of `SUCCESS` (with `result`)
///   or `FAILURE` (with `error`). The `status` field represents the row outcome. It isn’t an HTTP status code.
/// - Accounts that don't exist fail their respective rows with `404` (`account-not-found`).
/// - If a request returns `503`, partial writes may have occurred; retrying the batch with the same
///   absolute limits is safe (idempotent).
///
/// Learn how to set limits for multiple accounts in one request with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/set-limits-for-multiple-accounts/).
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `write:meters:admin`
#[derive(Clone)]
pub struct SetAccountMeterLimitsRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
    ubp_set_limits_request: UbpSetLimitsRequest,
}

impl<'a> SetAccountMeterLimitsRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        ubp_set_limits_request: UbpSetLimitsRequest,
    ) -> Self {
        Self { client, org_id: org_id.into(), meter_id: meter_id.into(), ubp_set_limits_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/admin/v1/orgs/{}/meters/{}/limits",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id)
            ),
        );

        let body = match serde_json::to_value(&self.ubp_set_limits_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UbpSetLimitsResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SetAccountMeterLimitsRequest, UbpSetLimitsResponse);

/// Removes limits for multiple accounts in a single batch (between 1 and 50 rows), without deleting usage.
///
/// - Duplicate account IDs cause the entire request to be rejected before any limits are removed.
/// - Rows apply independently, and processed batches always return `207`, even when all rows succeed.
/// - Results preserve the request order. Each item returns a `status` of `SUCCESS` or `FAILURE` (with `error`).
///   The `status` field represents the row outcome. It isn’t an HTTP status code.
/// - A row fails with `404` (`limit-not-found`) if the account has no configured limit or doesn’t exist.
///   A malformed account ID fails only its row with `400` (`invalid-account`).
/// - If the whole request returns `503`, some limits may already have been removed. You can safely retry
///   the batch. A row whose limit was removed on the first attempt can return `FAILURE` with `404`
///   (`limit-not-found`) on retry. Treat that limit as already removed and omit the row from further retries.
/// - Removing a usage limit does not bypass organization-level or system limits.
///
/// Learn how to delete limits for multiple accounts in one request with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/delete-limits-for-multiple-accounts/).
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `delete:meters:admin`
#[derive(Clone)]
pub struct DeleteAccountMeterLimitsRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
    ubp_delete_limits_request: UbpDeleteLimitsRequest,
}

impl<'a> DeleteAccountMeterLimitsRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        ubp_delete_limits_request: UbpDeleteLimitsRequest,
    ) -> Self {
        Self { client, org_id: org_id.into(), meter_id: meter_id.into(), ubp_delete_limits_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!(
                "/admin/v1/orgs/{}/meters/{}/limits/delete",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id)
            ),
        );

        let body = match serde_json::to_value(&self.ubp_delete_limits_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UbpDeleteLimitsResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(DeleteAccountMeterLimitsRequest, UbpDeleteLimitsResponse);

/// Returns the configured limit, or `limit-not-found` if the account has no usage limit.
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
#[derive(Clone)]
pub struct GetAccountMeterLimitRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
    account_id: String,
}

impl<'a> GetAccountMeterLimitRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_id: impl Into<String>,
    ) -> Self {
        Self { client, org_id: org_id.into(), meter_id: meter_id.into(), account_id: account_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/admin/v1/orgs/{}/meters/{}/limits/{}",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id),
                crate::core::encode_path_segment(&self.account_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UbpLimitResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAccountMeterLimitRequest, UbpLimitResponse);

/// Creates or replaces an absolute integer limit of at least 25 for an existing account.
///
/// - Accounts that don't exist return a `404` (`account-not-found`); malformed IDs return a `400`
///   (`invalid-account`).
/// - The request doesn't check if an account has organization membership or Atlassian app access.
/// - Setting a limit higher than the organization limit won't cause the request to fail.
/// - Repeating the same value is safe.
///
/// Learn how to check an account's usage and raise its limit with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/check-account-usage-and-raise-limit/).
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `write:meters:admin`
#[derive(Clone)]
pub struct SetAccountMeterLimitRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
    account_id: String,
    ubp_set_limit_request: UbpSetLimitRequest,
}

impl<'a> SetAccountMeterLimitRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_id: impl Into<String>,
        ubp_set_limit_request: UbpSetLimitRequest,
    ) -> Self {
        Self {
            client,
            org_id: org_id.into(),
            meter_id: meter_id.into(),
            account_id: account_id.into(),
            ubp_set_limit_request,
        }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!(
                "/admin/v1/orgs/{}/meters/{}/limits/{}",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id),
                crate::core::encode_path_segment(&self.account_id)
            ),
        );

        let body = match serde_json::to_value(&self.ubp_set_limit_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UbpLimitResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SetAccountMeterLimitRequest, UbpLimitResponse);

/// Removes the account's usage limit without deleting usage.
///
/// - An account with no usage limit, including one already removed, returns `limit-not-found`.
/// - Removing a usage limit does not bypass organization-level or system limits.
///
/// Learn how to delete an account's limit with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/delete-account-limit/).
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `delete:meters:admin`
#[derive(Clone)]
pub struct DeleteAccountMeterLimitRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
    account_id: String,
}

impl<'a> DeleteAccountMeterLimitRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_id: impl Into<String>,
    ) -> Self {
        Self { client, org_id: org_id.into(), meter_id: meter_id.into(), account_id: account_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!(
                "/admin/v1/orgs/{}/meters/{}/limits/{}",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id),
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

await_request!(DeleteAccountMeterLimitRequest, ());

/// Lists accounts in the current billing period with a usage above zero. The request doesn’t check that a meter supports limits.
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
#[derive(Clone)]
pub struct ListAccountMeterUsageRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
    limit: Option<i64>,
    cursor: Option<String>,
}

impl<'a> ListAccountMeterUsageRequest<'a> {
    fn new(client: &'a crate::core::Client, org_id: impl Into<String>, meter_id: impl Into<String>) -> Self {
        Self { client, org_id: org_id.into(), meter_id: meter_id.into(), limit: None, cursor: None }
    }

    /// Page size for the first page. Accepts 1–100 and defaults to 50. The cursor carries the page size to later pages, so don't send `limit` with `cursor`; it's ignored.
    #[must_use]
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);

        self
    }

    /// Opaque cursor carrying the original path, filters, sort and page size. Use it only on the path that issued it. Repeated filters or sort must match. Don't send `limit` with a cursor; it's ignored.
    #[must_use]
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/admin/v1/orgs/{}/meters/{}/usage",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id)
            ),
        );

        if let Some(value) = &self.limit {
            config.query.push(("limit".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.cursor {
            config.query.push(("cursor".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages follow the next cursor under `links`. The stream ends
    /// at the last page or when no next cursor remains.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<AccountMeterUsage>> {
        let first = self.cursor.clone();

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.cursor = position.clone();
            let page = request.send().await?;
            let items = page.data;
            Ok(crate::core::PageStep::cursor(
                items,
                &position,
                crate::core::cursor_from_url(page.links.next.clone())?.map(Some),
                false,
            ))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UbpUsagePage> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(ListAccountMeterUsageRequest, UbpUsagePage);

/// Returns an account’s details for the current billing period, including recorded usage and
/// any configured limit.
///
/// - An account with no recorded usage or configured limit returns `usage` as `0`, and both `limit`
///   and `balance` as `null`.
/// - The request doesn’t check that an account is active, or whether a meter supports limits.
///
/// Learn how to check an account's usage and raise its limit with a detailed [tutorial](https://developer.atlassian.com/cloud/admin/organization/rovo-credits/check-account-usage-and-raise-limit/).
///
/// #### Scopes
/// **[Authorization scopes](https://developer.atlassian.com/cloud/admin/scopes/) required:** `read:meters:admin`
#[derive(Clone)]
pub struct GetAccountMeterUsageRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    meter_id: String,
    account_id: String,
}

impl<'a> GetAccountMeterUsageRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        meter_id: impl Into<String>,
        account_id: impl Into<String>,
    ) -> Self {
        Self { client, org_id: org_id.into(), meter_id: meter_id.into(), account_id: account_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/admin/v1/orgs/{}/meters/{}/usage/{}",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.meter_id),
                crate::core::encode_path_segment(&self.account_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UbpUsageResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAccountMeterUsageRequest, UbpUsageResponse);
