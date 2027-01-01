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
async fn streams_empty_pages_on_the_configured_gateway() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(|request: &Request| {
            let next = if request.url.query_pairs().any(|(key, _)| key == "cursor") {
                None
            } else {
                Some("https://api.atlassian.com/audit-log/v1/workspaces/ari%3Acloud%3Ajira%3A%3Asite%2Fabc/events?cursor=x%2By%3D&limit=1")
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
        .ip(["192.0.2.1", "192.0.2.2"])
        .q("A+B & C")
        .from(jira::audit_log::EventTimeInput::Variant0(123))
        .to(jira::audit_log::EventTimeInput::Variant1("2027-01-01T00:00:00+03:00".into()))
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
        if values("cursor").is_empty() {
            assert_eq!(values("actors"), [r#"[{"id":"abc"}]"#]);
            assert_eq!(values("locations"), [r#"[{"city":"Paris"}]"#]);
            assert_eq!(values("action"), ["one", "two"]);
            assert_eq!(values("ip"), ["192.0.2.1", "192.0.2.2"]);
            assert_eq!(values("q"), ["A+B & C"]);
            assert_eq!(values("from"), ["123"]);
            assert_eq!(values("to"), ["2027-01-01T00:00:00+03:00"]);
            assert_eq!(values("limit"), ["2"]);
        } else {
            assert_eq!(request.url.query(), Some("cursor=x%2By%3D&limit=1"));
        }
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

#[tokio::test]
async fn result_status_controls_poll_and_send() {
    let server = MockServer::start().await;
    let api = audit(&server);
    let request = api.event_queries().get_workspace_event_query_results("site", "job");
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "data": [], "links": {"self":"url"}, "meta": {}
        })))
        .mount(&server)
        .await;
    assert!(request.poll().await.unwrap().0.is_none());
    assert!(request.clone().await.unwrap().is_none());
    for response in [ResponseTemplate::new(200), ResponseTemplate::new(200).set_body_json(Value::Null)] {
        server.reset().await;
        Mock::given(method("GET")).respond_with(response).mount(&server).await;
        assert!(request.poll().await.unwrap_err().is_schema_mismatch());
        assert!(request.clone().await.unwrap_err().is_schema_mismatch());
    }
    for status in [409, 410, 429] {
        server.reset().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(status).insert_header("Retry-After", "15"))
            .expect(1)
            .mount(&server)
            .await;
        let error = request.poll().await.unwrap_err();
        assert_eq!(error.status(), Some(status));
        assert_eq!(error.retry_after(), Some(std::time::Duration::from_secs(15)));
    }
}

#[tokio::test]
async fn query_creation_timeout_after_receipt_is_not_replayed() {
    use std::time::Duration;
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(202).set_delay(Duration::from_secs(2)))
        .expect(1)
        .mount(&server)
        .await;
    let client = Client::builder()
        .host(server.uri())
        .timeout(Duration::from_millis(250))
        .retry(RetryConfig::attempts(3))
        .build()
        .unwrap();
    let api = AuditLogClient::new(client);
    let body = serde_json::from_value(json!({"filters":{"from":1,"to":2}})).unwrap();
    let error = api.event_queries().create_workspace_event_query("site", body).await.unwrap_err();
    assert!(error.is_network());
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn gateway_and_absolute_creation_urls_are_not_replayed() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(503)).expect(2).mount(&server).await;
    let client = Client::builder().host(server.uri()).retry(RetryConfig::attempts(2)).build().unwrap();
    for prefix in [server.uri(), "/gateway/api".to_owned()] {
        let path = format!("{prefix}/audit-log/v1/workspaces/site/event-queries");
        assert_eq!(client.post(path).send_empty().await.unwrap_err().status(), Some(503));
    }
}

#[tokio::test]
async fn long_workspace_retry_after_returns_control_without_an_early_retry() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503).insert_header("Retry-After", "120"))
        .expect(1)
        .mount(&server)
        .await;
    let error =
        audit(&server).event_queries().get_workspace_event_query_results("site", "job").poll().await.unwrap_err();
    assert_eq!(error.retry_after(), Some(std::time::Duration::from_secs(120)));
}

