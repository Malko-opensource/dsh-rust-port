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
    collections::HashMap,
    future::Future,
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock, atomic::{AtomicU64, Ordering}},
};
use tokio::sync::{mpsc, oneshot};
use ported_runtime::plugins::permissions::{ApprovalOutcome, ApprovalRequest, ApprovalRequestEvent};
use crate::model::approval::{Answer, Request as ApprovalAsk};

pub use crate::model::quit::CloseOutcome;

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
    approvals: Arc<ApprovalDesk>,
}

/// A window's subscription to approval requests ([`ShellHost::approvals`]).
pub struct ApprovalListener {
    /// Pass with every answer: a later listener supersedes this one.
    pub generation: u64,
    pub events: mpsc::UnboundedReceiver<ApprovalEvent>,
}

/// What the approval answerer tells the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalEvent {
    /// A request waits for the card's answer.
    Asked(ApprovalAsk),
    /// The Host withdrew it (its turn was cancelled): no answer is taken.
    Withdrawn(u64),
}

/// The shell's `approval/request` answerer (the original client's
/// `ctx.remote.$on('approval/request', …)` in ui-approval): requests go to
/// the window that listens; without one they delegate to `next()`, as a
/// request without a Session scope does in the original.
#[derive(Default)]
struct ApprovalDesk {
    window: Mutex<Option<mpsc::UnboundedSender<ApprovalEvent>>>,
    /// The listening window's generation: a superseded window's answers are refused.
    generation: AtomicU64,
    /// Waiting requests: what the window was told and the answer's sender.
    replies: Mutex<HashMap<u64, (ApprovalAsk, oneshot::Sender<Answer>)>>,
    next: AtomicU64,
}

impl ApprovalDesk {
    /// Hand a request to the window: its key and the answer's receiver, or
    /// `None` when no window listens.
    fn ask(&self, request: &ApprovalRequest) -> Option<(u64, oneshot::Receiver<Answer>)> {
        let window = self.window.lock().unwrap();
        let window = window.as_ref()?;
        let key = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        let (reply, answer) = oneshot::channel();
        let asked = ApprovalAsk {
            key,
            session_id: request.agent.id().to_string(),
            tool_name: request.tool_name.clone(),
            call_id: request.call_id.clone(),
            reason: request.reason.clone(),
            display_reason: request.display_reason.clone(),
        };
        self.replies.lock().unwrap().insert(key, (asked.clone(), reply));
        if window.send(ApprovalEvent::Asked(asked)).is_err() {
            self.replies.lock().unwrap().remove(&key);
            return None;
        }
        Some((key, answer))
    }

    /// The listening window's sender, if one still listens.
    fn listening(&self) -> Option<mpsc::UnboundedSender<ApprovalEvent>> {
        let mut window = self.window.lock().unwrap();
        if window.as_ref().is_some_and(|sender| sender.is_closed()) {
            *window = None;
        }
        window.clone()
    }

    /// Drop a request nobody can answer any more.
    fn forget(&self, key: u64) {
        self.replies.lock().unwrap().remove(&key);
    }

    fn withdraw(&self, key: u64) {
        self.replies.lock().unwrap().remove(&key);
        if let Some(window) = self.window.lock().unwrap().as_ref() {
            let _ = window.send(ApprovalEvent::Withdrawn(key));
        }
    }

