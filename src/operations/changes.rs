use super::{CustomField, Resource};
use crate::{Body, Client, Error, Result, core::encode_path_segment};
use serde_json::{Map, Value, json};

#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    #[error(transparent)]
    Request(#[from] Error),
    #[error("Jira changed {key} but the refresh failed")]
    Refresh {
        key: String,
        write_result: Value,
        #[source]
        source: Error,
    },
    #[error("Step {index} ({operation}) failed")]
    Sequence {
        index: usize,
        operation: &'static str,
        completed: Vec<Value>,
        #[source]
        source: Error,
    },
}

#[derive(Clone, Default)]
pub struct Changes {
    fields: Map<String, Value>,
    updates: Map<String, Value>,
}
impl Changes {
    fn set(mut self, key: &str, value: Value) -> Self {
        self.fields.insert(key.into(), value);
        self
    }
    fn update(mut self, key: &str, action: &str, values: impl IntoIterator<Item = Value>) -> Self {
        let operations = self.updates.entry(key).or_insert_with(|| json!([]));
        if let Value::Array(items) = operations {
            items.extend(values.into_iter().map(|value| json!({(action):value})))
        }
        self
    }
    pub fn build(&self) -> Result<Value> {
        if self.fields.is_empty() && self.updates.is_empty() {
            return Err(Error::Config("Empty issue update".into()));
        }
        if let Some(key) = self.fields.keys().find(|k| self.updates.contains_key(*k)) {
            return Err(Error::Config(format!("Conflicting update for {key}")));
        }
        let mut payload = json!({});
        if !self.fields.is_empty() {
            payload["fields"] = Value::Object(self.fields.clone())
        }
        if !self.updates.is_empty() {
            payload["update"] = Value::Object(self.updates.clone())
        }
        Ok(payload)
    }
}

pub struct Edit<'a, C> {
    client: &'a C,
    key: String,
    changes: Changes,
    selection: Option<Vec<String>>,
    expand: Option<Vec<String>>,
}
impl<C> Clone for Edit<'_, C> {
    fn clone(&self) -> Self {
        Self {
            client: self.client,
            key: self.key.clone(),
            changes: self.changes.clone(),
            selection: self.selection.clone(),
            expand: self.expand.clone(),
        }
    }
}
impl<'a, C> Edit<'a, C> {
    fn new(client: &'a C, key: String) -> Self {
        Self { client, key, changes: Changes::default(), selection: None, expand: None }
    }
    pub fn set_field(mut self, key: &str, value: Value) -> Self {
        self.changes = self.changes.set(key, value);
        self
    }
    pub fn set_custom<R, W: serde::Serialize>(self, field: &CustomField<R, W>, value: W) -> Result<Self> {
        if self.changes.fields.contains_key(field.id()) {
            return Err(Error::Config(format!("Duplicate field {}", field.id())));
        }
        Ok(self.set_field(field.id(), serde_json::to_value(value)?))
    }
    pub fn set_summary(self, value: impl Into<String>) -> Self {
        self.set_field("summary", Value::String(value.into()))
    }
    pub fn set_description(self, value: impl Into<String>) -> Self {
        self.set_field("description", Value::String(value.into()))
    }
    pub fn set_priority(self, name: &str) -> Self {
        self.set_field("priority", json!({"name":name}))
    }
    pub fn set_due_date(self, date: Option<&str>) -> Self {
        self.set_field("duedate", json!(date))
    }
    pub fn set_labels(self, labels: &[&str]) -> Self {
        self.set_field("labels", json!(labels))
    }
    pub fn add_labels(mut self, labels: &[&str]) -> Self {
        self.changes = self.changes.update("labels", "add", labels.iter().map(|l| json!(l)));
        self
    }
    pub fn remove_labels(mut self, labels: &[&str]) -> Self {
        self.changes = self.changes.update("labels", "remove", labels.iter().map(|l| json!(l)));
        self
    }
    pub fn set_components(self, names: &[&str]) -> Self {
        self.set_field("components", Value::Array(components(names)))
    }
    pub fn add_components(mut self, names: &[&str]) -> Self {
        self.changes = self.changes.update("components", "add", components(names));
        self
    }
    pub fn remove_components(mut self, names: &[&str]) -> Self {
        self.changes = self.changes.update("components", "remove", components(names));
        self
    }
    pub fn select(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.selection = Some(fields.into_iter().map(Into::into).collect());
        self
    }
    pub fn expand(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.expand = Some(names.into_iter().map(Into::into).collect());
        self
    }
    pub fn build(&self) -> Result<Value> {
        self.changes.build()
    }
}
fn components(names: &[&str]) -> Vec<Value> {
    names.iter().map(|name| json!({"name":name})).collect()
}

