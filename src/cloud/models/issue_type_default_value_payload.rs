// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::Serialize;

/// **Experimental.** The default value. The shape depends on the custom field's type.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
pub enum IssueTypeDefaultValuePayload {
    IssueTypeDefaultValueCascadingOptionPayload(IssueTypeDefaultValueCascadingOptionPayload),
    IssueTypeDefaultValueMultipleOptionPayload(IssueTypeDefaultValueMultipleOptionPayload),
    IssueTypeDefaultValueSingleOptionPayload(IssueTypeDefaultValueSingleOptionPayload),
    IssueTypeDefaultValueSingleUserPickerPayload(IssueTypeDefaultValueSingleUserPickerPayload),
    IssueTypeDefaultValueMultiUserPickerPayload(IssueTypeDefaultValueMultiUserPickerPayload),
    IssueTypeDefaultValueSingleGroupPickerPayload(IssueTypeDefaultValueSingleGroupPickerPayload),
    IssueTypeDefaultValueMultipleGroupPickerPayload(IssueTypeDefaultValueMultipleGroupPickerPayload),
    IssueTypeDefaultValueDatePickerPayload(IssueTypeDefaultValueDatePickerPayload),
    IssueTypeDefaultValueDateTimePickerPayload(IssueTypeDefaultValueDateTimePickerPayload),
    IssueTypeDefaultValueUrlPayload(IssueTypeDefaultValueUrlPayload),
    IssueTypeDefaultValueProjectPayload(IssueTypeDefaultValueProjectPayload),
    IssueTypeDefaultValueFloatPayload(IssueTypeDefaultValueFloatPayload),
    IssueTypeDefaultValueLabelsPayload(IssueTypeDefaultValueLabelsPayload),
    IssueTypeDefaultValueTextFieldPayload(IssueTypeDefaultValueTextFieldPayload),
    IssueTypeDefaultValueTextAreaPayload(IssueTypeDefaultValueTextAreaPayload),
    IssueTypeDefaultValueLongTextPayload(IssueTypeDefaultValueLongTextPayload),
    IssueTypeDefaultValueReadOnlyPayload(IssueTypeDefaultValueReadOnlyPayload),
    IssueTypeDefaultValueSingleVersionPayload(IssueTypeDefaultValueSingleVersionPayload),
    IssueTypeDefaultValueMultipleVersionPayload(IssueTypeDefaultValueMultipleVersionPayload),
    IssueTypeDefaultValueForgeStringFieldPayload(IssueTypeDefaultValueForgeStringFieldPayload),
    IssueTypeDefaultValueForgeMultiStringFieldPayload(IssueTypeDefaultValueForgeMultiStringFieldPayload),
    IssueTypeDefaultValueForgeObjectFieldPayload(IssueTypeDefaultValueForgeObjectFieldPayload),
    IssueTypeDefaultValueForgeDateFieldPayload(IssueTypeDefaultValueForgeDateFieldPayload),
    IssueTypeDefaultValueForgeDateTimeFieldPayload(IssueTypeDefaultValueForgeDateTimeFieldPayload),
    IssueTypeDefaultValueForgeGroupFieldPayload(IssueTypeDefaultValueForgeGroupFieldPayload),
    IssueTypeDefaultValueForgeMultiGroupFieldPayload(IssueTypeDefaultValueForgeMultiGroupFieldPayload),
    IssueTypeDefaultValueForgeNumberFieldPayload(IssueTypeDefaultValueForgeNumberFieldPayload),
    IssueTypeDefaultValueForgeUserFieldPayload(IssueTypeDefaultValueForgeUserFieldPayload),
    IssueTypeDefaultValueForgeMultiUserFieldPayload(IssueTypeDefaultValueForgeMultiUserFieldPayload),
    /// A shape the specification does not describe.
    Other(serde_json::Value),
}

crate::core::untagged::untagged!(IssueTypeDefaultValuePayload {
    IssueTypeDefaultValueCascadingOptionPayload,
    IssueTypeDefaultValueMultipleOptionPayload,
    IssueTypeDefaultValueSingleOptionPayload,
    IssueTypeDefaultValueSingleUserPickerPayload,
    IssueTypeDefaultValueMultiUserPickerPayload,
    IssueTypeDefaultValueSingleGroupPickerPayload,
    IssueTypeDefaultValueMultipleGroupPickerPayload,
    IssueTypeDefaultValueDatePickerPayload,
    IssueTypeDefaultValueDateTimePickerPayload,
    IssueTypeDefaultValueUrlPayload,
    IssueTypeDefaultValueProjectPayload,
    IssueTypeDefaultValueFloatPayload,
    IssueTypeDefaultValueLabelsPayload,
    IssueTypeDefaultValueTextFieldPayload,
    IssueTypeDefaultValueTextAreaPayload,
    IssueTypeDefaultValueLongTextPayload,
    IssueTypeDefaultValueReadOnlyPayload,
    IssueTypeDefaultValueSingleVersionPayload,
    IssueTypeDefaultValueMultipleVersionPayload,
    IssueTypeDefaultValueForgeStringFieldPayload,
    IssueTypeDefaultValueForgeMultiStringFieldPayload,
    IssueTypeDefaultValueForgeObjectFieldPayload,
    IssueTypeDefaultValueForgeDateFieldPayload,
    IssueTypeDefaultValueForgeDateTimeFieldPayload,
    IssueTypeDefaultValueForgeGroupFieldPayload,
    IssueTypeDefaultValueForgeMultiGroupFieldPayload,
    IssueTypeDefaultValueForgeNumberFieldPayload,
    IssueTypeDefaultValueForgeUserFieldPayload,
    IssueTypeDefaultValueForgeMultiUserFieldPayload,
    Other
});
