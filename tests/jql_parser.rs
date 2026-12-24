#![cfg(feature = "jql-parser")]

use jira::jql::{
    field, func,
    parser::{Expected, Kind, Position, TokenKind, parse},
};

#[test]
fn builder_output_and_precedence() {
    let query = field("Story Points")
        .gte(3)
        .and(field("assignee").eq(func("currentUser")))
        .order_by_desc("created")
        .to_string();
    let parsed = parse(&query);
    assert_eq!(parsed.diagnostics(), []);
    let q = parse("a=1 OR b=2 AND NOT (c=3 OR d=4) ORDER BY created DESC, key ASC");
    assert_eq!(q.diagnostics(), []);
    let root = &q.root().children;
    assert_eq!(root[0].kind, Kind::Or);
    let and = &root[0].children[1];
    assert_eq!(and.kind, Kind::And);
    assert_eq!(and.children[1].kind, Kind::Not);
    assert_eq!(and.children[1].children[0].kind, Kind::Group);
    assert_eq!(root[1].kind, Kind::OrderBy);
    assert_eq!(root[1].children.len(), 2);
    assert_eq!(&q.source()[root[1].children[0].span.clone()], "created DESC");
}

#[test]
fn history_and_functions() {
    for s in [
        r#"status WAS NOT IN ("In Progress", Done) BY currentUser() BEFORE endOfWeek()"#,
        "assignee WAS admin AFTER startOfDay(-1)",
        "status CHANGED FROM 'Open' TO Done DURING (startOfWeek(), endOfWeek())",
        "priority changed BY user ON '2025/10/22'",
        "cf[123] NOT IN membersOf('ops') AND resolution IS NOT EMPTY",
        r#"summary !~ "say \"hello\"" AND description ~ 'it\'s done'"#,
        "assignee IS NULL OR project IN (A,B,C)",
        "ORDER BY updated",
    ] {
        let q = parse(s);
        assert!(q.diagnostics().is_empty(), "{s}: {:?}", q.diagnostics());
    }
    let q = parse("status CHANGED BY currentUser()");
    let predicate = &q.root().children[0].children[2];
    assert_eq!(predicate.kind, Kind::Predicate);
    assert_eq!(predicate.children[0].kind, Kind::Function);
    assert!(q.tokens().iter().any(|t| t.kind == TokenKind::Function));
}

#[test]
fn recovery_preserves_the_next_clause() {
    let s = "priority = AND status IN (Done, Open) OR assignee = currentUser()";
    let q = parse(s);
    assert_eq!(q.diagnostics()[0].span, 11..14);
    let next = &q.root().children[0].children[0].children[1];
    assert_eq!(&s[next.span.clone()], "status IN (Done, Open)");
    assert_eq!(next.children[2].kind, Kind::List);
    for broken in [
        "a IN ()",
        "a =",
        "a NOT foo",
        "a IN foo",
        "a IS Done",
        "x CHANGED DURING (now())",
        "x=1 AND",
        "(a=1",
        "x ~ 'tail\\",
        "x=1 order by",
        "a = = 1",
    ] {
        assert!(!parse(broken).diagnostics().is_empty(), "{broken}");
    }
}

#[test]
fn completion_at_incomplete_input() {
    for (s, kind) in [
        ("", Expected::Field),
        ("project = DEMO AND ", Expected::Field),
        ("status ", Expected::Operator),
        ("status NOT ", Expected::In),
        ("resolution IS NOT ", Expected::Empty),
        ("status IN (", Expected::Value),
        ("status IN (Open, ", Expected::Value),
        ("status CHANGED ", Expected::Predicate),
        ("status CHANGED FROM ", Expected::Value),
        ("assignee = membersOf(", Expected::Value),
        ("status = Open ORDER ", Expected::By),
        ("ORDER BY ", Expected::Field),
        ("ORDER BY key ", Expected::Direction),
    ] {
        let q = parse(s);
        let c = q.completion_context(s.len()).unwrap();
        assert_eq!(c.expected, kind, "{s}");
        assert_eq!(c.replace, s.len()..s.len());
    }
}