pub struct Step<'a, C> {
    client: &'a C,
    key: String,
    operation: &'static str,
    run: crate::core::BoxFuture<'a, Result<Value>>,
}
impl<'a, C> Step<'a, C> {
    pub async fn without_result(self) -> Result<Value> {
        self.run.await
    }
}

pub struct Sequence<'a, C> {
    client: &'a C,
    key: String,
    steps: Vec<Step<'a, C>>,
}
impl<C> Sequence<'_, C> {
    fn validate(&self) -> Result<()> {
        if self.steps.is_empty() || self.steps.iter().any(|s| s.key != self.key || !std::ptr::eq(s.client, self.client))
        {
            return Err(Error::Config("Expected steps for one issue on the same client".into()));
        }
        Ok(())
    }
    pub async fn settled(self) -> Result<Vec<Result<Value>>> {
        self.validate()?;
        let mut report = Vec::new();
        for step in self.steps {
            report.push(step.run.await)
        }
        Ok(report)
    }
    pub async fn without_result(self) -> std::result::Result<Vec<Value>, WriteError> {
        self.validate()?;
        let mut completed = Vec::new();
        for step in self.steps {
            match step.run.await {
                Ok(value) => completed.push(value),
                Err(source) => {
                    return Err(WriteError::Sequence {
                        index: completed.len(),
                        operation: step.operation,
                        completed,
                        source,
                    });
                }
            }
        }
        Ok(completed)
    }
}

async fn agile_move(client: &Client, path: &str, key: &str) -> Result<Value> {
    client.post(format!("/rest/agile/1.0/{path}")).json(&json!({"issues":[key]}))?.send_empty().await?;
    Ok(Value::Null)
}

