// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// The dependencies for the plan. This is "Sequential" or "Concurrent".
    pub enum GetSchedulingResponseDependencies {
        Sequential => "Sequential",
        Concurrent => "Concurrent",
    }
}

crate::open_enum! {
    /// The estimation unit for the plan. This is "StoryPoints", "Days" or "Hours".
    pub enum GetSchedulingResponseEstimation {
        StoryPoints => "StoryPoints",
        Days => "Days",
        Hours => "Hours",
    }
}

crate::open_enum! {
    /// The inferred dates for the plan.
    pub enum GetSchedulingResponseInferredDates {
        None => "None",
        SprintDates => "SprintDates",
        ReleaseDates => "ReleaseDates",
        AnySprintDates => "AnySprintDates",
    }
}

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetSchedulingResponse {
    /// The dependencies for the plan. This is "Sequential" or "Concurrent".
    pub dependencies: GetSchedulingResponseDependencies,
    #[serde(rename = "endDate")]
    pub end_date: GetDateFieldResponse,
    /// The estimation unit for the plan. This is "StoryPoints", "Days" or "Hours".
    pub estimation: GetSchedulingResponseEstimation,
    /// The inferred dates for the plan.
    #[serde(rename = "inferredDates")]
    pub inferred_dates: GetSchedulingResponseInferredDates,
    #[serde(rename = "startDate")]
    pub start_date: GetDateFieldResponse,
}
