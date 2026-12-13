//! `@deepseek-ai/dsh-working-directory` (packages/session/working-directory):
//! the `workingDirectory` service, one owner for each Session's directory and
//! its model-visible changes.
//!
//! Design note (original 841f76d → Rust):
//! - The `workingDirectory` projection (`init: header.cwd ?? null`, last
//!   `workspace-root/change` wins) is the live log's own fold
//!   (`BufferedSessionEvents::working_directory`) over the header `cwd`.
//!   Stored `working-directory/change` events are ignored, as in the original.
//! - `ensure` / `set` run the `working-directory/access` waterfall around the
//!   validation and commit; operations on one Session are serialized in call
//!   order and the service's disposal aborts them.
//! - The original re-runs `ensure` from a `system-prompt/assemble` waterfall
//!   listener before each assembly. This host assembles synchronously, so the
//!   same `ensure` runs from the `agent/pre-step` waterfall, which precedes the
//!   step's assembly and fails the step when `ensure` rejects. The
//!   `working-directory:current` context then renders the committed directory.
//! - The service is published as the host's `WorkingDirectoryRead` trait
//!   object (`plugin_host::registries::working_directory`), so consumers
//!   (SDK server, permissions, fs, shell) never name this type.
use crate::plugin_host::fiber::{FiberState, Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepNext};
use crate::plugin_host::registries::system_prompt::{
    AssembleContext, PromptContext, SystemPrompt, Text,
};
use crate::plugin_host::registries::{self, AgentHandle, AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, Event, ServiceBridge};
use crate::plugins::agent_loop::Agents;
use crate::plugins::core::context_order;
use crate::plugins::fs::service::{FileType, FsService};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::watch;

pub const PACKAGE: &str = "@deepseek-ai/dsh-working-directory";

/// `WorkingDirectoryErrorCode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkingDirectoryErrorCode {
    Invalid,
    NotFound,
    Unavailable,
}

impl WorkingDirectoryErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Invalid => "WORKING_DIRECTORY_INVALID",
            Self::NotFound => "WORKING_DIRECTORY_NOT_FOUND",
            Self::Unavailable => "WORKING_DIRECTORY_UNAVAILABLE",
        }
    }
}

/// A rejection of `ensure` / `set`: a `WorkingDirectoryError` with its code,
/// or another failure (an abort reason, a filesystem error, an access
/// listener's rejection) with its error name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkingDirectoryFailure {
    /// `WorkingDirectoryError`, `AbortError`, `FsError`, or a listener's error name.
    pub name: String,
    pub code: Option<WorkingDirectoryErrorCode>,
    pub message: String,
}

impl WorkingDirectoryFailure {
    fn new(message: impl Into<String>, code: WorkingDirectoryErrorCode) -> Self {
        Self {
            name: "WorkingDirectoryError".into(),
            code: Some(code),
            message: message.into(),
        }
    }

    fn aborted() -> Self {
        Self {
            name: "AbortError".into(),
            code: None,
            message: "This operation was aborted".into(),
        }
    }

