// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// **Experimental.** The sanitized JQL queries for the given account IDs.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SanitizedJqlQueries {
    /// The list of sanitized JQL queries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queries: Option<Vec<SanitizedJqlQuery>>,
}
