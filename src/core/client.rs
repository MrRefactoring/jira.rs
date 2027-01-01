use std::sync::Arc;
use std::time::{Duration, SystemTime};

use bytes::Bytes;
use reqwest::Method;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::core::auth::{Auth, BoxFuture};
use crate::core::body::{Body, FORM_URLENCODED, json_to_form, should_set_json_content_type};
use crate::core::error::{
    ApiErrorDetails, ApiErrorKind, Error, Result, SchemaMismatchIssue, SchemaMismatchReport, create_api_error,
    is_transient_status, parse_retry_after, to_network_error,
};
use crate::core::oauth::OAuth2Manager;
use crate::core::product::USER_AGENT;
use crate::core::query::{QueryValue, build_url_with_search_params};
use crate::core::retry::RetryConfig;

/// Supplies fresh credentials once, when the ones in hand are refused.
pub trait AuthRefresher: Send + Sync + 'static {
    /// The credentials to try next.
    fn refresh(&self) -> BoxFuture<'_, Result<Auth>>;
}

impl<F, Fut> AuthRefresher for F
where
    F: Fn() -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<Auth>> + Send + 'static,
{
    fn refresh(&self) -> BoxFuture<'_, Result<Auth>> {
        Box::pin(self())
    }
}

/// One request, in the shape the transport sends it.
///
/// Generated operations build this and hand it to [`Client::send`]; [`Client::request`] is the same thing by hand.
#[derive(Debug, Clone, Default)]
pub struct RequestConfig {
    /// The HTTP method.
    pub method: Method,
    /// The path, e.g. `/rest/api/3/myself`. Joined onto the client's host.
    pub url: String,
    /// Headers for this request, on top of the client's own.
    pub headers: Vec<(String, String)>,
    /// The query string, as name and value pairs; a [`QueryValue::Skip`] is left out.
    pub query: Vec<(String, QueryValue)>,
    /// The body, for the methods that carry one.
    pub body: Option<Body>,
    /// The media type to send the body as, for the endpoints that do not take JSON.
    pub content_type: Option<String>,
}

impl RequestConfig {
    /// A request with this method and path, and nothing else yet.
    pub fn new(method: Method, url: impl Into<String>) -> Self {
        RequestConfig { method, url: url.into(), ..RequestConfig::default() }
    }

    fn endpoint(&self) -> String {
        format!("{} {}", self.method, self.url)
    }
}

const SERAPH_LOGIN_FAILURES: &[&str] = &["AUTHENTICATED_FAILED", "AUTHENTICATION_DENIED"];

macro_rules! debug {
    ($($arg:tt)*) => {
        #[cfg(feature = "tracing")]
        tracing::debug!($($arg)*);
    };
}

struct Inner {
    #[cfg(any(feature = "cloud", feature = "server", feature = "agile"))]
    fields: crate::operations::FieldCache,
    http: reqwest::Client,
    host: Option<String>,
    auth: Option<Auth>,
    headers: Vec<(String, String)>,
    retry: RetryConfig,
    oauth: Option<OAuth2Manager>,
    get_auth_on_401: Option<Arc<dyn AuthRefresher>>,
}

/// A low-level API client.
///
/// It carries only transport, auth and retry policy — it knows nothing about any one API surface, so a single
/// instance drives every surface this crate exposes, and with it a single set of credentials. Cloning is cheap: every
/// clone shares one connection pool and one OAuth token state.
#[derive(Clone)]
pub struct Client {
    inner: Arc<Inner>,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Client")
            .field("host", &self.inner.host)
            .field("auth", &self.inner.auth)
            .finish_non_exhaustive()
    }
}

impl Client {
    #[cfg(any(feature = "cloud", feature = "server", feature = "agile"))]
    pub(crate) fn field_cache(&self) -> &crate::operations::FieldCache {
        &self.inner.fields
    }

    /// Starts building a client. `host` is the bare site URL — the API path belongs to the request, not here.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// The site this client sends to, as configured.
    ///
    /// Absent under Cloud OAuth 2.0 (3LO), where the base URL is derived per request from the accessible resources.
    pub fn host(&self) -> Option<&str> {
        self.inner.host.as_deref()
    }

