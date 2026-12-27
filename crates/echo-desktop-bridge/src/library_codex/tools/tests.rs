use super::*;

#[test]
fn proposals_accept_only_current_handles_and_are_consumed_once() {
    let tools = LibraryTools::new("private catalog".to_owned());
    let cancelled = AtomicBool::new(false);
    let scope = Scope {
        ids: vec!["secret real id".to_owned()],
        ..Scope::default()
    };
    tools.publish(scope.clone(), "secret real id");
    let context = tools
        .call("echo_library_context", json!({}), &cancelled)
        .unwrap();
    let handle = context["selection"].as_str().unwrap();
    assert!(!context.to_string().contains("secret real id"));
    let input = json!({"name":"Meeting review","handles":[handle]});
    let output = tools
        .call("echo_prepare_collection", input.clone(), &cancelled)
        .unwrap();
    assert_eq!(output["status"], "review_required");
    assert!(!output.to_string().contains("Meeting review"));
    let id = output["proposal"].as_str().unwrap();
    assert!(tools.take_proposal("wrong id", true).is_empty());
    assert!(tools.take_proposal(id, true).contains("secret real id"));
    assert!(tools.take_proposal(id, true).is_empty());
    tools.report(id, true);
    assert_eq!(
        tools
            .call("echo_review_status", json!({}), &cancelled)
            .unwrap()["status"],
        "applied"
    );
    tools.publish(
        Scope {
            revision: 1,
            ..scope
        },
        "",
    );
    assert_eq!(
        tools.call("echo_prepare_collection", input, &cancelled),
        Err("unknown_or_stale_handle")
    );
}

#[test]
fn raw_file_arguments_and_unregistered_tools_are_rejected() {
    let tools = LibraryTools::new("private catalog".to_owned());
    let cancelled = AtomicBool::new(false);
    assert_eq!(
        tools.call(
            "echo_search_library",
            json!({"query":"foo","path":"/private/audio.wav"}),
            &cancelled
        ),
        Err("invalid_arguments")
    );
    assert_eq!(
        tools.call("read_file", json!({}), &cancelled),
        Err("unknown_tool_or_arguments")
    );
    assert_eq!(
        tools.call("echo_search_library", json!({"query":"foo"}), &cancelled),
        Err("empty_scope")
    );
}

#[test]
fn new_searches_keep_distinct_evidence_and_reuse_handles_for_repeated_passages() {
    let mut state = State::default();
    let first = Hit {
        handle: "a".into(),
        asset_id: "recording".into(),
        text: "first quote".into(),
        ..Hit::default()
    };
    let second = Hit {
        handle: "b".into(),
        asset_id: "recording".into(),
        text: "second quote".into(),
        start_millis: 6000,
        ..Hit::default()
    };
    state.remember("early keyword", &mut [first.clone()]);
    state.remember("missed keyword", &mut []);
    state.remember("later keyword", &mut [second]);
    assert_eq!(
        state
            .projection
            .matches
            .iter()
            .map(|hit| hit.query.as_str())
            .collect::<Vec<_>>(),
        ["later keyword", "early keyword"]
    );

    let mut repeated = [Hit {
        handle: "new".into(),
        ..first
    }];
    state.remember("early-keyword alternative", &mut repeated);
    assert_eq!(repeated[0].handle, "a");
    assert_eq!(state.projection.matches.len(), 2);
    assert_eq!(
        state.projection.matches[0].query,
        "early-keyword alternative"
    );
}

#[test]
fn selection_updates_the_scoped_handle_without_republishing_evidence() {
    let tools = LibraryTools::new("private catalog".to_owned());
    let cancel = AtomicBool::new(false);
    tools.publish(
        Scope {
            ids: vec!["first".into(), "second".into()],
            ..Scope::default()
        },
        "first",
    );
    let initial = tools
        .call("echo_library_context", json!({}), &cancel)
        .unwrap();
    tools.select("second");
    assert_ne!(
        tools
            .call("echo_library_context", json!({}), &cancel)
            .unwrap()["selection"],
        initial["selection"]
    );
    assert!(tools.projection(Some(1)).is_empty());
    tools.select("outside");
    assert!(
        tools
            .call("echo_library_context", json!({}), &cancel)
            .unwrap()["selection"]
            .is_null()
    );
    tools.publish(
        Scope {
            ids: vec!["other".into()],
            ..Scope::default()
        },
        "second",
    );
    assert!(!tools.projection(Some(1)).is_empty());
}
