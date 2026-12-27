use serde_json::json;

use super::*;
use crate::infer_runtime::tests::{FakeTransport, sdk_job_fixture};

fn cloud_job() -> infer_runtime_client::JobSnapshot {
    let mut job = sdk_job_fixture(INTENT, RESPONSES_CAPABILITY);
    job.placement = "cloud".to_owned();
    job.deployment = DEPLOYMENT.to_owned();
    job.constraints["placement"] = json!("cloud_only");
    job.constraints["prefer"] = json!("cloud");
    job.constraints["offline_required"] = json!(false);
    job.constraints["provider_access_class"] = json!("subscription");
    job.routing.named_route = Some(infer_runtime_client::NamedRouteDecision {
        kind: "deployment".to_owned(),
        ordered_ids: vec![DEPLOYMENT.to_owned()],
    });
    job.attempts[0].deployment = DEPLOYMENT.to_owned();
    job
}

fn response() -> infer_runtime_client::ResponsesResult {
    serde_json::from_value(json!({
        "id": "resp_example",
        "object": "response",
        "created_at": 1,
        "model": INTENT,
        "status": "completed",
        "output_text": "{\"queries\":[\"预算与续签\", \"budget renewal\", \"BUDGET RENEWAL\", \"\"]}"
    })).unwrap()
}

#[test]
fn explicit_cloud_request_sends_only_the_query_and_verifies_the_named_route() {
    let transport = FakeTransport::contextual(response(), cloud_job());
    let client = InferRuntimeClient::with_transport(transport.clone());
    assert_eq!(
        client
            .expand_library_search("  budget   renewal  ")
            .unwrap(),
        ["预算与续签"],
    );
    let calls = transport.response_requests.lock().unwrap();
    assert_eq!(calls.len(), 1);
    let request = &calls[0];
    assert_eq!(request.input, Value::String("budget renewal".into()));
    assert!(request.tools.is_empty() && !request.stream && !request.background);
    assert!(request.max_output_tokens.is_none());
    assert_eq!(request.metadata["infer.deployment_ids"], DEPLOYMENT);
    assert_eq!(request.metadata["infer.placement"], "cloud_only");
    assert_eq!(request.metadata["infer.fallback"], "none");
    assert_eq!(request.metadata["infer.max_cost_usd"], "0");
}

#[test]
fn route_mismatch_or_malformed_suggestions_do_not_alter_local_search() {
    let mut job = cloud_job();
    job.placement = "local".into();
    let transport = FakeTransport::contextual(response(), job);
    let client = InferRuntimeClient::with_transport(transport);
    assert!(client.expand_library_search("budget").is_err());
    for invalid in [
        "Here is an answer",
        r#"{"queries":["x"], "answer":"y"}"#,
        r#"{"queries":["a","b","c","d","e"]}"#,
        r#"{"queries":["line\nbreak"]}"#,
    ] {
        assert!(parse_expansion("budget", invalid).is_err());
    }
    assert!(client.expand_library_search(&"q".repeat(241)).is_err());
}
