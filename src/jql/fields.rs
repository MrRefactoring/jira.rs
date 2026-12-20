// @generated. Do not edit: change the JQL catalog in apis-code-gen.
use super::{Clause, Field, Value, field};
/// Supported comparisons for choice fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice(Field);
impl Choice {
    pub fn name(&self) -> &str {
        self.0.name()
    }
    pub fn eq(self, value: impl Into<Value>) -> Clause {
        self.0.eq(value)
    }
    pub fn ne(self, value: impl Into<Value>) -> Clause {
        self.0.ne(value)
    }
    pub fn is_in(self, value: impl IntoIterator<Item = impl Into<Value>>) -> Clause {
        self.0.is_in(value)
    }
    pub fn not_in(self, value: impl IntoIterator<Item = impl Into<Value>>) -> Clause {
        self.0.not_in(value)
    }
    pub fn is_empty(self) -> Clause {
        self.0.is_empty()
    }
    pub fn is_not_empty(self) -> Clause {
        self.0.is_not_empty()
    }

    pub fn in_function(self, function: Value) -> Clause {
        self.0.in_function(function)
    }
    pub fn not_in_function(self, function: Value) -> Clause {
        self.0.not_in_function(function)
    }
}
/// Supported comparisons for required fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Required(Field);
impl Required {
    pub fn name(&self) -> &str {
        self.0.name()
    }
    pub fn eq(self, value: impl Into<Value>) -> Clause {
        self.0.eq(value)
    }
    pub fn ne(self, value: impl Into<Value>) -> Clause {
        self.0.ne(value)
    }
    pub fn is_in(self, value: impl IntoIterator<Item = impl Into<Value>>) -> Clause {
        self.0.is_in(value)
    }
    pub fn not_in(self, value: impl IntoIterator<Item = impl Into<Value>>) -> Clause {
        self.0.not_in(value)
    }

    pub fn in_function(self, function: Value) -> Clause {
        self.0.in_function(function)
    }
    pub fn not_in_function(self, function: Value) -> Clause {
        self.0.not_in_function(function)
    }
}
/// Supported comparisons for comparable fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparable(Field);
impl Comparable {
    pub fn name(&self) -> &str {
        self.0.name()
    }
    pub fn eq(self, value: impl Into<Value>) -> Clause {
        self.0.eq(value)
    }
    pub fn ne(self, value: impl Into<Value>) -> Clause {
        self.0.ne(value)
    }
    pub fn is_in(self, value: impl IntoIterator<Item = impl Into<Value>>) -> Clause {
        self.0.is_in(value)
    }
    pub fn not_in(self, value: impl IntoIterator<Item = impl Into<Value>>) -> Clause {
        self.0.not_in(value)
    }
    pub fn gt(self, value: impl Into<Value>) -> Clause {
        self.0.gt(value)
    }
    pub fn gte(self, value: impl Into<Value>) -> Clause {
        self.0.gte(value)
    }
    pub fn lt(self, value: impl Into<Value>) -> Clause {
        self.0.lt(value)
    }
    pub fn lte(self, value: impl Into<Value>) -> Clause {
        self.0.lte(value)
    }
    pub fn is_empty(self) -> Clause {
        self.0.is_empty()
    }
    pub fn is_not_empty(self) -> Clause {
        self.0.is_not_empty()
    }

    pub fn in_function(self, function: Value) -> Clause {
        self.0.in_function(function)
    }
    pub fn not_in_function(self, function: Value) -> Clause {
        self.0.not_in_function(function)
    }
}
/// Supported comparisons for count fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Count(Field);
impl Count {
    pub fn name(&self) -> &str {
        self.0.name()
    }
    pub fn eq(self, value: impl Into<Value>) -> Clause {
        self.0.eq(value)
    }
    pub fn ne(self, value: impl Into<Value>) -> Clause {
        self.0.ne(value)
    }
    pub fn is_in(self, value: impl IntoIterator<Item = impl Into<Value>>) -> Clause {
        self.0.is_in(value)
    }
    pub fn not_in(self, value: impl IntoIterator<Item = impl Into<Value>>) -> Clause {
        self.0.not_in(value)
    }
    pub fn gt(self, value: impl Into<Value>) -> Clause {
        self.0.gt(value)
    }
    pub fn gte(self, value: impl Into<Value>) -> Clause {
        self.0.gte(value)
    }
    pub fn lt(self, value: impl Into<Value>) -> Clause {
        self.0.lt(value)
    }
    pub fn lte(self, value: impl Into<Value>) -> Clause {
        self.0.lte(value)
    }

