// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The EventActions operations.
pub struct EventActionsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> EventActionsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns the event actions available for the workspace. The application
    /// is inferred from the workspace ARI supplied in the request path.
    pub fn get_event_actions(&self, workspace_id: impl Into<String>) -> GetEventActionsRequest<'a> {
        GetEventActionsRequest::new(self.client, workspace_id)
    }
}

/// Returns the event actions available for the workspace. The application
/// is inferred from the workspace ARI supplied in the request path.
#[derive(Clone)]
pub struct GetEventActionsRequest<'a> {
    client: &'a crate::core::Client,
    accept_language: Option<String>,
    workspace_id: String,
}

impl<'a> GetEventActionsRequest<'a> {
    fn new(client: &'a crate::core::Client, workspace_id: impl Into<String>) -> Self {
        Self { client, workspace_id: workspace_id.into(), accept_language: None }
    }

    /// A single BCP 47 language tag used to localize display content, for
    /// example `de-DE`. Omit the header to use US English. Weighted language
    /// lists and quality values are not negotiated.
    #[must_use]
    pub fn accept_language(mut self, value: impl Into<String>) -> Self {
        self.accept_language = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/audit-log/v1/workspaces/{}/event-actions",
                crate::core::encode_path_segment(&self.workspace_id).replace(':', "%3A")
            ),
        );

        if let Some(value) = &self.accept_language {
            config.headers.push(("Accept-Language".to_owned(), value.clone()));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<EventActionPage> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetEventActionsRequest, EventActionPage);
