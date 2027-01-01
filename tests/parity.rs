#![cfg(all(feature = "cloud", feature = "agile", feature = "server"))]

use jira::core::Client;

#[tokio::test]
async fn delete_subtasks_is_a_boolean_sent_as_one_query_value_on_both_platforms() {
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    for version in [2, 3] {
        Mock::given(method("DELETE"))
            .and(path(format!("/rest/api/{version}/issue/TEST-1")))
            .and(query_param("deleteSubtasks", "true"))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
    }

    let client = Client::builder().host(server.uri()).build().unwrap();
    jira::cloud::CloudClient::new(client.clone())
        .issues()
        .delete_issue("TEST-1")
        .delete_subtasks(true)
        .send()
        .await
        .unwrap();
    jira::server::ServerClient::new(client).issues().delete_issue("TEST-1").delete_subtasks(true).send().await.unwrap();

    for request in server.received_requests().await.unwrap() {
        assert_eq!(request.url.query_pairs().collect::<Vec<_>>(), [("deleteSubtasks".into(), "true".into())]);
    }
}

macro_rules! parity {
    ($name:ident, $left:path, $right:path, $left_module:path, $right_module:path, $member:ident => ($left_value:expr, $right_value:expr), |$jira:ident, $surface:ident| $body:block) => {
        mod $name {
            use super::*;

            fn left() {
                use $left_module as $surface;
                let client = Client::builder().host("https://example.com").build().unwrap();
                let $jira = <$left>::new(client);
                let $member = $left_value;
                $body
            }

            fn right() {
                use $right_module as $surface;
                let client = Client::builder().host("https://example.com").build().unwrap();
                let $jira = <$right>::new(client);
                let $member = $right_value;
                $body
            }

            #[test]
            fn both_compile() {
                let _ = (left as fn(), right as fn());
            }
        }
    };
    ($name:ident, $left:path, $right:path, $left_module:path, $right_module:path, |$jira:ident, $surface:ident| $body:block) => {
        mod $name {
            use super::*;

            fn left() {
                use $left_module as $surface;
                let client = Client::builder().host("https://example.com").build().unwrap();
                let $jira = <$left>::new(client);
                $body
            }

            fn right() {
                use $right_module as $surface;
                let client = Client::builder().host("https://example.com").build().unwrap();
                let $jira = <$right>::new(client);
                $body
            }

            #[test]
            fn both_compile() {
                let _ = (left as fn(), right as fn());
            }
        }
    };
    ($name:ident, $left:path, $right:path, |$jira:ident| $body:block) => {
        mod $name {
            use super::*;

            fn left() {
                let client = Client::builder().host("https://example.com").build().unwrap();
                let $jira = <$left>::new(client);
                $body
            }

            fn right() {
                let client = Client::builder().host("https://example.com").build().unwrap();
                let $jira = <$right>::new(client);
                $body
            }

            #[test]
            fn both_compile() {
                left();
                right();
            }
        }
    };
}

parity!(
    typed_projects,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    jira::cloud,
    jira::server,
    |jira, surface| {
        use futures_util::StreamExt;
        drop(async {
            let item: surface::Project = jira.projects().search_projects().stream().next().await.unwrap().unwrap();
            let _ = item;
        });
    }
);

parity!(
    typed_issues,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    jira::cloud,
    jira::server,
    |jira, surface| {
        use futures_util::StreamExt;
        drop(async {
            let item: surface::Issue = jira
                .issue_search()
                .search_issues()
                .jql("project = X")
                .fields(["summary"])
                .expand(["changelog"])
                .stream()
                .next()
                .await
                .unwrap()
                .unwrap();
            let _ = (item.key, item.changelog);
        });
    }
);

parity!(
    typed_comment,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    jira::cloud,
    jira::server,
    |jira, surface| {
        drop(async {
            let _: surface::Comment = jira.issue_comments().get_comment("X-1", "1").send().await.unwrap();
        });
    }
);

parity!(
    typed_worklog,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    jira::cloud,
    jira::server,
    |jira, surface| {
        drop(async {
            let _: surface::Worklog = jira.issue_worklogs().get_worklog("X-1", "1").send().await.unwrap();
        });
    }
);