    /// A request to `url` by hand, for an endpoint the generated surfaces do not cover.
    pub fn request(&self, method: Method, url: impl Into<String>) -> RequestBuilder {
        RequestBuilder { client: self.clone(), config: RequestConfig::new(method, url) }
    }

    /// A `GET` request to `url`.
    pub fn get(&self, url: impl Into<String>) -> RequestBuilder {
        self.request(Method::GET, url)
    }

    /// A `POST` request to `url`.
    pub fn post(&self, url: impl Into<String>) -> RequestBuilder {
        self.request(Method::POST, url)
    }

    /// A `PUT` request to `url`.
    pub fn put(&self, url: impl Into<String>) -> RequestBuilder {
        self.request(Method::PUT, url)
    }

    /// A `PATCH` request to `url`.
    pub fn patch(&self, url: impl Into<String>) -> RequestBuilder {
        self.request(Method::PATCH, url)
    }

    /// A `DELETE` request to `url`.
    pub fn delete(&self, url: impl Into<String>) -> RequestBuilder {
        self.request(Method::DELETE, url)
    }

    /// Sends the request and deserializes the JSON body into `T`.
    pub async fn send<T: DeserializeOwned>(&self, config: &RequestConfig) -> Result<T> {
        let response = self.execute(config).await?;
        Self::decode(config, &response)
    }

    #[cfg(feature = "cloud")]
    pub(crate) async fn poll<T: DeserializeOwned>(&self, config: &RequestConfig) -> Result<(T, Option<Duration>)> {
        let response = self.execute(config).await?;
        let delay = parse_retry_after(response.header("retry-after"), SystemTime::now());
        Ok((Self::decode(config, &response)?, delay))
    }

    #[cfg(feature = "audit-log")]
    pub(crate) async fn poll_workspace<T: DeserializeOwned>(
        &self,
        config: &RequestConfig,
    ) -> Result<(Option<T>, Option<Duration>)> {
        let response = self.execute(config).await?;
        let delay = parse_retry_after(response.header("retry-after"), SystemTime::now());
        match response.status {
            202 => Ok((None, delay)),
            200 => Ok((Some(Self::decode(config, &response)?), delay)),
            status => Err(Error::SchemaMismatch {
                report: Box::new(SchemaMismatchReport {
                    endpoint: config.endpoint(),
                    issues: vec![SchemaMismatchIssue {
                        path: String::new(),
                        expected: "HTTP 200 or 202".to_owned(),
                        received: format!("HTTP {status}"),
                    }],
                }),
                source: None,
            }),
        }
    }

