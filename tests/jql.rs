use jira::jql;
use jira::jql::{fields, functions};

#[test]
fn nested_query_matches_the_builder() {
    let project = "ABC";
    let query = jql! {
        project: project,
        status: { not_in: ["Done", "Closed"] },
        or: [{ assignee: current_user() }, { priority: "High" }],
        created: { gte: start_of_day() },
        order_by: { created: desc, key: asc },
    };
    let expected = fields::project()
        .eq(project)
        .and(fields::status().not_in(["Done", "Closed"]))
        .and(fields::assignee().eq(functions::current_user()).or(fields::priority().eq("High")))
        .and(fields::created().gte(functions::start_of_day()))
        .order_by_desc("created")
        .order_by("key");
    assert_eq!(query.to_string(), expected.to_string());
}

#[test]
fn handles_functions_lists_custom_fields_and_groups() {
    let query = jql! {
        and: [{ assignee: { in: members_of("ops") } }, { not: { labels: { is_empty: true } } }],
        "cf[10001]": { in: [1, 2] },
    };
    assert_eq!(query.to_string(), r#"assignee IN membersOf("ops") AND (NOT labels IS EMPTY) AND cf[10001] IN (1, 2)"#);
    assert_eq!(jql! { summary: { contains: "a\"b" } }.to_string(), r#"summary ~ "a\"b""#);
}
