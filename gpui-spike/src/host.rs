//! The toolkit-free half of the spike: the `dsh-host` runtime thread, the
//! desktop root mounted on it (the subset of `desktop/src/backend.rs::mount`
//! the conversation needs), and the calls a shell makes into it.
//!
//! Nothing here names a GPUI type. It is the shape `desktop-core` should
//! take (gpui-migration.md step 1): the Tauri shell and the GPUI shell both
//! hold a [`SpikeHost`] and call it from their own threads.
//!
//! Thread policy (integrator/briefs/thread-policy.md): Host state lives on
//! the `dsh-host` thread only. Every method here posts a job through the
//! runtime's [`Mailbox`] and returns a future that resolves on whatever
//! executor awaits it (GPUI's foreground executor in the app). Live frames
//! leave the host thread through an unbounded channel whose receiver is
//! runtime-agnostic, so GPUI never polls tokio and tokio never touches GPUI.
use ported_runtime::{
    attachment_store::LocalAttachments,
    deepseek_messages::DeepSeekApiKeyProvider,
    desktop_profile::DesktopProfile,
    desktop_root::{compose_rows, DesktopRoot, DesktopRootParts, RootProfile},
    desktop_sessions::{default_selection, DesktopSessions, SpineSessionAgents},
    live_agents::{OwnerPrompt, OwnerPromptPart},
    mailbox::{self, HostCx, Mailbox},
    plugin_host::registries::llm::{Adapter, BoxStream, ChunkStream, GenerateOptions, Llm, ModelInfo},
    plugin_host::{BoxFuture, Effect},
    plugins::session_host::{request::FollowRequest, SessionAgents, SessionHost},
    plugins::session_persistence_jsonl::SessionPersistence,
    session_events::SessionSignals,
    session_files::{SessionReader, SessionStore},
    session_inbox::InboxTarget,
    sqlite_sessions::LiveSqliteSessions,
    wire::WireText,
    workspaces::WorkspaceFile,
};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, Mutex},
};
use tokio::sync::mpsc;

/// One live frame of `session/follow` (the Host stream's JSON text), or the
/// stream's failure.
pub type Frame = Result<String, String>;

/// What the mount reports back to the shell (plain data, `Send`).
#[derive(Debug, Clone)]
pub struct MountFacts {
    pub home: PathBuf,
    /// Root rows that failed to start (empty when the root is complete).
    pub root_errors: Vec<String>,
    /// The default model selection the desktop profile resolves.
    pub default_model: Option<String>,
}

/// Host state, on the host thread only (`Rc`, never crosses).
struct Mounted {
    root: Arc<DesktopRoot>,
    /// `Err` when the root is partial: owner Sessions must not run on an
    /// incomplete composition (backend::mount_root keeps them off it too).
    sessions: Result<Arc<DesktopSessions>, String>,
    session_host: SessionHost,
    store: Arc<SessionStore>,
    workspace: WorkspaceFile,
    provider: Option<Arc<DeepSeekApiKeyProvider>>,
    attachments: Option<LocalAttachments>,
    /// The loopback model's registration (kept for the root's life).
    _model: Option<Effect>,
}

