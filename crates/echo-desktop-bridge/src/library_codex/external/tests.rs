use super::*;

#[test]
fn disconnect_preserves_another_client_and_unrelated_settings() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("config.toml");
    let initial = "model = \"mine\"\n\n[mcp_servers.other]\nurl = \"http://127.0.0.1:9000/mcp\"\n";
    fs::write(&path, initial).unwrap();
    let endpoint = "http://127.0.0.1:9001/mcp";
    let registered = Registration::connect(&path, endpoint).unwrap();
    assert_eq!(
        Registration::connect(&path, "http://127.0.0.1:9002/mcp").err(),
        Some("echo_registration_conflict")
    );
    assert!(
        read_config(&path)
            .unwrap()
            .contains(registered.bearer.as_str())
    );
    registered.disconnect();
    let after = read_config(&path).unwrap();
    assert!(!after.contains("echo_library"));
    assert!(after.contains("[mcp_servers.other]") && after.contains("model = \"mine\""));
}
