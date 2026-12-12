//! `index.ts`: `TerminalController`, typed Remote control of transient Session-owned terminal processes.
//!
//! The Gateway's Agent resolution and the Agent context's providers are reached through [`TerminalOwner`]; the
//! Remote wire mapping lives in `remote.rs`. State is module-private (thread policy, rule 3): every method runs on the
//! runtime thread, and the only foreign input is the PTY output channel.
use super::agent::AgentTerminalError;
use super::config::{terminal_title, valid_terminal_id, Config};
use super::retention::{Activity, ActivityState as RetentionState, Hold, HoldError, TerminalRetention};
use super::shells::{
    discover_shells, find_shell, resolve_shell, Platform, ProviderError, ShellEnvironment, ShellProvider,
};
use super::terminal::{
    Attachment, BrowserTerminal, InputLimits, MarkedLines, Release, ScreenMark, TerminalFailure, ABORTED,
};
use super::types::{
    RemoteFailure, TerminalCreateRequest, TerminalEnvironment, TerminalInput, TerminalParty, TerminalSandboxMode,
    TerminalScreenPage, TerminalScreenRequest, TerminalShell, TerminalState, UplinkWindow, WebTerminalInfo,
};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use crate::plugins::subprocess_terminal::{
    ActivityState, SubprocessTerminals, TerminalForeground, TerminalHandle, TerminalPlatform, TerminalSignal,
    TerminalSpawnSpec,
};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::{mpsc, watch, Notify};

/// `workingDirectory` of the Agent's execution environment.
pub trait WorkingDirectory: Send + Sync {
    /// `workingDirectory.get(agent.session)`: the logged current directory.
    fn get(&self) -> String;
    /// `workingDirectory.ensure(agent, signal)`: the directory, created or verified.
    fn ensure(&self, signal: Signal) -> BoxFuture<'static, Result<String, String>>;
}

/// `sandbox.confine` of the Agent's execution environment.
pub trait TerminalSandbox: Send + Sync {
    fn confine(
        &self,
        argv: Vec<String>,
        policy: SandboxPolicy,
        signal: Signal,
    ) -> BoxFuture<'static, Result<Vec<String>, String>>;
}

/// `SandboxExecutionPolicy`: its mode plus the full policy object handed to the sandbox.
#[derive(Clone, Debug, PartialEq)]
pub struct SandboxPolicy {
    pub mode: TerminalSandboxMode,
    pub value: serde_json::Value,
}

/// The Gateway-resolved Session owner (`Agent`) with the providers of its context.
pub trait TerminalOwner: Send + Sync {
    /// `agent.id`.
    fn session_id(&self) -> String;
    /// `agent.ctx.get('subprocess')` (its terminal half).
    fn subprocess(&self) -> Option<Arc<dyn SubprocessTerminals>>;
    /// Whether `agent.ctx.get('sandboxPolicy')` is provided.
    fn has_sandbox_policy(&self) -> bool;
    /// `agent.ctx.get('workingDirectory')`.
    fn working_directory(&self) -> Option<Arc<dyn WorkingDirectory>>;
    /// `agent.ctx.get('sandbox')`.
    fn sandbox(&self) -> Option<Arc<dyn TerminalSandbox>>;
    /// `agent.ctx.effect(() => dispose)`: run `dispose` when the Agent's context is disposed.
    fn on_dispose(&self, dispose: Box<dyn FnOnce() -> BoxFuture<'static, ()> + Send>);
}

/// `AgentTerminalRequest`.
#[derive(Clone, Debug, PartialEq)]
pub struct AgentTerminalRequest {
    pub title: String,
    pub cwd: Option<String>,
    pub cols: f64,
    pub rows: f64,
    pub env: Vec<(String, String)>,
    pub policy: SandboxPolicy,
    pub preferred_shells: Vec<String>,
}

/// Diagnostic sink (`ctx.logger.error` / `warn`).
pub type Logger = Arc<dyn Fn(&str, &str) + Send + Sync>;

type Pending = watch::Receiver<Option<Result<Arc<BrowserTerminal>, TerminalFailure>>>;
type Shared = watch::Receiver<Option<Result<(), String>>>;

struct Allocation {
    info: WebTerminalInfo,
    cleanup: TerminalRetention,
}

#[derive(Default)]
struct OwnedInner {
    closed_ids: HashSet<String>,
    cleanup: Option<Shared>,
    terminals: Vec<(String, Arc<BrowserTerminal>)>,
    pending: Vec<(String, Pending)>,
    allocations: Vec<(String, Allocation)>,
    agent_pending: HashSet<String>,
}

struct Owned {
    lifetime: watch::Sender<bool>,
    inner: Mutex<OwnedInner>,
}

impl Owned {
    fn terminal(&self, id: &str) -> Option<Arc<BrowserTerminal>> {
        let inner = self.inner.lock().unwrap();
        inner.terminals.iter().find(|(key, _)| key == id).map(|(_, terminal)| terminal.clone())
    }

    fn pending(&self, id: &str) -> Option<Pending> {
        let inner = self.inner.lock().unwrap();
        inner.pending.iter().find(|(key, _)| key == id).map(|(_, pending)| pending.clone())
    }