parity!(
    typed_version,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    jira::cloud,
    jira::server,
    |jira, surface| {
        drop(async {
            let _: surface::Version = jira.project_versions().get_version("1").send().await.unwrap();
        });
    }
);

parity!(
    typed_sprint,
    jira::agile::AgileClient,
    jira::server::ServerClient,
    jira::agile,
    jira::server,
    |jira, surface| {
        drop(async {
            let _: surface::Sprint = jira.sprint().get_sprint(1).send().await.unwrap();
        });
    }
);

parity!(
    typed_board,
    jira::agile::AgileClient,
    jira::server::ServerClient,
    jira::agile,
    jira::server,
    |jira, surface| {
        use futures_util::StreamExt;
        drop(async {
            let _: surface::Board = jira.board().get_all_boards().stream().next().await.unwrap().unwrap();
        });
    }
);

parity!(agile_create_sprint, jira::agile::AgileClient, jira::server::ServerClient, |jira| {
    drop(jira.sprint().create_sprint("Sprint 1").origin_board_id(7));
});

parity!(agile_update_sprint, jira::agile::AgileClient, jira::server::ServerClient, |jira| {
    drop(jira.sprint().update_sprint(1, "Sprint 1", "active"));
});

parity!(agile_partial_sprint, jira::agile::AgileClient, jira::server::ServerClient, |jira| {
    drop(jira.sprint().partially_update_sprint(1).name("x"));
});

parity!(agile_swap_sprint, jira::agile::AgileClient, jira::server::ServerClient, |jira| {
    drop(jira.sprint().swap_sprint(1).sprint_to_swap_with(2));
});

parity!(agile_move_to_backlog, jira::agile::AgileClient, jira::server::ServerClient, |jira| {
    drop(jira.backlog().move_issues_to_backlog(["X-1"]));
});

parity!(agile_move_to_epic, jira::agile::AgileClient, jira::server::ServerClient, |jira| {
    drop(jira.epic().move_issues_to_epic("E-1").issues(["X-1"]));
});

parity!(agile_remove_from_epic, jira::agile::AgileClient, jira::server::ServerClient, |jira| {
    drop(jira.epic().remove_issues_from_epic(["X-1"]));
});

parity!(agile_estimate_issue, jira::agile::AgileClient, jira::server::ServerClient, |jira| {
    drop(jira.issue().estimate_issue_for_board("X-1").value("3"));
});

parity!(agile_move_to_sprint_and_rank, jira::agile::AgileClient, jira::server::ServerClient, |jira| {
    drop(jira.sprint().move_issues_to_sprint_and_rank(1, Default::default()));
});

parity!(
    typed_user,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    jira::cloud,
    jira::server,
    |jira, surface| {
        use futures_util::StreamExt;
        drop(async {
            let _: surface::User = jira.user_search().find_users().stream().next().await.unwrap().unwrap();
        });
    }
);

macro_rules! parity_with_value {
    ($name:ident, $left:path, $right:path, $left_value:expr, $right_value:expr, |$jira:ident, $value:ident| $body:block) => {
        mod $name {
            use super::*;

            fn left() {
                let client = Client::builder().host("https://example.com").build().unwrap();
                let $jira = <$left>::new(client);
                let $value = $left_value;
                $body
            }

            fn right() {
                let client = Client::builder().host("https://example.com").build().unwrap();
                let $jira = <$right>::new(client);
                let $value = $right_value;
                $body
            }

            #[test]
            fn both_compile() {
                let _ = (left as fn(), right as fn());
            }
        }
    };
}

parity!(projects, jira::cloud::CloudClient, jira::server::ServerClient, |jira| {
    let mut projects = jira.projects().search_projects().stream();
    let _ = projects.as_mut();
});

parity!(issue_search, jira::cloud::CloudClient, jira::server::ServerClient, |jira| {
    drop(jira.issue_search().search_issues().stream());
    drop(jira.issue_search().search_issues().jql("project = X").fields(["summary"]));
});

