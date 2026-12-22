# Upgrade from jira 0.5 to 0.6

Set the dependency version to `0.6`. Rust 1.91 remains the minimum version.

Existing calls to `.send().await` and `.send_raw().await` still work. Generated request builders also implement
`IntoFuture`, so `.await` alone sends one request. See [issue operations](issue-operations.md) for higher-level reads
and writes. Data Center keeps the original issue field map.

The experimental Cloud operation `screen_tabs().get_bulk_screen_tabs()` now returns `ScreenTabPage`.
Remove explicit unit return types at call sites or discard the returned page. Use `.stream()` to iterate over tabs.

# Upgrade from jira 0.4 to 0.5

Set the dependency version to `0.5`. Rust 1.91 remains the minimum version.
The crate now requires `serde` 1.0.221 or later for compatibility with Jiff.
Run `cargo check --all-targets` with the features your application uses.

## Dates

String dates remain the default. If you enabled `chrono`, replace that feature with `jiff`.
Change explicit `chrono::DateTime<chrono::Utc>` annotations to `jiff::Timestamp`.
Use `as_millisecond()` to get Unix milliseconds. Add `jiff = "1"` to your own dependencies if you name its types.
An invalid optional timestamp becomes `None`. Cargo unifies features across dependencies.

## Changes to existing calls

| API | Update |
|---|---|
| Cloud workflows | Remove the `.draft(..)` filter on transition rule configurations and reads of `WorkflowId.draft`. |
| Cloud custom field contexts | Send `CustomFieldContextDefaultValuesUpdate.contexts`. Put the context ID on `ContextDefaultValueUpdate`. Use the nested issue type updates and their operation and value types. Set defaults separately from `AddIssueTypesToContext`. |
| Cloud default values | Match `IssueTypeDefaultValueValue` and `IssueTypeDefaultValueUpdateValue`. Wrap user filters in `Some` when present. Remove `version_order` on single and multiple version picker defaults. |
| Cloud server information | Remove reads of `display_url_csm_help_seeker`. |
| Assets Cloud | Attribute creation and update return `ObjectTypeAttributeWithSiteInfo`. Schema and object type attribute searches return vectors of this type. |
| Data Center webhooks | Pass an iterable to `get_webhooks().event(["jira:issue_created"])`. Transition history returns `Vec<WebhookTransition>`. Handle `None` for the latest invocation. Statistics expose `last_error` as `Option<WebhookInvocation>`. |

Check struct literals for new properties. Use `send_raw()` to read JSON without deserializing it into a generated model.
Experimental methods use their existing product features. Atlassian can change experimental contracts. These bindings can follow those changes without a deprecation period.

## JQL

Existing strings and dynamic builders still work. See the [JQL guide](jql.md) to adopt typed fields incrementally.

## Direct dependencies

Locked versions for the jira package, including dev dependencies. Transitive and xtask-only dependencies are excluded.

| Dependency | 0.4.0 | 0.5.0 |
|---|---|---|
| bytes | 1.12.1 | 1.12.2 |
| chrono | 0.4.45 | — |
| dotenvy | 0.15.7 | 0.15.7 |
| form_urlencoded | 1.2.2 | 1.2.3 |
| futures-util | 0.3.34 | 0.3.34 |
| hmac | 0.13.0 | 0.13.0 |
| httpdate | 1.0.3 | 1.0.4 |
| jiff | — | 1.1.1 |
| reqwest | 0.13.5 | 0.13.5 |
| serde | 1.0.229 | 1.0.230 |
| serde_ignored | 0.1.14 | 0.1.14 |
| serde_json | 1.0.151 | 1.0.157 |
| serde_path_to_error | 0.1.20 | 0.1.20 |
| sha2 | 0.11.0 | 0.11.3 |
| thiserror | 2.0.21 | 2.0.21 |
| tokio | 1.53.3 | 1.54.2 |
| tracing | 0.1.44 | 0.1.45 |
| url | 2.5.8 | 2.5.9 |
| wiremock | 0.6.5 | 0.6.5 |
