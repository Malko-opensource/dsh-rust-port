//! The shell's handle on the desktop Backend (toolkit-free, `Send + Sync`).
//!
//! The Backend (`desktop_core::backend`) mounts the desktop profile on its
//! `dsh-host` thread exactly as the Tauri shell does. Every method here admits
//! one request ([`Backend::acquire`]) and returns a future that resolves on
//! whatever executor polls it (GPUI's foreground executor in the app). Live
//! streams leave the host thread through unbounded channels whose receivers
//! are runtime-agnostic, so GPUI never polls tokio and tokio never touches
//! GPUI (integrator/briefs/thread-policy.md).
use desktop_core::backend::{Backend, BackendShell, HostUse, Paths};
use desktop_core::native_session;
use ported_runtime::{
    desktop_backend::BackendState,
    plugins::session_host::request::FollowRequest,
    workspace_protocol,
    workspaces::WorkspaceFile,
};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
};
use tokio::sync::mpsc;

/// One live frame (JSON text) of a Host stream, or the stream's failure.
pub type Frame = Result<String, String>;

/// What the mount reports back to the shell.
#[derive(Debug, Clone)]
pub struct MountFacts {
    pub home: PathBuf,
    /// Root rows that failed to start, or why the root did not mount.
    pub root_errors: Vec<String>,
}

/// How to mount.
#[derive(Debug, Clone, Default)]
pub struct MountOptions {
    /// Register the scripted loopback model over the desktop route
    /// (development and tests: no request leaves the process).
    pub loopback: bool,
}

/// The Backend's view of the shell: no renderer requests to reset; a Host
/// failure is reported to the window through [`ShellHost::failure`].
struct GpuiShell {
    failure: Arc<Mutex<Option<String>>>,
}

impl BackendShell for GpuiShell {
    fn backend_state(&self, state: BackendState) {
        if let BackendState::Error { message, .. } = state {
            let message = String::from_utf16_lossy(&message.0);
            eprintln!("Desktop Host failed: {message}");
            *self.failure.lock().unwrap() = Some(message);
        }
    }
    fn reset_requests(&self) {}
}

pub struct ShellHost {
    /// Runs the Backend controller and detached request work. Stopped after
    /// the Backend closed.
    runtime: Mutex<Option<tokio::runtime::Runtime>>,
    backend: OnceLock<Backend>,
    failure: Arc<Mutex<Option<String>>>,
    closed: OnceLock<()>,
}

