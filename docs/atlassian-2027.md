# Jira API changes and migration from 0.6.1

Reviewed January 1, 2027 against the [Jira Cloud](https://developer.atlassian.com/cloud/jira/platform/changelog/), [Software](https://developer.atlassian.com/cloud/jira/software/changelog/), [JSM](https://developer.atlassian.com/cloud/jira/service-desk/changelog/) and [platform](https://developer.atlassian.com/changelog/) changelogs. Dates below are rollout dates where available. A date marked “announced” describes the notice.

## Rust migration

Keep the same import paths and enable only the API features you use. The default remains `cloud`. Consumers building exhaustive literals for `server::RoleActor`, `assets::ObjectTypeAttributeCreate` or `assets::ObjectTypeAttributeUpdate` need to supply the new optional members or use `..Default::default()`. In exhaustive patterns add `..` to ignore the new members. In particular, a People attribute (type 12) needs `ari_type_validation_configuration` listing the permitted kinds from `user`, `group` and `team`.

Named arrays now use a single `Vec<T>` for a single JSON array. Remove the extra vector around `admin::RoleIds`, `user_management::LifecycleErrors` and the Cloud aliases `LegacyJackson1ListAttachment`, `LegacyJackson1ListColumnItem`, `LegacyJackson1ListIssueEvent`, `LegacyJackson1ListIssueTypeWithStatus`, `LegacyJackson1ListProject`, `LegacyJackson1ListProjectComponent`, `LegacyJackson1ListProjectRoleDetails`, `LegacyJackson1ListProjectType`, `LegacyJackson1ListUserMigration`, `LegacyJackson1ListVersion` and `LegacyJackson1ListWorklog`. For example, replace `vec![vec![role]]` with `vec![role]` for a single role ID.

```rust
use jira::admin::RoleIds;
use jira::assets::{ObjectTypeAttributeCreate, ObjectTypeAttributeUpdate};
use jira::server::RoleActor;

let roles: RoleIds = vec!["atlassian/org-admin".to_owned()];
let actor = RoleActor { name: Some("team".into()), ..Default::default() };
let RoleActor { name, .. } = actor;
let create = ObjectTypeAttributeCreate {
    name: "Owner".into(),
    r#type: 12,
    ari_type_validation_configuration: Some(vec!["team".into()]),
    ..Default::default()
};
let update = ObjectTypeAttributeUpdate {
    ari_type_validation_configuration: Some(vec!["user".into(), "team".into()]),
    ..Default::default()
};
```

[Admin directory searches](https://dac-static.atlassian.com/cloud/admin/organization/swagger.v3.json) accept one sort criterion. The deprecated `get_directory_users` and `get_groups` now encode `sortBy` as one JSON array instead of a separate object per key. The schema describes an array of objects but does not specify the JSON encoding explicitly. This has not been verified against a live organization. Switch to `search_directory_users` and `search_directory_groups` before the old GETs stop working after June 30, 2027.

[Cloud user searches](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-user-search/) that filter after choosing a window advance through the first 1,000 users even when an intermediate window is empty. A small requested window can mean many requests. Use `.send()` to fetch only one window. For plain Cloud user arrays the stream can make a final request to distinguish a short page from a server-imposed cap. Numbered Data Center streams use the reported page size or the observed count to estimate skipped rows. They reject a mismatched page number. Cursor streams with an explicit non-final marker and no usable string token now report `Error::Pagination`.

## Software Cloud

[CHANGE-3193](https://developer.atlassian.com/cloud/jira/software/changelog/#CHANGE-3193) announced the migration. The current [board](https://developer.atlassian.com/cloud/jira/software/rest/api-group-board/), [epic](https://developer.atlassian.com/cloud/jira/software/rest/api-group-epic/) and [sprint](https://developer.atlassian.com/cloud/jira/software/rest/api-group-sprint/) references give **January 30, 2027** for retirement of the eight legacy Cloud issue lists. Version 0.6.1 already uses these paths under `/rest/software/1.0`.

| Resource | Issue list paths |
| --- | --- |
| Board | `/board/{boardId}/issue`, `/board/{boardId}/backlog` |
| Board and epic | `/board/{boardId}/epic/{epicId}/issue`, `/board/{boardId}/epic/none/issue` |
| Board and sprint | `/board/{boardId}/sprint/{sprintId}/issue` |
| Epic | `/epic/{epicIdOrKey}/issue`, `/epic/none/issue` |
| Sprint | `/sprint/{sprintId}/issue` |

Use `.stream()` with `jira::futures_util::TryStreamExt`, or read a single page with `.send()`. Keep JQL and selections stable. The builder joins `fields` and `expand` with commas and repeats `reconcileIssues` for individual IDs. Use `max_results` for page size and `next_page_token` for resumption. A final page can have a missing or null token. An empty intermediate page may still point to more results. A non-final Software page without a usable token, a cursor cycle or a stalled offset now raises `Error::Pagination`. Dropping a stream stops future requests. For estimates use `get_approximate_issue_count_for_board` or `get_approximate_issue_count_for_backlog` with optional JQL.

## Cloud contracts

| Change | Date | SDK behavior |
| --- | --- | --- |
| [Issue archive status](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3719) | Dec 18, 2026 announcement | Cloud v2/v3 and Software expose read-only `fields.softArchived`. The Cloud model used by issue webhooks adds optional `archived_by` alongside `is_archived`. For Agile, `issue.typed_fields()?` decodes the fields while the public map stays available. Request the field explicitly when projections omit it. |
| [Workflow history](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3748) | Dec 21, 2026 announcement | Already supported. `POST /rest/api/3/workflows/update` accepts a per-workflow `changeSummary` up to 2,048 characters without control characters. Blank means absent. Both `POST /rest/api/3/workflow/history/list` and `POST /rest/api/3/workflow/history` can return `fromVersion`, `summary` and `writtenAt` in the summary. The list omits it for intermediate versions. |
| [Issue writes v2](https://developer.atlassian.com/cloud/jira/platform/rest/v2/api-group-issues/) and [v3](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issues/) | Current | Use `.notify_users(false)` on `create_issue`, `create_issues`, `assign_issue`, `delete_issue` and `do_transition`. Omit the setter for Jira defaults. The existing wiki markup fallback retains the query. Permissions still apply. |
| [Notification schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-notification-schemes/) | Current | Create, update and delete are now stable in the reference. |
| [Customer requests](https://developer.atlassian.com/cloud/jira/service-desk/changelog/#CHANGE-3696) | Dec 14, 2026 announcement | Existing `service_desk_ids` repeats up to 100 IDs. Do not combine it with `serviceDeskId`. A request type needs exactly one desk. Invalid combinations return 400. Inaccessible desks are skipped and none accessible returns 404. |
| [Cloud Assets](https://developer.atlassian.com/cloud/assets/swagger.v3.json) | Current | People attribute validation is now available on read, create and update. |
| [Meters scopes](https://developer.atlassian.com/changelog/#CHANGE-3697) and [batch deletion](https://developer.atlassian.com/changelog/#CHANGE-3698) | Dec 10 and 18, 2026 announcements | Existing Admin methods accept organization keys. Use `read:meters:admin`, `write:meters:admin` or `delete:meters:admin` as applicable. Unscoped keys remain supported. Check each account in the 207 result from `delete_account_meter_limits` (up to 50 accounts). |

## Server-enforced limits

The SDK preserves HTTP status and JSON error details via `error.status()` and `error.body()`. Check the server response before retrying. Site configuration and existing issue contents cannot be inferred from a request.

- [Cloud issue sizes](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3691) affect Jira and JSM. Previously unbounded fields have a 25 MB cap from December 14, 2026. The total per issue is 500 MB excluding attachments from December 22. Rich text entries retain their 1 MB cap. Reduce the payload or stored data after HTTP 413.
- From January 11, 2027 the [JQL Match and search limits](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3657) reject Match requests above 50 issue IDs or 10 JQL expressions. Each AQL/IQL function is limited to 10,000 matches. Circular saved filters and nesting beyond eight levels fail. Searches may silently exclude links after 1,000 local or 500 remote links per issue and worklogs outside the latest 1,000. Paging cannot recover excluded matches.
- The [history window](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3652) for WAS, WAS IN, CHANGED and updatedBy starts January 11. It defaults to one year, or three for sites with frequent use, and admins can set one to three years. Full issue histories remain accessible separately.
- Also from January 11, [searchable issue properties](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3700) share a budget of 1,000 per issue across apps. Excess writes fail. Existing properties remain. Atlassian does not guarantee a specific status in the notice.

## Workspace Events

The [Jira audit endpoint](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3711) remains callable. On May 31, 2027 a compatibility layer takes over. IDs may be nonsequential, filters and time ranges can change and large reads may time out. No final removal date is announced.

Enable `audit-log` for [Workspace Events](https://developer.atlassian.com/cloud/admin/audit-log/rest/intro/). The independent `audit` feature checks schema drift. A workspace administrator on an eligible plan needs a user API token with Basic authentication or Cloud OAuth. For Jira use `manage:jira-configuration` or both `read:audit-log:jira` and `read:user:jira`. For Confluence use `read:audit-log:confluence`. For Basic use a dedicated client with host `https://api.atlassian.com` or `https://<site>.atlassian.net/gateway/api`. Cloud OAuth uses the global gateway without resolving a site. Supply the raw workspace ARI once.

Use `event_actions().get_event_actions` to discover actions. `events().get_workspace_events` repeats action and IP filters and sends actors and locations as individual JSON arrays. Streams for events and query listings reuse the complete query string from `links.next` on the original gateway and route. Each actor or location array contains 1–10 unique nonempty objects. Supply at most 10 IPs. Page limits are 1–1,000 for events and results, or 1–500 for query listings. The service validates these limits. Workspace behavior has been tested with HTTP mocks and schema examples only.

For exports use `event_queries().create_workspace_event_query` with at least one filter. Supply both time bounds together in milliseconds or ISO 8601. Save `data.id`. After an uncertain response, recover via `list_workspace_event_queries` before submitting another query. The built-in transient retry policy skips creation. Do not wrap creation in `with_retry` or configure a custom transport to replay it. There is no idempotency key. Inspect `get_workspace_event_query` for status or use `cancel_workspace_event_query`. Call `get_workspace_event_query_results(...).poll().await?` for one page and the optional Retry-After delay. Wait before polling again on a pending 202 (`None`). A completed empty page is `Some(page)`. For the next result page follow the complete `links.next` on the trusted gateway, preserving its parameters. Stop when the link is absent.

Each `.poll()` performs one logical request. It does not sleep between polls. Apply an overall timeout, respect `Retry-After` and use bounded backoff with jitter for transient failures. The client's optional 502/503/504 retries wait at least the advertised delay for Workspace Events. A delay above 60 seconds returns the error to the caller. Handle 429 separately. Dropping the future stops local polling. Only a cancellation request asks the server to stop. After a conflict (409), check status. `COMPLETED`, `FAILED` and `CANCELLED` are terminal. Only completed queries have results. Each query materializes at most 10,000 events and results expire after seven days (410). Partition larger exports by time.

## OAuth and retirements

[Restricted consent](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3732) was announced December 28, 2026. Use `jira::core::oauth::generate_authorization_url_with_selected_ids(&params, &["site-id"])?` for 1–50 site IDs, organization IDs or workspace ARIs, at most 128 characters each. The helper repeats `selectedIds`. Use the original helper to omit it. This does not grant access or select a runtime site. If no ID matches an accessible site, the consent screen reports an error.

From July 1, 2027 [eight operations](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3742) require one of the following scopes. Obtain consent before enforcement.

| Paths | Classic | Granular |
| --- | --- | --- |
| PUT and DELETE `/rest/forge/1/app/properties/{propertyKey}` | `write:jira-work` | `write:app-data:jira` |
| POST `/rest/api/3/app/field/value`, PUT `/rest/api/3/app/field/{fieldIdOrKey}/value` | `write:jira-work` | `write:app-data:jira` |
| GET `/rest/api/3/jql/function/computation`, POST `/rest/api/3/jql/function/computation/search` | `read:jira-work` | `read:app-data:jira` |
| POST `/rest/api/3/jql/function/computation`, DELETE `/rest/api/3/uiModifications/{uiModificationId}` | `write:jira-work` | `write:app-data:jira` |

- From February 1, 2027 [portfolioChildIssuesOf](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3526) begins including team-managed descendants. Check saved filters for wider results.
- [Personal API tokens](https://developer.atlassian.com/changelog/#CHANGE-3551) unused for 90 days face revocation from March 1. Treat access tokens as opaque. The [scope claim](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3695) can omit scopes. Use introspection if necessary.
- Authenticate [expression evaluation](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3612) on v2 and v3 before June 7. Remove [default editor](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3707) calls before June 15. The editor is always NEW. Use plural [context defaultValues](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3543); the notice says July 2027 but does not confirm a specific enforcement date.
- [Forge Story Points](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3595) on January 18 and [app server TLS requirements](https://developer.atlassian.com/changelog/#CHANGE-3704) on February 22 concern UI or hosting. The [Quick Search notice](https://developer.atlassian.com/cloud/jira/platform/changelog/#CHANGE-3737) announces removal of Smart Queries without specifying a date. These changes do not add REST operations to this client.

## Data Center

Compare [Jira 11.3](https://developer.atlassian.com/server/jira/platform/rest/v11003/intro/) with [12.0](https://developer.atlassian.com/server/jira/platform/rest/v12000/intro/) and JSM [11.3](https://dac-static.atlassian.com/server/jira-servicedesk/11.3.swagger.v3.json) with [12.0](https://dac-static.atlassian.com/server/jira-servicedesk/12.0.swagger.v3.json). These are schema comparisons only. Keep the instance base URL and prefer `Auth::bearer` with a PAT. Basic is disabled by default on Jira 11. Use instance OAuth rather than the Cloud consent helper. Continue using instance-specific offset and numbered pages. Provide seconds and an explicit offset for sprint dates on 12.0.

Role actors gain optional ID, display name and type. Reciprocal issue links can contain `id` and `self` under source and target. JSM portal and software information expose both field spellings via `links.or(get_links)` and request choices support nested `children`. A removed optional cluster lock field can still be absent. No new servlet internals are exposed.

## Verification limits

Workspace Events behavior has not been checked against a live Atlassian tenant; current coverage uses HTTP mocks and schema examples. Admin directory `sortBy` is schema-supported but its JSON encoding has no live runtime confirmation. Jira Data Center 11.3 and 12.0 changes come from schema comparisons, not live instances. The official Version example supplies a numeric `releaseDate` although its schema declares a date string; that example does not validate against the unchanged SDK field type. Exhaustive user-search pagination may issue more requests, including a final request to distinguish a capped response from a short page. Treat these as documented compatibility limits, not verified server behavior.