macro_rules! changes {
    ($module:ident,$client:ident,$request:ident,$user:literal,$version:literal) => {
        impl<'a> Resource<'a, crate::$module::$client, String, crate::$module::$request<'a>> {
            pub fn edit(&self) -> Edit<'a, crate::$module::$client> {
                Edit::new(self.client, self.id.clone())
            }
            pub fn set_summary(&self, summary: impl Into<String>) -> Edit<'a, crate::$module::$client> {
                self.edit().set_summary(summary)
            }
            pub fn set_description(&self, description: impl Into<String>) -> Edit<'a, crate::$module::$client> {
                self.edit().set_description(description)
            }
            pub fn set_priority(&self, name: &str) -> Edit<'a, crate::$module::$client> {
                self.edit().set_priority(name)
            }
            pub fn set_due_date(&self, date: Option<&str>) -> Edit<'a, crate::$module::$client> {
                self.edit().set_due_date(date)
            }
            pub fn set_labels(&self, labels: &[&str]) -> Edit<'a, crate::$module::$client> {
                self.edit().set_labels(labels)
            }
            pub fn add_labels(&self, labels: &[&str]) -> Edit<'a, crate::$module::$client> {
                self.edit().add_labels(labels)
            }
            pub fn remove_labels(&self, labels: &[&str]) -> Edit<'a, crate::$module::$client> {
                self.edit().remove_labels(labels)
            }
            pub fn set_components(&self, names: &[&str]) -> Edit<'a, crate::$module::$client> {
                self.edit().set_components(names)
            }
            pub fn add_components(&self, names: &[&str]) -> Edit<'a, crate::$module::$client> {
                self.edit().add_components(names)
            }
            pub fn remove_components(&self, names: &[&str]) -> Edit<'a, crate::$module::$client> {
                self.edit().remove_components(names)
            }
            fn step<F, Fut>(&self, operation: &'static str, f: F) -> Step<'a, crate::$module::$client>
            where
                F: FnOnce(&'a crate::$module::$client, String) -> Fut,
                Fut: Future<Output = Result<Value>> + Send + 'a,
            {
                Step { client: self.client, key: self.id.clone(), operation, run: Box::pin(f(self.client, self.id.clone())) }
            }
            pub fn sequence(
                &self,
                steps: impl IntoIterator<Item = Step<'a, crate::$module::$client>>,
            ) -> Sequence<'a, crate::$module::$client> {
                Sequence { client: self.client, key: self.id.clone(), steps: steps.into_iter().collect() }
            }
            pub fn assign(&self, user: impl Into<String>) -> Step<'a, crate::$module::$client> {
                self.assignee(Some(user.into()), false)
            }
            pub fn unassign(&self) -> Step<'a, crate::$module::$client> {
                self.assignee(None, false)
            }
            pub fn assign_to_me(&self) -> Step<'a, crate::$module::$client> {
                self.assignee(None, true)
            }
            fn assignee(&self, user: Option<String>, current: bool) -> Step<'a, crate::$module::$client> {
                self.step("assign", move |c, key| async move {
                    let id = if current {
                        let me = c.myself().get_current_user().send_raw().await?;
                        Some(
                            me[$user]
                                .as_str()
                                .ok_or_else(|| Error::Config("Missing Jira user identifier".into()))?
                                .to_owned(),
                        )
                    } else {
                        user
                    };
                    c.client()
                        .put(format!("/rest/api/{}/issue/{}/assignee", $version, encode_path_segment(&key)))
                        .json(&json!({$user:id}))?
                        .send_empty()
                        .await?;
                    Ok(Value::Null)
                })
            }
            pub fn transition(&self, id: &str) -> Step<'a, crate::$module::$client> {
                let payload = json!({"transition":{"id":id}});
                self.step("transition", move |c, key| async move {
                    c.issues().do_transition(key, serde_json::from_value(payload)?).await?;
                    Ok(Value::Null)
                })
            }
            pub fn vote(&self) -> Step<'a, crate::$module::$client> {
                self.step("vote", |c, k| async move {
                    c.issue_votes().add_vote(k).await?;
                    Ok(Value::Null)
                })
            }
            pub fn unvote(&self) -> Step<'a, crate::$module::$client> {
                self.step("unvote", |c, k| async move {
                    c.issue_votes().remove_vote(k).await?;
                    Ok(Value::Null)
                })
            }
            pub fn watch(&self, user: impl Into<String>) -> Step<'a, crate::$module::$client> {
                let user = user.into();
                self.step("watch", move |c, k| async move {
                    c.issue_watchers().add_watcher(k, user).await?;
                    Ok(Value::Null)
                })
            }
            pub fn add_comment(&self, body: crate::$module::CommentInput) -> Step<'a, crate::$module::$client> {
                self.step("comment", move |c, k| async move {
                    Ok(serde_json::to_value(c.issue_comments().add_comment(k, body).await?)?)
                })
            }
            pub fn add_attachment(&self, file: crate::Attachment) -> Step<'a, crate::$module::$client> {
                self.step("attachment", move |c, k| async move {
                    Ok(serde_json::to_value(c.issue_attachments().add_attachment(k, [file]).await?)?)
                })
            }
            pub fn link(&self, other: &str, name: &str) -> Step<'a, crate::$module::$client> {
                let payload = json!({"outwardIssue":{"key":self.id},"inwardIssue":{"key":other},"type":{"name":name}});
                self.step("link", move |c, _| async move {
                    c.issue_links().link_issues(serde_json::from_value(payload)?).await?;
                    Ok(Value::Null)
                })
            }
            pub fn unlink(&self, id: impl Into<String>) -> Step<'a, crate::$module::$client> {
                let id = id.into();
                self.step("unlink", move |c, _| async move {
                    c.issue_links().delete_issue_link(id).await?;
                    Ok(Value::Null)
                })
            }
            pub fn move_to_sprint(&self, id: i64) -> Step<'a, crate::$module::$client> {
                self.step("sprint", move |c, k| async move { agile_move(c.client(), &format!("sprint/{id}/issue"), &k).await })
            }
            pub fn move_to_backlog(&self) -> Step<'a, crate::$module::$client> {
                self.step("backlog", |c, k| async move { agile_move(c.client(), "backlog/issue", &k).await })
            }
            pub fn set_story_points(&self, board: i64, value: f64) -> Step<'a, crate::$module::$client> {
                self.step("storyPoints", move |c, k| async move {
                    let fields = c.custom_fields();
                    let id = fields.story_points(Some(board)).await.map_err(|e| match e {
                        super::FieldResolutionError::Request(e) => e,
                        other => Error::Config(other.to_string()),
                    })?;
                    if !value.is_finite() || fields.board_estimate(board).await?.as_deref() != Some(id.id()) {
                        return Err(Error::Config("Expected a numeric Story Points board".into()));
                    }
                    c.client()
                        .put(format!("/rest/agile/1.0/issue/{}/estimation", encode_path_segment(&k)))
                        .query("boardId", board.to_string())
                        .json(&json!({"value":value.to_string()}))?
                        .send_raw()
                        .await
                })
            }
        }
        impl<'a> Edit<'a, crate::$module::$client> {
            pub async fn without_result(self) -> Result<()> {
                let payload = self.build()?;
                let mut config = self.client.issues().edit_issue(&self.key, Default::default()).config()?;
                if payload["fields"]["description"].is_string() {
                    config.url = format!("/rest/api/2/issue/{}", encode_path_segment(&self.key))
                }
                config.body = Some(Body::Json(payload));
                self.client.client().send_empty(&config).await
            }
            pub fn step(self) -> Step<'a, crate::$module::$client> {
                Step {
                    client: self.client,
                    key: self.key.clone(),
                    operation: "edit",
                    run: Box::pin(async move {
                        self.without_result().await?;
                        Ok(Value::Null)
                    }),
                }
            }
        }
        impl<'a> std::future::IntoFuture for Edit<'a, crate::$module::$client> {
            type Output = std::result::Result<crate::$module::Issue, WriteError>;
            type IntoFuture = crate::core::BoxFuture<'a, Self::Output>;
            fn into_future(mut self) -> Self::IntoFuture {
                Box::pin(async move {
                    let key = self.key.clone();
                    let mut get = self.client.issues().get_issue(&key);
                    if let Some(fields) = self.selection.take() {
                        get = get.fields(fields)
                    }
                    if let Some(expand) = self.expand.take() {
                        get = get.expand(expand)
                    }
                    self.without_result().await?;
                    get.await.map_err(|source| WriteError::Refresh { key, write_result: Value::Null, source })
                })
            }
        }
        impl<'a> std::future::IntoFuture for Step<'a, crate::$module::$client> {
            type Output = std::result::Result<crate::$module::Issue, WriteError>;
            type IntoFuture = crate::core::BoxFuture<'a, Self::Output>;
            fn into_future(self) -> Self::IntoFuture {
                Box::pin(async move {
                    let write_result = self.run.await?;
                    self.client.issues().get_issue(&self.key).await.map_err(|source| WriteError::Refresh {
                        key: self.key,
                        write_result,
                        source,
                    })
                })
            }
        }
        impl<'a> std::future::IntoFuture for Sequence<'a, crate::$module::$client> {
            type Output = std::result::Result<crate::$module::Issue, WriteError>;
            type IntoFuture = crate::core::BoxFuture<'a, Self::Output>;
            fn into_future(self) -> Self::IntoFuture {
                Box::pin(async move {
                    let key = self.key.clone();
                    let client = self.client;
                    let values = self.without_result().await?;
                    client.issues().get_issue(&key).await.map_err(|source| WriteError::Refresh {
                        key,
                        write_result: Value::Array(values),
                        source,
                    })
                })
            }
        }
        impl crate::$module::$client {
            pub async fn create_issue(
                &self,
                input: crate::$module::IssueUpdateDetails,
            ) -> std::result::Result<crate::$module::Issue, WriteError> {
                let created = serde_json::to_value(self.issues().create_issue(input).await?).map_err(Error::from)?;
                let key = created["key"]
                    .as_str()
                    .or_else(|| created["id"].as_str())
                    .ok_or_else(|| Error::Config("Jira omitted the new issue ID".into()))?
                    .to_owned();
                self.issues().get_issue(&key).await.map_err(|source| WriteError::Refresh { key, write_result: created, source })
            }
        }
    };
}

