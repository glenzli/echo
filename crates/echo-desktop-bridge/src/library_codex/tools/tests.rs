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
