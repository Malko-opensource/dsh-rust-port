// CHECK-CRATE OVERRIDE (core-shell only): shared terminal/mod.rs with startSend's active-send
// release ordered before the caller's `done` (radio to expC); drop once the shared file has it.
//! Port of `@deepseek-ai/dsh-terminal` (packages/terminal/terminal): the agent-owned persistent terminal registry
//! (`TerminalSessionService`, provided as `terminals`). Backends (bash, the visible panel) register by type; sessions
//! are owned by the agent that spawned them and closed with it.
//!
//! The Cordis parts are reached through [`OwnerHooks`]: `isLiveOwner` (`ctx.get('agents').get(id) === owner`) and
//! the owner's `ctx.effect` disposer. Owner identity is the agent object (`Arc` pointer identity of the `AgentRef`).
pub mod bash;

use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::BoxFuture;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::watch;

/// `TerminalErrorCode`.
pub const CODES: [&str; 15] = [
    "CLEANUP_FAILED",
    "DUPLICATE_BACKEND",
    "DUPLICATE_NAME",
    "FOREIGN_SESSION",
    "INIT_REJECTED",
    "NO_BACKEND",
    "NO_SANDBOX",
    "NO_SESSION",
    "OWNER_NOT_LIVE",
    "SEND_ACTIVE",
    "SERVICE_DISPOSING",
    "SESSION_CLOSING",
    "SESSION_EXITED",
    "STARTUP_EXITED",
    "STARTUP_TIMEOUT",
];

/// A thrown failure: `TerminalError` (with its code), `TerminalBackendCleanupError`, `AggregateError` or a plain
/// `Error`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalError {
    pub name: String,
    pub code: Option<String>,
    pub message: String,
    /// `TerminalBackendCleanupError.cleanupError`, or the members of an `AggregateError`.
    pub errors: Vec<TerminalError>,
}

impl TerminalError {
    pub fn coded(message: impl Into<String>, code: &str) -> Self {
        Self {
            name: "TerminalError".into(),
            code: Some(code.into()),
            message: message.into(),
            errors: Vec::new(),
        }
    }

    /// An error with its own `name` and no code (`AbortError`, `SubprocessError`, ...).
    pub fn named_error(name: &str, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            code: None,
            message: message.into(),
            errors: Vec::new(),
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            name: "Error".into(),
            code: None,
            message: message.into(),
            errors: Vec::new(),
        }
    }

    /// `new TerminalBackendCleanupError(spawnError, cleanupError)`.
    pub fn backend_cleanup(spawn: TerminalError, cleanup: TerminalError) -> Self {
        Self {
            name: "TerminalBackendCleanupError".into(),
            code: Some("CLEANUP_FAILED".into()),
            message: "PTY backend startup and cleanup both failed".into(),
            errors: vec![spawn, cleanup],
        }
    }

    pub fn aggregate(errors: Vec<TerminalError>, message: impl Into<String>) -> Self {
        Self {
            name: "AggregateError".into(),
            code: None,
            message: message.into(),
            errors,
        }
    }

    fn cleanup_error(&self) -> Option<TerminalError> {
        (self.name == "TerminalBackendCleanupError").then(|| self.errors.get(1).cloned()).flatten()
    }
}

impl std::fmt::Display for TerminalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// `TerminalSessionStatus`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionStatus {
    Running,
    Exited {
        exit_code: Option<i64>,
        signal: Option<String>,
    },
}

/// `TerminalWaitReason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitReason {
    StdinRead,
    InferredIdle,
    Timeout,
    SessionExit,
}

/// `TerminalSpawnRequest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpawnRequest {
    pub r#type: String,
    pub name: Option<String>,
    pub cwd: Option<String>,
}

/// `TerminalBackendSpawnSpec`.
#[derive(Clone)]
pub struct BackendSpawnSpec {
    pub session_id: String,
    pub owner: AgentRef,
    pub r#type: String,
    pub name: Option<String>,
    pub cwd: Option<String>,
    pub signal: Signal,
}

