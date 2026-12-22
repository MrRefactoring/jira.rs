use crate::Result;
use futures_util::{StreamExt, TryStreamExt, stream::BoxStream};

pub struct IssueSearch<'a, C> {
    client: &'a C,
    jql: String,
    fields: Option<Vec<String>>,
    size: Option<i64>,
    limit: usize,
}

impl<C> IssueSearch<'_, C> {
    pub fn select(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.fields = Some(fields.into_iter().map(Into::into).collect());
        self
    }
    pub fn page_size(mut self, size: std::num::NonZeroU32) -> Self {
        self.size = Some(i64::from(size.get()));
        self
    }
    pub fn limit(mut self, n: usize) -> Self {
        self.limit = self.limit.min(n);
        self
    }
}

macro_rules! search {
    ($module:ident,$client:ident,$fields:expr) => {
        impl crate::$module::$client {
            pub fn search(&self, query: impl Into<String>) -> IssueSearch<'_, Self> {
                IssueSearch { client: self, jql: query.into(), fields: $fields, size: None, limit: usize::MAX }
            }
        }
        impl<'a> IssueSearch<'a, crate::$module::$client> {
            pub fn request(&self) -> crate::$module::SearchIssuesRequest<'a> {
                let mut request = self.client.issue_search().search_issues().jql(&self.jql);
                if let Some(fields) = &self.fields {
                    request = request.fields(fields);
                }
                if let Some(size) = self.size {
                    request = request.max_results(size);
                }
                request
            }
            pub fn stream(self) -> BoxStream<'a, Result<crate::$module::Issue>> {
                self.request().stream().take(self.limit).boxed()
            }
            pub async fn all(self) -> Result<Vec<crate::$module::Issue>> {
                self.stream().try_collect().await
            }
            pub async fn first(self) -> Result<Option<crate::$module::Issue>> {
                self.stream().try_next().await
            }
        }
        impl<'a> std::future::IntoFuture for IssueSearch<'a, crate::$module::$client> {
            type Output = Result<Vec<crate::$module::Issue>>;
            type IntoFuture = crate::core::BoxFuture<'a, Self::Output>;
            fn into_future(self) -> Self::IntoFuture {
                Box::pin(self.all())
            }
        }
    };
}

#[cfg(feature = "cloud")]
search!(cloud, CloudClient, Some(vec!["summary".into()]));
#[cfg(feature = "server")]
search!(server, ServerClient, None);

#[cfg(feature = "cloud")]
impl IssueSearch<'_, crate::cloud::CloudClient> {
    pub async fn count(self) -> Result<usize> {
        self.stream().try_fold(0, |n, _| async move { Ok(n + 1) }).await
    }
    pub async fn estimated_count(self) -> Result<usize> {
        if self.limit == 0 {
            return Ok(0);
        }
        let count =
            self.client.issue_search().count_issues(crate::cloud::JQLCountRequest { jql: Some(self.jql) }).await?.count;
        Ok(count
            .and_then(|value| usize::try_from(value).ok())
            .ok_or_else(|| crate::Error::Config("Missing or invalid Jira estimate".into()))?
            .min(self.limit))
    }
}
#[cfg(feature = "server")]
impl IssueSearch<'_, crate::server::ServerClient> {
    pub async fn count(self) -> Result<usize> {
        if self.limit == 0 {
            return Ok(0);
        }
        let page = self.request().await?;
        if let Some(total) = page.total.and_then(|n| usize::try_from(n).ok()) {
            return Ok(total.min(self.limit));
        }
        let seen = page.issues.as_ref().map_or(0, Vec::len);
        if seen == 0 || seen >= self.limit {
            return Ok(seen.min(self.limit));
        }
        self.request()
            .start_at(seen as i64)
            .stream()
            .take(self.limit - seen)
            .try_fold(seen, |n, _| async move { Ok(n + 1) })
            .await
    }
}
