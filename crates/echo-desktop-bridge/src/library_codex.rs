//! Desktop bridge for scoped Codex conversations and the external MCP connection.
mod codex;
mod external;
mod tools;

use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

use serde_json::{Value, json};
use tools::{LibraryTools, Scope};

struct Native {
    work: Option<tokio::runtime::Runtime>,
    connection: Option<codex::Connection>,
    executable: Option<PathBuf>,
    thread: Option<String>,
}

impl Native {
    fn new() -> Result<Self, String> {
        Ok(Self {
            work: Some(
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|_| "codex_unavailable")?,
            ),
            connection: None,
            executable: None,
            thread: None,
        })
    }

    async fn execute(
        connection: &mut Option<codex::Connection>,
        thread: &mut Option<String>,
        executable: &Path,
        request: Request<'_>,
        tools: Arc<LibraryTools>,
        cancelled: Arc<AtomicBool>,
        progress: impl FnMut(&str, &str),
    ) -> Result<String, String> {
        if connection.is_none() {
            *connection = Some(codex::Connection::open(executable).await?);
        }
        let session = connection.as_mut().expect("connected Codex App Server");
        if request.input.is_empty() {
            return serde_json::to_string(&session.models().await?)
                .map_err(|_| "codex_protocol".into());
        }
        if thread.is_none() {
            *thread = Some(session.start_thread(request.model, request.effort).await?);
        }
        let thread = thread.as_deref().expect("started Codex conversation");
        session
            .turn(
                thread,
                request.model,
                request.effort,
                request.input,
                tools,
                cancelled,
                progress,
            )
            .await
    }

    fn clear(&mut self) {
        self.thread = None;
        self.connection = None;
    }
}

impl Drop for Native {
    fn drop(&mut self) {
        self.clear();
        if let Some(runtime) = self.work.take() {
            runtime.shutdown_background();
        }
    }
}

struct Request<'a> {
    model: &'a str,
    effort: &'a str,
    input: &'a str,
}

/// One desktop window's library scope, optional MCP listener, and Codex conversation.
#[allow(missing_debug_implementations)] // Never format the child process or MCP registration.
pub struct LibraryCodex {
    tools: Arc<LibraryTools>,
    native: Mutex<Option<Native>>,
    external: Mutex<Option<external::External>>,
    epoch: AtomicU64,
    active: Mutex<Option<Arc<AtomicBool>>>,
    progress: Mutex<Vec<Value>>,
}

#[must_use]
#[allow(clippy::unnecessary_box_returns)] // CXX owns this instance.
pub fn new_library_codex(catalog: &str) -> Box<LibraryCodex> {
    Box::new(LibraryCodex {
        tools: Arc::new(LibraryTools::new(catalog.to_owned())),
        native: Mutex::new(None),
        external: Mutex::new(None),
        epoch: AtomicU64::new(0),
        active: Mutex::new(None),
        progress: Mutex::new(Vec::new()),
    })
}

impl LibraryCodex {
    pub fn codex_scope(&self, ids: &[String], revision: i32, selected: &str, endpoint: &str) {
        let mut ids = ids.to_vec();
        ids.sort_unstable();
        ids.dedup();
        self.tools.publish(
            Scope {
                ids,
                revision,
                endpoint: endpoint.to_owned(),
            },
            selected,
        );
    }

    pub fn codex_selection(&self, selected: &str) {
        self.tools.select(selected);
    }

    #[must_use]
    pub fn codex_ticket(&self) -> u64 {
        self.epoch.load(Ordering::Acquire)
    }

    pub fn codex_cancel(&self) {
        self.epoch.fetch_add(1, Ordering::AcqRel);
        if let Some(active) = self.active.lock().expect("Codex request control").as_ref() {
            active.store(true, Ordering::Release);
        }
        if let Ok(mut state) = self.native.try_lock()
            && let Some(native) = state.as_mut()
        {
            native.clear();
        }
    }

    /// Discover a model catalog or send one turn through the already signed-in local App Server.
    /// An empty input requests the catalog.
    ///
    /// # Errors
    /// Returns a bounded application error code on launch, policy, model, or transport failure.
    pub fn codex_run(
        &self,
        ticket: u64,
        configured: &str,
        model: &str,
        effort: &str,
        input: &str,
    ) -> Result<String, String> {
        if input.chars().count() > 600
            || input.contains(|c: char| c.is_control() && c != '\n' && c != '\t')
        {
            return Err("codex_input_too_long".into());
        }
        let executable = codex::executable(configured)?;
        let mut slot = self.native.try_lock().map_err(|_| "codex_busy")?;
        if ticket != self.codex_ticket() {
            return Err("codex_stopped".into());
        }
        if slot.is_none() {
            *slot = Some(Native::new()?);
        }
        let native = slot.as_mut().expect("initialized Codex runtime");
        if native.executable.as_ref() != Some(&executable) {
            native.clear();
            native.executable = Some(executable.clone());
        }
        self.progress.lock().expect("Codex progress").clear();
        let cancelled = Arc::new(AtomicBool::new(false));
        *self.active.lock().expect("Codex request control") = Some(Arc::clone(&cancelled));
        let result = native
            .work
            .as_ref()
            .expect("active runtime")
            .block_on(async {
                let work = Native::execute(
                    &mut native.connection,
                    &mut native.thread,
                    &executable,
                    Request {
                        model,
                        effort,
                        input,
                    },
                    Arc::clone(&self.tools),
                    Arc::clone(&cancelled),
                    |tool, status| {
                        self.progress
                            .lock()
                            .expect("Codex progress")
                            .push(json!({"tool":tool,"status":status}))
                    },
                );
                let duration = if input.is_empty() { 35 } else { 150 };
                tokio::select! {
                    result = tokio::time::timeout(Duration::from_secs(duration), work) => {
                        result.unwrap_or_else(|_| Err("codex_timeout".into()))
                    }
                    () = self.wait_for_cancel(ticket) => Err("codex_stopped".into()),
                }
            });
        self.active.lock().expect("Codex request control").take();
        if result.is_err() {
            cancelled.store(true, Ordering::Release);
            native.clear();
        }
        result
    }

    async fn wait_for_cancel(&self, ticket: u64) {
        while self.codex_ticket() == ticket {
            tokio::time::sleep(Duration::from_millis(90)).await;
        }
    }

    #[must_use]
    pub fn codex_progress(&self) -> String {
        serde_json::to_string(&*self.progress.lock().expect("Codex progress"))
            .expect("serializable progress")
    }

    #[must_use]
    pub fn codex_view(&self) -> String {
        self.tools.projection(None)
    }

    /// Returns the projection only when its revision differs from the caller's copy.
    #[must_use]
    pub fn codex_view_since(&self, last_version: u64) -> String {
        self.tools.projection(Some(last_version))
    }

    #[must_use]
    pub fn codex_take_proposal(&self, id: &str, approve: bool) -> String {
        self.tools.take_proposal(id, approve)
    }

    pub fn codex_report(&self, id: &str, success: bool) {
        self.tools.report(id, success);
    }

    /// Register an opted-in window with a local Codex client configuration.
    ///
    /// # Errors
    /// Returns an application error code when the listener or registration cannot be created.
    pub fn codex_connect_external(&self, config: &str) -> Result<(), String> {
        let mut external = self.external.lock().expect("Echo MCP connection");
        if external.is_none() {
            *external = Some(external::External::start(
                Arc::clone(&self.tools),
                Path::new(config),
            )?);
        }
        Ok(())
    }

    pub fn codex_disconnect_external(&self) {
        self.external.lock().expect("Echo MCP connection").take();
    }
}
