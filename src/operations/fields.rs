use crate::{Client, Error, Result};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{
    collections::HashMap,
    marker::PhantomData,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::Mutex;

pub(crate) type FieldCache = Mutex<HashMap<String, (Instant, Arc<Value>)>>;

#[derive(Debug, Clone)]
pub struct CustomField<R, W = R> {
    id: String,
    marker: PhantomData<fn(W) -> R>,
}

fn valid(id: &str) -> bool {
    id.strip_prefix("customfield_").is_some_and(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()))
}

impl<R, W> CustomField<R, W> {
    pub fn new(id: impl Into<String>) -> Result<Self> {
        let id = id.into();
        if !valid(&id) {
            return Err(Error::Config("Expected customfield_ followed by digits".into()));
        }
        Ok(Self { id, marker: PhantomData })
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn jql(&self) -> crate::jql::Field {
        crate::jql::field(format!("cf[{}]", self.id.trim_start_matches("customfield_")))
    }
    pub fn read(&self, issue: &impl FieldValues) -> Result<Option<R>>
    where
        R: DeserializeOwned,
    {
        issue.value(&self.id).map(|v| serde_json::from_value(v.clone())).transpose().map_err(Into::into)
    }
    pub fn insert(&self, fields: &mut HashMap<String, Value>, value: W) -> Result<()>
    where
        W: serde::Serialize,
    {
        if fields.contains_key(&self.id) {
            return Err(Error::Config(format!("Duplicate field {}", self.id)));
        }
        fields.insert(self.id.clone(), serde_json::to_value(value)?);
        Ok(())
    }
}

pub trait FieldValues {
    fn value(&self, id: &str) -> Option<&Value>;
}

#[cfg(feature = "cloud")]
impl FieldValues for crate::cloud::Issue {
    fn value(&self, id: &str) -> Option<&Value> {
        self.fields.as_ref()?.additional.get(id)
    }
}
#[cfg(feature = "server")]
impl FieldValues for crate::server::Issue {
    fn value(&self, id: &str) -> Option<&Value> {
        self.fields.as_ref()?.get(id)
    }
}
#[cfg(feature = "agile")]
impl FieldValues for crate::agile::Issue {
    fn value(&self, id: &str) -> Option<&Value> {
        self.fields.as_ref()?.get(id)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FieldResolutionError {
    #[error(transparent)]
    Request(#[from] Error),
    #[error("Cannot resolve {alias}: {reason}")]
    Unresolved { alias: String, reason: &'static str, candidates: Vec<String> },
}

pub struct FieldCatalog<'a> {
    client: &'a Client,
    url: &'static str,
    ttl: Duration,
}

macro_rules! catalog {
    ($client:ty,$url:literal) => {
        impl $client {
            pub fn custom_fields(&self) -> FieldCatalog<'_> {
                FieldCatalog { client: self.client(), url: $url, ttl: Duration::from_secs(3600) }
            }
        }
    };
}
#[cfg(feature = "cloud")]
catalog!(crate::cloud::CloudClient, "/rest/api/3/field");
#[cfg(feature = "agile")]
catalog!(crate::agile::AgileClient, "/rest/api/3/field");
#[cfg(feature = "server")]
catalog!(crate::server::ServerClient, "/rest/api/2/field");

impl FieldCatalog<'_> {
    pub fn ttl(mut self, ttl: Duration) -> Self {
        self.ttl = ttl;
        self
    }
    pub async fn refresh(&self) {
        self.client.field_cache().lock().await.clear();
    }
    async fn load(&self, url: &str) -> Result<Arc<Value>> {
        let mut cache = self.client.field_cache().lock().await;
        if let Some((at, v)) = cache.get(url)
            && at.elapsed() < self.ttl
        {
            return Ok(v.clone());
        }
        let data = Arc::new(self.client.get(url).send_raw().await?);
        if url == self.url && !data.is_array() {
            return Err(Error::Config("Expected a Jira field list".into()));
        }
        if !self.ttl.is_zero() {
            cache.retain(|_, (at, _)| at.elapsed() < self.ttl);
            cache.insert(url.into(), (Instant::now(), data.clone()));
        }
        Ok(data)
    }

    pub async fn board_estimate(&self, board: i64) -> Result<Option<String>> {
        if board < 1 {
            return Err(Error::Config("Expected a positive board ID".into()));
        }
        let config = self.load(&format!("/rest/agile/1.0/board/{board}/configuration")).await?;
        if config["estimation"]["type"] != "field" {
            return Ok(None);
        }
        Ok(config.pointer("/estimation/field/fieldId").and_then(Value::as_str).map(str::to_owned))
    }

    pub async fn named<R, W>(&self, name: &str) -> std::result::Result<CustomField<R, W>, FieldResolutionError> {
        self.lookup(name, None, |f| f["name"] == name).await
    }
    pub async fn story_points(
        &self,
        board: Option<i64>,
    ) -> std::result::Result<CustomField<Option<f64>, f64>, FieldResolutionError> {
        let target = match board {
            Some(id) => self.board_estimate(id).await?,
            None => None,
        };
        self.lookup("storyPoints", target.as_deref(), |f| {
            f["schema"]["type"] == "number"
                && (f["name"] == "Story Points"
                    || f["schema"]["custom"] == "com.pyxis.greenhopper.jira:jsw-story-points")
        })
        .await
    }
    pub async fn discover<R, W>(&self, alias: &str) -> std::result::Result<CustomField<R, W>, FieldResolutionError> {
        let suffix = match alias {
            "sprint" => "gh-sprint",
            "epicLink" => "gh-epic-link",
            "epicName" => "gh-epic-label",
            "epicStatus" => "gh-epic-status",
            "epicColor" => "gh-epic-color",
            "rank" => "gh-lexo-rank",
            "storyPointEstimate" => "jsw-story-points",
            _ => {
                return Err(FieldResolutionError::Unresolved {
                    alias: alias.into(),
                    reason: "unknown alias",
                    candidates: vec![],
                });
            }
        };
        let plugin = format!("com.pyxis.greenhopper.jira:{suffix}");
        self.lookup(alias, None, |f| f["schema"]["custom"] == plugin).await
    }
    async fn lookup<R, W>(
        &self,
        alias: &str,
        preferred: Option<&str>,
        matches: impl Fn(&Value) -> bool,
    ) -> std::result::Result<CustomField<R, W>, FieldResolutionError> {
        let list = self.load(self.url).await?;
        let candidates: Vec<_> = list
            .as_array()
            .into_iter()
            .flatten()
            .filter(|f| matches(f))
            .filter_map(|f| f["id"].as_str())
            .filter(|id| valid(id))
            .map(str::to_owned)
            .collect();
        if let Some(id) = preferred
            && candidates.iter().any(|key| key == id)
        {
            return Ok(CustomField::new(id)?);
        }
        if let [id] = candidates.as_slice() {
            return Ok(CustomField::new(id)?);
        }
        Err(FieldResolutionError::Unresolved {
            alias: alias.into(),
            reason: if candidates.is_empty() { "missing" } else { "ambiguous" },
            candidates,
        })
    }
}

#[cfg(feature = "server")]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ServerIssueFields {
    pub summary: Option<String>,
    pub description: Option<String>,
    pub environment: Option<String>,
    pub labels: Option<Vec<String>>,
    pub duedate: Option<String>,
    pub priority: Option<crate::server::Priority>,
    pub status: Option<crate::server::StatusDetails>,
    pub project: Option<crate::server::ProjectJson>,
    pub assignee: Option<crate::server::UserDetails>,
    pub reporter: Option<crate::server::UserDetails>,
    pub creator: Option<crate::server::UserDetails>,
    pub issuetype: Option<crate::server::IssueTypeDetails>,
    pub components: Option<Vec<crate::server::ProjectComponent>>,
    pub fix_versions: Option<Vec<crate::server::Version>>,
    pub versions: Option<Vec<crate::server::Version>>,
    pub resolution: Option<crate::server::ResolutionJson>,
    pub security: Option<crate::server::SecurityLevel>,
    pub created: Option<String>,
    pub updated: Option<String>,
    pub resolutiondate: Option<String>,
    pub last_viewed: Option<String>,
    pub archiveddate: Option<String>,
    pub sprint: Option<crate::server::Sprint>,
    pub closed_sprints: Option<Vec<crate::server::Sprint>>,
    pub epic: Option<crate::server::Epic>,
    pub flagged: Option<bool>,
    pub parent: Option<crate::server::IssueRefJson>,
    pub subtasks: Option<Vec<crate::server::IssueRefJson>>,
    pub issuelinks: Option<Vec<crate::server::IssueLink>>,
    pub attachment: Option<Vec<crate::server::AttachmentJson>>,
    pub comment: Option<IssueComments>,
    pub worklog: Option<IssueWorklogs>,
    pub timetracking: Option<IssueTimeTracking>,
    pub timespent: Option<i64>,
    pub timeestimate: Option<i64>,
    pub timeoriginalestimate: Option<i64>,
    pub aggregatetimespent: Option<i64>,
    pub aggregatetimeestimate: Option<i64>,
    pub aggregatetimeoriginalestimate: Option<i64>,
    pub progress: Option<IssueProgress>,
    pub aggregateprogress: Option<IssueProgress>,
    pub workratio: Option<i64>,
    pub votes: Option<crate::server::Votes>,
    pub watches: Option<crate::server::Watchers>,
    #[serde(flatten)]
    pub additional: HashMap<String, Value>,
}

#[cfg(feature = "server")]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct IssueComments {
    pub comments: Option<Vec<crate::server::Comment>>,
    pub start_at: Option<i64>,
    pub max_results: Option<i64>,
    pub total: Option<i64>,
}

