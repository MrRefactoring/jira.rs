// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// A list of connected issues
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Tickets {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tickets: Option<Vec<Ticket>>,
    /// A JQL query that finds all connected issues on the primary Jira site of the Assets workspace.
    #[serde(rename = "allTicketsQuery")]
    pub all_tickets_query: String,
    /// A map from Jira cloudId to a JQL query that finds all connected issues on that site. Returned when the Assets workspace is part of a Unit with multiple connected Jira sites. Sites with no connected issues are omitted; defaults to an empty object.
    #[serde(rename = "allTicketsQueryBySite", default, skip_serializing_if = "Option::is_none")]
    pub all_tickets_query_by_site: Option<std::collections::HashMap<String, String>>,
}