impl ShellHost {
    /// Start the shell's tokio runtime. The Backend starts with [`ShellHost::mount`].
    pub fn start() -> std::io::Result<Arc<Self>> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("dsh-shell-rt")
            .enable_all()
            .build()?;
        Ok(Arc::new(Self {
            runtime: Mutex::new(Some(runtime)),
            backend: OnceLock::new(),
            failure: Arc::default(),
            closed: OnceLock::new(),
        }))
    }

    /// The last Host failure the Backend reported, if any.
    pub fn failure(&self) -> Option<String> {
        self.failure.lock().unwrap().clone()
    }

    /// Whether [`ShellHost::shutdown`] has finished.
    pub fn is_closed(&self) -> bool {
        self.closed.get().is_some()
    }

    /// The default profile paths under `home` (the GPUI shell keeps its own
    /// data beside the profile until the app identity is decided).
    pub fn paths(home: &std::path::Path) -> Paths {
        Paths {
            data: home.join("shell-data"),
            user_home: home.to_path_buf(),
            resources: home.join("resources"),
            home: home.to_path_buf(),
            migrate_legacy: false,
        }
    }

    /// Mount the desktop profile under `home` through the Backend, then fire
    /// the root's `appReady` (the window is up). The Host's plugins read
    /// `$DSH_HOME` from the process environment, as in the Tauri shell.
    pub async fn mount(&self, home: PathBuf, options: MountOptions) -> Result<MountFacts, String> {
        let runtime = self.runtime.lock().unwrap().as_ref().ok_or("the shell has shut down")?.handle().clone();
        let paths = Self::paths(&home);
        for path in [&paths.home, &paths.data, &paths.resources] {
            std::fs::create_dir_all(path).map_err(|error| error.to_string())?;
        }
        let shell = Arc::new(GpuiShell { failure: self.failure.clone() });
        if self.backend.set(Backend::new(shell, runtime, paths)).is_err() {
            return Err("the desktop Host is already mounted".into());
        }
        let backend = self.backend.get().expect("set above");
        backend.start().await.map_err(|failure| failure.message_string())?;
        let host = self.access()?;
        host.run(move |host| {
            let root_errors = match &*host.plugin_root {
                Ok(root) => {
                    root.ready();
                    if options.loopback {
                        // A root fiber effect: it lives as long as the root.
                        let _ = crate::loopback::register(root)?;
                    }
                    root.report().errors.clone()
                }
                Err(error) => vec![error.clone()],
            };
            Ok(MountFacts { home, root_errors })
        })
        .await
        .map_err(|error| error.to_string())?
    }

    fn access(&self) -> Result<HostUse, String> {
        self.backend.get().and_then(Backend::acquire).ok_or_else(|| "Desktop Host is unavailable".into())
    }

    /// A unary Session host method (`session/list`, ...): the `{ok, value}`
    /// packet, or the IPC failure text.
    pub async fn call(&self, endpoint: String, request: String) -> Result<String, String> {
        native_session::session_host_request(|| self.access(), endpoint, request, None).await
    }

    /// `session/create` in a Workspace (or a bare `cwd`); the new Session id.
    pub async fn create_session(&self, workspace_id: Option<String>, cwd: Option<PathBuf>) -> Result<String, String> {
        let mut request = serde_json::Map::new();
        if let Some(id) = workspace_id {
            request.insert("workspaceId".into(), json!(id));
        }
        if let Some(cwd) = cwd {
            let host = self.access()?;
            let dir = cwd.clone();
            host.blocking(move || std::fs::create_dir_all(dir))
                .await
                .map_err(|error| error.to_string())?
                .map_err(|error| error.to_string())?;
            request.insert("cwd".into(), json!(cwd));
        }
        let packet = native_session::session_create(|| self.access(), Value::Object(request).to_string())
            .await
            .map_err(|failure| plain(&failure))?;
        let packet: Value = serde_json::from_str(&packet).map_err(|error| error.to_string())?;
        packet["value"]["sessionId"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("session/create answered no sessionId: {packet}"))
    }

    /// `session/prompt` (mode queue).
    pub async fn prompt(&self, session_id: String, request_id: String, text: String) -> Result<(), String> {
        let request = json!({
            "sessionId": session_id,
            "requestId": request_id,
            "mode": "queue",
            "content": [{ "type": "text", "text": text }],
        });
        native_session::session_prompt(|| self.access(), request.to_string()).await.map(drop).map_err(|failure| plain(&failure))
    }

    /// The Host's Remote events (`$events`: `api-session/added|removed|
    /// status|activity|error`), pumped from a local task on the host thread.
    /// Ends when the receiver is dropped or the Host closes its streams.
    pub async fn events(&self) -> Result<mpsc::UnboundedReceiver<Frame>, String> {
        let host = self.access()?;
        host.spawn(move |host| async move {
            let streams = (*host.streams).clone();
            let id = streams.open(streams.generation(), "$events", r#"{"args":{}}"#, None)?;
            let (sender, receiver) = mpsc::unbounded_channel();
            tokio::task::spawn_local(async move {
                loop {
                    let frame = tokio::select! {
                        frame = streams.next(id) => frame,
                        () = sender.closed() => break,
                    };
                    match frame {
                        Ok(Some(frame)) => {
                            if sender.send(Ok(frame)).is_err() {
                                break;
                            }
                        }
                        Ok(None) => break,
                        Err(error) => {
                            let _ = sender.send(Err(error));
                            break;
                        }
                    }
                }
                let _ = streams.close(id);
            });
            Ok::<_, String>(receiver)
        })
        .await
        .map_err(|error| error.to_string())?
    }

    /// `session/control`: one baseline of every attached Session's
    /// projections, then per-event projection changes (titles, list metadata).
    pub async fn control(&self) -> Result<mpsc::UnboundedReceiver<Frame>, String> {
        let host = self.access()?;
        host.spawn(move |host| async move {
            let session_host = host.session_host.as_ref().ok_or("the profile mounts no Session controller")?;
            let control = session_host.control().map_err(|error| error.into_ipc())?;
            Ok(pump(Box::new(control)))
        })
        .await
        .map_err(|error| error.to_string())?
    }

    /// `session/follow` with the assistant stream (step 3's conversation; the
    /// tests use it to wait for a turn).
    pub async fn follow(&self, session_id: String) -> Result<mpsc::UnboundedReceiver<Frame>, String> {
        let host = self.access()?;
        host.spawn(move |host| async move {
            let session_host = host.session_host.as_ref().ok_or("the profile mounts no Session controller")?;
            let request: FollowRequest = serde_json::from_value(json!({
                "address": { "kind": "session", "sessionId": session_id },
                "assistantStream": true,
            }))
            .map_err(|e| e.to_string())?;
            let follower = session_host.follow(&request).map_err(|error| error.into_ipc())?;
            Ok(pump(Box::new(follower)))
        })
        .await
        .map_err(|error| error.to_string())?
    }

    /// The Workspace registry feed (`workspace/follow`): the baseline, then
    /// one frame per committed change. The feed calls back on the host thread
    /// when a registry commit lands; the subscription ends when the receiver
    /// is gone (next frame) or the Host drops its feed.
    pub async fn workspaces(&self) -> Result<mpsc::UnboundedReceiver<Frame>, String> {
        let host = self.access()?;
        host.run(move |host| {
            host.workspace_services.clone()?;
            let WorkspaceFile::Observed(feed) = host.workspace_file.clone()? else {
                return Err("Workspace feed unavailable".to_string());
            };
            let (sender, receiver) = mpsc::unbounded_channel();
            let first = {
                let sender = sender.clone();
                feed.follow(uuid::Uuid::new_v4(), feed.generation(), move |frame| sender.send(Ok(frame.to_owned())).is_ok())?
            };
            sender.send(Ok(first)).map_err(|_| "the shell stopped listening".to_string())?;
            Ok(receiver)
        })
        .await
        .map_err(|error| error.to_string())?
    }

    /// `workspace/create` for a picked directory: the Workspace id.
    pub async fn create_workspace(&self, path: PathBuf) -> Result<String, String> {
        let host = self.access()?;
        let request = json!({ "path": path }).to_string();
        let packet = host
            .run(move |host| -> Result<String, String> {
                host.workspace_services.clone()?;
                let file = host.workspace_file.clone()?;
                workspace_protocol::create(&file, &request).map_err(|failure| plain(&failure.into_ipc()))
            })
            .await
            .map_err(|error| error.to_string())??;
        let value: Value = serde_json::from_str(&packet).map_err(|error| error.to_string())?;
        // The protocol answers the bare value or an `{ok, value}` packet.
        let value = if value.get("ok").is_some() { value["value"].clone() } else { value };
        value["workspace"]["workspaceId"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("workspace/create answered no workspace: {value}"))
    }

    /// The quit roster check's dialog row (`desktop_core::quit`).
    pub async fn quit_row(&self) -> usize {
        let inspector = self.access().ok().map(HostUse::detach);
        desktop_core::quit::decision_row(desktop_core::quit::inspection(inspector).await)
    }

    /// Close the Backend (teardown on the host thread in the desktop's
    /// order, then the thread exits), then stop the shell's runtime. Blocks
    /// nothing; the caller must keep the UI thread running meanwhile (UI
    /// tasks parked on a request hold Host admissions the teardown drains).
    pub async fn shutdown(&self) {
        if let Some(backend) = self.backend.get() {
            if let Err(failure) = backend.close().await {
                eprintln!("Desktop Host cleanup failed: {}", failure.message_string());
            }
        }
        if let Some(runtime) = self.runtime.lock().unwrap().take() {
            runtime.shutdown_background();
        }
        let _ = self.closed.set(());
    }

    /// [`ShellHost::shutdown`] on a thread of its own; the returned receiver
    /// resolves when it finished (on any executor).
    pub fn shutdown_in_background(self: &Arc<Self>) -> tokio::sync::oneshot::Receiver<()> {
        let (done, finished) = tokio::sync::oneshot::channel();
        let host = self.clone();
        let spawned = std::thread::Builder::new().name("dsh-shell-quit".into()).spawn(move || {
            match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(runtime) => runtime.block_on(host.shutdown()),
                Err(error) => eprintln!("Desktop Host cleanup could not start: {error}"),
            }
            let _ = done.send(());
        });
        if let Err(error) = spawned {
            eprintln!("Desktop Host cleanup could not start: {error}");
        }
        finished
    }
}

