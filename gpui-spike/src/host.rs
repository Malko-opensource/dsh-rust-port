//! The toolkit-free half of the spike, over `desktop-core` (gpui-migration.md
//! step 1): the same Backend controller, Host mount and owner Session
//! commands the Tauri shell runs, adapted to the calls the GPUI shell makes.
//!
//! Nothing here names a GPUI type. The Backend mounts the desktop profile on
//! its `dsh-host` thread (desktop_core::host_thread) exactly as `desktop/`
//! does; its controller and detached request work run on a small tokio
//! runtime this host owns (the Tauri shell lends Tauri's).
//!
//! Thread policy (integrator/briefs/thread-policy.md): Host state lives on
//! the `dsh-host` thread only. Every method admits one request
//! ([`Backend::acquire`]) and awaits a future that resolves on whatever
//! executor polls it (GPUI's foreground executor in the app). Live frames
//! leave the host thread through an unbounded channel whose receiver is
//! runtime-agnostic, so GPUI never polls tokio and tokio never touches GPUI.
use desktop_core::backend::{Backend, BackendShell, HostUse, Paths};
use desktop_core::native_session;
use ported_runtime::{
    desktop_backend::BackendState,
    desktop_sessions::default_selection,
    plugin_host::BoxFuture,
    plugin_host::registries::llm::{Adapter, BoxStream, ChunkStream, GenerateOptions, Llm, ModelInfo},
    plugins::session_host::request::FollowRequest,
};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
};
use tokio::sync::mpsc;

/// One live frame of `session/follow` (the Host stream's JSON text), or the
/// stream's failure.
pub type Frame = Result<String, String>;

/// What the mount reports back to the shell (plain data, `Send`).
#[derive(Debug, Clone)]
pub struct MountFacts {
    pub home: PathBuf,
    /// Root rows that failed to start, or why the root did not mount (empty
    /// when the root is complete).
    pub root_errors: Vec<String>,
    /// The default model selection the desktop profile resolves.
    pub default_model: Option<String>,
}

/// The spike's [`BackendShell`]: no renderer requests to reset; a Host
/// failure is printed (the shell shows the mount error it returns).
struct SpikeShell;

impl BackendShell for SpikeShell {
    fn backend_state(&self, state: BackendState) {
        if let BackendState::Error { message, .. } = state {
            eprintln!("Desktop Host failed: {}", String::from_utf16_lossy(&message.0));
        }
    }
    fn reset_requests(&self) {}
}

/// The shell's handle on the desktop Backend (`Send + Sync`).
pub struct SpikeHost {
    /// Runs the Backend controller and detached request work (uploads,
    /// cancellation clean-up, blocking jobs). Stopped after the Backend closed.
    runtime: Mutex<Option<tokio::runtime::Runtime>>,
    backend: OnceLock<Backend>,
}