/// `TerminalSendRequest`.
#[derive(Clone)]
pub struct SendRequest {
    pub text: String,
    pub submit: bool,
    pub signal: Option<Signal>,
}

/// `TerminalSendResult`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendResult {
    pub viewport: String,
    pub wait_reason: WaitReason,
    pub session_status: SessionStatus,
    pub truncated: bool,
}

/// `TerminalSendOperation`.
pub trait SendOperation: Send + Sync {
    fn done(&self) -> BoxFuture<'static, Result<SendResult, TerminalError>>;
    /// `readOutput()`: the delta since the prior call and whether unread output was dropped.
    fn read_output(&self) -> (String, bool);
    fn cancel(&self) -> bool;
}

/// `TerminalReadRequest`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReadRequest {
    pub offset: Option<f64>,
    pub count: Option<f64>,
}

/// `TerminalReadResult`.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadResult {
    pub text: String,
    pub total_lines: f64,
    pub line_begin: f64,
    pub line_end: f64,
    pub truncated: bool,
}

/// `TerminalSessionSnapshot` (with `motd` for a spawn result).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionSnapshot {
    pub session_id: String,
    pub name: Option<String>,
    pub r#type: String,
    pub pid: Option<i64>,
    pub status: SessionStatus,
    pub motd: Option<String>,
}

/// `TerminalBackendSession`.
pub trait BackendSession: Send + Sync {
    fn motd(&self) -> String;
    fn pid(&self) -> Option<i64>;
    fn start_send(&self, request: SendRequest) -> Result<Arc<dyn SendOperation>, TerminalError>;
    fn read(&self, request: ReadRequest) -> Result<ReadResult, TerminalError>;
    /// Resolves with the target process group (`{ delivered: true, targetPgid }`).
    fn signal(&self, signal: &str) -> BoxFuture<'static, Result<i64, TerminalError>>;
    fn status(&self) -> SessionStatus;
    fn close(&self, reason: &str) -> BoxFuture<'static, Result<(), TerminalError>>;
}

/// `TerminalBackend`.
pub trait Backend: Send + Sync {
    fn r#type(&self) -> String;
    fn spawn(&self, spec: BackendSpawnSpec) -> BoxFuture<'static, Result<Arc<dyn BackendSession>, TerminalError>>;
}

/// The Cordis edges the service needs from the host.
#[derive(Clone)]
pub struct OwnerHooks {
    /// `ctx.get('agents')?.get(owner.id) === owner`.
    pub live: Arc<dyn Fn(&AgentRef) -> bool + Send + Sync>,
    /// `owner.ctx.effect(() => dispose)`: run `dispose` when the owner's context is disposed.
    pub on_dispose: Arc<dyn Fn(&AgentRef, Box<dyn FnOnce() -> BoxFuture<'static, ()> + Send>) + Send + Sync>,
}

fn key(owner: &AgentRef) -> usize {
    Arc::as_ptr(owner) as *const () as usize
}

type Shared = watch::Receiver<Option<Result<(), TerminalError>>>;

async fn shared(mut receiver: Shared) -> Result<(), TerminalError> {
    match receiver.wait_for(Option::is_some).await {
        Ok(value) => value.clone().unwrap(),
        Err(_) => Err(TerminalError::error("PTY session close was dropped")),
    }
}

struct Record {
    id: String,
    owner: AgentRef,
    name: Option<String>,
    r#type: String,
    session: Arc<dyn BackendSession>,
    active: Option<(u64, Arc<dyn SendOperation>)>,
    closing: Option<Shared>,
}

struct PendingSpawn {
    id: u64,
    owner: usize,
    abort: watch::Sender<bool>,
    settled: watch::Receiver<bool>,
    cleanup_failure: Option<TerminalError>,
}

#[derive(Default)]
struct State {
    backends: Vec<(String, u64, Arc<dyn Backend>)>,
    sessions: Vec<Record>,
    reserved_names: Vec<(usize, HashSet<String>)>,
    pending: Vec<PendingSpawn>,
    owner_cleanups: HashSet<usize>,
    disposed_owners: Vec<Weak<dyn crate::plugin_host::registries::AgentHandle>>,
    next_id: u64,
    next_token: u64,
    disposing: bool,
}

/// `TerminalSessionService`.
pub struct TerminalSessionService {
    me: Weak<TerminalSessionService>,
    hooks: OwnerHooks,
    state: Mutex<State>,
}

/// Unregisters a backend (`registerBackend`'s disposer).
pub struct BackendRegistration {
    service: Weak<TerminalSessionService>,
    r#type: String,
    token: u64,
}

impl BackendRegistration {
    pub fn dispose(self) {
        if let Some(service) = self.service.upgrade() {
            let mut state = service.state.lock().unwrap();
            state
                .backends
                .retain(|(kind, token, _)| !(kind == &self.r#type && *token == self.token));
        }
    }
}

impl TerminalSessionService {
    pub fn new(hooks: OwnerHooks) -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            me: me.clone(),
            hooks,
            state: Mutex::default(),
        })
    }