/// The sending side of the host thread (`Send + Sync`).
pub struct SpikeHost {
    mailbox: Mailbox,
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl SpikeHost {
    /// Start the `dsh-host` thread: a tokio current_thread runtime and a
    /// `LocalSet` running the mailbox loop (as desktop/src/host_thread.rs).
    pub fn start() -> std::io::Result<Arc<Self>> {
        let (mailbox, lane) = mailbox::mailbox("dsh-host");
        // thread-policy: allow(runtime, thread, block_on) the shell's one host thread (thread-policy.md).
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        let thread = std::thread::Builder::new().name("dsh-host".into()).spawn(move || {
            ported_runtime::host_thread::enter();
            let local = tokio::task::LocalSet::new();
            local.block_on(&runtime, lane.run(HostCx::new(None)));
            drop(local);
            drop(runtime);
        })?;
        Ok(Arc::new(Self { mailbox, thread: Mutex::new(Some(thread)) }))
    }

    /// Mount the desktop profile under `home` on the plugin root. With
    /// `loopback`, a scripted model shadows the desktop route
    /// (`deepseek-official`), so no request leaves the process.
    pub async fn mount(&self, home: PathBuf, loopback: bool) -> Result<MountFacts, String> {
        let mailbox = self.mailbox.clone();
        self.mailbox
            .request(move |cx: &HostCx| {
                let mounted = mount(&home, mailbox, loopback)?;
                let facts = MountFacts {
                    home: home.clone(),
                    root_errors: mounted.root.report().errors.clone(),
                    default_model: mounted.provider.as_deref().and_then(default_selection).map(|s| s.model),
                };
                cx.insert(Rc::new(mounted));
                Ok(facts)
            })
            .await
            .map_err(|error| error.to_string())?
    }

    /// Run `job` with the mounted Host on the host thread.
    async fn with<T, F, Fut>(&self, job: F) -> Result<T, String>
    where
        T: Send + 'static,
        F: FnOnce(Rc<Mounted>) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<T, String>> + 'static,
    {
        self.mailbox
            .request_async(move |cx: &HostCx| {
                let mounted = cx.get::<Rc<Mounted>>();
                async move { job(mounted.ok_or("Desktop Host is not mounted")?).await }
            })
            .await
            .map_err(|error| error.to_string())?
    }

    /// A unary Session host method (`session/list`, `session/page`, ...):
    /// the `{ok: true, value}` packet, or the IPC failure text. The same
    /// JSON contract the Svelte app and webview islands use.
    pub async fn call(&self, endpoint: String, request: String) -> Result<String, String> {
        self.with(move |host| async move { host.session_host.call(&endpoint, &request).await }).await
    }

    /// `session/create` through `desktop_sessions` (cwd under the home).
    pub async fn create_session(&self, cwd: PathBuf) -> Result<String, String> {
        self.with(move |host| async move {
            std::fs::create_dir_all(&cwd).map_err(|error| error.to_string())?;
            let request = serde_json::from_str(&json!({ "cwd": cwd }).to_string()).map_err(|e| e.to_string())?;
            let default = host.provider.as_deref().and_then(default_selection);
            let sessions = host.sessions.as_ref().map_err(Clone::clone)?;
            let created = sessions
                .create(Some(&host.workspace), request, default)
                .await
                .map_err(|error| format!("{}: {}", error.code, error.message))?;
            Ok(String::from_utf16_lossy(&created.f_sessionId.value().0))
        })
        .await
    }

    /// `session/prompt` (mode queue) through `desktop_sessions`.
    pub async fn prompt(&self, session_id: String, request_id: String, text: String) -> Result<(), String> {
        self.with(move |host| async move {
            let id = WireText::from(session_id.as_str());
            let (header, _) = host
                .store
                .workspace_file_session(&id, false)?
                .ok_or_else(|| format!("session/not-found: {session_id}"))?;
            let default = host.provider.as_deref().and_then(default_selection);
            let sessions = host.sessions.as_ref().map_err(Clone::clone)?;
            let agent = sessions.resolve(&header, default).await?;
            let content: Vec<OwnerPromptPart> = serde_json::from_str(&json!([{ "type": "text", "text": text }]).to_string())
                .map_err(|e| e.to_string())?;
            let request_id = WireText::from(request_id.as_str());
            let prompt = OwnerPrompt { request_id: &request_id, target: InboxTarget::NextTurn, content, client_time_zone: None };
            sessions
                .prompt(&agent, host.provider.as_deref(), &host.workspace, host.attachments.as_ref(), prompt)
                .await
                .map_err(|error| format!("{}: {}", error.code, error.message))
        })
        .await
    }

    /// Open `session/follow` (with the assistant stream) and pump its frames
    /// into the returned channel from a local task on the host thread. The
    /// pump ends when the receiver is dropped (next frame) or the Host closes.
    pub async fn follow(&self, session_id: String) -> Result<mpsc::UnboundedReceiver<Frame>, String> {
        self.with(move |host| async move {
            let request: FollowRequest = serde_json::from_value(json!({
                "address": { "kind": "session", "sessionId": session_id },
                "assistantStream": true,
            }))
            .map_err(|e| e.to_string())?;
            let mut follower = host.session_host.follow(&request).map_err(|error| error.into_ipc())?;
            let (sender, receiver) = mpsc::unbounded_channel();
            // Ends when the shell drops the receiver (even while parked on
            // the next frame) or the Host closes the stream; dropping the
            // follower closes its subscription.
            tokio::task::spawn_local(async move {
                loop {
                    let frame = tokio::select! {
                        frame = follower.next_frame() => frame,
                        () = sender.closed() => None,
                    };
                    let Some(frame) = frame else { break };
                    if sender.send(frame).is_err() {
                        break;
                    }
                }
            });
            Ok(receiver)
        })
        .await
    }

    /// Unload the root (host thread), then close the mailbox and join.
    pub async fn shutdown(&self) {
        let _ = self
            .mailbox
            .request_async(|cx: &HostCx| {
                let mounted = cx.get::<Rc<Mounted>>();
                async move {
                    if let Some(mounted) = mounted {
                        mounted.root.dispose().await;
                    }
                }
            })
            .await;
        self.mailbox.shutdown();
        self.mailbox.stopped().await;
        if let Some(thread) = self.thread.lock().unwrap().take() {
            let _ = thread.join();
        }
    }
}

/// The subset of `backend::mount` (desktop/src/backend.rs) the spike needs:
/// JSONL store + live writers with signals, the root over them, spine
/// Sessions, the Session host attached to the root. Host thread only.
fn mount(home: &Path, mailbox: Mailbox, loopback: bool) -> Result<Mounted, String> {
    ported_runtime::debug_assert_host_thread!();
    let profile = DesktopProfile::open(home)?;
    let store = profile.jsonl_session_store(home)?.ok_or("the desktop profile stores no JSONL Sessions")?;
    let signals = Arc::new(SessionSignals::default());
    let live = Arc::new(LiveSqliteSessions::new(store.clone()).with_signals(Some(signals.clone())));
    let persistence = Arc::new(SessionPersistence::new(store.clone(), live.clone()));
    let workspace = profile.workspace_file(home)?;
    let provider = profile.deepseek_api_key_provider(home, home, None)?.map(Arc::new);
    let attachments = profile.attachment_store(home, home).ok();
    let mut env = profile.launch_environment.process_env();
    env.insert("DSH_HOME".into(), home.to_string_lossy().into_owned());
    let root = Arc::new(DesktopRoot::mount(DesktopRootParts {
        home: home.to_path_buf(),
        profile: RootProfile::of(&profile, home)?,
        env,
        launch_environment: profile.launch_environment.snapshot.clone(),
        telemetry_disabled_env: None,
        mailbox,
        persistence: Some(persistence),
        compose: Some(compose_rows()),
    })?);
    // `appReady`: the shell fires it once its window is published; the spike
    // has no separate readiness step, and hmr hangs on unload without it.
    root.ready();
    let model = if loopback { Some(register_loopback(&root)?) } else { None };
    let errors = &root.report().errors;
    let sessions = if errors.is_empty() {
        DesktopSessions::new(root.context())
    } else {
        Err(format!("the desktop root is incomplete; owner Sessions do not run on it: {}", errors.join("; ")))
    };
    let spine = match &sessions {
        Ok(sessions) => {
            let spine = Arc::new(SpineSessionAgents {
                sessions: sessions.clone(),
                default: {
                    let provider = provider.clone();
                    Arc::new(move || provider.as_deref().and_then(default_selection))
                },
            });
            use ported_runtime::plugins::leaves2::tool_session_control::{SessionControllerService, CONTROLLER_SERVICE};
            root.context().provide(CONTROLLER_SERVICE, Arc::new(SessionControllerService(spine.clone())), None)?;
            Some(spine)
        }
        Err(error) => {
            eprintln!("{error}");
            None
        }
    };
    let mut session_host = SessionHost::new(store.clone() as Arc<dyn SessionReader>);
    session_host.live = Some(live);
    session_host.projections = profile.projection_registry().ok().flatten();
    session_host.signals = Some(signals);
    session_host.attachments = attachments.clone();
    if let Some(spine) = spine {
        session_host.agents = Some(spine as Arc<dyn SessionAgents>);
        root.attach_session_host(&mut session_host)?;
    }
    Ok(Mounted { root, sessions, session_host, store, workspace, provider, attachments, _model: model })
}

/// The loopback model: echoes the last user text back in a few deltas with
/// a short pause between them, so the transcript visibly streams.
struct Loopback;

impl Adapter for Loopback {
    fn model_info(&self, _: &str, _: &str) -> Result<ModelInfo, String> {
        Ok(ModelInfo::default())
    }
    fn list_models(&self, provider: &str) -> BoxFuture<'static, Result<Vec<Value>, String>> {
        let listed = json!({"id": "loopback", "name": "Loopback", "provider": provider});
        Box::pin(async move { Ok(vec![listed]) })
    }
    fn stream(&self, options: GenerateOptions) -> BoxStream {
        let said = last_user_text(&options.body).unwrap_or_default();
        let reply = format!("Echo: {said}");
        let mut chunks = vec![json!({"type": "block-start", "index": 0, "blockType": "text"})];
        let words: Vec<&str> = reply.split_inclusive(' ').collect();
        for word in &words {
            chunks.push(json!({"type": "text-delta", "index": 0, "text": word}));
        }
        chunks.push(json!({"type": "block-end", "index": 0, "block": {"type": "text", "text": reply}}));
        chunks.push(json!({"type": "finish", "reason": {"kind": "stop"}}));
        Box::new(Paced { rest: chunks.into() })
    }
}

struct Paced {
    rest: std::collections::VecDeque<Value>,
}

impl ChunkStream for Paced {
    fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
        Box::pin(async move {
            tokio::time::sleep(std::time::Duration::from_millis(40)).await;
            self.rest.pop_front()
        })
    }
}

/// The text of the last owner message in the request body (runtime-context
/// reminders are user-role messages too; they start with `<system-reminder>`).
fn last_user_text(body: &Value) -> Option<String> {
    let messages = body.get("messages")?.as_array()?;
    messages.iter().rev().filter(|message| message["role"] == "user").find_map(|message| {
        let text = match &message["content"] {
            Value::String(text) => text.clone(),
            Value::Array(parts) => {
                parts.iter().filter_map(|part| part.get("text").and_then(Value::as_str)).collect::<Vec<_>>().join("")
            }
            _ => return None,
        };
        (!text.starts_with("<system-reminder>")).then_some(text)
    })
}

fn register_loopback(root: &DesktopRoot) -> Result<Effect, String> {
    let llm = root.context().get::<Llm>("llm").ok_or("the root has no llm registry")?;
    llm.register_adapter(root.context(), vec!["deepseek-official".into()], Arc::new(Loopback))
}
