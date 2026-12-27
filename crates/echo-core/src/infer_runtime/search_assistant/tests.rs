use super::*;
use crate::infer_runtime::tests::{FakeTransport, sdk_job_fixture};

fn response() -> infer_runtime_client::ResponsesResult {
    serde_json::from_value(json!({
        "id": "resp_example", "object": "response", "created_at": 1,
        "model": INTENT, "status": "completed",
        "output_text": "{\"matches\":[{\"excerpt\":1,\"quote\":\"security review\"}],\"terms\":[\"rollback\"]}"
    })).unwrap()
}

#[test]
fn excerpts_only_use_the_local_offline_route_with_no_tools_or_fallback() {
    let transport =
        FakeTransport::contextual(response(), sdk_job_fixture(INTENT, RESPONSES_CAPABILITY));
    let client = InferRuntimeClient::with_transport(transport.clone());
    let excerpt = SearchAssistantExcerpt {
        excerpt: 1,
        recording: 1,
        text: "We postponed rollout until the security review.".into(),
        anchors: vec!["security review".into()],
    };
    let result = client
        .review_library_search("防护核查", &[], &[excerpt])
        .unwrap();
    assert_eq!(result.matches[0].quote, "security review");
    let calls = transport.response_requests.lock().unwrap();
    assert_eq!(calls.len(), 1);
    let request = &calls[0];
    assert_eq!(request.model, "text.edit");
    assert_eq!(request.metadata["infer.placement"], "local_only");
    assert_eq!(request.metadata["infer.prefer"], "local");
    assert_eq!(request.metadata["infer.offline_required"], "true");
    assert_eq!(request.metadata["infer.fallback"], "none");
    assert!(request.tools.is_empty() && !request.background);
    let input: Value = serde_json::from_str(request.input.as_str().unwrap()).unwrap();
    assert_eq!(
        input["excerpts"][0]["text"],
        "We postponed rollout until the security review."
    );
}

#[test]
fn a_nonlocal_receipt_cannot_supply_a_search_decision() {
    let mut job = sdk_job_fixture(INTENT, RESPONSES_CAPABILITY);
    job.placement = "cloud".into();
    let client = InferRuntimeClient::with_transport(FakeTransport::contextual(response(), job));
    assert!(client.review_library_search("security", &[], &[]).is_err());
    assert!(parse_decision(r#"{"matches":[],"terms":[],"answer":"unverified"}"#).is_err());
    assert!(parse_decision(r#"{"matches":[],"terms":["1","2","3","4","5","6","7"]}"#).is_err());
}

#[test]
fn the_sdk_rejects_a_remote_endpoint_before_receiving_private_inputs() {
    let client = InferRuntimeClient::new(crate::InferRuntimeConfig {
        base_url: "http://192.0.2.2:8080".into(),
        credential_path: std::path::PathBuf::new(),
    });
    let failure = client
        .review_library_search("private query", &[], &[])
        .unwrap_err();
    assert_eq!(failure.code, "invalid_runtime_endpoint");
    let matches = parse_decision("```json\n{\"matches\":[2],\"terms\":[]}\n```")
        .unwrap()
        .matches;
    assert_eq!(
        matches,
        [SearchAssistantMatch {
            excerpt: 2,
            quote: String::new()
        }]
    );
}