#[test]
fn replace_only_the_selected_token() {
    let s = "  project = OPS  aNd  status IN ('Open', \"In Pr\")\nORDER BY key ";
    let q = parse(s);
    let ctx = q.completion_context(s.find("Pr").unwrap() + 1).unwrap();
    assert_eq!(ctx.field, Some("status"));
    assert_eq!(ctx.expected, Expected::Value);
    let mut edited = s.to_owned();
    edited.replace_range(ctx.replace, "\"In Progress\"");
    assert_eq!(edited, s.replace("In Pr", "In Progress"));
    let unfinished = "status = \"In Pr";
    let ctx = parse(unfinished).completion_context(unfinished.len()).unwrap();
    assert_eq!(ctx.expected, Expected::Value);
    assert_eq!(&unfinished[ctx.replace], "\"In Pr");
}

#[test]
fn offsets_round_trip_only_at_valid_boundaries() {
    let s = "summary ~ \"Привет🌳\"\nAND key=ABC-1\n";
    let q = parse(s);
    for byte in 0..=s.len() {
        if s.is_char_boundary(byte) {
            assert_eq!(q.byte_at(q.position(byte).unwrap()), Some(byte));
            assert_eq!(q.byte_from_utf16(q.utf16_offset(byte).unwrap()), Some(byte));
            assert_eq!(q.byte_from_chars(q.char_offset(byte).unwrap()), Some(byte));
            assert!(q.completion_context(byte).is_some());
        } else {
            assert!(q.position(byte).is_none());
            assert!(q.completion_context(byte).is_none());
        }
    }
    assert_eq!(q.position(s.len()), Some(Position { line: 2, column: 0 }));
    assert_eq!(q.byte_from_utf16(q.utf16_offset(s.find('🌳').unwrap()).unwrap() + 1), None);
    assert_eq!(q.byte_at(Position { line: 2, column: 1 }), None);
    assert_eq!(q.completion_context(s.len() + 1), None);
}

#[test]
fn bounds_depth_and_keeps_long_boolean_chains_flat() {
    for s in ["(".repeat(2000), "NOT ".repeat(2000), format!("x = {}", "f(".repeat(2000))] {
        assert!(parse(&s).diagnostics().iter().any(|d| d.message == "Nesting limit reached"));
    }
    let s = vec!["project = TEST"; 2000].join(" AND ");
    assert_eq!(parse(&s).root().children[0].children.len(), 2000);
}

#[test]
fn completion_tracks_the_current_history_predicate() {
    for s in ["status CHANGED BY ", "status WAS Done BY ad", "status CHANGED FROM Open TO Done BY \"ab"] {
        let c = parse(s).completion_context(s.len()).unwrap();
        assert_eq!(c.field, Some("status"));
        assert_eq!(c.predicate, Some("BY"));
        assert_eq!(c.expected, Expected::Value);
    }
    for (s, expected) in [
        ("status CHANGED FR", Expected::Predicate),
        ("ORDER BY key DE", Expected::Direction),
        ("status N", Expected::Operator),
    ] {
        let ctx = parse(s).completion_context(s.len()).unwrap();
        assert_eq!(ctx.expected, expected);
    }
    let s = "priority CHANGED BY admin AND project = ";
    assert_eq!(parse(s).completion_context(s.len()).unwrap().predicate, None);
}

#[test]
fn editor_can_parse_every_prefix_and_slice_every_span() {
    let s = r#"NOT ("Команда" = "🚀" OR status WAS IN ("In Progress", Done) BY currentUser()) ORDER BY created DESC"#;
    for end in s.char_indices().map(|(i, _)| i).chain([s.len()]) {
        let prefix = &s[..end];
        let q = parse(prefix);
        let mut pending = vec![q.root()];
        while let Some(node) = pending.pop() {
            assert!(prefix.get(node.span.clone()).is_some());
            pending.extend(&node.children);
        }
        for d in q.diagnostics() {
            assert!(prefix.get(d.span.clone()).is_some());
        }
        for token in q.tokens() {
            assert!(prefix.get(token.span.clone()).is_some());
        }
        let completion = q.completion_context(end).unwrap();
        assert!(prefix.get(completion.replace).is_some());
    }
}