    /// The listener the root composes.
    fn listener(self: &Arc<Self>) -> Arc<<ApprovalRequestEvent as ported_runtime::plugin_host::Event>::Listener> {
        let desk = self.clone();
        Arc::new(move |request: Arc<ApprovalRequest>, next: ported_runtime::plugins::permissions::user_approval::ApprovalNext| {
            let desk = desk.clone();
            Box::pin(async move {
                let Some((key, mut answer)) = desk.ask(&request) else { return next().await };
                let signal = request.signal.clone();
                let aborted = async move {
                    match signal {
                        Some(mut signal) => ported_runtime::plugin_host::registries::aborted(&mut signal).await,
                        None => std::future::pending().await,
                    }
                };
                tokio::pin!(aborted);
                // Wait for the answer while a window listens; a window that
                // closes hands the request to its replacement (which was
                // shown it again), or, with none, the request delegates.
                let answered = loop {
                    let Some(window) = desk.listening() else {
                        desk.forget(key);
                        return next().await;
                    };
                    tokio::select! {
                        biased;
                        () = &mut aborted => {
                            desk.withdraw(key);
                            return Ok(ApprovalOutcome::Cancelled);
                        }
                        answered = &mut answer => break answered,
                        () = window.closed() => continue,
                    }
                };
                match answered {
                    Ok(Answer::AllowedOnce) => Ok(ApprovalOutcome::AllowedOnce),
                    Ok(Answer::Rejected) => Ok(ApprovalOutcome::Rejected),
                    // The window went away unanswered: delegate (the
                    // original's interaction-domain unload).
                    Err(_) => next().await,
                }
            })
        })
    }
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
            approvals: Arc::default(),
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
    async fn mount_on_host(&self, home: PathBuf, options: MountOptions) -> Result<MountFacts, String> {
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
        let approvals = self.approvals.listener();
        host.run(move |host| {
            let root_errors = match &*host.plugin_root {
                Ok(root) => {
                    // The shell answers approvals (a root fiber effect).
                    let _ = root.context().on::<ApprovalRequestEvent>(approvals)?;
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
    async fn call_on_host(&self, endpoint: String, request: String) -> Result<String, String> {
        native_session::session_host_request(|| self.access(), endpoint, request, None).await
    }

    /// `session/create` in a Workspace (or a bare `cwd`); the new Session id.
    async fn create_session_on_host(&self, workspace_id: Option<String>, cwd: Option<PathBuf>) -> Result<String, String> {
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
    async fn prompt_on_host(&self, session_id: String, request_id: String, text: String) -> Result<(), String> {
        let request = json!({
            "sessionId": session_id,
            "requestId": request_id,
            "mode": "queue",
            "content": [{ "type": "text", "text": text }],
        });
        native_session::session_prompt(|| self.access(), request.to_string()).await.map(drop).map_err(|failure| plain(&failure))
    }

    /// `session/cancel`: stop the Session's running turn.
    async fn cancel_on_host(&self, session_id: String) -> Result<(), String> {
        let request = json!({ "sessionId": session_id }).to_string();
        native_session::session_cancel(|| self.access(), request).await.map(drop).map_err(|failure| plain(&failure))
    }

    /// `session/modelCatalog`: the owner's default model and choices (the
    /// read-only model seat).
    async fn model_catalog_on_host(&self) -> Result<Value, String> {
        let packet = native_session::session_model_catalog(|| self.access()).await.map_err(|failure| plain(&failure))?;
        let packet: Value = serde_json::from_str(&packet).map_err(|error| error.to_string())?;
        Ok(packet["value"].clone())
    }

    /// The Host's Remote events (`$events`: `api-session/added|removed|
    /// status|activity|error`), pumped from a local task on the host thread.
    /// Ends when the receiver is dropped or the Host closes its streams.
    async fn events_on_host(&self) -> Result<mpsc::UnboundedReceiver<Frame>, String> {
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
    async fn control_on_host(&self) -> Result<mpsc::UnboundedReceiver<Frame>, String> {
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
    async fn follow_on_host(&self, session_id: String) -> Result<mpsc::UnboundedReceiver<Frame>, String> {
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
    async fn workspaces_on_host(&self) -> Result<mpsc::UnboundedReceiver<Frame>, String> {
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
    async fn create_workspace_on_host(&self, path: PathBuf) -> Result<String, String> {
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

    /// The welcome facts (`desktop_welcome::WelcomeState`: signed in, API
    /// key stored, locale preference). An unmounted welcome service is an error.
    async fn welcome_on_host(&self) -> Result<ported_runtime::desktop_welcome::WelcomeState, String> {
        let host = self.access()?;
        let service = host.welcome.clone()?;
        host.blocking(move || service.read()).await.map_err(|error| error.to_string())?
    }

    /// Store the official provider's API key (`saveApiKey`): whether the write completed.
    async fn save_api_key_on_host(&self, value: String) -> Result<bool, String> {
        let host = self.access()?;
        let Ok(service) = host.welcome.clone() else { return Ok(false) };
        host.blocking(move || service.save(&value)).await.map_err(|error| error.to_string())
    }

    /// The safe account projection (`AccountView`) the welcome window shows.
    async fn account_view_on_host(&self) -> Result<Value, String> {
        let host = self.access()?;
        let service = host.welcome.clone()?;
        host.blocking(move || service.account_view()).await.map_err(|error| error.to_string())?
    }

    /// Run a request on the shell's tokio runtime and return a future for its
    /// answer (any executor may await it). The request, and the Host
    /// admission it holds, live in that runtime task: a UI task dropped or
    /// parked while the app quits never keeps an admission the Backend's
    /// teardown waits for.
    fn on_runtime<T, F, Fut>(self: &Arc<Self>, work: F) -> impl Future<Output = Result<T, String>> + 'static
    where
        F: FnOnce(Arc<Self>) -> Fut + Send + 'static,
        Fut: Future<Output = Result<T, String>> + Send + 'static,
        T: Send + 'static,
    {
        let handle = self.runtime.lock().unwrap().as_ref().map(|runtime| runtime.handle().clone());
        let host = self.clone();
        let task = handle.map(|handle| handle.spawn(async move { work(host).await }));
        async move {
            match task {
                Some(task) => task.await.map_err(|error| format!("the request stopped: {error}"))?,
                None => Err("the shell has shut down".into()),
            }
        }
    }

    /// See `mount_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn mount(self: &Arc<Self>, home: PathBuf, options: MountOptions) -> impl Future<Output = Result<MountFacts, String>> + 'static {
        self.on_runtime(move |host| async move { host.mount_on_host(home, options).await })
    }

    /// See `call_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn call(self: &Arc<Self>, endpoint: String, request: String) -> impl Future<Output = Result<String, String>> + 'static {
        self.on_runtime(move |host| async move { host.call_on_host(endpoint, request).await })
    }

    /// See `create_session_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn create_session(self: &Arc<Self>, workspace_id: Option<String>, cwd: Option<PathBuf>) -> impl Future<Output = Result<String, String>> + 'static {
        self.on_runtime(move |host| async move { host.create_session_on_host(workspace_id, cwd).await })
    }

    /// See `prompt_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn prompt(self: &Arc<Self>, session_id: String, request_id: String, text: String) -> impl Future<Output = Result<(), String>> + 'static {
        self.on_runtime(move |host| async move { host.prompt_on_host(session_id, request_id, text).await })
    }

    /// See `cancel_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn cancel(self: &Arc<Self>, session_id: String) -> impl Future<Output = Result<(), String>> + 'static {
        self.on_runtime(move |host| async move { host.cancel_on_host(session_id).await })
    }

    /// See `model_catalog_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn model_catalog(self: &Arc<Self>) -> impl Future<Output = Result<Value, String>> + 'static {
        self.on_runtime(move |host| async move { host.model_catalog_on_host().await })
    }

    /// Listen for approval requests (one listener: a later call replaces the
    /// earlier one, whose pending requests delegate when it is dropped).
    pub fn approvals(&self) -> ApprovalListener {
        let (sender, receiver) = mpsc::unbounded_channel();
        let mut window = self.approvals.window.lock().unwrap();
        let generation = self.approvals.generation.fetch_add(1, Ordering::Relaxed) + 1;
        // Requests still waiting (a recreated window) are shown again, oldest first.
        let mut waiting: Vec<ApprovalAsk> = self.approvals.replies.lock().unwrap().values().map(|(asked, _)| asked.clone()).collect();
        waiting.sort_by_key(|asked| asked.key);
        for asked in waiting {
            let _ = sender.send(ApprovalEvent::Asked(asked));
        }
        *window = Some(sender);
        ApprovalListener { generation, events: receiver }
    }

    /// Answer a pending request. `Err` when it is no longer waiting
    /// (withdrawn, or answered already).
    pub fn answer_approval(&self, generation: u64, key: u64, answer: Answer) -> Result<(), String> {
        // Checked under the window lock, so a replacement cannot slip in between.
        let _window = self.approvals.window.lock().unwrap();
        if self.approvals.generation.load(Ordering::Relaxed) != generation {
            return Err("this window no longer answers approvals".into());
        }
        let (_, reply) = self.approvals.replies.lock().unwrap().remove(&key).ok_or("the approval request is no longer waiting")?;
        reply.send(answer).map_err(|_| "the approval request is no longer waiting".to_string())
    }

    /// See `events_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn events(self: &Arc<Self>) -> impl Future<Output = Result<mpsc::UnboundedReceiver<Frame>, String>> + 'static {
        self.on_runtime(move |host| async move { host.events_on_host().await })
    }

    /// See `control_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn control(self: &Arc<Self>) -> impl Future<Output = Result<mpsc::UnboundedReceiver<Frame>, String>> + 'static {
        self.on_runtime(move |host| async move { host.control_on_host().await })
    }

    /// See `follow_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn follow(self: &Arc<Self>, session_id: String) -> impl Future<Output = Result<mpsc::UnboundedReceiver<Frame>, String>> + 'static {
        self.on_runtime(move |host| async move { host.follow_on_host(session_id).await })
    }

    /// See `workspaces_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn workspaces(self: &Arc<Self>) -> impl Future<Output = Result<mpsc::UnboundedReceiver<Frame>, String>> + 'static {
        self.on_runtime(move |host| async move { host.workspaces_on_host().await })
    }

    /// See `create_workspace_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn create_workspace(self: &Arc<Self>, path: PathBuf) -> impl Future<Output = Result<String, String>> + 'static {
        self.on_runtime(move |host| async move { host.create_workspace_on_host(path).await })
    }

