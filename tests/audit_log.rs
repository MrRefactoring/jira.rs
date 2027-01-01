#![cfg(feature = "audit-log")]

use jira::audit_log::{
    AuditLogClient, EventQueryCreateRequest, EventQueryFilters, GetWorkspaceEventsRequestActors,
    GetWorkspaceEventsRequestLocations,
};
use jira::futures_util::TryStreamExt;
use jira::{Auth, Client, RetryConfig};
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const WORKSPACE: &str = "ari:cloud:jira::site/abc";

fn audit(server: &MockServer) -> AuditLogClient {
    let client = Client::builder()
        .host(server.uri())
        .auth(Auth::api_token("test@example.org", "test"))
        .retry(RetryConfig::attempts(2))
        .build()
        .unwrap();
    AuditLogClient::new(client)
}

#[tokio::test]
async fn streams_empty_pages_using_only_the_cursor_from_the_link() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(|request: &Request| {
            let next = if request.url.query_pairs().any(|(key, _)| key == "cursor") {
                None
            } else {
                Some("https://api.atlassian.com/other?cursor=x%2By%3D&limit=999")
            };

            ResponseTemplate::new(200).set_body_json(json!({
                "data": [], "links": {"self": "https://api.atlassian.com/", "next": next}, "meta": {}
            }))
        })
        .expect(2)
        .mount(&server)
        .await;

    let api = audit(&server);
    let mut stream = api
        .events()
        .get_workspace_events(WORKSPACE)
        .actors([GetWorkspaceEventsRequestActors { id: Some("abc".into()), ..Default::default() }])
        .locations([GetWorkspaceEventsRequestLocations { city: Some("Paris".into()), ..Default::default() }])
        .action(["one", "two"])
        .limit(2)
        .stream();
    assert!(server.received_requests().await.unwrap().is_empty());
    assert!(stream.try_next().await.unwrap().is_none());

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);

    for request in &requests {
        assert_eq!(request.url.path(), "/audit-log/v1/workspaces/ari%3Acloud%3Ajira%3A%3Asite%2Fabc/events");
        assert!(request.headers["authorization"].to_str().unwrap().starts_with("Basic "));
        let values = |name: &str| {
            request.url.query_pairs().filter(|(k, _)| k == name).map(|(_, v)| v.into_owned()).collect::<Vec<_>>()
        };
        assert_eq!(values("actors"), [r#"[{"id":"abc"}]"#]);
        assert_eq!(values("locations"), [r#"[{"city":"Paris"}]"#]);
        assert_eq!(values("action"), ["one", "two"]);
        assert_eq!(values("limit"), ["2"]);
    }

    assert!(requests[1].url.query_pairs().any(|(key, value)| key == "cursor" && value == "x+y="));
}

#[tokio::test]
async fn pending_results_are_distinct_from_an_empty_result_page() {
    let server = MockServer::start().await;
    Mock::given(path("/audit-log/v1/workspaces/site/event-queries/job/results"))
        .respond_with(ResponseTemplate::new(202).insert_header("Retry-After", "10"))
        .mount(&server)
        .await;
    let api = audit(&server);
    let request = api.event_queries().get_workspace_event_query_results("site", "job");
    let (page, delay) = request.poll().await.unwrap();
    assert!(page.is_none());
    assert_eq!(delay, Some(std::time::Duration::from_secs(10)));

    server.reset().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [], "links": {"self": "https://api.atlassian.com/"}, "meta": {}
        })))
        .mount(&server)
        .await;
    assert!(request.await.unwrap().unwrap().data.is_empty());
}

#[tokio::test]
async fn a_transient_error_does_not_replay_query_creation() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/audit-log/v1/workspaces/site/event-queries"))
        .respond_with(ResponseTemplate::new(503))
        .expect(1)
        .mount(&server)
        .await;
    let filters: EventQueryFilters = serde_json::from_value(json!({"actors": [{"id":"abc"}]})).unwrap();
    let api = audit(&server);
    let error = api
        .event_queries()
        .create_workspace_event_query("site", EventQueryCreateRequest { filters })
        .await
        .unwrap_err();
    assert_eq!(error.status(), Some(503));
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].body_json::<Value>().unwrap(), json!({"filters":{"actors":[{"id":"abc"}]}}));
}

#[tokio::test]
async fn query_creation_requires_a_filter_and_paired_time_bounds() {
    let server = MockServer::start().await;
    let api = audit(&server);

    for value in [json!({}), json!({"from": 1}), json!({"to": 2})] {
        let filters = serde_json::from_value(value).unwrap();
        assert!(
            api.event_queries()
                .create_workspace_event_query("site", EventQueryCreateRequest { filters })
                .config()
                .unwrap_err()
                .is_config()
        );
    }
}
