//! Version 1 of the single-source, saved-state stdio contract. No GUI drafts
//! or live desktop-session attachment are represented by these types.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Base {
    pub session_id: String,
    pub asset_id: String,
    pub content_hash_blake3: String,
    pub adjustment_revision: i64,
    pub graph_hash_blake3: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Request {
    Capabilities {},
    Snapshot {},
    Preview {
        base: Base,
        gain_centibels: i16,
        #[serde(default = "default_timeout")]
        timeout_ms: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trim: Option<Trim>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fades: Option<Fades>,
    },
    Apply {
        request_key: String,
        base: Base,
        gain_centibels: i16,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trim: Option<Trim>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fades: Option<Fades>,
    },
    Export {
        request_key: String,
        base: Base,
        destination: String,
        #[serde(default = "default_timeout")]
        timeout_ms: u32,
    },
    Handoff {
        request_key: String,
        base: Base,
        destination: String,
    },
    Quit {},
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Trim {
    pub start_millis: u64,
    pub end_millis: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Fades {
    pub in_millis: u64,
    pub out_millis: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RenderControls {
    pub trim_start_millis: u64,
    pub trim_end_millis: u64,
    pub fade_in_millis: u64,
    pub fade_out_millis: u64,
    pub identity_timeline: bool,
}
pub(super) const fn default_timeout() -> u32 {
    30000
}
pub(super) fn capabilities() -> Value {
    json!({"schema_version":1,"ok":true,"command":"capabilities","operations":["snapshot","preview","apply","export","handoff","quit"],
        "operation_scope":"single_source_gain_trim_fades","optional_edit_fields":["trim","fades"],"trim_coordinates":"absolute_original_milliseconds","fade_unit":"milliseconds","fade_curves":"preserve_saved","trim_timeline_scope":"identity_only","gain_unit":"centibels","gain_range":[-2400,1200],
        "session_owner":"exclusive_tool_process","project_input":"pinned_saved_single_source_project","project_input_identity":"blake3_exact_file_bytes","project_input_adoption":"new_tool_session","state_scope":"saved_private_session","gui_drafts":"unavailable","resume_storage":"quiescent_rollback_journal","hot_journal_recovery":"unsupported",
        "idempotency":"durable_request_key_and_canonical_request_hash","export_policy":"new_file_only","handoff_policy":"independent_saved_project_copy_new_file_only","handoff_cancellation":"not_supported",
        "render_spec":{"format":"wav_pcm24","sample_rate":48000,"channels":2},
        "cancellation":"per_render_deadline","timeout_ms_range":[1,30000],"transport":"ordered_json_lines","max_request_bytes":16384})
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AudioEvidence {
    pub sample_rate: u32,
    pub channel_count: u32,
    pub bit_depth: u16,
    pub frame_count: u64,
    pub size_bytes: u64,
    pub integrated_lufs: f32,
    pub true_peak_dbtp: f32,
    pub source_disclosure_comment: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct RenderJob {
    pub base: Base,
    pub source_path: String,
    pub destination: String,
    pub gain_centibels: i16,
    pub timeout_ms: u32,
    pub request_key: Option<String>,
    pub request_hash: String,
    pub source_disclosure_comment: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controls: Option<RenderControls>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct PendingExport {
    pub job: RenderJob,
    pub candidate_path: String,
    pub candidate_hash_blake3: String,
    pub evidence: AudioEvidence,
}
pub(super) fn error(code: &str, message: impl std::fmt::Display) -> Value {
    json!({"schema_version":1,"ok":false,"error":{"code":code,"message":message.to_string()}})
}