    fn other(name: &str, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            code: None,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for WorkingDirectoryFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// `JSON.stringify(text)` of a string.
fn quoted(text: &str) -> String {
    Value::String(text.to_owned()).to_string()
}

/// One access request of the `working-directory/access` waterfall.
pub struct AccessRequest {
    pub agent: AgentRef,
    /// The requested path; `None` validates the current directory (`ensure`).
    pub path: Option<String>,
    pub signal: Signal,
}

pub type AccessResult = Result<String, WorkingDirectoryFailure>;
pub type AccessNext = Box<dyn FnOnce() -> BoxFuture<'static, AccessResult> + Send>;

/// `working-directory/access` (waterfall): coordinate validation and
/// publication with a resource operation on the directory. A listener calls
/// `next()` to perform them; a rejection fails the access and leaves the
/// recorded directory unchanged.
pub struct WorkingDirectoryAccess;
impl Event for WorkingDirectoryAccess {
    const NAME: &'static str = "working-directory/access";
    type Listener =
        dyn Fn(Arc<AccessRequest>, AccessNext) -> BoxFuture<'static, AccessResult> + Send + Sync;
}

/// The `workingDirectory` service.
pub struct WorkingDirectoryService {
    ctx: Context,
    /// This service, for queued operations that outlive the caller's borrow.
    me: Weak<WorkingDirectoryService>,
    /// Absolute deployment fallback for Sessions with no recorded original directory.
    pub default_directory: String,
    /// Per-Session operation queues: each operation waits for the previous one.
    pending: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    /// The lifecycle signal: true once the service is disposed.
    lifecycle: watch::Sender<bool>,
}

impl WorkingDirectoryService {
    /// The recorded directory (`stateOf`): the last `workspace-root/change`,
    /// else the header's original project, else `None`.
    fn recorded(&self, agent: &dyn AgentHandle) -> Option<String> {
        let changed = self
            .ctx
            .get::<Agents>("agents")
            .and_then(|agents| agents.get(&agent.id()))
            .and_then(|live| live.session().working_directory().ok().flatten())
            .map(|cwd| String::from_utf16_lossy(&cwd.0));
        changed.or_else(|| agent.header()["cwd"].as_str().map(str::to_owned))
    }

    /// The committed directory without filesystem I/O: the directory of the
    /// last Host move, the original project before any, or the deployment
    /// default when none is recorded.
    pub fn get(&self, agent: &dyn AgentHandle) -> String {
        self.recorded(agent)
            .unwrap_or_else(|| self.default_directory.clone())
    }

    fn context_text(&self, agent: &dyn AgentHandle) -> String {
        format!("Current working directory: {}.", quoted(&self.get(agent)))
    }

    fn fs(&self) -> Result<Arc<FsService>, WorkingDirectoryFailure> {
        self.ctx
            .get::<FsService>("fs")
            .ok_or_else(|| WorkingDirectoryFailure::other("Error", "the fs service is unavailable"))
    }

    /// Validate the current directory and restore the original project when
    /// it disappeared. Recovery is committed before this resolves; a notice
    /// failure is warned without reverting it.
    pub async fn ensure(&self, agent: &AgentRef, signal: Option<Signal>) -> AccessResult {
        self.serialize(agent, signal, None).await
    }

    /// Move one Session's directory to `path` (absolute, or relative to its
    /// current directory). Existing processes keep their directories.
    pub async fn set(&self, agent: &AgentRef, path: &str, signal: Option<Signal>) -> AccessResult {
        self.serialize(agent, signal, Some(path.to_owned())).await
    }

    async fn serialize(
        &self,
        agent: &AgentRef,
        signal: Option<Signal>,
        path: Option<String>,
    ) -> AccessResult {
        let queue = self
            .pending
            .lock()
            .unwrap()
            .entry(agent.id())
            .or_default()
            .clone();
        let _turn = queue.lock().await;
        let lifecycle = self.lifecycle.subscribe();
        let control = Control { lifecycle, signal };
        control.throw_if_aborted()?;
        assert_active(agent)?;
        let request = Arc::new(AccessRequest {
            agent: agent.clone(),
            path: path.clone(),
            signal: control.merged(),
        });
        let this = self.me.upgrade();
        let inner_agent = agent.clone();
        let inner: AccessNext = Box::new(move || {
            Box::pin(async move {
                let this = this.ok_or_else(|| {
                    WorkingDirectoryFailure::new(
                        "working-directory service disposed",
                        WorkingDirectoryErrorCode::Unavailable,
                    )
                })?;
                match path {
                    None => this.ensure_now(&inner_agent, &control),
                    Some(path) => this.set_now(&inner_agent, &path, &control),
                }
            })
        });
        let mut next = inner;
        for listener in self
            .ctx
            .listeners::<WorkingDirectoryAccess>()
            .into_iter()
            .rev()
        {
            let request = request.clone();
            let rest = next;
            next = Box::new(move || listener(request, rest));
        }
        next().await
    }

    fn ensure_now(&self, agent: &AgentRef, control: &Control) -> AccessResult {
        let fs = self.fs()?;
        let current = self.get(agent.as_ref());
        let target = fs
            .resolve(&current, None, control.signal.as_ref())
            .map_err(|error| fs_failure(error, control))?;
        let info = fs
            .stat(&target, control.signal.as_ref())
            .map_err(|error| fs_failure(error, control))?;
        control.throw_if_aborted()?;
        assert_active(agent)?;
        if info.is_some_and(|info| info.file_type == FileType::Directory) {
            if self.recorded(agent.as_ref()).is_none() {
                agent
                    .append(
                        "workspace-root/change",
                        json!({"cwd": current}),
                        None,
                        false,
                    )
                    .map_err(|error| WorkingDirectoryFailure::other("Error", error))?;
            }
            return Ok(current);
        }
        let original = agent.header()["cwd"]
            .as_str()
            .map_or_else(|| self.default_directory.clone(), str::to_owned);
        let missing = WorkingDirectoryFailure::new(
            format!(
                "working-directory: directory does not exist: {}; the current working directory {} is also unavailable",
                quoted(&original),
                quoted(&current)
            ),
            WorkingDirectoryErrorCode::Unavailable,
        );
        let restored = self.directory(&original, &original, control, Some(missing))?;
        self.commit(agent, &restored, true, control)?;
        Ok(restored)
    }

    fn set_now(&self, agent: &AgentRef, path: &str, control: &Control) -> AccessResult {
        if path.is_empty() {
            return Err(WorkingDirectoryFailure::new(
                "working-directory: path must not be empty",
                WorkingDirectoryErrorCode::Invalid,
            ));
        }
        let directory = self.directory(path, &self.get(agent.as_ref()), control, None)?;
        self.commit(agent, &directory, false, control)?;
        Ok(directory)
    }

    fn directory(
        &self,
        path: &str,
        cwd: &str,
        control: &Control,
        missing: Option<WorkingDirectoryFailure>,
    ) -> AccessResult {
        let fs = self.fs()?;
        let target = fs
            .resolve(path, Some(cwd), control.signal.as_ref())
            .map_err(|error| fs_failure(error, control))?;
        let info = fs
            .stat(&target, control.signal.as_ref())
            .map_err(|error| fs_failure(error, control))?;
        control.throw_if_aborted()?;
        if !info.is_some_and(|info| info.file_type == FileType::Directory) {
            return Err(missing.unwrap_or_else(|| {
                WorkingDirectoryFailure::new(
                    format!(
                        "working-directory: directory does not exist: {}",
                        quoted(path)
                    ),
                    WorkingDirectoryErrorCode::NotFound,
                )
            }));
        }
        Ok(fs.process_path(&target))
    }

    fn commit(
        &self,
        agent: &AgentRef,
        directory: &str,
        recovered: bool,
        control: &Control,
    ) -> Result<(), WorkingDirectoryFailure> {
        control.throw_if_aborted()?;
        assert_active(agent)?;
        let previous = self.get(agent.as_ref());
        if previous == directory {
            return Ok(());
        }
        agent
            .append(
                "workspace-root/change",
                json!({"cwd": directory}),
                None,
                false,
            )
            .map_err(|error| WorkingDirectoryFailure::other("Error", error))?;
        let text = if recovered {
            format!(
                "The working directory {} is unavailable. The working directory is now {}.",
                quoted(&previous),
                quoted(directory)
            )
        } else {
            format!(
                "The working directory changed from {} to {}.",
                quoted(&previous),
                quoted(directory)
            )
        };
        let notice = crate::plugins::session::user_message(
            json!([{"type": "text", "text": text}]),
            json!({"kind": "working-directory"}),
        );
        if let Err(error) = agent.inject(notice) {
            self.ctx.warn(format!(
                "working-directory: committed {}, but could not queue its notice: Error: {error}",
                quoted(directory)
            ));
        }
        Ok(())
    }
}

/// The access's cancellation: the service lifecycle, plus the caller's signal.
struct Control {
    lifecycle: watch::Receiver<bool>,
    signal: Option<Signal>,
}

impl Control {
    /// `control.throwIfAborted()`: the lifecycle's reason first (`AbortSignal.any`
    /// takes the first aborted source), then the caller's.
    fn throw_if_aborted(&self) -> Result<(), WorkingDirectoryFailure> {
        if *self.lifecycle.borrow() {
            return Err(WorkingDirectoryFailure::new(
                "working-directory service disposed",
                WorkingDirectoryErrorCode::Unavailable,
            ));
        }
        if self.signal.as_ref().is_some_and(|signal| *signal.borrow()) {
            return Err(WorkingDirectoryFailure::aborted());
        }
        Ok(())
    }

    /// One signal that fires with either source.
    fn merged(&self) -> Signal {
        let (sender, receiver) = watch::channel(false);
        let mut lifecycle = self.lifecycle.clone();
        let mut caller = self.signal.clone();
        if *lifecycle.borrow() || caller.as_ref().is_some_and(|signal| *signal.borrow()) {
            let _ = sender.send(true);
            return receiver;
        }
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(async move {
                let caller_fired = async {
                    match caller.as_mut() {
                        Some(signal) => crate::plugin_host::registries::aborted(signal).await,
                        None => std::future::pending().await,
                    }
                };
                tokio::select! {
                    _ = crate::plugin_host::registries::aborted(&mut lifecycle) => {}
                    _ = caller_fired => {}
                    _ = sender.closed() => return,
                }
                let _ = sender.send(true);
            });
        }
        receiver
    }
}

/// `agent.ctx.fiber.assertActive()`.
fn assert_active(agent: &AgentRef) -> Result<(), WorkingDirectoryFailure> {
    let fiber = agent.context().fiber().clone();
    if fiber.state() == FiberState::Active {
        Ok(())
    } else {
        Err(WorkingDirectoryFailure::other(
            "Error",
            format!("fiber {} is not active", fiber.label()),
        ))
    }
}

/// A filesystem rejection; an abort reports the aborted source's reason.
fn fs_failure(
    error: crate::plugins::fs::service::FsError,
    control: &Control,
) -> WorkingDirectoryFailure {
    if let Err(reason) = control.throw_if_aborted() {
        return reason;
    }
    WorkingDirectoryFailure::other("FsError", error.message)
}

/// The host contract consumers read through
/// `registries::working_directory::working_directory(ctx)`; a rejection is
/// carried as its message.
impl registries::working_directory::WorkingDirectoryRead for WorkingDirectoryService {
    fn get(&self, agent: &dyn AgentHandle) -> String {
        WorkingDirectoryService::get(self, agent)
    }

