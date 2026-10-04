use super::*;

#[test]
fn an_existing_candidate_is_never_truncated_or_removed() {
    let directory = std::env::temp_dir().join(format!("echo-render-sink-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let output = directory
        .canonicalize()
        .unwrap()
        .join("owned-elsewhere.wav");
    fs::write(&output, b"keep existing bytes").unwrap();
    let controls = RenderControls {
        trim_start_millis: 0,
        trim_end_millis: 100,
        fade_in_millis: 0,
        fade_out_millis: 0,
        gain_centibels: 0,
    };
    assert!(candidate(Path::new("absent-input.wav"), &output, controls, "", 30_000).is_err());
    assert_eq!(fs::read(&output).unwrap(), b"keep existing bytes");
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn native_input_failure_removes_only_its_new_candidate() {
    let directory =
        std::env::temp_dir().join(format!("echo-render-failure-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let directory = directory.canonicalize().unwrap();
    let candidate_path = directory.join("candidate.wav");
    let controls = RenderControls {
        trim_start_millis: 0,
        trim_end_millis: 100,
        fade_in_millis: 0,
        fade_out_millis: 0,
        gain_centibels: 0,
    };
    assert!(
        candidate(
            &directory.join("absent.wav"),
            &candidate_path,
            controls,
            "",
            30_000
        )
        .is_err()
    );
    assert!(!candidate_path.exists());
    fs::remove_dir_all(directory).unwrap();
}
