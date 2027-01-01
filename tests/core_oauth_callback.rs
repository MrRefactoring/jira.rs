use jira::core::oauth::parse_callback_url;

#[test]
fn returns_the_code_when_state_matches() {
    let parsed = parse_callback_url("https://app.example.com/cb?code=abc&state=xyz", "xyz").unwrap();

    assert_eq!(parsed.code, "abc");
    assert_eq!(parsed.state, "xyz");
}

#[test]
fn accepts_a_relative_url_as_frameworks_hand_it_over() {
    let parsed = parse_callback_url("/cb?code=abc&state=xyz", "xyz").unwrap();

    assert_eq!(parsed.code, "abc");
}

#[test]
fn reports_a_declined_consent_as_access_denied() {
    let error =
        parse_callback_url("https://app.example.com/cb?error=access_denied&error_description=User+said+no", "xyz")
            .unwrap_err();

    assert!(error.is_oauth());
    assert_eq!(error.oauth_code(), Some("access_denied"));
    assert!(error.is_reauthorization_required());
    assert!(error.to_string().contains("User said no"), "{error}");
}

#[test]
fn reports_any_other_error_code_from_the_callback() {
    let error = parse_callback_url("https://app.example.com/cb?error=server_error", "xyz").unwrap_err();

    assert_eq!(error.oauth_code(), Some("server_error"));
    assert!(!error.is_reauthorization_required());
}

#[test]
fn rejects_a_mismatched_state_before_looking_at_the_code() {
    let error = parse_callback_url("https://app.example.com/cb?code=abc&state=nope", "xyz").unwrap_err();

    assert_eq!(error.oauth_code(), Some("invalid_state"));
}

#[test]
fn rejects_a_missing_state() {
    let error = parse_callback_url("https://app.example.com/cb?code=abc", "xyz").unwrap_err();

    assert_eq!(error.oauth_code(), Some("invalid_state"));
}

#[test]
fn rejects_a_callback_carrying_neither_code_nor_error() {
    let error = parse_callback_url("https://app.example.com/cb?state=xyz", "xyz").unwrap_err();

    assert_eq!(error.oauth_code(), Some("invalid_request"));
}

#[test]
fn checks_the_error_before_the_state_so_a_decline_is_not_reported_as_tampering() {
    let error = parse_callback_url("https://app.example.com/cb?error=access_denied&state=nope", "xyz").unwrap_err();

    assert_eq!(error.oauth_code(), Some("access_denied"));
}

#[test]
fn a_state_of_a_different_length_never_matches() {
    let error = parse_callback_url("https://app.example.com/cb?code=abc&state=xy", "xyz").unwrap_err();

    assert_eq!(error.oauth_code(), Some("invalid_state"));
}

#[test]
fn consent_filters_are_repeated_encoded_and_bounded() {
    use jira::core::oauth::{
        AuthorizationUrlParams, generate_authorization_url, generate_authorization_url_with_selected_ids,
    };

    let params = AuthorizationUrlParams::new("app", ["read:jira-work"], "https://example.org", "state");
    let original = generate_authorization_url(&params);
    assert!(!original.contains("selectedIds"));
    let filtered =
        generate_authorization_url_with_selected_ids(&params, &["site", "ari:cloud:jira::site/a+b"]).unwrap();
    assert_eq!(filtered, format!("{original}&selectedIds=site&selectedIds=ari%3Acloud%3Ajira%3A%3Asite%2Fa%2Bb"));

    let ids = ["site-id", "organization-id", "ari:cloud:confluence::site/a+b&c=d"];
    let url = generate_authorization_url_with_selected_ids(&params, &ids).unwrap();
    let parsed = url::Url::parse(&url).unwrap();
    let decoded: Vec<_> =
        parsed.query_pairs().filter(|(key, _)| key == "selectedIds").map(|(_, id)| id.into_owned()).collect();
    assert_eq!(decoded, ids);

    for ids in [vec![], vec!["a"; 51], vec!["a,b"], vec![" "], vec![&"a".repeat(129)[..]]] {
        assert!(generate_authorization_url_with_selected_ids(&params, &ids).unwrap_err().is_config());
    }

    assert!(generate_authorization_url_with_selected_ids(&params, &vec!["a".repeat(128); 50]).is_ok());
}
