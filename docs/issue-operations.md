# Issue operations

These examples use the development version of the crate. Use a configured `CloudClient` or `ServerClient` named `jira`.
The resource constructors do not send HTTP requests. Reading a child resource does not load its parent.

## Read one page or walk the results

```rust
use jira::futures_util::TryStreamExt;
use jira::jql::field;

let request = jira.issue_search().search_issues().jql("project = EX");
let page = request.clone().await?;
let mut stream = request.stream();
while let Some(issue) = stream.try_next().await? {
    println!("{:?}", issue.key);
}

let recent = jira.search(field("project").eq("EX"))
    .select(["summary", "status"])
    .limit(20)
    .await?;
```

Awaiting a generated request runs `.send().await`. It consumes the request. Cloning the request and calling
`.stream()` starts a separate read, including the first page. Dropping the stream stops further requests.
Use `.send_raw()` for the untyped response body. For a plain array returned by one request, iterate over the returned vector.

The higher-level `search` accepts a string, a JQL clause or an ordered query. Awaiting it collects results across pages.
Use `.request().await` for one page, `.first().await` for one issue, or `.stream()` for incremental processing.
Pass a nonzero integer to `.page_size(std::num::NonZeroU32::new(50).unwrap())` to control the request size and `.limit(n)` to cap the result.
Cloud selects summary by default. Exact Cloud counts walk the stream. Use `.estimated_count().await` for a Cloud estimate.
Data Center uses the reported total when available. For transformations, use StreamExt and TryStreamExt from
`jira::futures_util`. For example, `.stream().try_chunks(25)` groups issues as they arrive.

## Select and update custom fields

```rust
let catalog = jira.custom_fields();
let points = catalog.story_points(Some(42)).await?;
let issue = jira.issue_ref("EX-1").select([points.id()]).await?;
let current = points.read(&issue)?;
let large = jira.search(points.jql().gte(5)).await?;
let edit = jira.issue_ref("EX-1").set_summary("Review estimate")
    .set_custom(&points, 8.0)?.add_labels(&["estimated"]);
let payload = edit.build()?;
let updated = edit.select(["summary", points.id()]).await?;
```

Call `catalog.story_points(None).await` without board context. Use `named::<R, W>("Name")` for exact names, or
`discover::<R, W>("sprint")` for a known plugin schema. Missing or ambiguous matches return a resolution error.
Metadata is shared by clones of a client for one hour. Set `.ttl(duration)` or call `.refresh().await` to clear the cache.
Use `jira::operations::CustomField::<R, W>::new("customfield_12345")?` to skip discovery.
R is the decoded type and W is the input type. For story points, an absent field gives `None`, a null value gives
`Some(None)`, and a numeric value gives `Some(Some(value))`. The wire key stays unchanged.
On Data Center, `issue.typed_fields()?` gives a typed view of system fields and retains additional keys.
The original `issue.fields` is still available.

## Write in order

```rust
let issue = jira.issue_ref("EX-1");
let updated = issue.sequence([
    issue.set_summary("Ready").step(),
    issue.assign_to_me(),
    issue.transition("31"),
]).await?;
```

A sequence validates the targets before it sends requests. Steps run in order. A failure stops the sequence.
`WriteError::Sequence` carries the step index, operation and completed results. Jira does not roll back earlier writes.
Use `.settled().await` for a result per step, including failures. Use `.without_result().await` to skip the final read.
A successful edit, action, sequence or `jira.create_issue(input)` normally reads the issue once after the writes.
If that read fails, match `WriteError::Refresh { key, write_result, source }` and retry only `jira.issue_ref(key).await`.
To create an issue without a follow-up read, use `jira.issues().create_issue(input).await`.

## Read many issues and track Cloud tasks

`jira.get_many(["EX-2", "EX-1", "EX-2"]).select(["summary"]).await` sends up to 100 unique IDs or keys
per bulk request and restores input order and duplicates. Moved keys can require extra reads.
Use `.settled().await` to inspect each result. A transport failure can still fail the entire call.

Use `jira.bulk()` with `edit`, `transition`, `move_issues`, `watch`, `unwatch` or `delete` and the corresponding
generated payload. Await submission to obtain a task. Resume polling with `jira.bulk_task(id)` or use `jira.task(id)`
for general tasks. Read one status with `.get_progress().await` or follow updates with `.stream()`.
`.wait().await` treats partial completion as an error. `.settled().await` returns the final status for inspection.
Polling respects Retry-After. Wrap the wait in `tokio::time::timeout` to bound the local wait. Dropping the wait leaves
the remote task running. Only general tasks support `.cancel().await`.