    fn closed(&self, id: &str) -> bool {
        self.inner.lock().unwrap().closed_ids.contains(id)
    }
}

fn remove<T>(list: &mut Vec<(String, T)>, id: &str) -> Option<T> {
    let index = list.iter().position(|(key, _)| key == id)?;
    Some(list.remove(index).1)
}

fn set<T>(list: &mut Vec<(String, T)>, id: &str, value: T) {
    match list.iter_mut().find(|(key, _)| key == id) {
        Some(slot) => slot.1 = value,
        None => list.push((id.to_string(), value)),
    }
}

struct Listener {
    dirty: AtomicBool,
    wake: Notify,
}

#[derive(Default)]
struct ControllerState {
    owners: Vec<(String, Arc<Owned>)>,
    rosters: HashMap<String, Vec<(u64, Arc<Listener>)>>,
    next_listener: u64,
}

/// Process launch and the metadata published once the process is committed (`TerminalLaunch`).
struct TerminalLaunch {
    argv: Vec<String>,
    env: Vec<(String, String)>,
    info: WebTerminalInfo,
    release: Option<Release>,
}

/// `AbortSignal.any(signals)`.
fn any_signal(signals: Vec<Signal>) -> Signal {
    let aborted = signals.iter().any(|signal| *signal.borrow());
    let (tx, rx) = watch::channel(aborted);
    if !aborted {
        let tx = Arc::new(tx);
        for mut signal in signals {
            let tx = tx.clone();
            tokio::spawn(async move {
                tokio::select! {
                    result = signal.wait_for(|aborted| *aborted) => {
                        if result.is_ok() {
                            tx.send_replace(true);
                        }
                    }
                    _ = tx.closed() => {}
                }
            });
        }
    }
    rx
}

fn aborted(signal: &Signal) -> Result<(), TerminalFailure> {
    if *signal.borrow() {
        Err(TerminalFailure::Error(ABORTED.into()))
    } else {
        Ok(())
    }
}

/// `ShellProvider` over the subprocess seam.
struct Provider(Arc<dyn SubprocessTerminals>);

fn provider_error(error: crate::plugins::subprocess_terminal::TerminalError) -> ProviderError {
    ProviderError {
        name: error.name,
        message: error.message,
    }
}

impl ShellProvider for Provider {
    fn terminal_environment(&self) -> BoxFuture<'_, Result<ShellEnvironment, ProviderError>> {
        Box::pin(async move {
            let environment = self.0.terminal_environment().await.map_err(provider_error)?;
            Ok(ShellEnvironment {
                platform: match environment.platform {
                    TerminalPlatform::Posix => Platform::Posix,
                    TerminalPlatform::Windows => Platform::Windows,
                },
                default_shell: environment.default_shell,
            })
        })
    }

    fn resolve_executable<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<String, ProviderError>> {
        Box::pin(async move { self.0.resolve_executable(path.to_string()).await.map_err(provider_error) })
    }
}

/// The agent's handle of a committed terminal (`AgentTerminalHandle`).
#[derive(Clone)]
pub struct AgentTerminal {
    terminal: Arc<BrowserTerminal>,
    controller: Arc<TerminalController>,
    owner: Arc<dyn TerminalOwner>,
}

impl AgentTerminal {
    pub fn id(&self) -> String {
        self.terminal.info().id
    }

    pub fn pid(&self) -> i64 {
        self.terminal.pid()
    }

    pub fn info(&self) -> WebTerminalInfo {
        self.terminal.info()
    }

    pub fn revision(&self) -> u64 {
        self.terminal.revision()
    }

    pub async fn changed(&self, after: u64, signal: Signal) -> Result<u64, String> {
        self.terminal.changed(after, signal).await
    }

    pub fn write(&self, data: String) -> BoxFuture<'static, Result<(), TerminalFailure>> {
        self.terminal.agent_write(data)
    }

    pub fn drain(&self) -> BoxFuture<'static, ()> {
        self.terminal.drain()
    }

    pub fn read(&self, request: TerminalScreenRequest) -> Result<TerminalScreenPage, AgentTerminalError> {
        self.terminal.read_screen(request)
    }

    pub fn mark(&self) -> Result<ScreenMark, AgentTerminalError> {
        self.terminal.mark_screen()
    }

    pub fn inspect_foreground(&self) -> BoxFuture<'static, Result<Option<TerminalForeground>, String>> {
        self.terminal.inspect_foreground()
    }

    pub fn signal(&self, signal: TerminalSignal) -> BoxFuture<'static, Result<i64, TerminalFailure>> {
        self.terminal.agent_signal(signal)
    }

    pub async fn close(&self) -> Result<(), TerminalFailure> {
        if self.terminal.info().control != TerminalParty::Agent {
            return Err(TerminalFailure::Agent(AgentTerminalError::user_control()));
        }
        self.controller.close(&self.owner, &self.id()).await
    }
}

/// `TerminalController`.
pub struct TerminalController {
    me: Weak<TerminalController>,
    config: Config,
    lifetime: watch::Sender<bool>,
    state: Mutex<ControllerState>,
    log: Logger,
}

