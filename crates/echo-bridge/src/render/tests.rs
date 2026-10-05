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
        low_cut_hertz: 0,
        equalizer_enabled: false,
        equalizer_bands: [EqualizerBand {
            enabled: false,
            filter_kind: 0,
            frequency_hertz: 1000,
            q_hundredths: 100,
            gain_centibels: 0,
        }; 6],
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
        low_cut_hertz: 0,
        equalizer_enabled: false,
        equalizer_bands: [EqualizerBand {
            enabled: false,
            filter_kind: 0,
            frequency_hertz: 1000,
            q_hundredths: 100,
            gain_centibels: 0,
        }; 6],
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

#[test]
fn invalid_tone_controls_are_rejected_before_candidate_creation() {
    let directory = std::env::temp_dir().join(format!("echo-invalid-tone-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let directory = directory.canonicalize().unwrap();
    let output = directory.join("candidate.wav");
    let mut controls = RenderControls {
        trim_start_millis: 0,
        trim_end_millis: 100,
        fade_in_millis: 0,
        fade_out_millis: 0,
        gain_centibels: 0,
        low_cut_hertz: 19,
        equalizer_enabled: false,
        equalizer_bands: [EqualizerBand {
            enabled: false,
            filter_kind: 0,
            frequency_hertz: 1000,
            q_hundredths: 100,
            gain_centibels: 0,
        }; 6],
    };
    let error = candidate(Path::new("absent.wav"), &output, controls, "", 30000).unwrap_err();
    assert!(error.message.contains("invalid render controls"));
    assert!(!output.exists());
    controls.low_cut_hertz = 0;
    controls.equalizer_bands[2].filter_kind = 4;
    let error = candidate(Path::new("absent.wav"), &output, controls, "", 30000).unwrap_err();
    assert!(error.message.contains("invalid render controls"));
    assert!(!output.exists());
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn invalid_delivery_profile_fails_before_input_or_candidate_creation() {
    let directory =
        std::env::temp_dir().join(format!("echo-invalid-profile-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let directory = directory.canonicalize().unwrap();
    let output = directory.join("candidate.wav");
    let controls = RenderControls {
        trim_start_millis: 0,
        trim_end_millis: 100,
        fade_in_millis: 0,
        fade_out_millis: 0,
        gain_centibels: 0,
        low_cut_hertz: 0,
        equalizer_enabled: false,
        equalizer_bands: [EqualizerBand {
            enabled: false,
            filter_kind: 0,
            frequency_hertz: 1000,
            q_hundredths: 100,
            gain_centibels: 0,
        }; 6],
    };
    let profile = ExportProfile {
        format: "mp3".into(),
        sample_rate: 96000,
        ..ExportProfile::default()
    };
    let error = candidate_with_profile(
        &directory.join("absent.wav"),
        &output,
        controls,
        &profile,
        "",
        30000,
    )
    .unwrap_err();
    assert!(
        error
            .message
            .contains("unsupported compressed audio profile"),
        "{error:?}"
    );
    assert!(!output.exists());
    fs::remove_dir_all(directory).unwrap();
}