impl ShellHost {
    /// Close the Backend on a thread of its own and wait for it on this one,
    /// at most `wait`. For the system-initiated quit only, where GPUI no
    /// longer runs its tasks: UI tasks parked on a request keep their Host
    /// admissions, so the teardown may not finish in time (`false`).
    pub fn shutdown_blocking(self: &Arc<Self>, wait: std::time::Duration) -> bool {
        let (done, finished) = std::sync::mpsc::channel();
        let host = self.clone();
        let spawned = std::thread::Builder::new().name("dsh-shell-quit".into()).spawn(move || {
            if let Ok(runtime) = tokio::runtime::Builder::new_current_thread().enable_all().build() {
                runtime.block_on(host.shutdown());
            }
            let _ = done.send(());
        });
        spawned.is_ok() && finished.recv_timeout(wait).is_ok()
    }
}

/// Pump a host-thread frame source into a channel from a local task. Ends
/// when the receiver is dropped (even while parked on the next frame) or the
/// source ends; it holds no admission.
fn pump(mut source: Box<dyn ported_runtime::host_stream::FrameSource>) -> mpsc::UnboundedReceiver<Frame> {
    let (sender, receiver) = mpsc::unbounded_channel();
    tokio::task::spawn_local(async move {
        loop {
            let frame = tokio::select! {
                frame = source.next() => frame,
                () = sender.closed() => None,
            };
            let Some(frame) = frame else { break };
            if sender.send(frame).is_err() {
                break;
            }
        }
    });
    receiver
}

/// `code: message` of a Remote failure packet, or the text as it is.
pub fn plain(failure: &str) -> String {
    match serde_json::from_str::<Value>(failure) {
        Ok(value) if value["code"].is_string() => {
            format!("{}: {}", value["code"].as_str().unwrap_or(""), value["message"].as_str().unwrap_or(""))
        }
        _ => failure.to_owned(),
    }
}
