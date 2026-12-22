#![cfg(all(
    feature = "cloud",
    feature = "server",
    feature = "agile",
    feature = "service-desk",
    feature = "assets-server"
))]

use jira::{
    Client,
    cloud::CloudClient,
    operations::{BulkError, CustomField, WriteError},
    server::ServerClient,
};
use serde_json::json;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, method, path, query_param},
};

fn client(server: &MockServer) -> Client {
    Client::builder().host(server.uri()).build().unwrap()
}

#[tokio::test]
async fn await_one_page_and_stream_a_limited_search() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/rest/api/3/search/jql"))
        .and(query_param("fields", "summary"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"issues":[{"key":"EX-1"}],"nextPageToken":"more"})),
        )
        .expect(2)
        .mount(&server)
        .await;
    let jira = CloudClient::new(client(&server));
    let page = jira.issue_search().search_issues().jql("project = EX").fields(["summary"]).await.unwrap();
    assert_eq!(page.next_page_token.as_deref(), Some("more"));
    let issues = jira.search(jira::jql::field("project").eq("EX")).limit(1).await.unwrap();
    assert_eq!(issues[0].key.as_deref(), Some("EX-1"));
    assert_eq!(jira.search("project = EX").limit(0).count().await.unwrap(), 0);
}

#[tokio::test]
async fn aliases_share_metadata_and_preserve_wire_keys() {
    let server = MockServer::start().await;
    Mock::given(path("/rest/api/3/field"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {"id":"customfield_10","schema":{"type":"number"},"name":"Story Points"}
        ])))
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(path("/rest/api/3/issue/EX-1"))
        .and(query_param("fields", "customfield_10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"fields":{"customfield_10":5}})))
        .expect(1)
        .mount(&server)
        .await;
    let jira = CloudClient::new(client(&server));
    let catalog = jira.custom_fields();
    let (a, b) = tokio::join!(catalog.story_points(None), catalog.named::<i64, i64>("Story Points"));
    let field = a.unwrap();
    assert_eq!(field.id(), b.unwrap().id());
    assert_eq!(field.jql().gte(3).to_string(), "cf[10] >= 3");
    let issue = jira.issue_ref("EX-1").select([field.id()]).await.unwrap();
    assert_eq!(field.read(&issue).unwrap(), Some(Some(5.0)));
    let change = jira.issue_ref("EX-1").set_summary("New").set_custom(&field, 8.0).unwrap();
    assert_eq!(change.build().unwrap(), json!({"fields":{"summary":"New","customfield_10":8.0}}));
    assert!(CustomField::<i64>::new("summary").is_err());
    catalog.refresh().await;
    catalog.story_points(None).await.unwrap();
}

#[tokio::test]
async fn sequence_uses_one_refresh_and_checks_the_target_before_writes() {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path("/rest/api/3/issue/EX-1"))
        .and(body_json(json!({"fields":{"summary":"New"},"update":{"labels":[{"add":"triage"}]}})))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/rest/api/3/issue/EX-1/votes"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/rest/api/3/issue/EX-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"key":"EX-1"})))
        .expect(1)
        .mount(&server)
        .await;
    let jira = CloudClient::new(client(&server));
    let issue = jira.issue_ref("EX-1");
    assert!(issue.add_labels(&["a"]).set_labels(&["b"]).build().is_err());
    assert!(issue.sequence([issue.vote(), jira.issue_ref("EX-2").vote()]).await.is_err());
    let edit = issue.set_summary("New").add_labels(&["triage"]);
    assert_eq!(issue.sequence([edit.step(), issue.vote()]).await.unwrap().key.as_deref(), Some("EX-1"));
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.iter().map(|r| r.method.as_str()).collect::<Vec<_>>(), ["PUT", "POST", "GET"]);
}