    pub fn in_function(self, function: Value) -> Clause {
        self.0.in_function(function)
    }
    pub fn not_in_function(self, function: Value) -> Clause {
        self.0.not_in_function(function)
    }
}
/// Supported comparisons for text fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text(Field);
impl Text {
    pub fn name(&self) -> &str {
        self.0.name()
    }
    pub fn contains(self, value: impl Into<Value>) -> Clause {
        self.0.contains(value)
    }
    pub fn not_contains(self, value: impl Into<Value>) -> Clause {
        self.0.not_contains(value)
    }
    pub fn is_empty(self) -> Clause {
        self.0.is_empty()
    }
    pub fn is_not_empty(self) -> Clause {
        self.0.is_not_empty()
    }
}
/// Supported comparisons for search fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search(Field);
impl Search {
    pub fn name(&self) -> &str {
        self.0.name()
    }
    pub fn contains(self, value: impl Into<Value>) -> Clause {
        self.0.contains(value)
    }
}
/// Supported comparisons for comment fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment(Field);
impl Comment {
    pub fn name(&self) -> &str {
        self.0.name()
    }
    pub fn contains(self, value: impl Into<Value>) -> Clause {
        self.0.contains(value)
    }
    pub fn not_contains(self, value: impl Into<Value>) -> Clause {
        self.0.not_contains(value)
    }
}
/// Supported comparisons for key fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key(Field);
impl Key {
    pub fn name(&self) -> &str {
        self.0.name()
    }
    pub fn eq(self, value: impl Into<Value>) -> Clause {
        self.0.eq(value)
    }
    pub fn ne(self, value: impl Into<Value>) -> Clause {
        self.0.ne(value)
    }
    pub fn is_in(self, value: impl IntoIterator<Item = impl Into<Value>>) -> Clause {
        self.0.is_in(value)
    }
    pub fn not_in(self, value: impl IntoIterator<Item = impl Into<Value>>) -> Clause {
        self.0.not_in(value)
    }
    pub fn gt(self, value: impl Into<Value>) -> Clause {
        self.0.gt(value)
    }
    pub fn gte(self, value: impl Into<Value>) -> Clause {
        self.0.gte(value)
    }
    pub fn lt(self, value: impl Into<Value>) -> Clause {
        self.0.lt(value)
    }
    pub fn lte(self, value: impl Into<Value>) -> Clause {
        self.0.lte(value)
    }
    pub fn contains(self, value: impl Into<Value>) -> Clause {
        self.0.contains(value)
    }
    pub fn not_contains(self, value: impl Into<Value>) -> Clause {
        self.0.not_contains(value)
    }

