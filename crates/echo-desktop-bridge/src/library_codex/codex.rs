//! Adapted from Wave's MIT-licensed Codex App Server transport, based on Vox (f63f1a7).
//! Scoped Codex App Server transport. The provider is replaceable at this
//! boundary; only Echo can resolve private library handles.
use super::tools::{self, LibraryTools};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::{Child, ChildStdin, ChildStdout, Command},
};

const MAX_FRAME: u64 = 4 * 1024 * 1024;
const FEATURES: &[&str] = &[
    "apply_patch_freeform",
    "apps",
    "browser_use",
    "code_mode",
    "computer_use",
    "default_mode_request_user_input",
    "goals",
    "hooks",
    "memories",
    "mentions_v2",
    "multi_agent",
    "plugins",
    "remote_control",
    "remote_plugin",
    "search_tool",
    "shell_snapshot",
    "shell_tool",
    "skill_mcp_dependency_install",
    "skill_search",
    "tool_search",
    "undo",
    "view_image",
    "image_generation",
];

pub struct Session {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

fn config_for(profile: &str, servers: &[String]) -> Vec<String> {
    let mut args = vec![
        "approval_policy=\"never\"".into(),
        "sandbox_mode=\"read-only\"".into(),
        "web_search=\"disabled\"".into(),
        "notify=[]".into(),
        "analytics.enabled=false".into(),
        "project_doc_max_bytes=0".into(),
        "plugins._default.enabled=false".into(),
        "features.skip_host_skill_discovery=true".into(),
        format!(
            "permissions={{{profile}={{filesystem={{\":minimal\"=\"read\"}},network={{enabled=false}}}}}}"
        ),
    ];
    args.extend(
        FEATURES
            .iter()
            .map(|feature| format!("features.{feature}=false")),
    );
    if !servers.is_empty() {
        let mut entries = toml_edit::InlineTable::new();
        let mut disabled = toml_edit::InlineTable::new();
        disabled.insert("enabled", toml_edit::Value::from(false));
        for server in servers {
            entries.insert(server, toml_edit::Value::InlineTable(disabled.clone()));
        }
        args.push(format!("mcp_servers={entries}"));
    }
    args
}

fn active_servers(config: &Value) -> Vec<String> {
    config["mcp_servers"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, value)| value["enabled"] != false)
        .map(|(name, _)| name.clone())
        .collect()
}

fn validate_config(config: &Value, profile: &str) -> Result<(), String> {
    let selected = &config["permissions"][profile];
    let fs = selected["filesystem"]
        .as_object()
        .ok_or("codex_isolation_unavailable")?;
    if config["approval_policy"] != "never"
        || config["sandbox_mode"] != "read-only"
        || config["web_search"] != "disabled"
        || config["project_doc_max_bytes"] != 0
        || config["plugins"]["_default"]["enabled"] != false
        || config["features"]["skip_host_skill_discovery"] != true
        || !selected["extends"].is_null()
        || selected["network"]["enabled"] != false
        || fs.get(":minimal").and_then(Value::as_str) != Some("read")
        || fs.iter().any(|(key, value)| {
            key != ":minimal" && !(key == "glob_scan_max_depth" && value.is_null())
        })
        || FEATURES
            .iter()
            .any(|feature| config["features"][feature] != false)
    {
        return Err("codex_isolation_unavailable".into());
    }
    Ok(())
}

