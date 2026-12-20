# Build a JQL query

Use a string for an existing query. Use `jira::jql!` for a fixed tree or combine clauses in Rust when the filters depend on user input. All three forms work with `.jql(...)`.

## Two ways to build the same query

Run `cargo run --example jql` locally. This example does not contact Jira.

```rust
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
```

The example prints this query.

```text
project = "OPS" AND status NOT IN ("Closed", "Done") AND (assignee = currentUser() OR assignee IS EMPTY) AND created >= startOfDay("-7d") ORDER BY created DESC, key ASC
```

The macro joins adjacent entries with `AND`. Use `and` or `or` with a nonempty array of groups. Use `not` with one group.
Put `order_by` last at the top level. The order of its fields sets the sort priority.

```rust
let query = jira::jql! {
    and: [
        { project: "OPS" },
        { not: { or: [{ status: "Done" }, { labels: { is_empty: true } }] } },
    ],
    assignee: { in: members_of("ops") },
    "cf[10001]": { in: [1, 2] },
};
```

## Add a filter at runtime

```rust
use jira::jql::{field, fields};

fn search(project: &str, phrase: Option<&str>) -> String {
    let mut clause = fields::project().eq(project);
    if let Some(text) = phrase {
        clause = clause.and(fields::summary().contains(text));
    }
    clause.and(field("Team name").eq("Support")).order_by_desc("created").to_string()
}
```

## What Rust checks

- Use [the catalog](jql-reference.md) for field names, methods, function arguments and platform availability. Type `fields::summary().` in your editor to see text operations. A numeric comparison on this field fails to compile.
- Use `in` in the macro and `is_in` in the builder for lists. Use `in_function` for a function that returns a collection. Use `is_empty: false` for `IS NOT EMPTY`.
- A bare call in the macro selects a built-in function. Bind application results to a local variable before you pass them to the macro.
- Jira checks field values, function compatibility, permissions and installed products. Rust does not check these. Use a complete JQL string for history operators such as `WAS` and `CHANGED`.
- Use `field`, `func` and `func_with` for custom names. Keep function names under application control. Use `raw` only for trusted JQL fragments. String values are escaped, but Jira still interprets text search syntax inside a search term.
