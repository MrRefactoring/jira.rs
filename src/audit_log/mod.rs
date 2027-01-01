// @generated. Do not edit: change the generator or the specification.

//! The AuditLog surface.

pub mod api;
pub mod models;

pub use api::*;
pub use models::*;

/// Every AuditLog operation, grouped the way the API documents them.
///
/// Build the transport once and hand it to each surface: a second client is a second set of OAuth tokens,
/// and whichever refreshes first invalidates the other.
pub struct AuditLogClient {
    client: crate::core::Client,
}

impl AuditLogClient {
    pub fn new(client: crate::core::Client) -> Self {
        Self { client }
    }

    /// The transport underneath, for a request this surface does not describe.
    pub fn client(&self) -> &crate::core::Client {
        &self.client
    }

    /// The EventActions operations.
    pub fn event_actions(&self) -> EventActionsService<'_> {
        EventActionsService::new(&self.client)
    }

    /// The Events operations.
    pub fn events(&self) -> EventsService<'_> {
        EventsService::new(&self.client)
    }

    /// The EventQueries operations.
    pub fn event_queries(&self) -> EventQueriesService<'_> {
        EventQueriesService::new(&self.client)
    }
}

impl From<crate::core::Client> for AuditLogClient {
    fn from(client: crate::core::Client) -> Self {
        Self::new(client)
    }
}