#[tokio::test]
async fn query_listing_keeps_the_complete_next_query_and_rejects_bad_links() {
    let server = MockServer::start().await;
    let query = "cursor=x%2By%3D&limit=1";
    let next = format!("{}/audit-log/v1/workspaces/site/event-queries?{query}", server.uri());
    Mock::given(method("GET"))
        .respond_with(move |request: &Request| {
            let link = if request.url.query() == Some("limit=2") {
                next.clone()
            } else {
                "https://other.invalid/bad?limit=1".into()
            };
            ResponseTemplate::new(200).set_body_json(json!({"data":[], "links":{"self":"url","next":link}}))
        })
        .expect(2)
        .mount(&server)
        .await;
    let api = audit(&server);
    let result = api.event_queries().list_workspace_event_queries("site").limit(2).stream().try_next().await;
    assert!(matches!(result, Err(jira::Error::Pagination(_))));
    assert_eq!(server.received_requests().await.unwrap()[1].url.query(), Some(query));
}

#[tokio::test]
async fn action_discovery_and_query_lifecycle_use_workspace_routes() {
    let server = MockServer::start().await;
    let base = "/audit-log/v1/workspaces/site";
    let query = json!({"data":{"id":"job","type":"eventQueries","attributes":{"status":"QUEUED"},
        "links":{"self":"job","cancel":"cancel","results":"results"}}});
    for (verb, suffix, response) in [
        (
            "GET",
            "event-actions",
            ResponseTemplate::new(200).set_body_json(json!({"data":[],"meta":{"total":0},"links":{"self":"url"}})),
        ),
        ("POST", "event-queries", ResponseTemplate::new(202).set_body_json(&query)),
        ("GET", "event-queries/job", ResponseTemplate::new(200).set_body_json(&query)),
        ("POST", "event-queries/job/cancel", ResponseTemplate::new(202)),
    ] {
        Mock::given(method(verb))
            .and(path(format!("{base}/{suffix}")))
            .respond_with(response)
            .expect(1)
            .mount(&server)
            .await;
    }
    let api = audit(&server);
    assert!(api.event_actions().get_event_actions("site").accept_language("de-DE").await.unwrap().data.is_empty());
    let queries = api.event_queries();
    let body = json!({"filters":{"from":1,"to":"2027-01-01T00:00:00Z","action":["a"],"locations":[{"city":"London"}]}});
    let job =
        queries.create_workspace_event_query("site", serde_json::from_value(body.clone()).unwrap()).await.unwrap();
    let current = queries.get_workspace_event_query("site", &job.data.id).await.unwrap();
    assert_eq!(serde_json::to_value(current).unwrap(), query);
    queries.cancel_workspace_event_query("site", &job.data.id).await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].headers["accept-language"], "de-DE");
    assert_eq!(requests[1].body_json::<Value>().unwrap(), body);
}

#[tokio::test]
async fn dropping_a_poll_during_retry_after_stops_the_retry() {
    use std::time::Duration;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503).insert_header("Retry-After", "1"))
        .expect(1)
        .mount(&server)
        .await;
    let api = audit(&server);
    let request = api.event_queries().get_workspace_event_query_results("site", "job");
    assert!(tokio::time::timeout(Duration::from_millis(750), request.poll()).await.is_err());
    tokio::time::sleep(Duration::from_millis(350)).await;
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn event_links_cannot_repeat_a_cursor_by_changing_the_limit() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).respond_with(ResponseTemplate::new(200).set_body_json(json!({
        "data":[], "links":{"self":"url","next":"https://api.atlassian.com/audit-log/v1/workspaces/site/events?limit=1&cursor=A%2BB"}, "meta":{}
    }))).expect(1).mount(&server).await;
    let api = audit(&server);
    let result = api.events().get_workspace_events("site").limit(2).cursor("A+B").stream().try_next().await;
    assert!(matches!(result, Err(jira::Error::Pagination(_))));
}
