//! Authenticated loopback MCP registration for one opted-in Echo window.
//! Streamable HTTP and configuration handling follow Wave's MIT-licensed bridge.
use std::{
    fs,
    io::Write,
    net::{Ipv4Addr, TcpListener},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use axum::{
    Router,
    extract::{Request, State},
    http::{
        StatusCode,
        header::{AUTHORIZATION, ORIGIN},
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResult, ContentBlock, ListToolsResult,
        PaginatedRequestParams, ServerCapabilities, ServerInfo, Tool,
    },
    service::RequestContext,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
    },
};
use serde_json::{Value, json};
use toml_edit::{DocumentMut, InlineTable, Item, Table, Value as TomlValue, value};
use uuid::Uuid;

use super::tools::{self, LibraryTools};

const PORT: u16 = 14322;
const SERVER: &str = "echo_library";

#[derive(Clone)]
struct Handler {
    tools: Arc<LibraryTools>,
    stopped: Arc<AtomicBool>,
}

impl ServerHandler for Handler {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(tools::INSTRUCTIONS)
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        Ok(ListToolsResult::with_all_items(
            tools::definitions()
                .into_iter()
                .map(|tool| {
                    Tool::new(
                        tool["name"].as_str().expect("Echo tool name").to_owned(),
                        tool["description"]
                            .as_str()
                            .expect("Echo tool description")
                            .to_owned(),
                        tool["inputSchema"]
                            .as_object()
                            .expect("Echo tool schema")
                            .clone(),
                    )
                })
                .collect(),
        ))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        let Self { tools, stopped } = self.clone();
        let result = tokio::task::spawn_blocking(move || {
            tools.call(
                &request.name,
                Value::Object(request.arguments.unwrap_or_default()),
                &stopped,
            )
        })
        .await
        .unwrap_or(Err("tool_unavailable"));
        Ok(match result {
            Ok(receipt) => CallToolResult::success(vec![ContentBlock::text(receipt.to_string())]),
            Err(error) => {
                CallToolResult::error(vec![ContentBlock::text(json!({"error":error}).to_string())])
            }
        })
    }
}

async fn authenticate(State(bearer): State<Arc<str>>, request: Request, next: Next) -> Response {
    if request.headers().contains_key(ORIGIN)
        || request
            .headers()
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            != Some(&bearer)
    {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    next.run(request).await
}

pub(super) struct External {
    runtime: Option<tokio::runtime::Runtime>,
    stopped: Arc<AtomicBool>,
    registration: Registration,
}

impl External {
    pub(super) fn start(tools: Arc<LibraryTools>, config: &Path) -> Result<Self, String> {
        let listener =
            TcpListener::bind((Ipv4Addr::LOCALHOST, PORT)).map_err(|_| "port_unavailable")?;
        listener
            .set_nonblocking(true)
            .map_err(|_| "port_unavailable")?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .map_err(|_| "mcp_unavailable")?;
        let listener = {
            let _guard = runtime.enter();
            tokio::net::TcpListener::from_std(listener).map_err(|_| "port_unavailable")?
        };
        let registration = Registration::connect(config, &format!("http://127.0.0.1:{PORT}/mcp"))?;
        let stopped = Arc::new(AtomicBool::new(false));
        let handler = Handler {
            tools,
            stopped: Arc::clone(&stopped),
        };
        let mut settings = StreamableHttpServerConfig::default()
            .with_stateful_mode(false)
            .with_json_response(true);
        settings.allowed_hosts = vec!["127.0.0.1".into(), format!("127.0.0.1:{PORT}")];
        settings.allowed_origins.clear();
        let upstream = StreamableHttpService::new(
            move || Ok(handler.clone()),
            Arc::new(LocalSessionManager::default()),
            settings,
        );
        let router =
            Router::new()
                .nest_service("/mcp", upstream)
                .layer(middleware::from_fn_with_state(
                    Arc::<str>::from(registration.bearer.as_str()),
                    authenticate,
                ));
        drop(runtime.spawn(async move {
            let _ = axum::serve(listener, router).await;
        }));
        Ok(Self {
            runtime: Some(runtime),
            stopped,
            registration,
        })
    }
}

impl Drop for External {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
        self.registration.disconnect();
    }
}

