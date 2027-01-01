// @generated. Do not edit: change the generator or the specification.

use super::*;
use serde::{Deserialize, Serialize};

/// A document in Atlassian Document Format, or a string of wiki markup — a string is sent to the v2 endpoint that parses it, and Jira stores the document it made of it. One write goes to one endpoint, so `description`, `environment`, the comment bodies and the worklog comments in `update` are all markup or all documents; a multi-line custom field is not looked at and has to be given in the same form as them.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
pub enum IssueFieldsDescription {
    Document(Document),
    Variant1(String),
    /// A shape the specification does not describe.
    Other(serde_json::Value),
}

crate::core::untagged::untagged!(IssueFieldsDescription { Document, Variant1, Other });

/// A document in Atlassian Document Format, or a string of wiki markup — a string is sent to the v2 endpoint that parses it, and Jira stores the document it made of it. One write goes to one endpoint, so `description`, `environment`, the comment bodies and the worklog comments in `update` are all markup or all documents; a multi-line custom field is not looked at and has to be given in the same form as them.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
pub enum IssueFieldsEnvironment {
    Document(Document),
    Variant1(String),
    /// A shape the specification does not describe.
    Other(serde_json::Value),
}

crate::core::untagged::untagged!(IssueFieldsEnvironment { Document, Variant1, Other });

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IssueFieldsSoftArchivedArchivedBy {
    /// The account ID of the user, which uniquely identifies the user across all Atlassian products. For example, *5b10ac8d82e05b22cc7d4ef5*.
    #[serde(rename = "accountId", default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// The type of account represented by this user. This will be one of 'atlassian' (normal users), 'app' (application user) or 'customer' (Jira Service Desk customer user)
    #[serde(rename = "accountType", default, skip_serializing_if = "Option::is_none")]
    pub account_type: Option<String>,
    /// Whether the user is active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(rename = "avatarUrls", default, skip_serializing_if = "Option::is_none")]
    pub avatar_urls: Option<AvatarUrls>,
    /// The display name of the user. Depending on the user’s privacy settings, this may return an alternative value.
    #[serde(rename = "displayName", default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(rename = "emailAddress", default, skip_serializing_if = "Option::is_none")]
    pub email_address: Option<String>,
    /// The URL of the user.
    #[serde(rename = "self", default, skip_serializing_if = "Option::is_none")]
    pub self_: Option<String>,
    #[serde(rename = "timeZone", default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IssueFieldsSoftArchived {
    #[serde(rename = "isArchived", default, skip_serializing_if = "Option::is_none")]
    pub is_archived: Option<bool>,
    #[serde(rename = "archivedBy", default, skip_serializing_if = "Option::is_none")]
    pub archived_by: Option<IssueFieldsSoftArchivedArchivedBy>,
}

