// @generated. Do not edit: change the generator or the specification.

use serde::{Deserialize, Serialize};

crate::open_enum! {
    /// The date field type. This must be "DueDate", "TargetStartDate", "TargetEndDate" or "DateCustomField".
    pub enum CreateDateFieldRequestType {
        DueDate => "DueDate",
        TargetStartDate => "TargetStartDate",
        TargetEndDate => "TargetEndDate",
        DateCustomField => "DateCustomField",
    }
}

/// **Experimental.**
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateDateFieldRequest {
    /// A date custom field ID. This is required if the type is "DateCustomField".
    #[serde(rename = "dateCustomFieldId", default, skip_serializing_if = "Option::is_none")]
    pub date_custom_field_id: Option<i64>,
    /// The date field type. This must be "DueDate", "TargetStartDate", "TargetEndDate" or "DateCustomField".
    pub r#type: CreateDateFieldRequestType,
}
