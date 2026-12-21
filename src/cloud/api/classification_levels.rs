// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

crate::open_enum! {
    /// The status of the project classification.
    pub enum GetAllUserDataClassificationLevelsRequestStatus {
        Published => "PUBLISHED",
        Archived => "ARCHIVED",
        Draft => "DRAFT",
    }
}

crate::open_enum! {
    /// Ordering of the results by a given field. If not provided, values will not be sorted.
    pub enum GetAllUserDataClassificationLevelsRequestOrderBy {
        Rank => "rank",
        RankDescending => "-rank",
        RankAscending => "+rank",
    }
}

/// The ClassificationLevels operations.
pub struct ClassificationLevelsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ClassificationLevelsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// **Experimental.** Returns all classification levels.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** None.
    pub fn get_all_user_data_classification_levels(&self) -> GetAllUserDataClassificationLevelsRequest<'a> {
        GetAllUserDataClassificationLevelsRequest::new(self.client)
    }
}

/// **Experimental.** Returns all classification levels.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** None.
#[derive(Clone)]
pub struct GetAllUserDataClassificationLevelsRequest<'a> {
    client: &'a crate::core::Client,
    status: Option<Vec<GetAllUserDataClassificationLevelsRequestStatus>>,
    order_by: Option<GetAllUserDataClassificationLevelsRequestOrderBy>,
}

impl<'a> GetAllUserDataClassificationLevelsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, status: None, order_by: None }
    }

    /// Optional set of statuses to filter by.
    #[must_use]
    pub fn status(
        mut self,
        value: impl IntoIterator<Item = impl Into<GetAllUserDataClassificationLevelsRequestStatus>>,
    ) -> Self {
        self.status = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// Ordering of the results by a given field. If not provided, values will not be sorted.
    #[must_use]
    pub fn order_by(mut self, value: impl Into<GetAllUserDataClassificationLevelsRequestOrderBy>) -> Self {
        self.order_by = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/classification-levels".to_owned());

        if let Some(value) = &self.status {
            config.query.push(("status".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.order_by {
            config.query.push(("orderBy".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<DataClassificationLevels> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAllUserDataClassificationLevelsRequest, DataClassificationLevels);