#[cfg(feature = "cloud")]
changes!(cloud, CloudClient, GetIssueRequest, "accountId", 3);
#[cfg(feature = "server")]
changes!(server, ServerClient, IssuesGetIssueRequest, "name", 2);

#[cfg(feature = "cloud")]
impl<'a> Resource<'a, crate::cloud::CloudClient, String, crate::cloud::GetIssueRequest<'a>> {
    pub fn unwatch(&self, user: impl Into<String>) -> Step<'a, crate::cloud::CloudClient> {
        let user = user.into();
        self.step("unwatch", move |c, k| async move {
            c.issue_watchers().remove_watcher(k, user).await?;
            Ok(Value::Null)
        })
    }
    pub fn move_to_epic(&self, key: &str) -> Edit<'a, crate::cloud::CloudClient> {
        self.edit().set_field("parent", json!({"key":key}))
    }
    pub fn remove_from_epic(&self) -> Edit<'a, crate::cloud::CloudClient> {
        self.edit().set_field("parent", Value::Null)
    }
}
#[cfg(feature = "server")]
impl<'a> Resource<'a, crate::server::ServerClient, String, crate::server::IssuesGetIssueRequest<'a>> {
    pub fn unwatch(&self, user: impl Into<String>) -> Step<'a, crate::server::ServerClient> {
        let user = user.into();
        self.step("unwatch", move |c, k| async move {
            c.issue_watchers().remove_watcher(k).username(user).await?;
            Ok(Value::Null)
        })
    }
    pub fn move_to_epic(&self, key: impl Into<String>) -> Step<'a, crate::server::ServerClient> {
        let key = key.into();
        self.step("epic", move |c, k| async move {
            c.epic().move_issues_to_epic(key).issues([k]).await?;
            Ok(Value::Null)
        })
    }
    pub fn remove_from_epic(&self) -> Step<'a, crate::server::ServerClient> {
        self.step("epic", |c, k| async move {
            c.epic().remove_issues_from_epic([k]).await?;
            Ok(Value::Null)
        })
    }
}