    pub fn arc(&self) -> Arc<Self> {
        self.me.upgrade().expect("TerminalSessionService is alive while called")
    }

    /// `registerBackend(backend)`.
    pub fn register_backend(&self, backend: Arc<dyn Backend>) -> Result<BackendRegistration, TerminalError> {
        let kind = backend.r#type();
        if kind.is_empty() {
            return Err(TerminalError::error("pty backend type must be non-empty"));
        }
        let mut state = self.state.lock().unwrap();
        if state.backends.iter().any(|(existing, _, _)| *existing == kind) {
            return Err(TerminalError::coded(
                format!("a PTY backend named \"{kind}\" is already registered"),
                "DUPLICATE_BACKEND",
            ));
        }
        state.next_token += 1;
        let token = state.next_token;
        state.backends.push((kind.clone(), token, backend));
        Ok(BackendRegistration {
            service: self.me.clone(),
            r#type: kind,
            token,
        })
    }

    /// `listBackends()`.
    pub fn list_backends(&self) -> Vec<String> {
        self.state.lock().unwrap().backends.iter().map(|(kind, _, _)| kind.clone()).collect()
    }

    fn is_live_owner(&self, owner: &AgentRef) -> bool {
        let disposed = self
            .state
            .lock()
            .unwrap()
            .disposed_owners
            .iter()
            .any(|weak| weak.as_ptr() as *const () as usize == key(owner));
        !disposed && (self.hooks.live)(owner)
    }