impl Session {
    fn spawn(binary: &Path, directory: &Path, config: &[String]) -> Result<Self, String> {
        let mut command = Command::new(binary);
        command
            .arg("app-server")
            .arg("--log-dir")
            .arg(directory)
            .current_dir(directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        // The app server uses its own signed-in account.
        command
            .env_remove("ECHO_INFER_CREDENTIAL_FILE")
            .env_remove("INFER_API_KEY")
            .env_remove("OPENAI_API_KEY")
            .env_remove("CODEX_API_KEY");
        for value in config {
            command.arg("-c").arg(value);
        }
        let mut child = command.spawn().map_err(|_| "codex_unavailable")?;
        let stdin = child.stdin.take().ok_or("codex_disconnected")?;
        let stdout = BufReader::new(child.stdout.take().ok_or("codex_disconnected")?);
        Ok(Self {
            child,
            stdin,
            stdout,
            next_id: 1,
        })
    }
    pub async fn send(&mut self, message: Value) -> Result<(), String> {
        let mut bytes = serde_json::to_vec(&message).map_err(|_| "codex_protocol")?;
        if bytes.len() as u64 > MAX_FRAME {
            return Err("codex_context_too_large".into());
        }
        bytes.push(b'\n');
        self.stdin
            .write_all(&bytes)
            .await
            .map_err(|_| "codex_disconnected")?;
        self.stdin.flush().await.map_err(|_| "codex_disconnected")?;
        Ok(())
    }
    pub async fn next(&mut self) -> Result<Value, String> {
        loop {
            let mut bytes = Vec::new();
            let size = (&mut self.stdout)
                .take(MAX_FRAME + 1)
                .read_until(b'\n', &mut bytes)
                .await
                .map_err(|_| "codex_disconnected")?;
            if size == 0 {
                return Err("codex_disconnected".into());
            }
            if size as u64 > MAX_FRAME {
                return Err("codex_context_too_large".into());
            }
            if bytes.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            return serde_json::from_slice(&bytes).map_err(|_| "codex_protocol".into());
        }
    }
    pub async fn request(&mut self, method: &str, params: Value) -> Result<u64, String> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({"id":id,"method":method,"params":params}))
            .await?;
        Ok(id)
    }
    pub async fn reject(&mut self, message: &Value) -> Result<(), String> {
        self.send(json!({"id":message["id"],"error":{"code":-32000,"message":"Echo authorizes only its registered library tools."}})).await?;
        Err("codex_tool_blocked".into())
    }
    async fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.request(method, params).await?;
        loop {
            let message = self.next().await?;
            if message.get("id").is_some() && message["method"].is_string() {
                self.reject(&message).await?;
            }
            if message["id"].as_u64() != Some(id) {
                continue;
            }
            if message.get("error").is_some() {
                return Err("codex_request_failed".into());
            }
            return message
                .get("result")
                .cloned()
                .ok_or_else(|| "codex_protocol".into());
        }
    }
    async fn configure(&mut self, directory: &Path) -> Result<Value, String> {
        self.call("initialize", json!({"clientInfo":{"name":"echo-library","title":"Echo","version":env!("CARGO_PKG_VERSION")},
            "capabilities":{"experimentalApi":true,"requestAttestation":false}})).await?;
        self.send(json!({"method":"initialized"})).await?;
        let result = self
            .call(
                "config/read",
                json!({"cwd":directory,"includeLayers":false}),
            )
            .await?;
        result
            .get("config")
            .cloned()
            .ok_or_else(|| "codex_isolation_unavailable".into())
    }
    pub async fn account(&mut self) -> Result<(), String> {
        let result = self
            .call("account/read", json!({"refreshToken":false}))
            .await?;
        if result["requiresOpenaiAuth"] == true && result["account"].is_null() {
            return Err("codex_login_required".into());
        }
        Ok(())
    }
    async fn catalog(&mut self) -> Result<Vec<Value>, String> {
        let response = self
            .call("model/list", json!({"limit":100,"includeHidden":false}))
            .await?;
        response["data"]
            .as_array()
            .cloned()
            .ok_or_else(|| "codex_protocol".into())
    }
    async fn shutdown(&mut self) {
        let _ = self.child.kill().await;
    }
}

pub struct Connection {
    session: Session,
    directory: tempfile::TempDir,
    profile: String,
}
impl Connection {
    pub(super) async fn open(binary: &Path) -> Result<Self, String> {
        let directory = tempfile::Builder::new()
            .prefix("echo-codex-")
            .tempdir()
            .map_err(|_| "codex_unavailable")?;
        let path = directory
            .path()
            .canonicalize()
            .map_err(|_| "codex_unavailable")?;
        let profile = format!("echo_read_{}", uuid::Uuid::now_v7().simple());
        let mut session = Session::spawn(binary, &path, &config_for(&profile, &[]))?;
        let config = session.configure(&path).await?;
        validate_config(&config, &profile)?;
        let servers = active_servers(&config);
        if !servers.is_empty() {
            if servers.len() > 256
                || servers
                    .iter()
                    .any(|name| name.len() > 200 || name.chars().any(char::is_control))
            {
                return Err("codex_isolation_unavailable".into());
            }
            session.shutdown().await;
            session = Session::spawn(binary, &path, &config_for(&profile, &servers))?;
            let config = session.configure(&path).await?;
            validate_config(&config, &profile)?;
            if !active_servers(&config).is_empty() {
                return Err("codex_isolation_unavailable".into());
            }
        }
        session.account().await?;
        Ok(Self {
            session,
            directory,
            profile,
        })
    }