/// The fields of an issue: the system fields by name, and every custom field by its `customfield_` key alongside them. Reading one, the fields the request did not ask for are absent; writing one, the fields left out are left as they were.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct IssueFields {
    /// The one-line title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// A document in Atlassian Document Format, or a string of wiki markup — a string is sent to the v2 endpoint that parses it, and Jira stores the document it made of it. One write goes to one endpoint, so `description`, `environment`, the comment bodies and the worklog comments in `update` are all markup or all documents; a multi-line custom field is not looked at and has to be given in the same form as them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<IssueFieldsDescription>,
    /// A document in Atlassian Document Format, or a string of wiki markup — a string is sent to the v2 endpoint that parses it, and Jira stores the document it made of it. One write goes to one endpoint, so `description`, `environment`, the comment bodies and the worklog comments in `update` are all markup or all documents; a multi-line custom field is not looked at and has to be given in the same form as them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<IssueFieldsEnvironment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issuetype: Option<IssueTypeDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<Project>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<StatusDetails>,
    #[serde(rename = "statusCategory", default, skip_serializing_if = "Option::is_none")]
    pub status_category: Option<StatusCategory>,
    #[serde(rename = "softArchived", default, skip_serializing_if = "Option::is_none")]
    pub soft_archived: Option<IssueFieldsSoftArchived>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<Resolution>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee: Option<UserDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reporter: Option<UserDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creator: Option<UserDetails>,
    /// When the issue was created.
    #[cfg(feature = "jiff")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime"
    )]
    pub created: Option<jiff::Timestamp>,
    /// When the issue was created.
    #[cfg(not(feature = "jiff"))]
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::core::deserialize_timestamp")]
    pub created: Option<String>,
    /// When the issue last changed.
    #[cfg(feature = "jiff")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime"
    )]
    pub updated: Option<jiff::Timestamp>,
    /// When the issue last changed.
    #[cfg(not(feature = "jiff"))]
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::core::deserialize_timestamp")]
    pub updated: Option<String>,
    /// When the issue was resolved.
    #[cfg(feature = "jiff")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime"
    )]
    pub resolutiondate: Option<jiff::Timestamp>,
    /// When the issue was resolved.
    #[cfg(not(feature = "jiff"))]
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::core::deserialize_timestamp")]
    pub resolutiondate: Option<String>,
    /// When the issue last moved between status categories.
    #[cfg(feature = "jiff")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime"
    )]
    pub statuscategorychangedate: Option<jiff::Timestamp>,
    /// When the issue last moved between status categories.
    #[cfg(not(feature = "jiff"))]
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::core::deserialize_timestamp")]
    pub statuscategorychangedate: Option<String>,
    /// When the current user last opened the issue.
    #[cfg(feature = "jiff")]
    #[serde(
        rename = "lastViewed",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_datetime",
        serialize_with = "crate::core::serialize_datetime"
    )]
    pub last_viewed: Option<jiff::Timestamp>,
    /// When the current user last opened the issue.
    #[cfg(not(feature = "jiff"))]
    #[serde(
        rename = "lastViewed",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::core::deserialize_timestamp"
    )]
    pub last_viewed: Option<String>,
    /// The due date, as `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duedate: Option<String>,
    /// The labels on the issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<ProjectComponent>>,
    #[serde(rename = "fixVersions", default, skip_serializing_if = "Option::is_none")]
    pub fix_versions: Option<Vec<Version>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub versions: Option<Vec<Version>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<Box<Issue>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtasks: Option<Vec<Issue>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issuelinks: Option<Vec<IssueLink>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<Vec<Attachment>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<PageOfComments>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worklog: Option<PageOfWorklogs>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timetracking: Option<TimeTrackingDetails>,
    /// Seconds logged on the issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timespent: Option<i64>,
    /// Seconds still estimated on the issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeestimate: Option<i64>,
    /// Seconds the issue was first estimated at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeoriginalestimate: Option<i64>,
    /// Seconds logged on the issue and its subtasks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aggregatetimespent: Option<i64>,
    /// Seconds still estimated on the issue and its subtasks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aggregatetimeestimate: Option<i64>,
    /// Seconds the issue and its subtasks were first estimated at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aggregatetimeoriginalestimate: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<IssueProgress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aggregateprogress: Option<IssueProgress>,
    /// Time spent as a percentage of the original estimate, or -1 where nothing was estimated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workratio: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub votes: Option<Votes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watches: Option<Watchers>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security: Option<SecurityLevel>,
    /// Keys the specification does not describe, kept rather than dropped.
    #[serde(flatten)]
    pub additional: std::collections::HashMap<String, serde_json::Value>,
}

impl crate::core::Extensible for IssueFields {
    const FIELDS: &'static [&'static str] = &[
        "summary",
        "description",
        "environment",
        "issuetype",
        "project",
        "status",
        "statusCategory",
        "softArchived",
        "priority",
        "resolution",
        "assignee",
        "reporter",
        "creator",
        "created",
        "updated",
        "resolutiondate",
        "statuscategorychangedate",
        "lastViewed",
        "duedate",
        "labels",
        "components",
        "fixVersions",
        "versions",
        "parent",
        "subtasks",
        "issuelinks",
        "attachment",
        "comment",
        "worklog",
        "timetracking",
        "timespent",
        "timeestimate",
        "timeoriginalestimate",
        "aggregatetimespent",
        "aggregatetimeestimate",
        "aggregatetimeoriginalestimate",
        "progress",
        "aggregateprogress",
        "workratio",
        "votes",
        "watches",
        "security",
    ];

    fn additional(&self) -> &std::collections::HashMap<String, serde_json::Value> {
        &self.additional
    }

    fn additional_mut(&mut self) -> &mut std::collections::HashMap<String, serde_json::Value> {
        &mut self.additional
    }
}