parity!(issue_search_expand, jira::cloud::CloudClient, jira::server::ServerClient, |jira| {
    drop(jira.issue_search().search_issues().jql("project = X").fields(["summary"]).expand(["changelog"]).stream());
});

parity_with_value!(
    issue_search_post_stream,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    jira::cloud::models::SearchAndReconcileRequest::default(),
    jira::server::models::SearchRequest::default(),
    |jira, body| {
        drop(jira.issue_search().search_issues_post(body).stream());
    }
);

parity!(list_expansions, jira::cloud::CloudClient, jira::server::ServerClient, |jira| {
    drop(jira.issues().get_issue("X-1").expand(["changelog", "names"]));
    drop(jira.issue_comments().get_comments("X-1").expand(["renderedBody"]));
    drop(jira.projects().get_project("X").expand(["description"]));
    drop(jira.project_versions().get_project_versions_paginated("X").expand(["operations"]).stream());
});

parity!(issues, jira::cloud::CloudClient, jira::server::ServerClient, |jira| {
    drop(jira.issues().get_issue("X-1").update_history(true).fields(["summary"]).properties(["key"]));
});

parity_with_value!(
    assign_issue,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    Some("account-id".to_owned()),
    serde_json::from_value::<jira::server::models::User>(serde_json::json!({})).unwrap(),
    |jira, body| {
        drop(jira.issues().assign_issue("X-1", body));
    }
);

parity!(board, jira::agile::AgileClient, jira::server::ServerClient, |jira| {
    drop(jira.board().get_all_boards().stream());
    drop(jira.board().get_all_sprints(1).stream());
    drop(jira.board().get_issues_for_board(1).fields(["summary"]).stream());
    drop(jira.board().get_board_property("7", "key"));
});

#[test]
fn agile_full_projects_has_a_single_page_stream() {
    let client = Client::builder().host("https://example.com").build().unwrap();
    let jira = jira::agile::AgileClient::new(client);
    assert!(jira.board().get_projects_full(1).config().unwrap().query.is_empty());
    drop(jira.board().get_projects_full(1).stream());
}

parity!(sprint, jira::agile::AgileClient, jira::server::ServerClient, |jira| {
    drop(jira.sprint().get_issues_for_sprint(1).fields(["summary", "status"]).stream());
    drop(jira.sprint().get_property("7", "key"));
});

parity!(dashboards, jira::cloud::CloudClient, jira::server::ServerClient, |jira| {
    drop(jira.dashboards().get_all_dashboards().start_at(0).max_results(50).stream());
});

parity!(issue_worklogs, jira::cloud::CloudClient, jira::server::ServerClient, |jira| {
    drop(jira.issue_worklogs().get_issue_worklog("X-1").stream());
});

parity!(
    add_worklog,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    jira::cloud,
    jira::server,
    comment => (Some(surface::WorklogInputComment::Variant1("work".to_owned())), Some("work".to_owned())),
    |jira, surface| {
        drop(jira.issue_worklogs().add_worklog("X-1", surface::WorklogInput {
            comment,
            time_spent: Some("1h".to_owned()),
            ..Default::default()
        }));
    }
);

parity!(project_versions, jira::cloud::CloudClient, jira::server::ServerClient, |jira| {
    drop(jira.project_versions().get_project_versions("X"));
    drop(jira.project_versions().get_project_versions_paginated("X").stream());
});

parity_with_value!(
    create_version,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    serde_json::from_value::<jira::cloud::models::Version>(serde_json::json!({})).unwrap(),
    serde_json::from_value::<jira::server::models::Version>(serde_json::json!({})).unwrap(),
    |jira, body| {
        drop(jira.project_versions().create_version(body));
    }
);

parity_with_value!(
    create_filter,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    serde_json::from_value::<jira::cloud::models::Filter>(serde_json::json!({})).unwrap(),
    serde_json::from_value::<jira::server::models::Filter>(serde_json::json!({})).unwrap(),
    |jira, body| {
        drop(jira.filters().create_filter(body));
    }
);

parity!(issue_comments, jira::cloud::CloudClient, jira::server::ServerClient, |jira| {
    drop(jira.issue_comments().get_comments("X-1").stream());
});