    pub(super) async fn start_thread(
        &mut self,
        model: &str,
        effort: &str,
    ) -> Result<String, String> {
        let catalog = self.session.catalog().await?;
        if !catalog.iter().any(|m| {
            m["model"] == model
                && m["hidden"] != true
                && m["supportedReasoningEfforts"]
                    .as_array()
                    .is_some_and(|v| v.iter().any(|e| e["reasoningEffort"] == effort))
        }) {
            return Err("codex_model_unavailable".into());
        }
        let path = self
            .directory
            .path()
            .canonicalize()
            .map_err(|_| "codex_unavailable")?;
        let response = self
            .session
            .call(
                "thread/start",
                json!({
                    "cwd":path,"ephemeral":true,"permissions":self.profile,"approvalPolicy":"never",
                    "model":model,"allowProviderModelFallback":false,"isolatedDynamicTools":true,
                    "environments":[],"runtimeWorkspaceRoots":[],"dynamicTools":tools::definitions(),
            "baseInstructions":tools::INSTRUCTIONS,"developerInstructions":"Use only the registered Echo Library tools. The user reviews all native actions. Do not ask for source content or paths.","personality":"none",
                    "config":{"model_reasoning_effort":effort}
                }),
            )
            .await?;
        if response["isolatedDynamicTools"] != true
            || response["model"] != model
            || response["approvalPolicy"] != "never"
            || response["thread"]["ephemeral"] != true
            || response["sandbox"]["type"] != "readOnly"
            || response["sandbox"]["networkAccess"] != false
            || response["activePermissionProfile"]["id"] != self.profile
            || !response["instructionSources"]
                .as_array()
                .is_some_and(Vec::is_empty)
            || response["reasoningEffort"]
                .as_str()
                .is_some_and(|reported| reported != effort)
            || response["cwd"]
                .as_str()
                .map(Path::new)
                .and_then(|cwd| cwd.canonicalize().ok())
                .as_ref()
                != Some(&path)
        {
            return Err("codex_isolation_unavailable".into());
        }
        response["thread"]["id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| "codex_protocol".into())
    }
}

impl Connection {
    pub(super) async fn models(&mut self) -> Result<Vec<Value>, String> {
        Ok(self.session.catalog().await?.into_iter()
            .filter(|model| model["hidden"] != true && model["model"].is_string())
            .map(|model| json!({
                "id": model["model"], "name": model["displayName"],
                "isDefault": model["isDefault"], "defaultEffort": model["defaultReasoningEffort"],
                "efforts": model["supportedReasoningEfforts"].as_array()
                    .into_iter().flatten().filter_map(|effort| effort["reasoningEffort"].as_str())
                    .collect::<Vec<_>>()
            })).collect())
    }
}

pub(super) fn executable(configured: &str) -> Result<PathBuf, &'static str> {
    let explicit = (!configured.trim().is_empty())
        .then(|| PathBuf::from(configured))
        .or_else(|| {
            std::env::var_os("ECHO_CODEX_BINARY")
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        });
    if let Some(path) = explicit {
        return check_executable(&path).ok_or("codex_unavailable");
    }
    let mut paths = Vec::new();
    #[cfg(target_os = "macos")]
    paths.extend([
        PathBuf::from("/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex"),
        PathBuf::from("/Applications/Codex.app/Contents/Resources/codex-cli/bin/codex"),
        PathBuf::from("/Applications/Codex.app/Contents/Resources/codex-cli/CodexCLI.app/Contents/MacOS/codex"),
    ]);
    let command = if cfg!(windows) { "codex.exe" } else { "codex" };
    if let Some(home) = std::env::home_dir() {
        paths.push(home.join(".local/bin").join(command));
    }
    paths.extend(
        ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"]
            .into_iter()
            .map(|root| Path::new(root).join(command)),
    );
    if let Some(path) = std::env::var_os("PATH") {
        paths.extend(
            std::env::split_paths(&path)
                .filter(|path| path.is_absolute())
                .take(64)
                .map(|path| path.join(command)),
        );
    }
    paths
        .iter()
        .find_map(|path| check_executable(path))
        .ok_or("codex_unavailable")
}

fn check_executable(path: &Path) -> Option<PathBuf> {
    if !path.is_absolute() {
        return None;
    }
    let canonical = path.canonicalize().ok()?;
    let metadata = canonical.metadata().ok()?;
    if !metadata.is_file() {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return None;
        }
    }
    Some(canonical)
}