    #[cfg(feature = "audit-log")]
    pub(crate) fn workspace_pages<'a, P, T>(
        &'a self,
        config: Result<RequestConfig>,
        split: fn(P) -> (Vec<T>, Option<String>),
    ) -> futures_util::stream::BoxStream<'a, Result<T>>
    where
        P: DeserializeOwned + 'a,
        T: Send + 'a,
    {
        use futures_util::{StreamExt, TryStreamExt, stream};
        let state = (Some(config), None::<String>, std::collections::HashSet::new());
        stream::try_unfold(state, move |(config, query, mut visited)| async move {
            let Some(config) = config else { return Ok::<_, Error>(None) };
            let config = config?;
            if query.is_none() {
                for (key, value) in &config.query {
                    if key == "cursor"
                        && let QueryValue::Scalar(cursor) = value
                    {
                        visited.insert(cursor.clone());
                    }
                }
            }
            let response = self.execute_with_query(&config, query.as_deref()).await?;
            let (items, next) = split(Self::decode(&config, &response)?);
            let query = if let Some(link) = next {
                let invalid = Error::Pagination("Invalid Workspace Events next link.");
                let url =
                    url::Url::parse(&link).map_err(|_| Error::Pagination("Invalid Workspace Events next URL."))?;
                let path = url.path().strip_prefix("/gateway/api").unwrap_or(url.path());
                let mut cursors = url.query_pairs().filter(|(key, _)| key == "cursor");
                let Some((_, cursor)) = cursors.next() else { return Err(invalid) };
                if path != config.url || cursor.trim().is_empty() || cursors.next().is_some() {
                    return Err(invalid);
                }
                if !visited.insert(cursor.into_owned()) {
                    return Err(Error::Pagination("The server returned a previously visited cursor."));
                }
                url.query().map(str::to_owned)
            } else {
                None
            };
            let state = (query.as_ref().map(|_| Ok(config)), query, visited);
            Ok(Some((stream::iter(items.into_iter().map(Ok)), state)))
        })
        .try_flatten()
        .boxed()
    }

    fn decode<T: DeserializeOwned>(config: &RequestConfig, response: &RawResponse) -> Result<T> {
        let endpoint = config.endpoint();

        if response.body.is_empty() {
            return deserialize_at(&endpoint, &Value::Null);
        }

        if !response.is_json() {
            return Err(Error::SchemaMismatch {
                report: Box::new(SchemaMismatchReport {
                    endpoint,
                    issues: vec![SchemaMismatchIssue {
                        path: String::new(),
                        expected: "application/json".to_owned(),
                        received: response.content_type().unwrap_or("no content type").to_owned(),
                    }],
                }),
                source: None,
            });
        }

        let value: Value = serde_json::from_slice(&response.body).unwrap_or_else(|_| Value::String(response.text()));

        #[cfg(feature = "audit")]
        record_undocumented_keys::<T>(&endpoint, &value);

        deserialize_at(&endpoint, &value)
    }

    #[cfg(feature = "server")]
    pub(crate) async fn send_avatar_upload<T: DeserializeOwned>(&self, config: &RequestConfig) -> Result<T> {
        let response = self.execute(config).await?;
        let endpoint = config.endpoint();
        let value = crate::core::avatar::parse(&response.text(), &endpoint)?;

        if value.get("errorMessages").and_then(Value::as_array).is_some_and(|errors| !errors.is_empty())
            || value.get("errors").and_then(Value::as_object).is_some_and(|errors| !errors.is_empty())
        {
            return Err(create_api_error(
                "The avatar upload was rejected".to_owned(),
                response.status,
                response.status_text,
                value,
                None,
            ));
        }

        #[cfg(feature = "audit")]
        record_undocumented_keys::<T>(&endpoint, &value);

        deserialize_at(&endpoint, &value)
    }

    /// Sends the request and hands back the JSON body unmodelled.
    pub async fn send_raw(&self, config: &RequestConfig) -> Result<Value> {
        let response = self.execute(config).await?;

        if response.body.is_empty() {
            return Ok(Value::Null);
        }

        Ok(serde_json::from_slice(&response.body)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&response.body).into_owned())))
    }

    /// Sends the request and hands back the raw bytes, for the endpoints that answer with a file.
    pub async fn send_bytes(&self, config: &RequestConfig) -> Result<Bytes> {
        Ok(self.execute(config).await?.body)
    }

    /// Sends the request and discards the body, for the endpoints that answer with nothing worth reading.
    pub async fn send_empty(&self, config: &RequestConfig) -> Result<()> {
        self.execute(config).await.map(|_| ())
    }

    async fn execute(&self, config: &RequestConfig) -> Result<RawResponse> {
        self.execute_with_query(config, None).await
    }

    async fn execute_with_query(&self, config: &RequestConfig, query: Option<&str>) -> Result<RawResponse> {
        let request = self.perform(config, query);

        #[cfg(feature = "tracing")]
        let request = {
            use tracing::Instrument;

            request.instrument(tracing::debug_span!("jira.request", method = %config.method, path = %config.url))
        };

        request.await
    }

    async fn perform(&self, config: &RequestConfig, query: Option<&str>) -> Result<RawResponse> {
        #[cfg(feature = "coverage")]
        crate::core::coverage::record(&config.endpoint());

        let absolute = config.url.starts_with("http://") || config.url.starts_with("https://");
        let path =
            if config.url.starts_with('/') || absolute { config.url.clone() } else { format!("/{}", config.url) };

        let base = match &self.inner.oauth {
            Some(_) if absolute => None,
            Some(manager) => Some(manager.base_for_path(&path).await?),
            None => self.inner.host.clone(),
        };

        let parsed = absolute.then(|| url::Url::parse(&path).ok()).flatten();
        let route = parsed.as_ref().map_or_else(|| path.split(['?', '#']).next().unwrap_or_default(), url::Url::path);
        let route = route.strip_prefix("/gateway/api").unwrap_or(route);
        let workspace = route.starts_with("/audit-log/v1/workspaces/");
        let creates_query =
            workspace && config.method == Method::POST && route.trim_end_matches('/').ends_with("/event-queries");
        let url = match base {
            Some(base) if !absolute => format!("{}{path}", base.trim_end_matches('/')),
            _ => path,
        };
        let url = match query {
            Some(query) => format!("{url}?{query}"),
            None => build_url_with_search_params(&url, &config.query),
        };

        let mut credential = self.current_credential().await?;

        reject_unsendable_headers(self.inner.headers.iter().chain(config.headers.iter()))?;

        if let Some(header) = credential.header.as_deref()
            && HeaderValue::from_str(header).is_err()
        {
            return Err(Error::config(
                "the credential holds a character HTTP cannot carry in a header, such as a trailing newline",
            ));
        }

        let mut attempt = 0;
        let mut delay = self.inner.retry.initial_delay;
        let mut reauthenticated = false;
        let max_attempts = if creates_query { 1 } else { self.inner.retry.max_attempts.max(1) };

        let response = loop {
            match self.send_once(config, &url, credential.header.as_deref()).await {
                Err(error) => {
                    let network = if workspace {
                        to_network_error(error.without_url(), "/audit-log/v1/workspaces")
                    } else {
                        to_network_error(error, &url)
                    };

                    if attempt + 1 < max_attempts && network.is_transient() {
                        attempt += 1;
                        debug!(attempt, wait_ms = delay.as_millis(), reason = %network, "retrying");
                        tokio::time::sleep(delay).await;
                        delay = self.inner.retry.next_delay(delay);
                        continue;
                    }

                    return Err(network);
                }
                Ok(response) => {
                    let has_auth = self.inner.auth.is_some();
                    let unauthenticated = response.status == 401 || credentials_rejected(&response.headers, has_auth);

                    debug!(status = response.status, attempt, "response");

                    if unauthenticated && !reauthenticated && !is_scope_mismatch_body(&response.body) {
                        if let Some(manager) = &self.inner.oauth
                            && manager.can_refresh().await
                        {
                            reauthenticated = true;
                            debug!("credentials refused, refreshing the OAuth 2.0 token");
                            manager.force_refresh(credential.generation).await?;
                            credential = self.current_credential().await?;
                            continue;
                        }

                        if let Some(refresher) = &self.inner.get_auth_on_401 {
                            reauthenticated = true;
                            debug!("credentials refused, asking the refresher for new ones");
                            credential = Credential {
                                header: refresher.refresh().await?.authorization_header().await?,
                                generation: credential.generation,
                            };
                            continue;
                        }
                    }

                    if is_transient_status(response.status) && attempt + 1 < max_attempts {
                        let mut wait = delay;
                        if workspace
                            && let Some(minimum) = parse_retry_after(response.header("retry-after"), SystemTime::now())
                        {
                            if minimum > crate::core::retry::LONGEST_WAIT {
                                break response;
                            }
                            wait = wait.max(minimum);
                        }
                        attempt += 1;
                        debug!(attempt, wait_ms = wait.as_millis(), status = response.status, "retrying");
                        tokio::time::sleep(wait).await;
                        delay = self.inner.retry.next_delay(delay);
                        continue;
                    }

                    break response;
                }
            }
        };

        if credentials_rejected(&response.headers, self.inner.auth.is_some()) {
            return Err(rejected_credentials_error(&response));
        }

        if !(200..300).contains(&response.status) {
            let text = response.text();
            let body = response.json_body();
            let suffix = if text.is_empty() { String::new() } else { format!(" - {text}") };

            return Err(create_api_error(
                format!("Request failed: {} {}{suffix}", response.status, response.status_text),
                response.status,
                response.status_text.clone(),
                body,
                parse_retry_after(response.header("retry-after"), SystemTime::now()),
            ));
        }

        Ok(response)
    }

    async fn send_once(
        &self,
        config: &RequestConfig,
        url: &str,
        auth_header: Option<&str>,
    ) -> std::result::Result<RawResponse, reqwest::Error> {
        let mut request = self.inner.http.request(config.method.clone(), url);
        let mut headers: Vec<(String, String)> = vec![("accept".to_owned(), "application/json".to_owned())];

        match (&config.content_type, &config.body) {
            (Some(_), Some(Body::Form(_)) | Some(Body::Multipart(_))) => {}
            (Some(content_type), _) => headers.push(("content-type".to_owned(), content_type.clone())),
            (None, body) if should_set_json_content_type(body.as_ref(), &config.method) => {
                headers.push(("content-type".to_owned(), "application/json".to_owned()));
            }
            _ => {}
        }

        if let Some(header) = auth_header {
            headers.push(("authorization".to_owned(), header.to_owned()));
        }

        headers.extend(self.inner.headers.iter().cloned());
        headers.extend(config.headers.iter().cloned());

        let mut header_map = HeaderMap::new();

        for (name, value) in headers {
            if let (Ok(name), Ok(value)) = (HeaderName::from_bytes(name.as_bytes()), HeaderValue::from_str(&value)) {
                header_map.insert(name, value);
            }
        }

        request = request.headers(header_map);

        request = match &config.body {
            None => request,
            Some(Body::Json(value)) => match (config.content_type.as_deref(), value) {
                (Some(FORM_URLENCODED), _) => request.form(&json_to_form(value)),
                (Some(declared), Value::String(text)) if !declared.contains("json") => request.body(text.clone()),
                _ => request.body(value.to_string()),
            },
            Some(Body::Text(text)) => request.body(text.clone()),
            Some(Body::Form(entries)) => request.form(entries),
            Some(Body::Bytes(bytes)) => request.body(bytes.clone()),
            Some(Body::Multipart(multipart)) => request.multipart(multipart.to_form()),
        };

        let response = request.send().await?;
        let status = response.status();
        let headers = response.headers().clone();
        let body = response.bytes().await?;

        Ok(RawResponse {
            status: status.as_u16(),
            status_text: status.canonical_reason().unwrap_or_default().to_owned(),
            headers,
            body,
        })
    }

    async fn current_credential(&self) -> Result<Credential> {
        if let Some(manager) = &self.inner.oauth {
            let (header, generation) = manager.authorization_header().await?;

            return Ok(Credential { header: Some(header), generation });
        }

        let header = match &self.inner.auth {
            Some(auth) => auth.authorization_header().await?,
            None => None,
        };

        Ok(Credential { header, generation: 0 })
    }
}

