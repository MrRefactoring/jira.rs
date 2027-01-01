// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkspaceEventPage {
    /// Events on the current page.
    pub data: Vec<WorkspaceEvent>,
    pub links: PageLinks,
    pub meta: WorkspaceEventPageMeta,
}