impl Connection {
    pub(super) async fn turn(
        &mut self,
        thread: &str,
        model: &str,
        effort: &str,
        input: &str,
        tools: Arc<LibraryTools>,
        cancelled: Arc<AtomicBool>,
        mut progress: impl FnMut(&str, &str),
    ) -> Result<String, String> {
        let session = &mut self.session;
        let requested = session
            .request(
                "turn/start",
                json!({
                    "threadId":thread,"model":model,"effort":effort,
                    "input":[{"type":"text","text":input,"text_elements":[]}]
                }),
            )
            .await?;
        let mut turn_id = None;
        let mut final_text = None;
        let mut calls = HashSet::new();
        let mut searches = 0;
        loop {
            let message = session.next().await?;
            let params = &message["params"];
            let method = message["method"].as_str().unwrap_or("");
            if message.get("id").is_some() && !method.is_empty() {
                let tool = params["tool"].as_str().unwrap_or("");
                let call_id = params["callId"].as_str().unwrap_or("");
                if method != "item/tool/call"
                    || params["threadId"] != thread
                    || turn_id.is_none()
                    || params["turnId"].as_str() != turn_id.as_deref()
                    || !params["namespace"].is_null()
                    || !tools::known_tool(tool)
                    || call_id.is_empty()
                    || !calls.insert(call_id.to_owned())
                    || calls.len() > 12
                {
                    session.reject(&message).await?;
                }
                searches += usize::from(tool == "echo_search_library");
                progress(tool, "running");
                let result = if searches > 3 && tool == "echo_search_library" {
                    Err("turn_search_limit")
                } else {
                    let args = params["arguments"].clone();
                    let name = tool.to_owned();
                    let (host, cancelled) = (Arc::clone(&tools), Arc::clone(&cancelled));
                    tokio::task::spawn_blocking(move || {
                        if cancelled.load(Ordering::Acquire) {
                            return Err("stopped");
                        }
                        host.call(&name, args, &cancelled)
                    })
                    .await
                    .map_err(|_| "codex_tool_failed")?
                };
                let ok = result.is_ok();
                let receipt = result.unwrap_or_else(|error| json!({"error":error}));
                session
                    .send(
                        json!({"id":message["id"],"result":{"success":ok,"contentItems":[
                            {"type":"inputText","text":receipt.to_string()}
                        ]}}),
                    )
                    .await?;
                progress(tool, if ok { "completed" } else { "failed" });
                continue;
            }
            if message["id"].as_u64() == Some(requested) {
                if message.get("error").is_some() {
                    return Err("codex_request_failed".into());
                }
                bind_turn(&mut turn_id, &message["result"]["turn"])?;
                continue;
            }
            if params["threadId"] != thread {
                continue;
            }
            if method == "turn/started" {
                bind_turn(&mut turn_id, &params["turn"])?;
                continue;
            }
            if method == "model/rerouted" && params["toModel"] != model {
                return Err("codex_model_changed".into());
            }
            if method == "error" && params["willRetry"] != true {
                return Err("codex_request_failed".into());
            }
            if method == "turn/completed" {
                if turn_id.is_none() || params["turn"]["id"].as_str() != turn_id.as_deref() {
                    continue;
                }
                if params["turn"]["status"] != "completed" {
                    return Err("codex_turn_incomplete".into());
                }
                return final_text.ok_or_else(|| "codex_empty_reply".to_owned());
            }
            if turn_id.is_none() || params["turnId"].as_str() != turn_id.as_deref() {
                continue;
            }
            if matches!(method, "item/started" | "item/completed") {
                let item = &params["item"];
                match item["type"].as_str() {
                    Some("userMessage" | "reasoning" | "contextCompaction") => {}
                    Some("agentMessage") => {
                        if method == "item/completed"
                            && item["phase"]
                                .as_str()
                                .is_none_or(|phase| phase == "final_answer")
                        {
                            let text = item["text"].as_str().ok_or("codex_protocol")?;
                            if text.len() > 24 * 1024 {
                                return Err("codex_output_too_large".into());
                            }
                            final_text = Some(text.to_owned());
                        }
                    }
                    Some("dynamicToolCall")
                        if item["namespace"].is_null()
                            && item["tool"].as_str().is_some_and(tools::known_tool) => {}
                    _ => return Err("codex_tool_blocked".into()),
                }
            }
        }
    }
}

fn bind_turn(turn_id: &mut Option<String>, value: &Value) -> Result<(), String> {
    let id = value["id"].as_str().ok_or("codex_protocol")?;
    if turn_id.as_deref().is_some_and(|existing| existing != id) {
        return Err("codex_protocol".into());
    }
    *turn_id = Some(id.to_owned());
    Ok(())
}