    fn ensure<'a>(
        &'a self,
        agent: &'a AgentRef,
        signal: Option<Signal>,
    ) -> BoxFuture<'a, Result<String, String>> {
        Box::pin(async move {
            WorkingDirectoryService::ensure(self, agent, signal)
                .await
                .map_err(|failure| failure.message)
        })
    }

    fn set<'a>(
        &'a self,
        agent: &'a AgentRef,
        path: &'a str,
        signal: Option<Signal>,
    ) -> BoxFuture<'a, Result<String, String>> {
        Box::pin(async move {
            WorkingDirectoryService::set(self, agent, path, signal)
                .await
                .map_err(|failure| failure.message)
        })
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

/// Parse `Config.defaultDirectory`; an omitted value is the launch directory.
fn default_directory(config: &Value) -> Result<String, String> {
    let directory = match config.get("defaultDirectory") {
        None | Some(Value::Null) => crate::plugins::fs::paths::process_cwd(),
        Some(Value::String(directory)) => directory.clone(),
        Some(_) => return Err("expected string but got non-string at defaultDirectory".into()),
    };
    if !crate::plugins::fs::paths::is_absolute(&directory) {
        return Err("working-directory: defaultDirectory must be absolute".into());
    }
    Ok(directory)
}

struct WorkingDirectoryPlugin;