    pub fn in_function(self, function: Value) -> Clause {
        self.0.in_function(function)
    }
    pub fn not_in_function(self, function: Value) -> Clause {
        self.0.not_in_function(function)
    }
}
/// Supported comparisons for exact fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exact(Field);
impl Exact {
    pub fn name(&self) -> &str {
        self.0.name()
    }
    pub fn eq(self, value: impl Into<Value>) -> Clause {
        self.0.eq(value)
    }
}
/// Supported comparisons for presence fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Presence(Field);
impl Presence {
    pub fn name(&self) -> &str {
        self.0.name()
    }
    pub fn is_empty(self) -> Clause {
        self.0.is_empty()
    }
    pub fn is_not_empty(self) -> Clause {
        self.0.is_not_empty()
    }
}
/// Supported comparisons for sla fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sla(Field);
impl Sla {
    pub fn name(&self) -> &str {
        self.0.name()
    }
    pub fn eq(self, value: impl Into<Value>) -> Clause {
        self.0.eq(value)
    }
    pub fn ne(self, value: impl Into<Value>) -> Clause {
        self.0.ne(value)
    }
    pub fn gt(self, value: impl Into<Value>) -> Clause {
        self.0.gt(value)
    }
    pub fn gte(self, value: impl Into<Value>) -> Clause {
        self.0.gte(value)
    }
    pub fn lt(self, value: impl Into<Value>) -> Clause {
        self.0.lt(value)
    }
    pub fn lte(self, value: impl Into<Value>) -> Clause {
        self.0.lte(value)
    }
}
/// `project` (project). Cloud and Data Center.
pub fn project() -> Choice {
    Choice(field("project"))
}
/// `space` (project). Cloud.
pub fn space() -> Choice {
    Choice(field("space"))
}
/// `spaceType` (project). Cloud.
pub fn space_type() -> Required {
    Required(field("spaceType"))
}
/// `parentSpace` (project). Cloud.
pub fn parent_space() -> Required {
    Required(field("parentSpace"))
}
/// `key` (issue). Cloud and Data Center.
pub fn key() -> Key {
    Key(field("key"))
}
/// `issueKey` (issue). Cloud and Data Center.
pub fn issue_key() -> Key {
    Key(field("issueKey"))
}
/// `workItemKey` (issue). Cloud.
pub fn work_item_key() -> Key {
    Key(field("workItemKey"))
}
/// `assignee` (user). Cloud and Data Center.
pub fn assignee() -> Choice {
    Choice(field("assignee"))
}
/// `creator` (user). Cloud and Data Center.
pub fn creator() -> Choice {
    Choice(field("creator"))
}
/// `reporter` (user). Cloud and Data Center.
pub fn reporter() -> Choice {
    Choice(field("reporter"))
}
/// `watcher` (user). Cloud and Data Center.
pub fn watcher() -> Choice {
    Choice(field("watcher"))
}
/// `voter` (user). Cloud and Data Center.
pub fn voter() -> Choice {
    Choice(field("voter"))
}
/// `worklogAuthor` (user). Data Center.
pub fn worklog_author() -> Choice {
    Choice(field("worklogAuthor"))
}
/// `created` (date). Cloud and Data Center.
pub fn created() -> Comparable {
    Comparable(field("created"))
}
/// `updated` (date). Cloud and Data Center.
pub fn updated() -> Comparable {
    Comparable(field("updated"))
}
/// `resolved` (date). Cloud and Data Center.
pub fn resolved() -> Comparable {
    Comparable(field("resolved"))
}
/// `due` (date). Cloud and Data Center.
pub fn due() -> Comparable {
    Comparable(field("due"))
}
/// `lastViewed` (date). Cloud and Data Center.
pub fn last_viewed() -> Comparable {
    Comparable(field("lastViewed"))
}
/// `worklogDate` (date). Cloud and Data Center.
pub fn worklog_date() -> Comparable {
    Comparable(field("worklogDate"))
}
/// `request-last-activity-time` (date). Cloud and Data Center.
pub fn request_last_activity_time() -> Comparable {
    Comparable(field("request-last-activity-time"))
}
/// `affectedVersion` (version). Cloud and Data Center.
pub fn affected_version() -> Comparable {
    Comparable(field("affectedVersion"))
}
/// `fixVersion` (version). Cloud and Data Center.
pub fn fix_version() -> Comparable {
    Comparable(field("fixVersion"))
}
/// `priority` (option). Cloud and Data Center.
pub fn priority() -> Comparable {
    Comparable(field("priority"))
}
/// `resolution` (option). Cloud and Data Center.
pub fn resolution() -> Comparable {
    Comparable(field("resolution"))
}
/// `timeSpent` (number). Cloud and Data Center.
pub fn time_spent() -> Comparable {
    Comparable(field("timeSpent"))
}
/// `originalEstimate` (number). Cloud and Data Center.
pub fn original_estimate() -> Comparable {
    Comparable(field("originalEstimate"))
}
/// `remainingEstimate` (number). Cloud and Data Center.
pub fn remaining_estimate() -> Comparable {
    Comparable(field("remainingEstimate"))
}
/// `workRatio` (number). Cloud and Data Center.
pub fn work_ratio() -> Comparable {
    Comparable(field("workRatio"))
}
/// `votes` (number). Cloud and Data Center.
pub fn votes() -> Count {
    Count(field("votes"))
}
/// `watchers` (number). Cloud and Data Center.
pub fn watchers() -> Count {
    Count(field("watchers"))
}
/// `hierarchyLevel` (number). Cloud.
pub fn hierarchy_level() -> Count {
    Count(field("hierarchyLevel"))
}
/// `status` (option). Cloud and Data Center.
pub fn status() -> Choice {
    Choice(field("status"))
}
/// `labels` (option). Cloud and Data Center.
pub fn labels() -> Choice {
    Choice(field("labels"))
}
/// `component` (option). Cloud and Data Center.
pub fn component() -> Choice {
    Choice(field("component"))
}
/// `category` (option). Cloud and Data Center.
pub fn category() -> Choice {
    Choice(field("category"))
}
/// `level` (option). Cloud and Data Center.
pub fn level() -> Choice {
    Choice(field("level"))
}
/// `type` (option). Cloud and Data Center.
pub fn r#type() -> Choice {
    Choice(field("type"))
}
/// `issueType` (option). Cloud and Data Center.
pub fn issue_type() -> Choice {
    Choice(field("issueType"))
}
/// `sprint` (option). Cloud and Data Center.
pub fn sprint() -> Choice {
    Choice(field("sprint"))
}
/// `request-channel-type` (option). Cloud and Data Center.
pub fn request_channel_type() -> Choice {
    Choice(field("request-channel-type"))
}
/// `statusCategory` (option). Cloud and Data Center.
pub fn status_category() -> Required {
    Required(field("statusCategory"))
}
/// `filter` (option). Cloud and Data Center.
pub fn filter() -> Required {
    Required(field("filter"))
}
/// `parent` (option). Cloud and Data Center.
pub fn parent() -> Required {
    Required(field("parent"))
}
/// `issueLinkType` (option). Cloud and Data Center.
pub fn issue_link_type() -> Required {
    Required(field("issueLinkType"))
}
/// `summary` (text). Cloud and Data Center.
pub fn summary() -> Text {
    Text(field("summary"))
}
/// `description` (text). Cloud and Data Center.
pub fn description() -> Text {
    Text(field("description"))
}
/// `environment` (text). Cloud and Data Center.
pub fn environment() -> Text {
    Text(field("environment"))
}
/// `text` (text). Cloud and Data Center.
pub fn text() -> Search {
    Search(field("text"))
}
/// `worklogComment` (text). Cloud and Data Center.
pub fn worklog_comment() -> Search {
    Search(field("worklogComment"))
}
/// `textfields` (text). Cloud.
pub fn textfields() -> Search {
    Search(field("textfields"))
}
/// `comment` (text). Cloud and Data Center.
pub fn comment() -> Comment {
    Comment(field("comment"))
}
/// `attachments` (attachment). Cloud and Data Center.
pub fn attachments() -> Presence {
    Presence(field("attachments"))
}
/// `approvals` (approval). Cloud and Data Center.
pub fn approvals() -> Exact {
    Exact(field("approvals"))
}
/// `Time to resolution` (duration). Cloud and Data Center.
pub fn time_to_resolution() -> Sla {
    Sla(field("Time to resolution"))
}
/// `Time to first response` (duration). Cloud and Data Center.
pub fn time_to_first_response() -> Sla {
    Sla(field("Time to first response"))
}
/// `Customer Request Type` (option). Data Center.
pub fn customer_request_type() -> Required {
    Required(field("Customer Request Type"))
}
/// `Epic Link` (issue). Cloud and Data Center.
pub fn epic_link() -> Choice {
    Choice(field("Epic Link"))
}
/// `Request Type` (option). Cloud.
pub fn request_type() -> Required {
    Required(field("Request Type"))
}
/// `organizations` (option). Cloud.
pub fn organizations() -> Required {
    Required(field("organizations"))
}
/// `workItemLink` (option). Cloud.
pub fn work_item_link() -> Required {
    Required(field("workItemLink"))
}
/// `workItemLinkType` (option). Cloud.
pub fn work_item_link_type() -> Required {
    Required(field("workItemLinkType"))
}
/// `linkedWorkItem` (issue). Cloud.
pub fn linked_work_item() -> Exact {
    Exact(field("linkedWorkItem"))
}
/// `parentEpic` (issue). Cloud.
pub fn parent_epic() -> Exact {
    Exact(field("parentEpic"))
}
/// `change-gating-type` (option). Cloud.
pub fn change_gating_type() -> Choice {
    Choice(field("change-gating-type"))
}
/// `journeyID` (option). Cloud.
pub fn journey_id() -> Choice {
    Choice(field("journeyID"))
}
/// `journeyParentOfTypeId` (option). Cloud.
pub fn journey_parent_of_type_id() -> Choice {
    Choice(field("journeyParentOfTypeId"))
}
/// `journeyTypeId` (option). Cloud.
pub fn journey_type_id() -> Choice {
    Choice(field("journeyTypeId"))
}
/// `journeyTypeVersion` (option). Cloud.
pub fn journey_type_version() -> Choice {
    Choice(field("journeyTypeVersion"))
}
/// `journeyWorkItemId` (option). Cloud.
pub fn journey_work_item_id() -> Choice {
    Choice(field("journeyWorkItemId"))
}