struct Credential {
    header: Option<String>,
    generation: u64,
}

struct RawResponse {
    status: u16,
    status_text: String,
    headers: HeaderMap,
    body: Bytes,
}

impl RawResponse {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    fn content_type(&self) -> Option<&str> {
        self.header("content-type")
    }

    fn is_json(&self) -> bool {
        self.content_type().is_some_and(|value| value.contains("application/json"))
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    fn json_body(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or_else(|_| Value::String(self.text()))
    }
}

fn reject_unsendable_headers<'a>(headers: impl Iterator<Item = &'a (String, String)>) -> Result<()> {
    for (name, value) in headers {
        if HeaderName::from_bytes(name.as_bytes()).is_err() {
            return Err(Error::config(format!("`{name}` is not a name HTTP can carry in a header")));
        }

        if HeaderValue::from_str(value).is_err() {
            return Err(Error::config(format!(
                "the value given for the `{name}` header holds a character HTTP cannot carry, such as a newline"
            )));
        }
    }

    Ok(())
}

fn credentials_rejected(headers: &HeaderMap, has_auth: bool) -> bool {
    if !has_auth {
        return false;
    }

    headers
        .get("x-seraph-loginreason")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|reason| SERAPH_LOGIN_FAILURES.contains(&reason))
}

fn rejected_credentials_error(response: &RawResponse) -> Error {
    let reason = response.header("x-seraph-loginreason").unwrap_or_default();
    let challenge = response.header("x-authentication-denied-reason");
    let advice = challenge.map_or_else(
        || "The API token or password may be expired, revoked or mistyped.".to_owned(),
        |challenge| {
            format!(
                "The credentials may well be correct: Jira is refusing the sign-in until a challenge is answered \
({challenge})."
            )
        },
    );
    let text = response.text();
    let anonymously = if (200..300).contains(&response.status) { " and answered as an anonymous user" } else { "" };
    let suffix = if text.is_empty() { String::new() } else { format!(" - {text}") };

    Error::Api {
        message: format!(
            "Request failed: Jira rejected the credentials (x-seraph-loginreason: {reason}){anonymously}. \
{advice}{suffix}"
        ),
        details: Box::new(ApiErrorDetails {
            kind: ApiErrorKind::Auth,
            status: response.status,
            status_text: response.status_text.clone(),
            body: response.json_body(),
            retry_after: None,
        }),
    }
}

