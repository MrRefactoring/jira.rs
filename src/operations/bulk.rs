use crate::cloud::{
    BulkFetchIssueRequest, BulkOperationProgress, CloudClient, Issue, SubmittedBulkOperation, TaskProgressObject,
};
use crate::{Error, RequestConfig, Result};
use futures_util::{
    StreamExt, TryStreamExt,
    stream::{self, BoxStream},
};
use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

#[derive(Debug, thiserror::Error)]
pub enum BulkError<T> {
    #[error(transparent)]
    Request(#[from] Error),
    #[error("Jira did not complete all requested operations")]
    Partial(Box<T>),
}

pub type IssueReport = Vec<std::result::Result<Issue, String>>;

pub struct ManyIssues<'a> {
    client: &'a CloudClient,
    keys: Vec<String>,
    fields: Option<Vec<String>>,
}

impl CloudClient {
    pub fn get_many(&self, keys: impl IntoIterator<Item = impl AsRef<str>>) -> ManyIssues<'_> {
        ManyIssues {
            client: self,
            keys: keys.into_iter().map(|k| k.as_ref().to_ascii_uppercase()).collect(),
            fields: None,
        }
    }
    pub fn bulk_task(&self, id: impl Into<String>) -> Task<'_, BulkOperationProgress> {
        Task {
            marker: std::marker::PhantomData,
            client: self,
            id: id.into(),
            interval: Duration::from_secs(1),
            request: |c, id| c.issue_bulk_operations().get_bulk_operation_progress(id).config(),
        }
    }
    pub fn task(&self, id: impl Into<String>) -> Task<'_, TaskProgressObject> {
        Task {
            marker: std::marker::PhantomData,
            client: self,
            id: id.into(),
            interval: Duration::from_secs(1),
            request: |c, id| c.tasks().get_task(id).config(),
        }
    }
    pub fn bulk(&self) -> Bulk<'_> {
        Bulk(self)
    }
}

impl ManyIssues<'_> {
    pub fn select(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.fields = Some(fields.into_iter().map(Into::into).collect());
        self
    }
    async fn fetch(&self, keys: &[String]) -> Result<crate::cloud::BulkIssueResults> {
        self.client
            .issues()
            .bulk_fetch_issues(BulkFetchIssueRequest {
                issue_ids_or_keys: keys.to_vec(),
                fields: self.fields.clone(),
                ..Default::default()
            })
            .await
    }
    pub async fn settled(self) -> Result<IssueReport> {
        let mut seen = HashSet::new();
        let unique: Vec<_> = self.keys.iter().filter(|k| seen.insert(*k)).cloned().collect();
        let mut issues = HashMap::new();
        let mut errors = HashMap::new();
        for keys in unique.chunks(100) {
            let response = self.fetch(keys).await?;
            for err in response.issue_errors.unwrap_or_default() {
                if let Some(id) = err.id {
                    errors.insert(id.to_ascii_uppercase(), err.error_message.unwrap_or_else(|| "Unavailable".into()));
                }
            }
            let items = response.issues.unwrap_or_default();
            if keys.len() == 1 && items.len() == 1 {
                issues.insert(keys[0].clone(), items[0].clone());
                continue;
            }
            let any = !items.is_empty();
            for issue in items {
                if let Some(id) = &issue.id {
                    issues.insert(id.clone(), issue.clone());
                }
                if let Some(key) = &issue.key {
                    issues.insert(key.to_ascii_uppercase(), issue);
                }
            }
            if any {
                for key in keys {
                    if issues.contains_key(key) || errors.contains_key(key) || key.bytes().all(|c| c.is_ascii_digit()) {
                        continue;
                    }
                    if let Some(issue) =
                        self.fetch(std::slice::from_ref(key)).await?.issues.and_then(|mut items| items.pop())
                    {
                        issues.insert(key.clone(), issue);
                    }
                }
            }
        }
        Ok(self
            .keys
            .iter()
            .map(|key| {
                issues
                    .get(key)
                    .cloned()
                    .ok_or_else(|| errors.get(key).cloned().unwrap_or_else(|| format!("Issue unavailable: {key}")))
            })
            .collect())
    }
    pub async fn all(self) -> std::result::Result<Vec<Issue>, BulkError<IssueReport>> {
        let report = self.settled().await?;
        if report.iter().any(|entry| entry.is_err()) {
            return Err(BulkError::Partial(Box::new(report)));
        }
        Ok(report.into_iter().flatten().collect())
    }
}
impl<'a> std::future::IntoFuture for ManyIssues<'a> {
    type Output = std::result::Result<Vec<Issue>, BulkError<IssueReport>>;
    type IntoFuture = crate::core::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.all())
    }
}

