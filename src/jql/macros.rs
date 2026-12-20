/// Build a JQL clause from typed fields. Put `order_by` last.
///
/// ```
/// use jira::jql;
/// let project = "ABC";
/// let query = jql! {
///     project: project,
///     status: { not_in: ["Closed", "Done"] },
///     or: [{ assignee: current_user() }, { priority: "High" }],
///     order_by: { created: desc },
/// };
/// assert!(query.to_string().ends_with("ORDER BY created DESC"));
/// ```
///
/// ```compile_fail
/// use jira::jql;
/// let invalid = jql! { summary: { gte: 42 } };
/// ```
///
/// ```compile_fail
/// use jira::jql::fields;
/// let invalid = fields::created().contains("bug");
/// ```
#[macro_export]
macro_rules! jql {
    (@field $field:ident) => { $crate::jql::fields::$field() };
    (@field $field:literal) => { $crate::jql::field($field) };
    (@item and: [{ $($head:tt)+ } $(, { $($tail:tt)+ })* $(,)?]) => {
        $crate::jql!($($head)+)$(.and($crate::jql!($($tail)+)))*
    };
    (@item or: [{ $($head:tt)+ } $(, { $($tail:tt)+ })* $(,)?]) => {
        $crate::jql!($($head)+)$(.or($crate::jql!($($tail)+)))*
    };
    (@item not: { $($inner:tt)+ }) => { $crate::jql!($($inner)+).negate() };
    (@item $field:tt: { $($inner:tt)+ }) => { $crate::jql!(@condition $field, $($inner)+) };
    (@item $field:tt: $value:expr) => { $crate::jql!(@field $field).eq($value) };
    (@condition $field:tt, in: $func:ident($($arg:expr),* $(,)?) $(,)?) => {
        $crate::jql!(@field $field).in_function($crate::jql::functions::$func($($arg),*))
    };
    (@condition $field:tt, not_in: $func:ident($($arg:expr),* $(,)?) $(,)?) => {
        $crate::jql!(@field $field).not_in_function($crate::jql::functions::$func($($arg),*))
    };
    (@condition $field:tt, in: $values:expr $(,)?) => { $crate::jql!(@field $field).is_in($values) };
    (@condition $field:tt, is_empty: true $(,)?) => { $crate::jql!(@field $field).is_empty() };
    (@condition $field:tt, is_empty: false $(,)?) => { $crate::jql!(@field $field).is_not_empty() };
    (@condition $field:tt, $op:ident: $func:ident($($arg:expr),* $(,)?) $(,)?) => {
        $crate::jql!(@field $field).$op($crate::jql::functions::$func($($arg),*))
    };
    (@condition $field:tt, $op:ident: $value:expr $(,)?) => { $crate::jql!(@field $field).$op($value) };
    (@sort $query:expr, $field:tt: asc) => { $query.order_by($crate::jql!(@field $field).name()) };
    (@sort $query:expr, $field:tt: desc) => { $query.order_by_desc($crate::jql!(@field $field).name()) };
    (@sort $query:expr, $field:tt: $direction:ident, $($rest:tt)+) => {
        $crate::jql!(@sort $crate::jql!(@sort $query, $field: $direction), $($rest)+)
    };
    (@add [] $term:expr) => { $term };
    (@add [$query:expr] $term:expr) => { $query.and($term) };
    (@parse [$query:expr] $(,)?) => { $query };
    (@parse [$query:expr] order_by: { $($field:tt: $direction:ident),+ $(,)? } , $(,)?) => {
        $crate::jql!(@sort $query, $($field: $direction),+)
    };
    (@parse $prev:tt $field:tt: $func:ident($($arg:expr),* $(,)?), $($rest:tt)*) => {
        $crate::jql!(@parse [$crate::jql!(@add $prev $crate::jql!(@field $field).eq($crate::jql::functions::$func($($arg),*)))] $($rest)*)
    };
    (@parse $prev:tt $field:tt: $value:tt, $($rest:tt)*) => {
        $crate::jql!(@parse [$crate::jql!(@add $prev $crate::jql!(@item $field: $value))] $($rest)*)
    };
    (@parse $prev:tt $field:tt: $value:expr, $($rest:tt)*) => {
        $crate::jql!(@parse [$crate::jql!(@add $prev $crate::jql!(@field $field).eq($value))] $($rest)*)
    };
    ($field:tt: $($rest:tt)+) => { $crate::jql!(@parse [] $field: $($rest)+ ,) };
}