fn is_scope_mismatch_body(body: &Bytes) -> bool {
    String::from_utf8_lossy(body).to_lowercase().contains("scope does not match")
}

fn deserialize_at<T: DeserializeOwned>(endpoint: &str, value: &Value) -> Result<T> {
    match serde_path_to_error::deserialize(value) {
        Ok(parsed) => Ok(parsed),
        Err(error) => {
            let path = error.path().to_string();
            let path = if path == "." { String::new() } else { path };
            let received = describe_value_at_path(value, &path);

            let expected = error.inner().to_string();

            Err(Error::SchemaMismatch {
                report: Box::new(SchemaMismatchReport {
                    endpoint: endpoint.to_owned(),
                    issues: vec![SchemaMismatchIssue { path, expected, received }],
                }),
                source: Some(error.into_inner()),
            })
        }
    }
}

fn describe_value_at_path(value: &Value, path: &str) -> String {
    let mut target = value;

    if !path.is_empty() {
        for segment in path.split('.') {
            let next = match target {
                Value::Object(map) => map.get(segment),
                Value::Array(items) => segment.parse::<usize>().ok().and_then(|index| items.get(index)),
                _ => None,
            };

            match next {
                Some(next) => target = next,
                None => return "nothing".to_owned(),
            }
        }
    }

    match target {
        Value::Null => "null".to_owned(),
        Value::Bool(_) => "boolean".to_owned(),
        Value::Number(_) => "number".to_owned(),
        Value::String(_) => "string".to_owned(),
        Value::Array(_) => "array".to_owned(),
        Value::Object(_) => "object".to_owned(),
    }
}