#[tokio::test]
async fn data_center_reports_a_failed_refresh_and_keeps_raw_fields() {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path("/rest/api/2/issue/EX-1"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/rest/api/2/issue/EX-1"))
        .respond_with(ResponseTemplate::new(403))
        .expect(1)
        .mount(&server)
        .await;
    let jira = ServerClient::new(client(&server));
    assert!(matches!(jira.issue_ref("EX-1").set_summary("New").await,Err(WriteError::Refresh{key,..}) if key=="EX-1"));
    let issue: jira::server::Issue = serde_json::from_value(json!({"fields":{"summary":"New","customfield_10":1,
        "fixVersions":[{"id":"100","name":"First"}],"closedSprints":[{"id":42}],"assignee":null,
        "timetracking":{"timeSpentSeconds":900},"comment":{"total":0,"comments":[]}}}))
    .unwrap();
    let fields = issue.typed_fields().unwrap().unwrap();
    assert_eq!(fields.summary.as_deref(), Some("New"));
    assert_eq!(fields.fix_versions.unwrap()[0].name.as_deref(), Some("First"));
    assert_eq!(fields.closed_sprints.unwrap()[0].id, Some(42));
    assert_eq!(fields.timetracking.unwrap().time_spent_seconds, Some(900));
    assert_eq!(fields.comment.unwrap().total, Some(0));
    assert_eq!(fields.additional["customfield_10"], 1);
    assert_eq!(CustomField::<i64>::new("customfield_10").unwrap().read(&issue).unwrap(), Some(1));
}

#[tokio::test]
async fn bulk_reads_restore_order_and_keep_partial_results() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/rest/api/3/issue/bulkfetch"))
        .and(body_json(json!({"issueIdsOrKeys":["EX-2","EX-1","EX-3"]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"issues":[{"key":"EX-1"},{"key":"EX-2"}],"issueErrors":[{"id":"EX-3","errorMessage":"missing"}]}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    let jira = CloudClient::new(client(&server));
    let Err(BulkError::Partial(report)) = jira.get_many(["ex-2", "EX-1", "EX-3", "EX-2"]).await else {
        panic!("missing report")
    };
    assert_eq!(report[0].as_ref().unwrap().key.as_deref(), Some("EX-2"));
    assert_eq!(report[0].as_ref().unwrap(), report[3].as_ref().unwrap());
    assert_eq!(report[2].as_ref().unwrap_err(), "missing");
}

#[tokio::test]
async fn polling_reports_partial_completion_and_respects_retry_after() {
    let server = MockServer::start().await;
    Mock::given(path("/rest/api/3/bulk/queue/42"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"status":"COMPLETE","invalidOrInaccessibleIssueCount":1})),
        )
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(path("/rest/api/3/bulk/queue/43"))
        .respond_with(
            ResponseTemplate::new(200).insert_header("Retry-After", "60").set_body_json(json!({"status":"RUNNING"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let jira = CloudClient::new(client(&server));
    let task = jira.bulk_task("42");
    assert!(matches!(task.wait().await, Err(BulkError::Partial(_))));
    assert_eq!(task.settled().await.unwrap().invalid_or_inaccessible_issue_count, Some(1));
    let running = jira.bulk_task("43").interval(std::time::Duration::ZERO);
    assert!(tokio::time::timeout(std::time::Duration::from_millis(250), running.wait()).await.is_err());
}

#[tokio::test]
async fn nested_resources_pass_parent_ids_without_reading_parents() {
    let server = MockServer::start().await;
    let client = client(&server);
    let jira = CloudClient::new(client.clone());
    let desk = jira::service_desk::ServiceDeskClient::new(client.clone());
    let agile = jira::agile::AgileClient::new(client.clone());
    let assets = jira::assets_server::AssetsServerClient::new(client);
    assert_eq!(jira.issue_ref("EX-1").comment("17").config().unwrap().url, "/rest/api/3/issue/EX-1/comment/17");
    assert_eq!(
        desk.request_ref("EX-1").comment(17).config().unwrap().url,
        "/rest/servicedeskapi/request/EX-1/comment/17"
    );
    assert_eq!(agile.board_ref(7).sprints().config().unwrap().url, "/rest/agile/1.0/board/7/sprint");
    assert!(assets.schema("9").types().config().unwrap().url.ends_with("/objectschema/9/objecttypes/flat"));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn bulk_reads_chunk_unique_keys_and_resolve_moved_issues() {
    let server = MockServer::start().await;
    let mut keys: Vec<_> = (1..=101).map(|i| format!("EX-{i}")).collect();
    let mut items: Vec<_> = keys[1..100].iter().map(|key| json!({"key":key})).collect();
    items.push(json!({"key":"NEW-1"}));
    for (batch, issues) in [
        (&keys[..100], items),
        (&keys[..1], vec![json!({"key":"NEW-1"})]),
        (&keys[100..], vec![json!({"key":"EX-101"})]),
    ] {
        Mock::given(method("POST"))
            .and(path("/rest/api/3/issue/bulkfetch"))
            .and(body_json(json!({"issueIdsOrKeys":batch,"fields":["summary"]})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"issues":issues})))
            .expect(1)
            .mount(&server)
            .await;
    }
    keys.push("ex-1".into());
    let issues = CloudClient::new(client(&server)).get_many(keys).select(["summary"]).await.unwrap();
    assert_eq!(issues.len(), 102);
    assert_eq!(issues[0].key.as_deref(), Some("NEW-1"));
    assert_eq!(issues[100].key.as_deref(), Some("EX-101"));
    assert_eq!(issues[0], issues[101]);
}

#[tokio::test]
async fn bulk_screen_tabs_return_typed_items_across_pages() {
    use jira::futures_util::TryStreamExt;
    let server = MockServer::start().await;
    for offset in 0..2 {
        Mock::given(method("GET"))
            .and(path("/rest/api/3/screens/tabs"))
            .and(query_param("startAt", offset.to_string()))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "startAt":offset,"total":2,"values":[{"screenId":42,"tabId":offset+1}]
            })))
            .expect(1)
            .mount(&server)
            .await;
    }
    let jira = CloudClient::new(client(&server));
    let tabs: Vec<_> = jira.screen_tabs().get_bulk_screen_tabs().stream().try_collect().await.unwrap();
    assert_eq!(tabs.iter().map(|tab| tab.tab_id).collect::<Vec<_>>(), [Some(1), Some(2)]);
}

#[tokio::test]
async fn sequence_stops_after_failure_but_settled_continues() {
    let server = MockServer::start().await;
    for (verb, status, count) in [("POST", 204, 3), ("DELETE", 403, 2)] {
        Mock::given(method(verb))
            .and(path("/rest/api/3/issue/EX-1/votes"))
            .respond_with(ResponseTemplate::new(status))
            .expect(count as u64)
            .mount(&server)
            .await;
    }
    let jira = CloudClient::new(client(&server));
    let issue = jira.issue_ref("EX-1");
    let run = || issue.sequence([issue.vote(), issue.unvote(), issue.vote()]);
    assert!(
        matches!(run().await, Err(WriteError::Sequence { index: 1, operation: "unvote", completed, .. }) if completed.len() == 1)
    );
    let results = run().settled().await.unwrap();
    assert!(matches!(results.as_slice(), [Ok(_), Err(_), Ok(_)]));
}