    fn ensure_owner_cleanup(&self, owner: &AgentRef) -> Result<(), TerminalError> {
        if !self.is_live_owner(owner) {
            return Err(TerminalError::coded(
                format!("agent \"{}\" is not the registered PTY owner", owner.id()),
                "OWNER_NOT_LIVE",
            ));
        }
        if !self.state.lock().unwrap().owner_cleanups.insert(key(owner)) {
            return Ok(());
        }
        let me = self.me.clone();
        let disposed = Arc::downgrade(owner);
        (self.hooks.on_dispose)(
            owner,
            Box::new(move || -> BoxFuture<'static, ()> {
                Box::pin(async move {
                    let (Some(me), Some(owner)) = (me.upgrade(), disposed.upgrade()) else {
                        return;
                    };
                    {
                        let mut state = me.state.lock().unwrap();
                        state.disposed_owners.push(Arc::downgrade(&owner));
                        state.owner_cleanups.remove(&key(&owner));
                    }
                    let _ = me.dispose_owned(&owner).await;
                })
            }),
        );
        Ok(())
    }

    fn reserve_name(&self, owner: &AgentRef, name: Option<&str>) -> Result<Option<(usize, String)>, TerminalError> {
        let Some(name) = name else {
            return Ok(None);
        };
        let mut state = self.state.lock().unwrap();
        let owner_key = key(owner);
        if state
            .sessions
            .iter()
            .any(|record| key(&record.owner) == owner_key && record.name.as_deref() == Some(name))
        {
            return Err(TerminalError::coded(
                format!("PTY session name \"{name}\" already exists for this owner"),
                "DUPLICATE_NAME",
            ));
        }
        let index = match state.reserved_names.iter().position(|(owner, _)| *owner == owner_key) {
            Some(index) => index,
            None => {
                state.reserved_names.push((owner_key, HashSet::new()));
                state.reserved_names.len() - 1
            }
        };
        if !state.reserved_names[index].1.insert(name.to_string()) {
            return Err(TerminalError::coded(
                format!("PTY session name \"{name}\" is already being created"),
                "DUPLICATE_NAME",
            ));
        }
        Ok(Some((owner_key, name.to_string())))
    }

    fn release_name(&self, reservation: Option<(usize, String)>) {
        let Some((owner, name)) = reservation else {
            return;
        };
        let mut state = self.state.lock().unwrap();
        if let Some(index) = state.reserved_names.iter().position(|(key, _)| *key == owner) {
            state.reserved_names[index].1.remove(&name);
            if state.reserved_names[index].1.is_empty() {
                state.reserved_names.remove(index);
            }
        }
    }

    /// `spawn(owner, request, signal)`.
    pub async fn spawn(
        &self,
        owner: &AgentRef,
        request: SpawnRequest,
        signal: Option<Signal>,
    ) -> Result<SessionSnapshot, TerminalError> {
        let aborted = |signal: &Option<Signal>| signal.as_ref().is_some_and(|signal| *signal.borrow());
        if self.state.lock().unwrap().disposing {
            return Err(TerminalError::coded("PTY service is disposing", "SERVICE_DISPOSING"));
        }
        if aborted(&signal) {
            return Err(abort_error());
        }
        self.ensure_owner_cleanup(owner)?;
        let backend = self
            .state
            .lock()
            .unwrap()
            .backends
            .iter()
            .find(|(kind, _, _)| *kind == request.r#type)
            .map(|(_, _, backend)| backend.clone());
        let Some(backend) = backend else {
            return Err(TerminalError::coded(
                format!("no PTY backend registered for \"{}\"", request.r#type),
                "NO_BACKEND",
            ));
        };
        if request.name.as_deref() == Some("") {
            return Err(TerminalError::error("PTY session name must be non-empty"));
        }
        let name = self.reserve_name(owner, request.name.as_deref())?;
        // reserveSpawn
        let (abort, reservation_signal) = watch::channel(false);
        let (settle, settled) = watch::channel(false);
        let pending_id = {
            let mut state = self.state.lock().unwrap();
            state.next_token += 1;
            let id = state.next_token;
            state.pending.push(PendingSpawn {
                id,
                owner: key(owner),
                abort,
                settled,
                cleanup_failure: None,
            });
            id
        };
        let backend_signal = match &signal {
            None => reservation_signal.clone(),
            Some(signal) => any_signal(vec![signal.clone(), reservation_signal.clone()]),
        };
        let session_id = {
            let mut state = self.state.lock().unwrap();
            state.next_id += 1;
            format!("pty-{}", state.next_id)
        };
        let spawned = backend
            .spawn(BackendSpawnSpec {
                session_id: session_id.clone(),
                owner: owner.clone(),
                r#type: request.r#type.clone(),
                name: request.name.clone(),
                cwd: request.cwd.clone(),
                signal: backend_signal,
            })
            .await;
        let mut cleanup_failure = None;
        let result = match spawned {
            Ok(session) => {
                let check = if aborted(&signal) {
                    Err(abort_error())
                } else if self.state.lock().unwrap().disposing {
                    Err(TerminalError::coded("PTY service is disposing", "SERVICE_DISPOSING"))
                } else if !self.is_live_owner(owner) {
                    Err(TerminalError::coded("PTY owner is no longer live", "OWNER_NOT_LIVE"))
                } else {
                    Ok(())
                };
                match check {
                    Ok(()) => {
                        let motd = session.motd();
                        let record = Record {
                            id: session_id.clone(),
                            owner: owner.clone(),
                            name: request.name.clone(),
                            r#type: request.r#type.clone(),
                            session,
                            active: None,
                            closing: None,
                        };
                        let mut snapshot = snapshot(&record);
                        snapshot.motd = Some(motd);
                        self.state.lock().unwrap().sessions.push(record);
                        Ok(snapshot)
                    }
                    Err(error) => {
                        let rollback = session.close("PTY spawn rolled back").await.err();
                        if let Some(rollback) = &rollback {
                            cleanup_failure = Some(rollback.clone());
                        }
                        self.fail_spawn(error, rollback, &signal, &reservation_signal)
                    }
                }
            }
            Err(error) => {
                if let Some(cleanup) = error.cleanup_error() {
                    cleanup_failure = Some(cleanup);
                }
                self.fail_spawn(error, None, &signal, &reservation_signal)
            }
        };
        // spawnReservation.release(cleanupFailure)
        {
            let mut state = self.state.lock().unwrap();
            if let Some(pending) = state.pending.iter_mut().find(|pending| pending.id == pending_id) {
                pending.cleanup_failure = cleanup_failure.clone();
            }
            if cleanup_failure.is_none() {
                state.pending.retain(|pending| pending.id != pending_id);
            }
        }
        settle.send_replace(true);
        self.release_name(name);
        result
    }

    fn fail_spawn(
        &self,
        error: TerminalError,
        rollback: Option<TerminalError>,
        signal: &Option<Signal>,
        reservation: &Signal,
    ) -> Result<SessionSnapshot, TerminalError> {
        let caller_aborted = signal.as_ref().is_some_and(|signal| *signal.borrow());
        let mut failure = error;
        if caller_aborted {
            failure = abort_error();
        } else if *reservation.borrow() {
            failure = self.reservation_reason();
        }
        if let Some(rollback) = rollback {
            if !caller_aborted {
                return Err(TerminalError::aggregate(
                    vec![failure, rollback],
                    "PTY spawn and rollback both failed",
                ));
            }
        }
        Err(failure)
    }

    /// The abort reason of a reservation (`OWNER_NOT_LIVE` for owner disposal, `SERVICE_DISPOSING` otherwise).
    fn reservation_reason(&self) -> TerminalError {
        if self.state.lock().unwrap().disposing {
            TerminalError::coded("PTY service is disposing", "SERVICE_DISPOSING")
        } else {
            TerminalError::coded("PTY owner is no longer live", "OWNER_NOT_LIVE")
        }
    }

    /// `hasOwnerActivity(owner)`.
    pub fn has_owner_activity(&self, owner: &AgentRef) -> bool {
        let state = self.state.lock().unwrap();
        state.pending.iter().any(|pending| pending.owner == key(owner))
            || state.sessions.iter().any(|record| key(&record.owner) == key(owner))
    }

    fn expect_owned<T>(
        &self,
        owner: &AgentRef,
        id: &str,
        with: impl FnOnce(&mut Record) -> Result<T, TerminalError>,
    ) -> Result<T, TerminalError> {
        let mut state = self.state.lock().unwrap();
        let Some(record) = state.sessions.iter_mut().find(|record| record.id == id) else {
            return Err(TerminalError::coded(format!("unknown PTY session {id}"), "NO_SESSION"));
        };
        if key(&record.owner) != key(owner) {
            return Err(TerminalError::coded(
                format!("PTY session {id} belongs to another agent"),
                "FOREIGN_SESSION",
            ));
        }
        with(record)
    }

    /// `startSend(owner, id, request)`.
    pub fn start_send(
        &self,
        owner: &AgentRef,
        id: &str,
        request: SendRequest,
    ) -> Result<Arc<dyn SendOperation>, TerminalError> {
        let session = self.expect_owned(owner, id, |record| {
            if record.closing.is_some() {
                return Err(TerminalError::coded(format!("PTY session {id} is closing"), "SESSION_CLOSING"));
            }
            if record.active.is_some() {
                return Err(TerminalError::coded(
                    format!("PTY session {id} already has an active send"),
                    "SEND_ACTIVE",
                ));
            }
            Ok(record.session.clone())
        })?;
        let operation = session.start_send(request)?;
        let token = {
            let mut state = self.state.lock().unwrap();
            state.next_token += 1;
            let token = state.next_token;
            if let Some(record) = state.sessions.iter_mut().find(|record| record.id == id) {
                record.active = Some((token, operation.clone()));
            }
            token
        };
        let me = self.me.clone();
        let done = operation.done();
        let id = id.to_string();
        {
            let me = me.clone();
            let id = id.clone();
            tokio::spawn(async move {
                let _ = done.await;
                release_send(&me, &id, token);
            });
        }
        // `operation.done.then(() => { record.active = undefined })` is
        // registered before the caller can await `done`, so the release runs
        // first: a caller that sends again right after `done` settles is not
        // refused with SEND_ACTIVE. The spawned release above covers callers
        // that never await `done`.
        Ok(Arc::new(ReleasedSend {
            inner: operation,
            service: me,
            id,
            token,
        }))
    }

    /// `read(owner, id, request)`.
    pub fn read(&self, owner: &AgentRef, id: &str, request: ReadRequest) -> Result<ReadResult, TerminalError> {
        let session = self.expect_owned(owner, id, |record| Ok(record.session.clone()))?;
        session.read(request)
    }

    /// `signal(owner, id, signal)`: the target process group.
    pub fn signal(&self, owner: &AgentRef, id: &str, signal: &str) -> BoxFuture<'static, Result<i64, TerminalError>> {
        match self.expect_owned(owner, id, |record| Ok(record.session.clone())) {
            Ok(session) => session.signal(signal),
            Err(error) => Box::pin(async move { Err(error) }),
        }
    }

    /// `kill(owner, id, reason)`: true when this call closed the session.
    pub async fn kill(&self, owner: &AgentRef, id: &str, reason: &str) -> Result<bool, TerminalError> {
        let (existing, session) =
            self.expect_owned(owner, id, |record| Ok((record.closing.clone(), record.session.clone())))?;
        if let Some(closing) = existing {
            let _ = shared(closing).await;
            return Ok(false);
        }
        let (tx, rx) = watch::channel(None);
        self.set_closing(id, Some(rx));
        let result = session.close(reason).await;
        tx.send_replace(Some(result.clone()));
        match result {
            Ok(()) => {
                self.state.lock().unwrap().sessions.retain(|record| record.id != id);
                Ok(true)
            }
            Err(error) => {
                self.set_closing(id, None);
                Err(error)
            }
        }
    }

    fn set_closing(&self, id: &str, closing: Option<Shared>) {
        let mut state = self.state.lock().unwrap();
        if let Some(record) = state.sessions.iter_mut().find(|record| record.id == id) {
            record.closing = closing;
        }
    }

    /// `list(owner)`.
    pub fn list(&self, owner: &AgentRef) -> Vec<SessionSnapshot> {
        let state = self.state.lock().unwrap();
        state
            .sessions
            .iter()
            .filter(|record| key(&record.owner) == key(owner))
            .map(snapshot)
            .collect()
    }

    async fn abort_pending(&self, owner: Option<usize>, _reason: &TerminalError) -> Result<(), TerminalError> {
        let pending: Vec<(u64, watch::Receiver<bool>)> = {
            let state = self.state.lock().unwrap();
            state
                .pending
                .iter()
                .filter(|pending| owner.is_none_or(|owner| pending.owner == owner))
                .map(|pending| {
                    pending.abort.send_replace(true);
                    (pending.id, pending.settled.clone())
                })
                .collect()
        };
        for (_, mut settled) in pending.iter().cloned() {
            let _ = settled.wait_for(|done| *done).await;
        }
        let ids: HashSet<u64> = pending.iter().map(|(id, _)| *id).collect();
        let mut state = self.state.lock().unwrap();
        let failures: Vec<TerminalError> = state
            .pending
            .iter()
            .filter(|pending| ids.contains(&pending.id))
            .filter_map(|pending| pending.cleanup_failure.clone())
            .collect();
        state.pending.retain(|pending| !ids.contains(&pending.id));
        if failures.is_empty() {
            Ok(())
        } else {
            Err(TerminalError::aggregate(failures, "failed to roll back unpublished PTY setup"))
        }
    }

    async fn abort_and_close(&self, owner: Option<usize>, reason: TerminalError, close_reason: &str) -> Result<(), TerminalError> {
        let mut failures = Vec::new();
        if let Err(error) = self.abort_pending(owner, &reason).await {
            failures.push(error);
        }
        let records: Vec<(String, Arc<dyn BackendSession>, Option<Shared>)> = {
            let state = self.state.lock().unwrap();
            state
                .sessions
                .iter()
                .filter(|record| owner.is_none_or(|owner| key(&record.owner) == owner))
                .map(|record| (record.id.clone(), record.session.clone(), record.closing.clone()))
                .collect()
        };
        let mut close_failures = Vec::new();
        for (id, session, closing) in records {
            let result = match closing {
                Some(closing) => shared(closing).await,
                None => {
                    let (tx, rx) = watch::channel(None);
                    self.set_closing(&id, Some(rx));
                    let result = session.close(close_reason).await;
                    tx.send_replace(Some(result.clone()));
                    if result.is_err() {
                        self.set_closing(&id, None);
                    }
                    result
                }
            };
            match result {
                Ok(()) => self.state.lock().unwrap().sessions.retain(|record| record.id != id),
                Err(error) => close_failures.push(error),
            }
        }
        if !close_failures.is_empty() {
            let count = close_failures.len();
            failures.push(TerminalError::aggregate(
                close_failures,
                format!("failed to close {count} PTY session(s)"),
            ));
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(TerminalError::aggregate(failures, "failed to clean up PTY lifecycle"))
        }
    }

    async fn dispose_owned(&self, owner: &AgentRef) -> Result<(), TerminalError> {
        let result = self
            .abort_and_close(
                Some(key(owner)),
                TerminalError::coded("PTY owner is no longer live", "OWNER_NOT_LIVE"),
                "PTY owner disposed",
            )
            .await;
        let owner_key = key(owner);
        self.state.lock().unwrap().reserved_names.retain(|(key, _)| *key != owner_key);
        result
    }

    /// The `pty teardown` disposer.
    pub async fn dispose_all(&self) -> Result<(), TerminalError> {
        self.state.lock().unwrap().disposing = true;
        let result = self
            .abort_and_close(
                None,
                TerminalError::coded("PTY service is disposing", "SERVICE_DISPOSING"),
                "PTY service disposed",
            )
            .await;
        let mut state = self.state.lock().unwrap();
        state.backends.clear();
        state.reserved_names.clear();
        state.pending.clear();
        state.owner_cleanups.clear();
        result
    }
}

