// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    pub enum PublicApiErrorErrorCode {
        InvalidParameter => "INVALID_PARAMETER",
        Unauthorized => "UNAUTHORIZED",
        Forbidden => "FORBIDDEN",
        NotFound => "NOT_FOUND",
        QueryStateConflict => "QUERY_STATE_CONFLICT",
        QueryResultsExpired => "QUERY_RESULTS_EXPIRED",
        TooManyRequests => "TOO_MANY_REQUESTS",
        InternalError => "INTERNAL_ERROR",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicApiError {
    #[serde(rename = "errorCode")]
    pub error_code: PublicApiErrorErrorCode,
    pub message: String,
    #[cfg(feature = "jiff")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime_rfc3339"
    )]
    pub timestamp: Option<jiff::Timestamp>,
    #[cfg(not(feature = "jiff"))]
    #[serde(deserialize_with = "crate::core::deserialize_required_timestamp")]
    pub timestamp: String,
}