pub struct Bulk<'a>(&'a CloudClient);

macro_rules! submit {
    ($name:ident,$method:ident,$payload:ident) => {
        pub async fn $name(&self, payload: crate::cloud::$payload) -> Result<Task<'a, BulkOperationProgress>> {
            let submitted: SubmittedBulkOperation = self.0.issue_bulk_operations().$method(payload).await?;
            let id = submitted
                .task_id
                .filter(|s| !s.is_empty())
                .ok_or_else(|| Error::Config("Missing Jira task ID".into()))?;
            Ok(self.0.bulk_task(id))
        }
    };
}

impl<'a> Bulk<'a> {
    submit!(watch, submit_bulk_watch, IssueBulkWatchOrUnwatchPayload);
    submit!(unwatch, submit_bulk_unwatch, IssueBulkWatchOrUnwatchPayload);
    submit!(edit, submit_bulk_edit, IssueBulkEditPayload);
    submit!(delete, submit_bulk_delete, IssueBulkDeletePayload);
    submit!(move_issues, submit_bulk_move, IssueBulkMovePayload);
    submit!(transition, submit_bulk_transition, IssueBulkTransitionPayload);
}

pub trait Progress {
    fn state(&self) -> &str;
    fn successful(&self) -> bool {
        self.state() == "COMPLETE"
    }
}

impl Progress for BulkOperationProgress {
    fn state(&self) -> &str {
        self.status.as_ref().map_or("", |s| s.as_str())
    }
    fn successful(&self) -> bool {
        self.state() == "COMPLETE"
            && self.failed_accessible_issues.as_ref().is_none_or(HashMap::is_empty)
            && self.invalid_or_inaccessible_issue_count.unwrap_or_default() == 0
    }
}
impl Progress for TaskProgressObject {
    fn state(&self) -> &str {
        self.status.as_str()
    }
}

pub struct Task<'a, P> {
    marker: std::marker::PhantomData<fn() -> P>,
    client: &'a CloudClient,
    id: String,
    interval: Duration,
    request: fn(&CloudClient, &str) -> Result<RequestConfig>,
}

impl Task<'_, TaskProgressObject> {
    pub async fn cancel(&self) -> Result<()> {
        self.client.tasks().cancel_task(&self.id).await
    }
}

impl<P: Progress + serde::de::DeserializeOwned + Send> Task<'_, P> {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn interval(mut self, interval: Duration) -> Self {
        self.interval = interval;
        self
    }
    async fn poll(&self) -> Result<(P, Option<Duration>)> {
        if self.id.is_empty() {
            return Err(Error::Config("Missing Jira task ID".into()));
        }
        self.client.client().poll(&(self.request)(self.client, &self.id)?).await
    }
    pub async fn get_progress(&self) -> Result<P> {
        Ok(self.poll().await?.0)
    }
    pub fn stream(&self) -> BoxStream<'_, Result<P>> {
        stream::try_unfold(Some(Duration::ZERO), move |next| async move {
            let Some(delay) = next else { return Ok(None) };
            if !delay.is_zero() {
                tokio::time::sleep(delay).await
            }
            let (page, retry) = self.poll().await?;
            let next = match page.state() {
                "RUNNING" | "ENQUEUED" | "CANCEL_REQUESTED" => Some(self.interval.max(retry.unwrap_or_default())),
                "COMPLETE" | "FAILED" | "CANCELLED" | "DEAD" => None,
                _ => return Err(Error::Config("Unexpected Jira task status".into())),
            };
            Ok(Some((page, next)))
        })
        .boxed()
    }
    pub async fn settled(&self) -> Result<P> {
        self.stream()
            .try_fold(None, |_, page| async move { Ok(Some(page)) })
            .await?
            .ok_or_else(|| Error::Config("No task progress".into()))
    }
    pub async fn wait(&self) -> std::result::Result<P, BulkError<P>> {
        let page = self.settled().await?;
        if !page.successful() {
            return Err(BulkError::Partial(Box::new(page)));
        }
        Ok(page)
    }
}