#[cfg(feature = "audit")]
fn record_undocumented_keys<T: DeserializeOwned>(endpoint: &str, value: &Value) {
    let _ = serde_ignored::deserialize::<_, _, T>(value, |path| {
        crate::core::audit::record_undocumented_key(endpoint, &path.to_string());
    });
}

/// Builds a [`Client`], rejecting a configuration that cannot work before the first request rather than as a puzzling
/// 401 an hour later.
#[derive(Default)]
pub struct ClientBuilder {
    host: Option<String>,
    auth: Option<Auth>,
    headers: Vec<(String, String)>,
    retry: RetryConfig,
    http: Option<reqwest::Client>,
    timeout: Option<Duration>,
    get_auth_on_401: Option<Arc<dyn AuthRefresher>>,
}

impl ClientBuilder {
    /// The bare site URL, e.g. `https://your-domain.atlassian.net`.
    ///
    /// Required for every strategy except Cloud OAuth 2.0 (3LO), whose tokens are not accepted on the site's own
    /// domain and which routes through `https://api.atlassian.com/ex/jira/{cloudId}` instead.
    #[must_use]
    pub fn host(mut self, host: impl Into<String>) -> Self {
        self.host = Some(host.into());
        self
    }

    /// How the client proves who it is. Validated when the client is built.
    #[must_use]
    pub fn auth(mut self, auth: Auth) -> Self {
        self.auth = Some(auth);
        self
    }

    /// A header sent with every request.
    #[must_use]
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Opt-in retry for transient transport failures and 502/503/504. Disabled by default.
    #[must_use]
    pub fn retry(mut self, retry: RetryConfig) -> Self {
        self.retry = retry;
        self
    }

    /// The HTTP client every request goes through, including the OAuth 2.0 token and cloud-id calls.
    ///
    /// The one seam the transport offers: build it with a proxy, a timeout, a connection pool or a TLS configuration
    /// of your own.
    #[must_use]
    pub fn http_client(mut self, http: reqwest::Client) -> Self {
        self.http = Some(http);
        self
    }