impl TerminalController {
    /// `new TerminalController(ctx, config)`.
    pub fn new(config: Config, log: Logger) -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            me: me.clone(),
            config,
            lifetime: watch::channel(false).0,
            state: Mutex::default(),
            log,
        })
    }

    fn arc(&self) -> Arc<Self> {
        self.me.upgrade().expect("TerminalController is alive while called")
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// The `terminal-controller.processes` disposer: abort the lifetime and dispose every owner.
    pub async fn dispose(&self) -> Result<(), Vec<String>> {
        self.lifetime.send_replace(true);
        let owners: Vec<(String, Arc<Owned>)> = self.state.lock().unwrap().owners.clone();
        let mut errors = Vec::new();
        for (id, owner) in owners {
            if let Err(error) = self.dispose_owner(&id, &owner).await {
                errors.push(error);
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    fn execution(&self, owner: &dyn TerminalOwner) -> Result<(Arc<dyn SubprocessTerminals>, Arc<dyn WorkingDirectory>), TerminalFailure> {
        let subprocess = owner.subprocess();
        let Some(subprocess) = subprocess.filter(|_| owner.has_sandbox_policy()) else {
            return Err(TerminalFailure::Error(
                "The Session execution environment requires subprocess and sandbox policy providers".into(),
            ));
        };
        let Some(working_directory) = owner.working_directory() else {
            return Err(TerminalFailure::Error(
                "The Session execution environment requires a working-directory provider".into(),
            ));
        };
        Ok((subprocess, working_directory))
    }

    /// `environment(agent, signal)`.
    pub fn environment(&self, owner: &dyn TerminalOwner, signal: &Signal) -> Result<TerminalEnvironment, TerminalFailure> {
        aborted(signal)?;
        let (_, working_directory) = self.execution(owner)?;
        Ok(TerminalEnvironment {
            cwd: working_directory.get(),
            max_input_bytes: self.config.max_input_bytes as u64,
            max_buffered_bytes: self.config.max_buffered_bytes as u64,
            max_cols: self.config.max_cols as u64,
            max_rows: self.config.max_rows as u64,
            scrollback: self.config.scrollback as u64,
        })
    }

    /// `shells(agent, signal)`.
    pub async fn shells(&self, owner: &dyn TerminalOwner, signal: &Signal) -> Result<Vec<TerminalShell>, TerminalFailure> {
        aborted(signal)?;
        let (subprocess, _) = self.execution(owner)?;
        discover_shells(&Provider(subprocess), self.config.shell.as_ref(), &self.config.shell_candidates)
            .await
            .map_err(|error| TerminalFailure::Error(error.message))
    }

    /// `list(sessionId)`.
    pub fn list(&self, session_id: &str) -> Vec<WebTerminalInfo> {
        let Some(owner) = self.find_owner(session_id) else {
            return Vec::new();
        };
        let inner = owner.inner.lock().unwrap();
        inner
            .terminals
            .iter()
            .map(|(_, terminal)| terminal.info())
            .chain(inner.allocations.iter().map(|(_, allocation)| allocation.info.clone()))
            .collect()
    }

    fn find_owner(&self, session_id: &str) -> Option<Arc<Owned>> {
        let state = self.state.lock().unwrap();
        state.owners.iter().find(|(key, _)| key == session_id).map(|(_, owner)| owner.clone())
    }

    /// `create(agent, request, signal)`.
    pub async fn create(
        &self,
        owner: &Arc<dyn TerminalOwner>,
        request: TerminalCreateRequest,
        signal: Signal,
    ) -> Result<WebTerminalInfo, TerminalFailure> {
        if *self.lifetime.borrow() {
            return Err(TerminalFailure::Error("Terminal controller disposed".into()));
        }
        if !valid_terminal_id(&request.id) {
            return Err(TerminalFailure::Error("Invalid terminal identity".into()));
        }
        self.config.dimensions(request.cols, request.rows).map_err(TerminalFailure::Error)?;
        let owned = self.owner(owner);
        if *owned.lifetime.borrow() {
            return Err(TerminalFailure::Error("Terminal Session owner disposed".into()));
        }
        self.require_open(&owned, &request.id)?;
        if let Some(existing) = owned.terminal(&request.id) {
            return Ok(existing.info());
        }
        if let Some(pending) = owned.pending(&request.id) {
            let terminal = wait_pending(pending).await?;
            self.require_open(&owned, &request.id)?;
            return Ok(terminal.info());
        }
        self.require_capacity(&owned)?;
        let id = request.id.clone();
        let me = self.arc();
        let launcher = owner.clone();
        let terminal = self
            .allocate(owner, &owned, &id, Box::new(move |launch_signal: Signal| -> BoxFuture<'static, Result<TerminalLaunch, TerminalFailure>> {
                Box::pin(async move { me.user_launch(launcher, request, launch_signal).await })
            }), signal)
            .await?;
        Ok(terminal.info())
    }

    /// `openForAgent(agent, request, signal)`.
    pub async fn open_for_agent(
        &self,
        owner: &Arc<dyn TerminalOwner>,
        request: AgentTerminalRequest,
        signal: Signal,
    ) -> Result<AgentTerminal, TerminalFailure> {
        if *self.lifetime.borrow() {
            return Err(TerminalFailure::Error("Terminal controller disposed".into()));
        }
        let title = terminal_title(&request.title).map_err(TerminalFailure::Error)?;
        self.config.dimensions(request.cols, request.rows).map_err(TerminalFailure::Error)?;
        let owned = self.owner(owner);
        if *owned.lifetime.borrow() {
            return Err(TerminalFailure::Error("Terminal Session owner disposed".into()));
        }
        self.require_capacity(&owned)?;
        {
            let inner = owned.inner.lock().unwrap();
            let mut controlled: HashSet<String> = inner.agent_pending.clone();
            let infos = inner
                .terminals
                .iter()
                .map(|(_, terminal)| terminal.info())
                .chain(inner.allocations.iter().map(|(_, allocation)| allocation.info.clone()));
            for info in infos {
                if info.origin == TerminalParty::Agent
                    && info.control == TerminalParty::Agent
                    && info.state == TerminalState::Running
                {
                    controlled.insert(info.id);
                }
            }
            if controlled.len() as f64 >= self.config.max_agent_terminals {
                return Err(TerminalFailure::Remote(RemoteFailure::LimitReached(
                    "Session Agent terminal limit reached".into(),
                    self.config.max_agent_terminals as u64,
                )));
            }
        }
        let id = uuid::Uuid::new_v4().to_string();
        owned.inner.lock().unwrap().agent_pending.insert(id.clone());
        let me = self.arc();
        let launcher = owner.clone();
        let launch_id = id.clone();
        let request = AgentTerminalRequest { title, ..request };
        let result = self
            .allocate(owner, &owned, &id, Box::new(move |launch_signal: Signal| -> BoxFuture<'static, Result<TerminalLaunch, TerminalFailure>> {
                Box::pin(async move { me.agent_launch(launcher, launch_id, request, launch_signal).await })
            }), signal)
            .await;
        owned.inner.lock().unwrap().agent_pending.remove(&id);
        let terminal = result?;
        Ok(AgentTerminal {
            terminal,
            controller: self.arc(),
            owner: owner.clone(),
        })
    }

    /// `readScreen(agent, id, request)`.
    pub async fn read_screen(
        &self,
        owner: &dyn TerminalOwner,
        id: &str,
        request: TerminalScreenRequest,
    ) -> Result<TerminalScreenPage, TerminalFailure> {
        let terminal = self.terminal(owner, id)?;
        terminal.drain().await;
        if terminal.screen_released() {
            return Err(TerminalFailure::Remote(RemoteFailure::Unavailable(
                "Terminal was closed in this Session".into(),
            )));
        }
        terminal.read_screen(request).map_err(TerminalFailure::Agent)
    }

    /// `inspectActivity(agent, id)`.
    pub async fn inspect_activity(&self, owner: &dyn TerminalOwner, id: &str) -> Result<ActivityState, TerminalFailure> {
        let terminal = self.terminal(owner, id)?;
        Ok(terminal.inspect_activity().await?)
    }

    /// `watch(sessionId, signal)`: the current set, then a new set after any change.
    pub fn watch(&self, session_id: &str, signal: Signal) -> RosterWatch {
        let lifetime = any_signal(vec![signal, self.lifetime.subscribe()]);
        let listener = Arc::new(Listener {
            dirty: AtomicBool::new(true),
            wake: Notify::new(),
        });
        let key = {
            let mut state = self.state.lock().unwrap();
            state.next_listener += 1;
            let key = state.next_listener;
            state
                .rosters
                .entry(session_id.to_string())
                .or_default()
                .push((key, listener.clone()));
            key
        };
        RosterWatch {
            controller: self.arc(),
            session_id: session_id.to_string(),
            key,
            listener,
            lifetime,
        }
    }

    /// `retain(sessionId, id, signal)`.
    pub fn retain(&self, session_id: &str, id: &str, signal: Signal) -> Result<Hold, TerminalFailure> {
        let unavailable = || {
            TerminalFailure::Remote(RemoteFailure::Unavailable("Terminal is closing or unavailable".into()))
        };
        let owner = self.find_owner(session_id).ok_or_else(unavailable)?;
        let terminal = owner.terminal(id).ok_or_else(unavailable)?;
        if owner.closed(id) || *owner.lifetime.borrow() {
            return Err(unavailable());
        }
        terminal.retain(signal).map_err(TerminalFailure::Error)
    }

    /// `attach(agent, id, signal)` with the invocation's uplink and window.
    pub async fn attach(
        &self,
        owner: &dyn TerminalOwner,
        id: &str,
        uplink: mpsc::Receiver<TerminalInput>,
        signal: Signal,
        input_window: Option<UplinkWindow>,
    ) -> Result<Attachment, TerminalFailure> {
        let terminal = self.terminal(owner, id)?;
        let limits = InputLimits {
            max_input_bytes: self.config.max_input_bytes,
            max_cols: self.config.max_cols,
            max_rows: self.config.max_rows,
        };
        terminal.attach(uplink, limits, signal, input_window).await
    }

    /// `rename(agent, id, title)`.
    pub fn rename(&self, owner: &dyn TerminalOwner, id: &str, title: &str) -> Result<(), TerminalFailure> {
        let trimmed = terminal_title(title).map_err(TerminalFailure::Error)?;
        self.terminal(owner, id)?.rename(trimmed);
        Ok(())
    }

    /// `close(agent, id)`: close the identity to future creation and kill its process range; repeated closes succeed.
    pub async fn close(&self, owner: &Arc<dyn TerminalOwner>, id: &str) -> Result<(), TerminalFailure> {
        let owned = self.owner(owner);
        owned.inner.lock().unwrap().closed_ids.insert(id.to_string());
        if let Some(pending) = owned.pending(id) {
            // Creation reports its failure; close still owns any allocated process.
            let _ = wait_pending(pending).await;
        }
        if let Some(terminal) = owned.terminal(id) {
            terminal.close().await?;
            remove(&mut owned.inner.lock().unwrap().terminals, id);
        } else {
            let cleanup = {
                let inner = owned.inner.lock().unwrap();
                inner
                    .allocations
                    .iter()
                    .find(|(key, _)| key == id)
                    .map(|(_, allocation)| allocation.cleanup.clone())
            };
            let Some(cleanup) = cleanup else {
                return Ok(());
            };
            cleanup.close().await?;
            remove(&mut owned.inner.lock().unwrap().allocations, id);
        }
        self.changed(&owner.session_id());
        Ok(())
    }

    fn owner(&self, owner: &Arc<dyn TerminalOwner>) -> Arc<Owned> {
        let session_id = owner.session_id();
        let mut state = self.state.lock().unwrap();
        if let Some((_, owned)) = state.owners.iter().find(|(key, _)| *key == session_id) {
            return owned.clone();
        }
        let owned = Arc::new(Owned {
            lifetime: watch::channel(false).0,
            inner: Mutex::default(),
        });
        state.owners.push((session_id.clone(), owned.clone()));
        drop(state);
        let me = self.me.clone();
        let disposed = owned.clone();
        owner.on_dispose(Box::new(move || -> BoxFuture<'static, ()> {
            Box::pin(async move {
                if let Some(me) = me.upgrade() {
                    let _ = me.dispose_owner(&session_id, &disposed).await;
                }
            })
        }));
        owned
    }

    fn dispose_owner(&self, id: &str, owner: &Arc<Owned>) -> BoxFuture<'static, Result<(), String>> {
        let mut inner = owner.inner.lock().unwrap();
        if let Some(cleanup) = inner.cleanup.clone() {
            return Box::pin(shared(cleanup));
        }
        owner.lifetime.send_replace(true);
        let (tx, rx) = watch::channel(None);
        inner.cleanup = Some(rx.clone());
        drop(inner);
        let me = self.arc();
        let owner = owner.clone();
        let id = id.to_string();
        tokio::spawn(async move {
            let pending: Vec<Pending> = owner.inner.lock().unwrap().pending.iter().map(|(_, p)| p.clone()).collect();
            for pending in pending {
                let _ = wait_pending(pending).await;
            }
            let (terminals, allocations) = {
                let inner = owner.inner.lock().unwrap();
                (
                    inner.terminals.iter().map(|(_, terminal)| terminal.clone()).collect::<Vec<_>>(),
                    inner.allocations.iter().map(|(_, allocation)| allocation.cleanup.clone()).collect::<Vec<_>>(),
                )
            };
            let mut errors = Vec::new();
            for terminal in terminals {
                if let Err(error) = terminal.dispose().await {
                    errors.push(error);
                }
            }
            for cleanup in allocations {
                if let Err(error) = cleanup.dispose().await {
                    errors.push(error);
                }
            }
            let result = if errors.is_empty() {
                {
                    let mut inner = owner.inner.lock().unwrap();
                    inner.terminals.clear();
                    inner.allocations.clear();
                }
                remove(&mut me.state.lock().unwrap().owners, &id);
                me.changed(&id);
                Ok(())
            } else {
                owner.inner.lock().unwrap().cleanup = None;
                Err(format!("Session terminal cleanup failed: {}", errors.join("; ")))
            };
            tx.send_replace(Some(result));
        });
        Box::pin(shared(rx))
    }

    fn changed(&self, session_id: &str) {
        let listeners: Vec<Arc<Listener>> = self
            .state
            .lock()
            .unwrap()
            .rosters
            .get(session_id)
            .map(|listeners| listeners.iter().map(|(_, listener)| listener.clone()).collect())
            .unwrap_or_default();
        for listener in listeners {
            listener.dirty.store(true, Ordering::SeqCst);
            listener.wake.notify_one();
        }
    }

    fn require_capacity(&self, owner: &Owned) -> Result<(), TerminalFailure> {
        let inner = owner.inner.lock().unwrap();
        let ids: HashSet<&String> = inner
            .terminals
            .iter()
            .map(|(id, _)| id)
            .chain(inner.pending.iter().map(|(id, _)| id))
            .chain(inner.allocations.iter().map(|(id, _)| id))
            .collect();
        if ids.len() as f64 >= self.config.max_terminals {
            return Err(TerminalFailure::Remote(RemoteFailure::LimitReached(
                "Session terminal limit reached".into(),
                self.config.max_terminals as u64,
            )));
        }
        Ok(())
    }

    #[allow(clippy::type_complexity)]
    async fn allocate(
        &self,
        owner: &Arc<dyn TerminalOwner>,
        owned: &Arc<Owned>,
        id: &str,
        prepare: Box<dyn FnOnce(Signal) -> BoxFuture<'static, Result<TerminalLaunch, TerminalFailure>> + Send>,
        signal: Signal,
    ) -> Result<Arc<BrowserTerminal>, TerminalFailure> {
        let combined = any_signal(vec![signal, self.lifetime.subscribe(), owned.lifetime.subscribe()]);
        let (tx, rx) = watch::channel(None);
        set(&mut owned.inner.lock().unwrap().pending, id, rx.clone());
        // The allocation runs on its own task, as the original's promise does, whatever happens to this caller.
        let me = self.arc();
        let spawn_owner = owner.clone();
        let spawn_owned = owned.clone();
        let spawn_id = id.to_string();
        tokio::spawn(async move {
            let result = me.spawn(&spawn_owner, &spawn_owned, &spawn_id, prepare, combined).await;
            tx.send_replace(Some(result));
        });
        let result = wait_pending(rx).await;
        let outcome = match result {
            Ok(terminal) => {
                {
                    let mut inner = owned.inner.lock().unwrap();
                    set(&mut inner.terminals, id, terminal.clone());
                    remove(&mut inner.allocations, id);
                }
                let session_id = owner.session_id();
                let closing_owner = Arc::downgrade(owned);
                let closing_id = id.to_string();
                let closed_owner = Arc::downgrade(owned);
                let closed_id = id.to_string();
                let closed_controller = self.me.clone();
                let closed_session = session_id.clone();
                let log = self.log.clone();
                terminal.monitor(
                    self.config.retention(),
                    Arc::new(move || {
                        if let Some(owned) = closing_owner.upgrade() {
                            owned.inner.lock().unwrap().closed_ids.insert(closing_id.clone());
                        }
                    }),
                    Arc::new(move || {
                        if let Some(owned) = closed_owner.upgrade() {
                            remove(&mut owned.inner.lock().unwrap().terminals, &closed_id);
                        }
                        if let Some(controller) = closed_controller.upgrade() {
                            controller.changed(&closed_session);
                        }
                    }),
                    Arc::new(move |error| log("error", &format!("Browser terminal cleanup failed: {error}"))),
                );
                let listener_controller = self.me.clone();
                let listener_session = session_id.clone();
                terminal.set_state_listener(Arc::new(move || {
                    if let Some(controller) = listener_controller.upgrade() {
                        controller.changed(&listener_session);
                    }
                }));
                self.changed(&session_id);
                self.require_open(owned, id).map(|()| terminal)
            }
            Err(error) => Err(error),
        };
        remove(&mut owned.inner.lock().unwrap().pending, id);
        outcome
    }

    async fn user_launch(
        &self,
        owner: Arc<dyn TerminalOwner>,
        request: TerminalCreateRequest,
        signal: Signal,
    ) -> Result<TerminalLaunch, TerminalFailure> {
        let (subprocess, working_directory) = self.execution(owner.as_ref())?;
        let cwd = working_directory.ensure(signal.clone()).await?;
        let shell = match &request.shell_path {
            None => Some(
                resolve_shell(&Provider(subprocess), self.config.shell.as_ref())
                    .await
                    .map_err(|error| TerminalFailure::Error(error.message))?,
            ),
            Some(path) => self
                .shells(owner.as_ref(), &signal)
                .await?
                .into_iter()
                .find(|candidate| candidate.path == *path),
        };
        let Some(shell) = shell else {
            return Err(TerminalFailure::Error(
                "Selected shell is not available in this execution environment".into(),
            ));
        };
        let mut argv = vec![shell.path.clone()];
        argv.extend(shell.args.iter().cloned());
        Ok(TerminalLaunch {
            argv,
            env: vec![("DSH_SESSION_ID".into(), owner.session_id())],
            info: WebTerminalInfo {
                id: request.id,
                title: shell.name.clone(),
                shell,
                cwd,
                cols: request.cols as u64,
                rows: request.rows as u64,
                state: TerminalState::Running,
                exit_code: None,
                origin: TerminalParty::User,
                control: TerminalParty::User,
                sandbox_mode: None,
                error: None,
            },
            release: None,
        })
    }

    async fn agent_launch(
        &self,
        owner: Arc<dyn TerminalOwner>,
        id: String,
        request: AgentTerminalRequest,
        signal: Signal,
    ) -> Result<TerminalLaunch, TerminalFailure> {
        let (subprocess, working_directory) = self.execution(owner.as_ref())?;
        let cwd = match &request.cwd {
            Some(cwd) => cwd.clone(),
            None => working_directory.ensure(signal.clone()).await?,
        };
        let shell = self.agent_shell(owner.as_ref(), &request.preferred_shells, &signal).await?;
        let mut argv = vec![shell.path.clone()];
        argv.extend(shell.args.iter().cloned());
        let argv = self.confine(owner.as_ref(), argv, &request.policy, signal).await?;
        let platform = subprocess
            .terminal_environment()
            .await
            .map_err(|error| TerminalFailure::Error(error.message))?
            .platform;
        // Confined shells cannot write the person's history file and must not load it. Only workspace-write grants
        // /tmp, so a read-only shell gets an empty HISTFILE and keeps no history file.
        let history_file = format!("/tmp/dsh-agent-history-{id}");
        let mode = request.policy.mode;
        let keeps_history = platform == TerminalPlatform::Posix && mode == TerminalSandboxMode::WorkspaceWrite;
        let confined = platform == TerminalPlatform::Posix && mode != TerminalSandboxMode::DangerFullAccess;
        let mut env: Vec<(String, String)> = Vec::new();
        // Object spread: a later value keeps the key's first position.
        let mut put = |key: &str, value: String| match env.iter_mut().find(|(existing, _)| existing == key) {
            Some(slot) => slot.1 = value,
            None => env.push((key.to_string(), value)),
        };
        for (key, value) in &request.env {
            put(key, value.clone());
        }
        put("DSH_SESSION_ID", owner.session_id());
        if confined {
            put("HISTFILE", if keeps_history { history_file.clone() } else { String::new() });
        }
        let release: Option<Release> = keeps_history.then(|| {
            let log = self.log.clone();
            let remove: Release = Arc::new(move || -> BoxFuture<'static, ()> {
                let subprocess = subprocess.clone();
                let path = history_file.clone();
                let log = log.clone();
                Box::pin(async move {
                    if let Err(error) = subprocess.remove_file(path.clone()).await {
                        log("warn", &format!("Agent terminal history cleanup failed: {path}: {error}"));
                    }
                })
            });
            remove
        });
        Ok(TerminalLaunch {
            argv,
            env,
            info: WebTerminalInfo {
                id,
                shell,
                title: request.title,
                cwd,
                cols: request.cols as u64,
                rows: request.rows as u64,
                state: TerminalState::Running,
                exit_code: None,
                origin: TerminalParty::Agent,
                control: TerminalParty::Agent,
                sandbox_mode: Some(mode),
                error: None,
            },
            release,
        })
    }

    async fn agent_shell(
        &self,
        owner: &dyn TerminalOwner,
        preferred: &[String],
        signal: &Signal,
    ) -> Result<TerminalShell, TerminalFailure> {
        if !preferred.is_empty() {
            let shells = self.shells(owner, signal).await?;
            for name in preferred {
                if let Some(shell) = find_shell(&shells, name) {
                    return Ok(shell.clone());
                }
            }
        }
        let (subprocess, _) = self.execution(owner)?;
        resolve_shell(&Provider(subprocess), self.config.shell.as_ref())
            .await
            .map_err(|error| TerminalFailure::Error(error.message))
    }

    async fn confine(
        &self,
        owner: &dyn TerminalOwner,
        argv: Vec<String>,
        policy: &SandboxPolicy,
        signal: Signal,
    ) -> Result<Vec<String>, TerminalFailure> {
        if policy.mode == TerminalSandboxMode::DangerFullAccess {
            return Ok(argv);
        }
        let Some(sandbox) = owner.sandbox() else {
            return Err(TerminalFailure::Error(format!(
                "Agent terminals in sandbox mode \"{}\" require a sandbox provider in the execution environment",
                policy.mode.as_str()
            )));
        };
        Ok(sandbox.confine(argv, policy.clone(), signal).await?)
    }

    fn terminal(&self, owner: &dyn TerminalOwner, id: &str) -> Result<Arc<BrowserTerminal>, TerminalFailure> {
        let owned = self.find_owner(&owner.session_id());
        let terminal = owned.as_ref().and_then(|owned| owned.terminal(id));
        let Some(terminal) = terminal else {
            return Err(TerminalFailure::Remote(RemoteFailure::Unavailable(
                "Terminal no longer exists in this Session".into(),
            )));
        };
        self.require_open(owned.as_ref().unwrap(), id)?;
        Ok(terminal)
    }

    fn require_open(&self, owner: &Owned, id: &str) -> Result<(), TerminalFailure> {
        if owner.closed(id) {
            return Err(TerminalFailure::Remote(RemoteFailure::Unavailable(
                "Terminal was closed in this Session".into(),
            )));
        }
        Ok(())
    }

    async fn spawn(
        &self,
        owner: &Arc<dyn TerminalOwner>,
        owned: &Arc<Owned>,
        id: &str,
        prepare: Box<dyn FnOnce(Signal) -> BoxFuture<'static, Result<TerminalLaunch, TerminalFailure>> + Send>,
        signal: Signal,
    ) -> Result<Arc<BrowserTerminal>, TerminalFailure> {
        let TerminalLaunch { argv, env, info, release } = prepare(signal.clone()).await?;
        let (subprocess, _) = self.execution(owner.as_ref())?;
        let handle = subprocess
            .spawn_terminal(TerminalSpawnSpec {
                argv,
                cwd: info.cwd.clone(),
                env,
                rows: info.rows.min(u16::MAX as u64) as u16,
                cols: info.cols.min(u16::MAX as u64) as u16,
                terminal_type: "xterm-256color".into(),
                shell_activity: true,
                grace_ms: self.config.dispose_grace_ms,
                signal: Some(signal.clone()),
            })
            .await
            .map_err(|error| TerminalFailure::Error(error.message))?;
        if !*signal.borrow() {
            return Ok(BrowserTerminal::new(
                handle,
                info,
                self.config.scrollback,
                self.config.max_buffered_bytes,
                release,
            ));
        }
        let error = TerminalFailure::Error(ABORTED.into());
        let inspect_handle = handle.clone();
        let cleanup_owned = Arc::downgrade(owned);
        let cleanup_id = id.to_string();
        let cleanup_controller = self.me.clone();
        let cleanup_session = owner.session_id();
        let log = self.log.clone();
        let cleanup = TerminalRetention::new(
            self.config.retention(),
            Arc::new(move || -> BoxFuture<'static, Result<Activity, String>> {
                let handle = inspect_handle.clone();
                Box::pin(async move { handle.inspect_activity().await.map(retention_activity) })
            }),
            Arc::new(move || -> BoxFuture<'static, Result<(), String>> {
                let handle: Arc<dyn TerminalHandle> = handle.clone();
                let release = release.clone();
                let owned = cleanup_owned.clone();
                let id = cleanup_id.clone();
                let controller = cleanup_controller.clone();
                let session = cleanup_session.clone();
                Box::pin(async move {
                    if let Some(owned) = owned.upgrade() {
                        owned.inner.lock().unwrap().closed_ids.insert(id.clone());
                    }
                    handle.terminate().await?;
                    if let Some(release) = release {
                        release().await;
                    }
                    if let Some(owned) = owned.upgrade() {
                        remove(&mut owned.inner.lock().unwrap().allocations, &id);
                    }
                    if let Some(controller) = controller.upgrade() {
                        controller.changed(&session);
                    }
                    Ok(())
                })
            }),
            Arc::new(move |error| log("error", &format!("Browser terminal allocation cleanup failed: {error}"))),
        );
        let failed = WebTerminalInfo {
            state: TerminalState::Failed,
            error: Some(error.message()),
            ..info
        };
        set(
            &mut owned.inner.lock().unwrap().allocations,
            id,
            Allocation {
                info: failed,
                cleanup: cleanup.clone(),
            },
        );
        self.changed(&owner.session_id());
        if let Err(cleanup_error) = cleanup.close().await {
            return Err(TerminalFailure::Error(format!(
                "Terminal allocation cleanup failed: {}; {cleanup_error}",
                error.message()
            )));
        }
        Err(error)
    }
}

