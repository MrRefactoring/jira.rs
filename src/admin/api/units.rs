// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

crate::open_enum! {
    /// Sorts the results in ascending (a-z) or descending (z-a) order by unit name.
    pub enum GetUnitsRequestSort {
        Ascending => "ascending",
        Descending => "descending",
    }
}

/// The Units operations.
pub struct UnitsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> UnitsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Gets the details of units in your organization.
    pub fn get_units(&self, org_id: impl Into<String>) -> GetUnitsRequest<'a> {
        GetUnitsRequest::new(self.client, org_id)
    }

    /// Creates units in the given organization. This is an asynchronous operation and returns a jobId. To check the job status, follow the status link returned in links.status.
    pub fn create_unit(
        &self,
        org_id: impl Into<String>,
        body: impl IntoIterator<Item = CreateUnitRequest>,
    ) -> UnitsCreateUnitRequest<'a> {
        UnitsCreateUnitRequest::new(self.client, org_id, body)
    }

    /// Retrieves the current status of an async unit job. This endpoint should be used in conjunction with the Create a Unit API to ensure a unit is successfully created.
    pub fn get_job_status(&self, org_id: impl Into<String>, job_id: impl Into<String>) -> GetJobStatusRequest<'a> {
        GetJobStatusRequest::new(self.client, org_id, job_id)
    }

    /// Gets the details of a unit.
    pub fn get_unit(&self, org_id: impl Into<String>, unit_id: impl Into<String>) -> GetUnitRequest<'a> {
        GetUnitRequest::new(self.client, org_id, unit_id)
    }

    /// Updates the details of a unit.
    pub fn update_unit(
        &self,
        org_id: impl Into<String>,
        unit_id: impl Into<String>,
        update_unit_request: UpdateUnitRequest,
    ) -> UnitsUpdateUnitRequest<'a> {
        UnitsUpdateUnitRequest::new(self.client, org_id, unit_id, update_unit_request)
    }
}

/// Gets the details of units in your organization.
#[derive(Clone)]
pub struct GetUnitsRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    name: Option<String>,
    cursor: Option<String>,
    limit: Option<i64>,
    sort: Option<GetUnitsRequestSort>,
}

impl<'a> GetUnitsRequest<'a> {
    fn new(client: &'a crate::core::Client, org_id: impl Into<String>) -> Self {
        Self { client, org_id: org_id.into(), name: None, cursor: None, limit: None, sort: None }
    }

    /// A name search key. Used to filter the list of units. Units are matched by partial name, ie. *&lt;search term&gt;*
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());

        self
    }

    /// The page token cursor indicating a page of units to retrieve. This token is provided in previous responses.
    #[must_use]
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());

        self
    }

    /// The number of units to include in a page. Maximum 100. Defaults to 20.
    #[must_use]
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);

        self
    }

    /// Sorts the results in ascending (a-z) or descending (z-a) order by unit name.
    #[must_use]
    pub fn sort(mut self, value: impl Into<GetUnitsRequestSort>) -> Self {
        self.sort = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/admin/v1/orgs/{}/units", crate::core::encode_path_segment(&self.org_id)),
        );

        if let Some(value) = &self.name {
            config.query.push(("name".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.cursor {
            config.query.push(("cursor".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.limit {
            config.query.push(("limit".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.sort {
            config.query.push(("sort".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        Ok(config)
    }

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages follow the next cursor under `links`. The stream ends
    /// at the last page or when no next cursor remains.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<Unit>> {
        let first = self.cursor.clone();

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.cursor = position.clone();
            let page = request.send().await?;
            let items = page.data.units;
            Ok(crate::core::PageStep::cursor(
                items,
                &position,
                crate::core::cursor_from_url(page.links.next.clone())?.map(Some),
                false,
            ))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UnitPage> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetUnitsRequest, UnitPage);

/// Creates units in the given organization. This is an asynchronous operation and returns a jobId. To check the job status, follow the status link returned in links.status.
#[derive(Clone)]
pub struct UnitsCreateUnitRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    body: Vec<CreateUnitRequest>,
}

impl<'a> UnitsCreateUnitRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        body: impl IntoIterator<Item = CreateUnitRequest>,
    ) -> Self {
        Self { client, org_id: org_id.into(), body: body.into_iter().collect() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/admin/v1/orgs/{}/units", crate::core::encode_path_segment(&self.org_id)),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<CreateUnitResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UnitsCreateUnitRequest, CreateUnitResponse);

/// Retrieves the current status of an async unit job. This endpoint should be used in conjunction with the Create a Unit API to ensure a unit is successfully created.
#[derive(Clone)]
pub struct GetJobStatusRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    job_id: String,
}

impl<'a> GetJobStatusRequest<'a> {
    fn new(client: &'a crate::core::Client, org_id: impl Into<String>, job_id: impl Into<String>) -> Self {
        Self { client, org_id: org_id.into(), job_id: job_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/admin/v1/orgs/{}/units/jobs/{}",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.job_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<JobStatus> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetJobStatusRequest, JobStatus);

/// Gets the details of a unit.
#[derive(Clone)]
pub struct GetUnitRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    unit_id: String,
}

impl<'a> GetUnitRequest<'a> {
    fn new(client: &'a crate::core::Client, org_id: impl Into<String>, unit_id: impl Into<String>) -> Self {
        Self { client, org_id: org_id.into(), unit_id: unit_id.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/admin/v1/orgs/{}/units/{}",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.unit_id)
            ),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UnitResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetUnitRequest, UnitResponse);

/// Updates the details of a unit.
#[derive(Clone)]
pub struct UnitsUpdateUnitRequest<'a> {
    client: &'a crate::core::Client,
    org_id: String,
    unit_id: String,
    update_unit_request: UpdateUnitRequest,
}

impl<'a> UnitsUpdateUnitRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        org_id: impl Into<String>,
        unit_id: impl Into<String>,
        update_unit_request: UpdateUnitRequest,
    ) -> Self {
        Self { client, org_id: org_id.into(), unit_id: unit_id.into(), update_unit_request }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PATCH,
            format!(
                "/admin/v1/orgs/{}/units/{}",
                crate::core::encode_path_segment(&self.org_id),
                crate::core::encode_path_segment(&self.unit_id)
            ),
        );

        let body = match serde_json::to_value(&self.update_unit_request)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<UnitResponse> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UnitsUpdateUnitRequest, UnitResponse);
