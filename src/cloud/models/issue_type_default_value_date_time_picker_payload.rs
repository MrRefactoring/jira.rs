// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IssueTypeDefaultValueDateTimePickerPayloadType {
    #[serde(rename = "datetimepicker")]
    Datetimepicker,
}

/// **Experimental.** The default value for a date time custom field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueTypeDefaultValueDateTimePickerPayload {
    /// The default date-time in ISO format. Ignored if `useCurrent` is true.
    #[serde(rename = "dateTime", default, skip_serializing_if = "Option::is_none")]
    pub date_time: Option<String>,
    pub r#type: IssueTypeDefaultValueDateTimePickerPayloadType,
    /// Whether to use the current date.
    #[serde(rename = "useCurrent", default, skip_serializing_if = "Option::is_none")]
    pub use_current: Option<bool>,
}
