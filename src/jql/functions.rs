// @generated. Do not edit: change the JQL catalog in apis-code-gen.
use super::{Value, func, func_with};
/// `currentUser()` returns user. Cloud and Data Center.
pub fn current_user() -> Value {
    func("currentUser")
}
/// `currentLogin()` returns date. Cloud and Data Center.
pub fn current_login() -> Value {
    func("currentLogin")
}
/// `lastLogin()` returns date. Cloud and Data Center.
pub fn last_login() -> Value {
    func("lastLogin")
}
/// `now()` returns date. Cloud and Data Center.
pub fn now() -> Value {
    func("now")
}
/// `startOfDay()` returns date. Cloud and Data Center.
pub fn start_of_day() -> Value {
    func("startOfDay")
}
/// `startOfDay()` returns date. Cloud and Data Center.
pub fn start_of_day_with(increment: impl Into<Value>) -> Value {
    func_with("startOfDay", [increment.into()])
}
/// `startOfWeek()` returns date. Cloud and Data Center.
pub fn start_of_week() -> Value {
    func("startOfWeek")
}
/// `startOfWeek()` returns date. Cloud and Data Center.
pub fn start_of_week_with(increment: impl Into<Value>) -> Value {
    func_with("startOfWeek", [increment.into()])
}
/// `startOfMonth()` returns date. Cloud and Data Center.
pub fn start_of_month() -> Value {
    func("startOfMonth")
}
/// `startOfMonth()` returns date. Cloud and Data Center.
pub fn start_of_month_with(increment: impl Into<Value>) -> Value {
    func_with("startOfMonth", [increment.into()])
}
/// `startOfYear()` returns date. Cloud and Data Center.
pub fn start_of_year() -> Value {
    func("startOfYear")
}
/// `startOfYear()` returns date. Cloud and Data Center.
pub fn start_of_year_with(increment: impl Into<Value>) -> Value {
    func_with("startOfYear", [increment.into()])
}
/// `endOfDay()` returns date. Cloud and Data Center.
pub fn end_of_day() -> Value {
    func("endOfDay")
}
/// `endOfDay()` returns date. Cloud and Data Center.
pub fn end_of_day_with(increment: impl Into<Value>) -> Value {
    func_with("endOfDay", [increment.into()])
}
/// `endOfWeek()` returns date. Cloud and Data Center.
pub fn end_of_week() -> Value {
    func("endOfWeek")
}
/// `endOfWeek()` returns date. Cloud and Data Center.
pub fn end_of_week_with(increment: impl Into<Value>) -> Value {
    func_with("endOfWeek", [increment.into()])
}
/// `endOfMonth()` returns date. Cloud and Data Center.
pub fn end_of_month() -> Value {
    func("endOfMonth")
}
/// `endOfMonth()` returns date. Cloud and Data Center.
pub fn end_of_month_with(increment: impl Into<Value>) -> Value {
    func_with("endOfMonth", [increment.into()])
}
/// `endOfYear()` returns date. Cloud and Data Center.
pub fn end_of_year() -> Value {
    func("endOfYear")
}
/// `endOfYear()` returns date. Cloud and Data Center.
pub fn end_of_year_with(increment: impl Into<Value>) -> Value {
    func_with("endOfYear", [increment.into()])
}
/// `membersOf()` returns users. Cloud and Data Center.
pub fn members_of(group: impl Into<Value>) -> Value {
    func_with("membersOf", [group.into()])
}
/// `cascadeOption()` returns options. Cloud and Data Center.
pub fn cascade_option(parent: impl Into<Value>) -> Value {
    func_with("cascadeOption", [parent.into()])
}
/// `cascadeOption()` returns options. Cloud and Data Center.
pub fn cascade_option_with(parent: impl Into<Value>, child: impl Into<Value>) -> Value {
    func_with("cascadeOption", [parent.into(), child.into()])
}
/// `choiceOption()` returns options. Cloud.
pub fn choice_option(choices: impl IntoIterator<Item = impl Into<Value>>) -> Value {
    func_with("choiceOption", choices)
}
/// `componentsLeadByUser()` returns components. Cloud and Data Center.
pub fn components_lead_by_user() -> Value {
    func("componentsLeadByUser")
}
/// `componentsLeadByUser()` returns components. Cloud and Data Center.
pub fn components_lead_by_user_with(user: impl Into<Value>) -> Value {
    func_with("componentsLeadByUser", [user.into()])
}
/// `closedSprints()` returns sprints. Cloud and Data Center.
pub fn closed_sprints() -> Value {
    func("closedSprints")
}
/// `futureSprints()` returns sprints. Cloud and Data Center.
pub fn future_sprints() -> Value {
    func("futureSprints")
}
/// `openSprints()` returns sprints. Cloud and Data Center.
pub fn open_sprints() -> Value {
    func("openSprints")
}
/// `earliestUnreleasedVersion()` returns version. Cloud and Data Center.
pub fn earliest_unreleased_version(project: impl Into<Value>) -> Value {
    func_with("earliestUnreleasedVersion", [project.into()])
}
/// `latestReleasedVersion()` returns version. Cloud and Data Center.
pub fn latest_released_version(project: impl Into<Value>) -> Value {
    func_with("latestReleasedVersion", [project.into()])
}
/// `releasedVersions()` returns versions. Cloud and Data Center.
pub fn released_versions() -> Value {
    func("releasedVersions")
}
/// `releasedVersions()` returns versions. Cloud and Data Center.
pub fn released_versions_with(project: impl Into<Value>) -> Value {
    func_with("releasedVersions", [project.into()])
}
/// `unreleasedVersions()` returns versions. Cloud and Data Center.
pub fn unreleased_versions() -> Value {
    func("unreleasedVersions")
}
/// `unreleasedVersions()` returns versions. Cloud and Data Center.
pub fn unreleased_versions_with(project: impl Into<Value>) -> Value {
    func_with("unreleasedVersions", [project.into()])
}
/// `updatedBy()` returns issues. Cloud and Data Center.
pub fn updated_by(user: impl Into<Value>) -> Value {
    func_with("updatedBy", [user.into()])
}
/// `updatedBy()` returns issues. Cloud and Data Center.
pub fn updated_by_with(user: impl Into<Value>, from: impl Into<Value>) -> Value {
    func_with("updatedBy", [user.into(), from.into()])
}
/// `updatedBy()` returns issues. Cloud and Data Center.
pub fn updated_by_between(user: impl Into<Value>, from: impl Into<Value>, to: impl Into<Value>) -> Value {
    func_with("updatedBy", [user.into(), from.into(), to.into()])
}
/// `approved()` returns approval. Cloud and Data Center.
pub fn approved() -> Value {
    func("approved")
}
/// `myApproval()` returns approval. Cloud and Data Center.
pub fn my_approval() -> Value {
    func("myApproval")
}
/// `myPending()` returns approval. Cloud and Data Center.
pub fn my_pending() -> Value {
    func("myPending")
}
/// `pending()` returns approval. Cloud and Data Center.
pub fn pending() -> Value {
    func("pending")
}
/// `approver()` returns approval. Cloud and Data Center.
pub fn approver(users: impl IntoIterator<Item = impl Into<Value>>) -> Value {
    func_with("approver", users)
}
/// `pendingBy()` returns approval. Cloud and Data Center.
pub fn pending_by(users: impl IntoIterator<Item = impl Into<Value>>) -> Value {
    func_with("pendingBy", users)
}
/// `pendingApprovalBy()` returns approval. Cloud.
pub fn pending_approval_by(users: impl IntoIterator<Item = impl Into<Value>>) -> Value {
    func_with("pendingApprovalBy", users)
}
/// `myPendingApproval()` returns approval. Cloud.
pub fn my_pending_approval() -> Value {
    func("myPendingApproval")
}
/// `breached()` returns SLA status. Cloud and Data Center.
pub fn breached() -> Value {
    func("breached")
}
/// `completed()` returns SLA status. Cloud and Data Center.
pub fn completed() -> Value {
    func("completed")
}
/// `everBreached()` returns SLA status. Cloud and Data Center.
pub fn ever_breached() -> Value {
    func("everBreached")
}
/// `paused()` returns SLA status. Cloud and Data Center.
pub fn paused() -> Value {
    func("paused")
}
/// `running()` returns SLA status. Cloud and Data Center.
pub fn running() -> Value {
    func("running")
}
/// `withinCalendarHours()` returns SLA status. Cloud and Data Center.
pub fn within_calendar_hours() -> Value {
    func("withinCalendarHours")
}
/// `remaining()` returns duration. Cloud and Data Center.
pub fn remaining() -> Value {
    func("remaining")
}
/// `remaining()` returns duration. Cloud and Data Center.
pub fn remaining_with(duration: impl Into<Value>) -> Value {
    func_with("remaining", [duration.into()])
}
/// `elapsed()` returns duration. Data Center.
pub fn elapsed() -> Value {
    func("elapsed")
}
/// `elapsed()` returns duration. Data Center.
pub fn elapsed_with(duration: impl Into<Value>) -> Value {
    func_with("elapsed", [duration.into()])
}
/// `outdated()` returns SLA status. Data Center.
pub fn outdated() -> Value {
    func("outdated")
}
/// `customerDetail()` returns users. Cloud.
pub fn customer_detail(field: impl Into<Value>, value: impl Into<Value>) -> Value {
    func_with("customerDetail", [field.into(), value.into()])
}
/// `entitlementDetail()` returns entitlements. Cloud.
pub fn entitlement_detail(field: impl Into<Value>, value: impl Into<Value>) -> Value {
    func_with("entitlementDetail", [field.into(), value.into()])
}
/// `entitlementProduct()` returns entitlements. Cloud.
pub fn entitlement_product(product: impl Into<Value>) -> Value {
    func_with("entitlementProduct", [product.into()])
}
/// `organizationDetail()` returns organizations. Cloud.
pub fn organization_detail(field: impl Into<Value>, value: impl Into<Value>) -> Value {
    func_with("organizationDetail", [field.into(), value.into()])
}
/// `organizationMembers()` returns users. Cloud.
pub fn organization_members(organizations: impl IntoIterator<Item = impl Into<Value>>) -> Value {
    func_with("organizationMembers", organizations)
}
/// `issueHistory()` returns issues. Data Center.
pub fn issue_history() -> Value {
    func("issueHistory")
}
/// `votedIssues()` returns issues. Data Center.
pub fn voted_issues() -> Value {
    func("votedIssues")
}
/// `watchedIssues()` returns issues. Data Center.
pub fn watched_issues() -> Value {
    func("watchedIssues")
}
/// `issuesWithRemoteLinksByGlobalId()` returns issues. Data Center.
pub fn issues_with_remote_links_by_global_id(ids: impl IntoIterator<Item = impl Into<Value>>) -> Value {
    func_with("issuesWithRemoteLinksByGlobalId", ids)
}
/// `linkedIssues()` returns issues. Data Center.
pub fn linked_issues(key: impl Into<Value>) -> Value {
    func_with("linkedIssues", [key.into()])
}
/// `linkedIssues()` returns issues. Data Center.
pub fn linked_issues_with(key: impl Into<Value>, link_type: impl Into<Value>) -> Value {
    func_with("linkedIssues", [key.into(), link_type.into()])
}
/// `standardIssueTypes()` returns issue types. Data Center.
pub fn standard_issue_types() -> Value {
    func("standardIssueTypes")
}
/// `subtaskIssueTypes()` returns issue types. Data Center.
pub fn subtask_issue_types() -> Value {
    func("subtaskIssueTypes")
}
/// `projectsLeadByUser()` returns projects. Data Center.
pub fn projects_lead_by_user() -> Value {
    func("projectsLeadByUser")
}
/// `projectsLeadByUser()` returns projects. Data Center.
pub fn projects_lead_by_user_with(user: impl Into<Value>) -> Value {
    func_with("projectsLeadByUser", [user.into()])
}
/// `projectsWhereUserHasPermission()` returns projects. Data Center.
pub fn projects_where_user_has_permission(permission: impl Into<Value>) -> Value {
    func_with("projectsWhereUserHasPermission", [permission.into()])
}
/// `projectsWhereUserHasRole()` returns projects. Data Center.
pub fn projects_where_user_has_role(role: impl Into<Value>) -> Value {
    func_with("projectsWhereUserHasRole", [role.into()])
}
/// `workItemHistory()` returns issues. Cloud.
pub fn work_item_history() -> Value {
    func("workItemHistory")
}
/// `votedWorkItems()` returns issues. Cloud.
pub fn voted_work_items() -> Value {
    func("votedWorkItems")
}
/// `watchedWorkItems()` returns issues. Cloud.
pub fn watched_work_items() -> Value {
    func("watchedWorkItems")
}
/// `workItemsWithRemoteLinksByGlobalId()` returns issues. Cloud.
pub fn work_items_with_remote_links_by_global_id(ids: impl IntoIterator<Item = impl Into<Value>>) -> Value {
    func_with("workItemsWithRemoteLinksByGlobalId", ids)
}
/// `linkedWorkItems()` returns issues. Cloud.
pub fn linked_work_items(key: impl Into<Value>) -> Value {
    func_with("linkedWorkItems", [key.into()])
}
/// `linkedWorkItems()` returns issues. Cloud.
pub fn linked_work_items_with(key: impl Into<Value>, link_types: impl IntoIterator<Item = impl Into<Value>>) -> Value {
    func_with("linkedWorkItems", [key.into()].into_iter().chain(link_types.into_iter().map(Into::into)))
}
/// `standardWorkTypes()` returns issue types. Cloud.
pub fn standard_work_types() -> Value {
    func("standardWorkTypes")
}
/// `subtaskWorkTypes()` returns issue types. Cloud.
pub fn subtask_work_types() -> Value {
    func("subtaskWorkTypes")
}
/// `spacesLeadByUser()` returns projects. Cloud.
pub fn spaces_lead_by_user() -> Value {
    func("spacesLeadByUser")
}
/// `spacesLeadByUser()` returns projects. Cloud.
pub fn spaces_lead_by_user_with(user: impl Into<Value>) -> Value {
    func_with("spacesLeadByUser", [user.into()])
}
/// `spacesWhereUserHasPermission()` returns projects. Cloud.
pub fn spaces_where_user_has_permission(permission: impl Into<Value>) -> Value {
    func_with("spacesWhereUserHasPermission", [permission.into()])
}
/// `spacesWhereUserHasRole()` returns projects. Cloud.
pub fn spaces_where_user_has_role(role: impl Into<Value>) -> Value {
    func_with("spacesWhereUserHasRole", [role.into()])
}