struct Registration {
    path: PathBuf,
    endpoint: String,
    bearer: String,
}

impl Registration {
    fn connect(path: &Path, endpoint: &str) -> Result<Self, &'static str> {
        let initial = read_config(path)?;
        let mut config = initial
            .parse::<DocumentMut>()
            .map_err(|_| "config_invalid")?;
        let servers = config
            .entry("mcp_servers")
            .or_insert_with(|| Item::Table(Table::new()))
            .as_table_like_mut()
            .ok_or("config_invalid")?;
        let bearer = if let Some(existing) = servers.get(SERVER) {
            owned_bearer(existing, endpoint)
                .ok_or("echo_registration_conflict")?
                .to_owned()
        } else {
            let bearer = format!(
                "Bearer {}{}",
                Uuid::new_v4().simple(),
                Uuid::new_v4().simple()
            );
            let mut headers = InlineTable::new();
            headers.insert("Authorization", TomlValue::from(bearer.clone()));
            let mut server = Table::new();
            server.insert("url", value(endpoint));
            server.insert("http_headers", Item::Value(TomlValue::InlineTable(headers)));
            server.insert("tool_timeout_sec", value(80));
            servers.insert(SERVER, Item::Table(server));
            write_config(path, &initial, &config.to_string())?;
            bearer
        };
        Ok(Self {
            path: path.to_owned(),
            endpoint: endpoint.to_owned(),
            bearer,
        })
    }

    fn disconnect(&self) {
        let Ok(initial) = read_config(&self.path) else {
            return;
        };
        let Ok(mut config) = initial.parse::<DocumentMut>() else {
            return;
        };
        let Some(servers) = config
            .get_mut("mcp_servers")
            .and_then(Item::as_table_like_mut)
        else {
            return;
        };
        if servers
            .get(SERVER)
            .and_then(|entry| owned_bearer(entry, &self.endpoint))
            != Some(&self.bearer)
        {
            return;
        }
        servers.remove(SERVER);
        let _ = write_config(&self.path, &initial, &config.to_string());
    }
}

fn owned_bearer<'a>(entry: &'a Item, endpoint: &str) -> Option<&'a str> {
    let table = entry.as_table_like()?;
    if table.len() != 3
        || entry.get("url")?.as_str()? != endpoint
        || entry.get("tool_timeout_sec")?.as_integer()? != 80
    {
        return None;
    }
    let headers = entry.get("http_headers")?.as_table_like()?;
    if headers.len() != 1 {
        return None;
    }
    let header = headers.get("Authorization")?.as_str()?;
    let token = header.strip_prefix("Bearer ")?;
    (token.len() == 64 && token.bytes().all(|byte| byte.is_ascii_hexdigit())).then_some(header)
}

fn read_config(path: &Path) -> Result<String, &'static str> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() && meta.len() <= 2 * 1024 * 1024 => {
            fs::read_to_string(path).map_err(|_| "config_unavailable")
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        _ => Err("config_unavailable"),
    }
}

fn write_config(path: &Path, initial: &str, next: &str) -> Result<(), &'static str> {
    let parent = path.parent().ok_or("config_unavailable")?;
    fs::create_dir_all(parent).map_err(|_| "config_unavailable")?;
    let mut file = tempfile::NamedTempFile::new_in(parent).map_err(|_| "config_unavailable")?;
    file.write_all(next.as_bytes())
        .and_then(|()| file.as_file().sync_all())
        .map_err(|_| "config_unavailable")?;
    if read_config(path)? != initial {
        return Err("config_changed");
    }
    file.persist(path).map_err(|_| "config_unavailable")?;
    Ok(())
}

#[cfg(test)]
mod tests;