fn snapshot(record: &Record) -> SessionSnapshot {
    SessionSnapshot {
        session_id: record.id.clone(),
        name: record.name.clone(),
        r#type: record.r#type.clone(),
        pid: record.session.pid(),
        status: record.session.status(),
        motd: None,
    }
}

/// Clear a session's active send if it is still `token`.
fn release_send(service: &Weak<TerminalSessionService>, id: &str, token: u64) {
    if let Some(me) = service.upgrade() {
        let mut state = me.state.lock().unwrap();
        if let Some(record) = state.sessions.iter_mut().find(|record| record.id == id) {
            if record.active.as_ref().is_some_and(|(active, _)| *active == token) {
                record.active = None;
            }
        }
    }
}

/// The operation `startSend` returns: its `done` releases the active send
/// before it settles for the caller.
struct ReleasedSend {
    inner: Arc<dyn SendOperation>,
    service: Weak<TerminalSessionService>,
    id: String,
    token: u64,
}

impl SendOperation for ReleasedSend {
    fn done(&self) -> BoxFuture<'static, Result<SendResult, TerminalError>> {
        let done = self.inner.done();
        let (service, id, token) = (self.service.clone(), self.id.clone(), self.token);
        Box::pin(async move {
            let result = done.await;
            release_send(&service, &id, token);
            result
        })
    }
    fn read_output(&self) -> (String, bool) {
        self.inner.read_output()
    }
    fn cancel(&self) -> bool {
        self.inner.cancel()
    }
}

fn abort_error() -> TerminalError {
    TerminalError {
        name: "AbortError".into(),
        code: None,
        message: "This operation was aborted".into(),
        errors: Vec::new(),
    }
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

#[cfg(test)]
mod tests;