impl SpikeHost {
    /// Start the shell's tokio runtime. The Backend (and its `dsh-host`
    /// thread) starts with [`SpikeHost::mount`].
    pub fn start() -> std::io::Result<Arc<Self>> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("dsh-shell-rt")
            .enable_all()
            .build()?;
        Ok(Arc::new(Self { runtime: Mutex::new(Some(runtime)), backend: OnceLock::new() }))
    }

    /// Mount the desktop profile under `home` through the Backend, as the
    /// Tauri shell does at startup, then fire the root's `appReady` (the
    /// shell's window is up). With `loopback`, a scripted model shadows the
    /// desktop route (`deepseek-official`), so no request leaves the process.
    /// The Host's plugins resolve `$DSH_HOME` from the process environment,
    /// as in the Tauri shell: the binary sets it from `--home`.
    pub async fn mount(&self, home: PathBuf, loopback: bool) -> Result<MountFacts, String> {
        let runtime = self.runtime.lock().unwrap().as_ref().ok_or("the shell has shut down")?.handle().clone();
        let paths = Paths {
            data: home.join("shell-data"),
            user_home: home.clone(),
            resources: home.join("resources"),
            home: home.clone(),
            migrate_legacy: false,
        };
        for path in [&paths.home, &paths.data, &paths.resources] {
            std::fs::create_dir_all(path).map_err(|error| error.to_string())?;
        }
        if self.backend.set(Backend::new(Arc::new(SpikeShell), runtime, paths)).is_err() {
            return Err("the desktop Host is already mounted".into());
        }
        let backend = self.backend.get().expect("set above");
        backend.start().await.map_err(|failure| failure.message_string())?;
        let host = self.access()?;
        host.run(move |host| {
            let root_errors = match &*host.plugin_root {
                Ok(root) => {
                    // `appReady`: the window is published (the Tauri shell
                    // posts it on workspace selection); hmr waits for it.
                    root.ready();
                    if loopback {
                        // The registration is a root fiber effect: it lives
                        // as long as the root, the handle is not needed.
                        let _ = register_loopback(root)?;
                    }
                    root.report().errors.clone()
                }
                Err(error) => vec![error.clone()],
            };
            let default_model = host
                .deepseek_api_key
                .as_ref()
                .ok()
                .and_then(Option::as_deref)
                .and_then(default_selection)
                .map(|selection| selection.model);
            Ok(MountFacts { home, root_errors, default_model })
        })
        .await
        .map_err(|error| error.to_string())?
    }

    /// Admit one request against the mounted Host.
    fn access(&self) -> Result<HostUse, String> {
        self.backend
            .get()
            .and_then(Backend::acquire)
            .ok_or_else(|| "Desktop Host is unavailable".into())
    }

    /// A unary Session host method (`session/list`, `session/page`, ...):
    /// the `{ok: true, value}` packet, or the IPC failure text. The same
    /// JSON contract the Svelte app and webview islands use.
    pub async fn call(&self, endpoint: String, request: String) -> Result<String, String> {
        native_session::session_host_request(|| self.access(), endpoint, request, None).await
    }

    /// `session/create` (cwd under the home), as the Tauri command runs it.
    pub async fn create_session(&self, cwd: PathBuf) -> Result<String, String> {
        let host = self.access()?;
        let dir = cwd.clone();
        host.blocking(move || std::fs::create_dir_all(dir))
            .await
            .map_err(|error| error.to_string())?
            .map_err(|error| error.to_string())?;
        let packet = native_session::session_create(|| Ok(host), json!({ "cwd": cwd }).to_string())
            .await
            .map_err(|failure| plain(&failure))?;
        let packet: Value = serde_json::from_str(&packet).map_err(|error| error.to_string())?;
        packet["value"]["sessionId"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("session/create answered no sessionId: {packet}"))
    }

    /// `session/prompt` (mode queue), as the Tauri command runs it.
    pub async fn prompt(&self, session_id: String, request_id: String, text: String) -> Result<(), String> {
        let request = json!({
            "sessionId": session_id,
            "requestId": request_id,
            "mode": "queue",
            "content": [{ "type": "text", "text": text }],
        });
        native_session::session_prompt(|| self.access(), request.to_string())
            .await
            .map(drop)
            .map_err(|failure| plain(&failure))
    }

    /// Open `session/follow` (with the assistant stream) and pump its frames
    /// into the returned channel from a local task on the host thread. The
    /// pump ends when the receiver is dropped (next frame) or the Host closes
    /// the stream (teardown closes the Session signals first).
    pub async fn follow(&self, session_id: String) -> Result<mpsc::UnboundedReceiver<Frame>, String> {
        let host = self.access()?;
        host.spawn(move |host| async move {
            let session_host = host.session_host.as_ref().ok_or("the profile mounts no Session controller")?;
            let request: FollowRequest = serde_json::from_value(json!({
                "address": { "kind": "session", "sessionId": session_id },
                "assistantStream": true,
            }))
            .map_err(|e| e.to_string())?;
            let mut follower = session_host.follow(&request).map_err(|error| error.into_ipc())?;
            let (sender, receiver) = mpsc::unbounded_channel();
            // Ends when the shell drops the receiver (even while parked on
            // the next frame) or the Host closes the stream; dropping the
            // follower closes its subscription. It holds no admission.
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
        .map_err(|error| error.to_string())?
    }

    /// Close the Backend (teardown in the desktop's order on the host
    /// thread, then the thread exits), then stop the shell's runtime.
    pub async fn shutdown(&self) {
        if let Some(backend) = self.backend.get() {
            if let Err(failure) = backend.close().await {
                eprintln!("Desktop Host cleanup failed: {}", failure.message_string());
            }
        }
        if let Some(runtime) = self.runtime.lock().unwrap().take() {
            runtime.shutdown_background();
        }
    }
}

/// `code: message` of a Remote failure packet (`{code, message, details}`),
/// or the text as it is.
fn plain(failure: &str) -> String {
    match serde_json::from_str::<Value>(failure) {
        Ok(value) if value["code"].is_string() => {
            format!("{}: {}", value["code"].as_str().unwrap_or(""), value["message"].as_str().unwrap_or(""))
        }
        _ => failure.to_owned(),
    }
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

fn register_loopback(root: &ported_runtime::desktop_root::DesktopRoot) -> Result<ported_runtime::plugin_host::Effect, String> {
    let llm = root.context().get::<Llm>("llm").ok_or("the root has no llm registry")?;
    llm.register_adapter(root.context(), vec!["deepseek-official".into()], Arc::new(Loopback))
}