parity!(
    add_comment,
    jira::cloud::CloudClient,
    jira::server::ServerClient,
    jira::cloud,
    jira::server,
    body => (Some(surface::CommentInputBody::Variant1("hello".to_owned())), Some("hello".to_owned())),
    |jira, surface| {
        drop(jira.issue_comments().add_comment("X-1", surface::CommentInput {
            body,
            ..Default::default()
        }));
    }
);

parity!(user_search, jira::cloud::CloudClient, jira::server::ServerClient, |jira| {
    drop(jira.user_search().find_users().stream());
    drop(jira.user_search().find_assignable_users());
});

#[test]
fn server_issue_lists_use_one_comma_separated_query_value() {
    let client = Client::builder().host("https://example.com").build().unwrap();
    let jira = jira::server::ServerClient::new(client);
    let issue = jira.issues().get_issue("X-1").fields(["summary", "status"]).properties(["a", "b"]).config().unwrap();
    assert!(issue.query.contains(&("fields".to_owned(), jira::core::QueryValue::Scalar("summary,status".to_owned()))));
    assert!(issue.query.contains(&("properties".to_owned(), jira::core::QueryValue::Scalar("a,b".to_owned()))));
    let agile = jira.board().get_issues_for_board(7).fields(["summary", "status"]).config().unwrap();
    assert!(agile.query.contains(&("fields".to_owned(), jira::core::QueryValue::Scalar("summary,status".to_owned()))));
}

#[tokio::test]
async fn issue_notification_preferences_preserve_false_and_omission() {
    use jira::cloud::{CloudClient, IssueFields, IssueFieldsDescription, IssueUpdateDetails};
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    let api = CloudClient::new(Client::builder().host(server.uri()).build().unwrap());
    let issues = api.issues();
    assert!(!issues.create_issue(Default::default()).config().unwrap().query.iter().any(|(k, _)| k == "notifyUsers"));

    for config in [
        issues.create_issue(Default::default()).notify_users(false).config(),
        issues.create_issues(Default::default()).notify_users(false).config(),
        issues.assign_issue("KEY-1", None).notify_users(false).config(),
        issues.delete_issue("KEY-1").notify_users(false).config(),
        issues.do_transition("KEY-1", Default::default()).notify_users(false).config(),
    ] {
        assert!(config.unwrap().query.contains(&("notifyUsers".into(), jira::QueryValue::Scalar("false".into()))));
    }

    Mock::given(method("POST"))
        .and(path("/rest/api/2/issue"))
        .and(query_param("notifyUsers", "false"))
        .respond_with(ResponseTemplate::new(413).set_body_json(serde_json::json!({"errorMessages":["too large"]})))
        .mount(&server)
        .await;
    let fields =
        IssueFields { description: Some(IssueFieldsDescription::Variant1("wiki".into())), ..Default::default() };
    let body = IssueUpdateDetails { fields: Some(fields), ..Default::default() };
    let error = issues.create_issue(body).notify_users(false).await.unwrap_err();
    assert_eq!(error.status(), Some(413));
    assert_eq!(error.body().unwrap()["errorMessages"][0], "too large");
}

#[cfg(feature = "service-desk-server")]
#[test]
fn data_center_accepts_legacy_links_and_nested_choices() {
    use jira::server::{RemoteIssueLinkCreateOrUpdateResponse, RoleActor};
    use jira::service_desk_server::{Portal, RequestTypeFieldValue, SoftwareInfo};
    use serde_json::{from_value, json};

    let actor: RoleActor = from_value(json!({"name":"team","id":3,"type":"group","displayName":"Team"})).unwrap();
    assert_eq!(actor.id, Some(3));
    assert_eq!(actor.display_name.as_deref(), Some("Team"));
    let link: RemoteIssueLinkCreateOrUpdateResponse = from_value(json!({"id":9,"self":"link"})).unwrap();
    assert_eq!(link.self_.as_deref(), Some("link"));

    for key in ["get_links", "_links"] {
        let body = json!({(key): {"self":"url"}});
        let portal: Portal = from_value(body.clone()).unwrap();
        let info: SoftwareInfo = from_value(body).unwrap();
        assert_eq!(portal.links.or(portal.get_links).unwrap().self_.as_deref(), Some("url"));
        assert_eq!(info.links.or(info.get_links).unwrap().self_.as_deref(), Some("url"));
    }

    let choice: RequestTypeFieldValue = from_value(json!({"children":[{"value":"child"}]})).unwrap();
    assert_eq!(choice.children.unwrap()[0].value.as_deref(), Some("child"));
}