    /// See `welcome_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn welcome(self: &Arc<Self>) -> impl Future<Output = Result<ported_runtime::desktop_welcome::WelcomeState, String>> + 'static {
        self.on_runtime(move |host| async move { host.welcome_on_host().await })
    }

    /// See `save_api_key_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn save_api_key(self: &Arc<Self>, value: String) -> impl Future<Output = Result<bool, String>> + 'static {
        self.on_runtime(move |host| async move { host.save_api_key_on_host(value).await })
    }

    /// See `account_view_on_host`; runs on the shell's runtime (see [`ShellHost::on_runtime`]).
    pub fn account_view(self: &Arc<Self>) -> impl Future<Output = Result<Value, String>> + 'static {
        self.on_runtime(move |host| async move { host.account_view_on_host().await })
    }

    /// Any future on the shell's runtime (update checks: reqwest needs
    /// tokio). It holds no Host admission.
    pub fn background<T, Fut>(self: &Arc<Self>, work: Fut) -> impl Future<Output = Result<T, String>> + 'static
    where
        Fut: Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        self.on_runtime(move |_| async move { Ok(work.await) })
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
    ///
    /// The answer is the Backend's close result. A failed close has still
    /// run the teardown (the Host is stopped as far as it could be).
    pub async fn shutdown(&self) -> Result<(), String> {
        let closed = match self.backend.get() {
            Some(backend) => backend.close().await.map_err(|failure| failure.message_string()),
            None => Ok(()),
        };
        if let Err(error) = &closed {
            eprintln!("Desktop Host cleanup failed: {error}");
        }
        if let Some(runtime) = self.runtime.lock().unwrap().take() {
            runtime.shutdown_background();
        }
        let _ = self.closed.set(());
        closed
    }

    /// [`ShellHost::shutdown`] on a thread of its own. The receiver (any
    /// executor) answers how the close ended (a dropped sender means it did
    /// not start).
    pub fn shutdown_in_background(self: &Arc<Self>) -> tokio::sync::oneshot::Receiver<CloseOutcome> {
        let (done, finished) = tokio::sync::oneshot::channel();
        let done = Arc::new(Mutex::new(Some(done)));
        let answer = done.clone();
        let host = self.clone();
        let spawned = std::thread::Builder::new().name("dsh-shell-quit".into()).spawn(move || {
            let result = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(runtime) => match runtime.block_on(host.shutdown()) {
                    Ok(()) => CloseOutcome::Closed,
                    Err(error) => CloseOutcome::Failed(error),
                },
                Err(error) => CloseOutcome::NotStarted(format!("Desktop Host cleanup could not start: {error}")),
            };
            if let Some(done) = answer.lock().unwrap().take() {
                let _ = done.send(result);
            }
        });
        if let Err(error) = spawned {
            if let Some(done) = done.lock().unwrap().take() {
                let _ = done.send(CloseOutcome::NotStarted(format!("Desktop Host cleanup could not start: {error}")));
            }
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
                let _ = runtime.block_on(host.shutdown());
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
