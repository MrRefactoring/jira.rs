# JQL reference

The platform column identifies the Atlassian reference that lists each name. Some functions require Jira Service Management or Jira Software.

Cloud [fields](https://support.atlassian.com/jira-software-cloud/docs/jql-fields/) and [functions](https://support.atlassian.com/jira-software-cloud/docs/jql-functions/).
Data Center [fields](https://confluence.atlassian.com/jirasoftwareserver/advanced-searching-fields-reference-939938743.html) and [functions](https://confluence.atlassian.com/jirasoftwareserver/advanced-searching-functions-reference-939938746.html).

## Fields

| Rust field | JQL | Type | Platform | Methods |
|---|---|---|---|---|
| `project` | `project` | project | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `space` | `space` | project | Cloud | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `space_type` | `spaceType` | project | Cloud | eq, ne, is_in, not_in |
| `parent_space` | `parentSpace` | project | Cloud | eq, ne, is_in, not_in |
| `key` | `key` | issue | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, contains, not_contains |
| `issue_key` | `issueKey` | issue | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, contains, not_contains |
| `work_item_key` | `workItemKey` | issue | Cloud | eq, ne, is_in, not_in, gt, gte, lt, lte, contains, not_contains |
| `assignee` | `assignee` | user | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `creator` | `creator` | user | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `reporter` | `reporter` | user | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `watcher` | `watcher` | user | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `voter` | `voter` | user | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `worklog_author` | `worklogAuthor` | user | Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `created` | `created` | date | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `updated` | `updated` | date | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `resolved` | `resolved` | date | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `due` | `due` | date | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `last_viewed` | `lastViewed` | date | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `worklog_date` | `worklogDate` | date | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `request_last_activity_time` | `request-last-activity-time` | date | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `affected_version` | `affectedVersion` | version | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `fix_version` | `fixVersion` | version | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `priority` | `priority` | option | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `resolution` | `resolution` | option | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `time_spent` | `timeSpent` | number | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `original_estimate` | `originalEstimate` | number | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `remaining_estimate` | `remainingEstimate` | number | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `work_ratio` | `workRatio` | number | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte, is_empty, is_not_empty |
| `votes` | `votes` | number | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte |
| `watchers` | `watchers` | number | Cloud and Data Center | eq, ne, is_in, not_in, gt, gte, lt, lte |
| `hierarchy_level` | `hierarchyLevel` | number | Cloud | eq, ne, is_in, not_in, gt, gte, lt, lte |
| `status` | `status` | option | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `labels` | `labels` | option | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `component` | `component` | option | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `category` | `category` | option | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `level` | `level` | option | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `r#type` | `type` | option | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `issue_type` | `issueType` | option | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `sprint` | `sprint` | option | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `request_channel_type` | `request-channel-type` | option | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `status_category` | `statusCategory` | option | Cloud and Data Center | eq, ne, is_in, not_in |
| `filter` | `filter` | option | Cloud and Data Center | eq, ne, is_in, not_in |
| `parent` | `parent` | option | Cloud and Data Center | eq, ne, is_in, not_in |
| `issue_link_type` | `issueLinkType` | option | Cloud and Data Center | eq, ne, is_in, not_in |
| `summary` | `summary` | text | Cloud and Data Center | contains, not_contains, is_empty, is_not_empty |
| `description` | `description` | text | Cloud and Data Center | contains, not_contains, is_empty, is_not_empty |
| `environment` | `environment` | text | Cloud and Data Center | contains, not_contains, is_empty, is_not_empty |
| `text` | `text` | text | Cloud and Data Center | contains |
| `worklog_comment` | `worklogComment` | text | Cloud and Data Center | contains |
| `textfields` | `textfields` | text | Cloud | contains |
| `comment` | `comment` | text | Cloud and Data Center | contains, not_contains |
| `attachments` | `attachments` | attachment | Cloud and Data Center | is_empty, is_not_empty |
| `approvals` | `approvals` | approval | Cloud and Data Center | eq |
| `time_to_resolution` | `Time to resolution` | duration | Cloud and Data Center | eq, ne, gt, gte, lt, lte |
| `time_to_first_response` | `Time to first response` | duration | Cloud and Data Center | eq, ne, gt, gte, lt, lte |
| `customer_request_type` | `Customer Request Type` | option | Data Center | eq, ne, is_in, not_in |
| `epic_link` | `Epic Link` | issue | Cloud and Data Center | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `request_type` | `Request Type` | option | Cloud | eq, ne, is_in, not_in |
| `organizations` | `organizations` | option | Cloud | eq, ne, is_in, not_in |
| `work_item_link` | `workItemLink` | option | Cloud | eq, ne, is_in, not_in |
| `work_item_link_type` | `workItemLinkType` | option | Cloud | eq, ne, is_in, not_in |
| `linked_work_item` | `linkedWorkItem` | issue | Cloud | eq |
| `parent_epic` | `parentEpic` | issue | Cloud | eq |
| `change_gating_type` | `change-gating-type` | option | Cloud | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `journey_id` | `journeyID` | option | Cloud | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `journey_parent_of_type_id` | `journeyParentOfTypeId` | option | Cloud | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `journey_type_id` | `journeyTypeId` | option | Cloud | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `journey_type_version` | `journeyTypeVersion` | option | Cloud | eq, ne, is_in, not_in, is_empty, is_not_empty |
| `journey_work_item_id` | `journeyWorkItemId` | option | Cloud | eq, ne, is_in, not_in, is_empty, is_not_empty |

## Functions

A question mark marks an optional argument. Use the suffix `_with` for one extra argument or `_between` for two. Pass an iterable for arguments with `...`.

| Rust function | JQL | Result | Platform |
|---|---|---|---|
| `current_user` | `currentUser()` | user | Cloud and Data Center |
| `current_login` | `currentLogin()` | date | Cloud and Data Center |
| `last_login` | `lastLogin()` | date | Cloud and Data Center |
| `now` | `now()` | date | Cloud and Data Center |
| `start_of_day` | `startOfDay(increment?)` | date | Cloud and Data Center |
| `start_of_week` | `startOfWeek(increment?)` | date | Cloud and Data Center |
| `start_of_month` | `startOfMonth(increment?)` | date | Cloud and Data Center |
| `start_of_year` | `startOfYear(increment?)` | date | Cloud and Data Center |
| `end_of_day` | `endOfDay(increment?)` | date | Cloud and Data Center |
| `end_of_week` | `endOfWeek(increment?)` | date | Cloud and Data Center |
| `end_of_month` | `endOfMonth(increment?)` | date | Cloud and Data Center |
| `end_of_year` | `endOfYear(increment?)` | date | Cloud and Data Center |
| `members_of` | `membersOf(group)` | users | Cloud and Data Center |
| `cascade_option` | `cascadeOption(parent, child?)` | options | Cloud and Data Center |
| `choice_option` | `choiceOption(choices...)` | options | Cloud |
| `components_lead_by_user` | `componentsLeadByUser(user?)` | components | Cloud and Data Center |
| `closed_sprints` | `closedSprints()` | sprints | Cloud and Data Center |
| `future_sprints` | `futureSprints()` | sprints | Cloud and Data Center |
| `open_sprints` | `openSprints()` | sprints | Cloud and Data Center |
| `earliest_unreleased_version` | `earliestUnreleasedVersion(project)` | version | Cloud and Data Center |
| `latest_released_version` | `latestReleasedVersion(project)` | version | Cloud and Data Center |
| `released_versions` | `releasedVersions(project?)` | versions | Cloud and Data Center |
| `unreleased_versions` | `unreleasedVersions(project?)` | versions | Cloud and Data Center |
| `updated_by` | `updatedBy(user, from?, to?)` | issues | Cloud and Data Center |
| `approved` | `approved()` | approval | Cloud and Data Center |
| `my_approval` | `myApproval()` | approval | Cloud and Data Center |
| `my_pending` | `myPending()` | approval | Cloud and Data Center |
| `pending` | `pending()` | approval | Cloud and Data Center |
| `approver` | `approver(users...)` | approval | Cloud and Data Center |
| `pending_by` | `pendingBy(users...)` | approval | Cloud and Data Center |
| `pending_approval_by` | `pendingApprovalBy(users...)` | approval | Cloud |
| `my_pending_approval` | `myPendingApproval()` | approval | Cloud |
| `breached` | `breached()` | SLA status | Cloud and Data Center |
| `completed` | `completed()` | SLA status | Cloud and Data Center |
| `ever_breached` | `everBreached()` | SLA status | Cloud and Data Center |
| `paused` | `paused()` | SLA status | Cloud and Data Center |
| `running` | `running()` | SLA status | Cloud and Data Center |
| `within_calendar_hours` | `withinCalendarHours()` | SLA status | Cloud and Data Center |
| `remaining` | `remaining(duration?)` | duration | Cloud and Data Center |
| `elapsed` | `elapsed(duration?)` | duration | Data Center |
| `outdated` | `outdated()` | SLA status | Data Center |
| `customer_detail` | `customerDetail(field, value)` | users | Cloud |
| `entitlement_detail` | `entitlementDetail(field, value)` | entitlements | Cloud |
| `entitlement_product` | `entitlementProduct(product)` | entitlements | Cloud |
| `organization_detail` | `organizationDetail(field, value)` | organizations | Cloud |
| `organization_members` | `organizationMembers(organizations...)` | users | Cloud |
| `issue_history` | `issueHistory()` | issues | Data Center |
| `voted_issues` | `votedIssues()` | issues | Data Center |
| `watched_issues` | `watchedIssues()` | issues | Data Center |
| `issues_with_remote_links_by_global_id` | `issuesWithRemoteLinksByGlobalId(ids...)` | issues | Data Center |
| `linked_issues` | `linkedIssues(key, link_type?)` | issues | Data Center |
| `standard_issue_types` | `standardIssueTypes()` | issue types | Data Center |
| `subtask_issue_types` | `subtaskIssueTypes()` | issue types | Data Center |
| `projects_lead_by_user` | `projectsLeadByUser(user?)` | projects | Data Center |
| `projects_where_user_has_permission` | `projectsWhereUserHasPermission(permission)` | projects | Data Center |
| `projects_where_user_has_role` | `projectsWhereUserHasRole(role)` | projects | Data Center |
| `work_item_history` | `workItemHistory()` | issues | Cloud |
| `voted_work_items` | `votedWorkItems()` | issues | Cloud |
| `watched_work_items` | `watchedWorkItems()` | issues | Cloud |
| `work_items_with_remote_links_by_global_id` | `workItemsWithRemoteLinksByGlobalId(ids...)` | issues | Cloud |
| `linked_work_items` | `linkedWorkItems(key, link_types...?)` | issues | Cloud |
| `standard_work_types` | `standardWorkTypes()` | issue types | Cloud |
| `subtask_work_types` | `subtaskWorkTypes()` | issue types | Cloud |
| `spaces_lead_by_user` | `spacesLeadByUser(user?)` | projects | Cloud |
| `spaces_where_user_has_permission` | `spacesWhereUserHasPermission(permission)` | projects | Cloud |
| `spaces_where_user_has_role` | `spacesWhereUserHasRole(role)` | projects | Cloud |