#[cfg(feature = "assets")]
#[test]
fn assets_people_attributes_serialize_allowed_identity_kinds() {
    let request = jira::assets::ObjectTypeAttributeCreate {
        name: "Owner".into(),
        r#type: 12,
        ari_type_validation_configuration: Some(vec!["user".into(), "team".into()]),
        ..Default::default()
    };
    let wire = serde_json::to_value(request).unwrap();
    assert_eq!(wire["ariTypeValidationConfiguration"], serde_json::json!(["user", "team"]));
}

#[test]
#[cfg(all(feature = "admin", feature = "user-management"))]
fn named_arrays_round_trip_one_json_dimension() {
    use jira::cloud::*;
    use serde_json::{Value, json};
    fn round_trip<T: serde::de::DeserializeOwned + serde::Serialize>(wire: Value) {
        let items: T = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(items).unwrap(), wire);
    }
    round_trip::<jira::admin::RoleIds>(json!(["atlassian/org-admin"]));
    round_trip::<jira::user_management::LifecycleErrors>(json!([{"code":"TEST"}]));
    round_trip::<LegacyJackson1ListAttachment>(json!([{"filename":"file"}]));
    round_trip::<LegacyJackson1ListColumnItem>(json!([{"label":"A"}]));
    round_trip::<LegacyJackson1ListIssueEvent>(json!([{"id":1}]));
    round_trip::<LegacyJackson1ListIssueTypeWithStatus>(
        json!([{"id":"1","name":"Bug","self":"url","statuses":[],"subtask":false}]),
    );
    round_trip::<LegacyJackson1ListProject>(json!([{"key":"ABC"}]));
    round_trip::<LegacyJackson1ListProjectComponent>(json!([{"id":"1"}]));
    round_trip::<LegacyJackson1ListProjectRoleDetails>(json!([{"id":1}]));
    round_trip::<LegacyJackson1ListProjectType>(json!([{"key":"software"}]));
    round_trip::<LegacyJackson1ListUserMigration>(json!([{"accountId":"abc"}]));
    round_trip::<LegacyJackson1ListVersion>(json!([{"releaseDate":"2010-07-06"}]));
    round_trip::<LegacyJackson1ListWorklog>(json!([{"id":"1"}]));
}

#[cfg(feature = "admin")]
#[tokio::test]
#[allow(deprecated)]
async fn directory_sort_uses_one_json_array_per_request() {
    use jira::admin::{AdminClient, GetDirectoryUsersRequestSortBy, GetGroupsRequestSortBy};
    use serde_json::{Value, json};
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .expect(2)
        .mount(&server)
        .await;
    let api = AdminClient::new(Client::builder().host(server.uri()).build().unwrap());
    let users: GetDirectoryUsersRequestSortBy =
        serde_json::from_value(json!({"field":"nick_name","direction":"desc"})).unwrap();
    let groups: GetGroupsRequestSortBy = serde_json::from_value(json!({"field":"name","direction":"asc"})).unwrap();
    api.users().get_directory_users("org", "dir").sort_by([users]).send_raw().await.unwrap();
    api.groups().get_groups("org", "dir").sort_by([groups]).send_raw().await.unwrap();
    for (request, (field, direction)) in
        server.received_requests().await.unwrap().iter().zip([("nick_name", "desc"), ("name", "asc")])
    {
        let criteria: Vec<Value> = request
            .url
            .query_pairs()
            .filter(|(key, _)| key == "sortBy")
            .map(|(_, v)| serde_json::from_str(&v).unwrap())
            .collect();
        assert_eq!(criteria, [json!([{"field":field,"direction":direction}])]);
    }
}