    /// A whole-request timeout, applied to the default HTTP client. Ignored when one is supplied.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Called once when the credentials are refused, to supply fresh ones and retry.
    ///
    /// Usually that is a 401. Not always: an endpoint permitting anonymous access answers `200` with an
    /// anonymous-scope body and reports the refusal only in `X-Seraph-LoginReason`, and this is called there too.
    #[must_use]
    pub fn get_auth_on_401(mut self, refresher: impl AuthRefresher) -> Self {
        self.get_auth_on_401 = Some(Arc::new(refresher));
        self
    }

    /// The client, or the reason the configuration cannot work.
    pub fn build(self) -> Result<Client> {
        if let Some(auth) = &self.auth {
            auth.validate()?;
        }

        let is_cloud_oauth = matches!(self.auth, Some(Auth::OAuth2(_)));

        let host = match self.host {
            Some(host) => {
                let parsed = url::Url::parse(&host)
                    .map_err(|error| Error::config(format!("`host` is not a valid URL: {error}")))?;

                if !matches!(parsed.scheme(), "http" | "https") {
                    return Err(Error::config("`host` must be an http or https URL."));
                }

                Some(host.trim_end_matches('/').to_owned())
            }
            None if is_cloud_oauth => None,
            None if matches!(self.auth, Some(Auth::OAuth2Server(_))) => {
                return Err(Error::config("Data Center OAuth 2.0 needs the instance it is talking to: pass `host`."));
            }
            None => {
                return Err(Error::config(
                    "`host` is required unless you authenticate with OAuth 2.0, which routes through the Atlassian \
gateway.",
                ));
            }
        };

        let http = match self.http {
            Some(http) => http,
            None => {
                let mut builder = reqwest::Client::builder().user_agent(USER_AGENT);

                if let Some(timeout) = self.timeout {
                    builder = builder.timeout(timeout);
                }

                builder
                    .build()
                    .map_err(|error| Error::config(format!("The HTTP client could not be built: {error}")))?
            }
        };

        let oauth = match &self.auth {
            Some(Auth::OAuth2(config)) => Some(OAuth2Manager::cloud(config, http.clone())),
            Some(Auth::OAuth2Server(config)) => {
                Some(OAuth2Manager::server(config, host.clone().unwrap_or_default(), http.clone()))
            }
            _ => None,
        };

        Ok(Client {
            inner: Arc::new(Inner {
                #[cfg(any(feature = "cloud", feature = "server", feature = "agile"))]
                fields: Default::default(),
                http,
                host,
                auth: self.auth,
                headers: self.headers,
                retry: self.retry,
                oauth,
                get_auth_on_401: self.get_auth_on_401,
            }),
        })
    }
}

/// One request, built fluently.
#[derive(Debug, Clone)]
pub struct RequestBuilder {
    client: Client,
    config: RequestConfig,
}

impl RequestBuilder {
    /// A query-string parameter.
    #[must_use]
    pub fn query(mut self, name: impl Into<String>, value: impl Into<QueryValue>) -> Self {
        self.config.query.push((name.into(), value.into()));
        self
    }

    /// A header for this request only.
    #[must_use]
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.config.headers.push((name.into(), value.into()));
        self
    }

    /// The body, in whatever shape the endpoint takes.
    #[must_use]
    pub fn body(mut self, body: Body) -> Self {
        self.config.body = Some(body);
        self
    }

    /// Anything serialisable, as a JSON body.
    pub fn json<T: serde::Serialize>(mut self, value: &T) -> Result<Self> {
        self.config.body = Some(Body::json(value)?);

        Ok(self)
    }

    /// The media type to send the body as, for the endpoints that do not take JSON.
    #[must_use]
    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.config.content_type = Some(content_type.into());
        self
    }

    /// Sends the request and deserializes the JSON body into `T`.
    pub async fn send<T: DeserializeOwned>(self) -> Result<T> {
        self.client.send(&self.config).await
    }

    /// Sends the request and hands back the JSON body unmodelled.
    pub async fn send_raw(self) -> Result<Value> {
        self.client.send_raw(&self.config).await
    }

    /// Sends the request and hands back the raw bytes, for the endpoints that answer with a file.
    pub async fn send_bytes(self) -> Result<Bytes> {
        self.client.send_bytes(&self.config).await
    }

    /// Sends the request and discards the body.
    pub async fn send_empty(self) -> Result<()> {
        self.client.send_empty(&self.config).await
    }
}