fn retention_activity(activity: crate::plugins::subprocess_terminal::TerminalActivity) -> Activity {
    Activity {
        state: match activity.state {
            ActivityState::Idle => RetentionState::Idle,
            ActivityState::Busy => RetentionState::Busy,
            ActivityState::Unknown => RetentionState::Unknown,
        },
        revision: activity.revision,
    }
}

async fn wait_pending(mut pending: Pending) -> Result<Arc<BrowserTerminal>, TerminalFailure> {
    match pending.wait_for(Option::is_some).await {
        Ok(value) => value.clone().unwrap(),
        Err(_) => Err(TerminalFailure::Error("Terminal allocation was dropped".into())),
    }
}

async fn shared(mut cleanup: Shared) -> Result<(), String> {
    match cleanup.wait_for(Option::is_some).await {
        Ok(value) => value.clone().unwrap(),
        Err(_) => Err("Session terminal cleanup was dropped".into()),
    }
}

/// `watch`'s stream: whole roster sets until cancellation or controller disposal.
pub struct RosterWatch {
    controller: Arc<TerminalController>,
    session_id: String,
    key: u64,
    listener: Arc<Listener>,
    lifetime: Signal,
}

impl RosterWatch {
    /// The next roster set, or `None` when the stream ends.
    pub async fn next(&mut self) -> Option<Vec<WebTerminalInfo>> {
        loop {
            if *self.lifetime.borrow() {
                return None;
            }
            if self.listener.dirty.swap(false, Ordering::SeqCst) {
                return Some(self.controller.list(&self.session_id));
            }
            tokio::select! {
                _ = self.listener.wake.notified() => {}
                _ = super::terminal::abort_wait(&mut self.lifetime) => {}
            }
        }
    }
}

impl Drop for RosterWatch {
    fn drop(&mut self) {
        let mut state = self.controller.state.lock().unwrap();
        if let Some(listeners) = state.rosters.get_mut(&self.session_id) {
            listeners.retain(|(key, _)| *key != self.key);
            if listeners.is_empty() {
                state.rosters.remove(&self.session_id);
            }
        }
    }
}

/// `retain`'s stream items: `Ok(())` once for the hold, then the stream stays open.
pub use super::retention::Hold as RetentionHold;

impl From<HoldError> for TerminalFailure {
    fn from(error: HoldError) -> Self {
        match error {
            HoldError::Aborted => TerminalFailure::Error(ABORTED.into()),
            HoldError::Remote(failure) => TerminalFailure::Remote(failure),
        }
    }
}

/// `MarkedLines` re-export for agent consumers.
pub type ScreenLines = MarkedLines;
