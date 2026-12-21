use jira::jql;
use jira::jql::{fields, functions};

fn main() {
    let project = "OPS";
    let query = jql! {
        project: project,
        status: { not_in: ["Closed", "Done"] },
        or: [{ assignee: current_user() }, { assignee: { is_empty: true } }],
        created: { gte: start_of_day_with("-7d") },
        order_by: { created: desc, key: asc },
    };
    let builder = fields::project()
        .eq(project)
        .and(fields::status().not_in(["Closed", "Done"]))
        .and(fields::assignee().eq(functions::current_user()).or(fields::assignee().is_empty()))
        .and(fields::created().gte(functions::start_of_day_with("-7d")))
        .order_by_desc("created")
        .order_by("key");

    assert_eq!(query.to_string(), builder.to_string());
    println!("{query}");
}