impl Plugin for WorkingDirectoryPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["fs", "systemPrompt", "agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let default_directory = default_directory(&config)?;
        let (lifecycle, _) = watch::channel(false);
        let service = Arc::new_cyclic(|me| WorkingDirectoryService {
            ctx: ctx.clone(),
            me: me.clone(),
            default_directory,
            pending: Mutex::default(),
            lifecycle,
        });
        registries::working_directory::provide(ctx, service.clone(), Some(Arc::new(Opaque)))?;
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("the systemPrompt service is unavailable")?;
        let reader = Arc::downgrade(&service);
        prompt.context(
            ctx,
            PromptContext {
                name: "working-directory:current".into(),
                order: context_order("WORKING_DIRECTORY")?,
                text: Text::Provided(Arc::new(move |context: &AssembleContext| {
                    match (&context.agent, reader.upgrade()) {
                        (Some(agent), Some(service)) => service.context_text(agent.as_ref()),
                        _ => String::new(),
                    }
                })),
                interpolate: false,
            },
        )?;
        let ensurer = Arc::downgrade(&service);
        ctx.on_prepend::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
            let service = ensurer.upgrade();
            Box::pin(async move {
                if let Some(service) = service {
                    service
                        .ensure(&input.agent, Some(input.signal.clone()))
                        .await
                        .map_err(|failure| failure.message)?;
                }
                next().await
            })
        }))?;
        let disposed = service.clone();
        ctx.effect(move || {
            let _ = disposed.lifecycle.send(true);
        })?;
        Ok(())
    }
}

pub(super) fn plugin() -> Arc<dyn Plugin> {
    Arc::new(WorkingDirectoryPlugin)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// working-directory.spec.ts: "rejects a relative deployment default before accepting Sessions".
    #[test]
    fn default_directory_must_be_absolute() {
        assert_eq!(
            default_directory(&json!({"defaultDirectory": "relative/project"})).unwrap_err(),
            "working-directory: defaultDirectory must be absolute"
        );
        assert_eq!(
            default_directory(&json!({"defaultDirectory": "/srv/project"})),
            Ok("/srv/project".into())
        );
        assert!(default_directory(&json!({}))
            .is_ok_and(|cwd| crate::plugins::fs::paths::is_absolute(&cwd)));
    }

    /// Directory names in notices and errors are `JSON.stringify`-quoted.
    #[test]
    fn quotes_like_json_stringify() {
        assert_eq!(quoted("/a \"b\"\\c\n${x}"), r#""/a \"b\"\\c\n${x}""#);
    }
}
