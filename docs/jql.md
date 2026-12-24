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

## Parse JQL in an editor

Enable the optional `jql-parser` feature to use `jira::jql::parser`. It works with `default-features = false` and makes no network requests. The builder and the `jql!` macro work without it.

```rust
use jira::jql::parser::{Expected, parse};

let input = "project = OPS  AND status IN (Open, Do)";
let parsed = parse(input);
let cursor = input.find("Do").unwrap() + 2;
let context = parsed.completion_context(cursor).unwrap();
assert_eq!(context.expected, Expected::Value);
assert_eq!(context.field, Some("status"));

let mut edited = input.to_owned();
edited.replace_range(context.replace, "Done");
assert_eq!(edited, "project = OPS  AND status IN (Open, Done)");
```

- `source()` borrows the original query. `tokens()` classifies tokens for highlighting. Whitespace stays in the source.
- `root()` returns a syntax tree even for incomplete input. Inspect `kind`, `span` and `children` on each node. A query can contain a filter expression and an `ORDER BY` clause. A comparison contains its field, operator, optional operand and any history predicates. Nesting is limited to 64 levels.
- `diagnostics()` reports local syntax errors. Parsing can resume at the next logical operator. Jira still checks field names, values, function arguments and permissions.
- `completion_context(byte)` gives the expected category and the range to replace. Field and history predicate names retain their original spelling. For example, `status CHANGED BY ` expects a value for the `BY` predicate.
- Ranges use UTF-8 bytes with an exclusive end. `position` and `byte_at` convert between byte offsets and zero-based lines and columns. Lines split at LF. Columns count Unicode scalar values. Use `char_offset` and `byte_from_chars` for scalar offsets or `utf16_offset` and `byte_from_utf16` for UTF-16 code units. Invalid boundaries return `None`.