#[cfg(feature = "server")]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct IssueWorklogs {
    pub worklogs: Option<Vec<crate::server::Worklog>>,
    pub start_at: Option<i64>,
    pub max_results: Option<i64>,
    pub total: Option<i64>,
}

#[cfg(feature = "server")]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct IssueTimeTracking {
    pub original_estimate: Option<String>,
    pub remaining_estimate: Option<String>,
    pub time_spent: Option<String>,
    pub original_estimate_seconds: Option<i64>,
    pub remaining_estimate_seconds: Option<i64>,
    pub time_spent_seconds: Option<i64>,
}

#[cfg(feature = "server")]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Default)]
pub struct IssueProgress {
    pub progress: Option<i64>,
    pub total: Option<i64>,
    pub percent: Option<i64>,
}

#[cfg(feature = "server")]
impl crate::server::Issue {
    pub fn typed_fields(&self) -> Result<Option<ServerIssueFields>> {
        self.fields.as_ref().map(|f| serde_json::from_value(serde_json::to_value(f)?)).transpose().map_err(Into::into)
    }
}

#[cfg(feature = "agile")]
impl crate::agile::Issue {
    /// Decode known Software fields while keeping custom fields in the additional map.
    pub fn typed_fields(&self) -> Result<Option<crate::agile::IssueFields>> {
        self.fields.as_ref().map(|f| serde_json::from_value(serde_json::to_value(f)?)).transpose().map_err(Into::into)
    }
}
