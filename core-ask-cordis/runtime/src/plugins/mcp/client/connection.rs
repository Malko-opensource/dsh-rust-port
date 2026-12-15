//! Connection supervisor (connection.ts): owns the client/transport
//! generations of one instance, keeps the tool registry in sync with the
//! live generation, and restarts a lost connection with bounded
//! exponential backoff. Everything here runs on the MCP thread.
use super::config::{Config, ReconnectPolicy};
use super::diagnostic::{event_stream_refused, mcp_request_error, session_rejected, SESSION_EXPIRED};
use super::generation::{with_deadline, CloseResult, Generation};
use super::server_context::{ResourceProvider, ResourceRequest, ServerContext};
use super::status::{Disposer, Status, StatusCell};
use super::templates::Binding;
use super::tool_loading::ToolLoader;
use super::tools::{sync_tools, BridgeOptions, Disposers, Recovery, Replacement, Sends};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::credentials::ReferenceUpdated;
use crate::plugins::mcp::wire::client::{Client, ClientOptions, RequestOptions};
use crate::plugins::mcp::wire::error::{ErrorValue, Mark};
use crate::plugins::mcp::wire::runtime;
use crate::plugins::mcp::wire::signal::AbortSignal;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Duration;
use tokio::sync::watch;

/// Epoch milliseconds (`Date.now()`).
pub fn now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as f64)
        .unwrap_or_default()
}

/// A settled background task (`Promise<void>`).
#[derive(Clone)]
pub struct Task(watch::Receiver<bool>);

impl Task {
    pub fn done() -> Self {
        Task(watch::channel(true).1)
    }

    pub fn spawn(future: impl std::future::Future<Output = ()> + Send + 'static) -> Self {
        let (sender, receiver) = watch::channel(false);
        runtime::spawn(async move {
            future.await;
            sender.send_replace(true);
        });
        Task(receiver)
    }

    pub async fn wait(&self) {
        let mut receiver = self.0.clone();
        let _ = receiver.wait_for(|done| *done).await;
    }
}

/// `ConnectionOutcome`, resolved once.
#[derive(Clone)]
pub struct Readiness(Arc<watch::Sender<Option<Option<ErrorValue>>>>);

impl Readiness {
    fn new() -> Self {
        Readiness(Arc::new(watch::channel(None).0))
    }

    fn resolve(&self, error: Option<ErrorValue>) {
        self.0.send_if_modified(|slot| {
            if slot.is_none() {
                *slot = Some(error);
                true
            } else {
                false
            }
        });
    }

    /// The first attempt's error, once settled.
    pub async fn wait(&self) -> Option<ErrorValue> {
        let mut receiver = self.0.subscribe();
        let settled = match receiver.wait_for(Option::is_some).await {
            Ok(value) => value.clone().flatten(),
            Err(_) => Some(ErrorValue::plain("MCP client disposed")),
        };
        settled
    }

    /// A blocking wait from a thread that is not the MCP thread.
    pub fn subscribe(&self) -> watch::Receiver<Option<Option<ErrorValue>>> {
        self.0.subscribe()
    }
}

/// One connection generation and the supervisor's facts about it.
pub struct Record {
    pub wire: Arc<Generation>,
    connected_at: Mutex<Option<f64>>,
    expired: Mutex<Option<Replacement>>,
}

impl Record {
    fn connected_at(&self) -> Option<f64> {
        *self.connected_at.lock().unwrap()
    }
    fn expired(&self) -> bool {
        self.expired.lock().unwrap().is_some()
    }
}

#[derive(Default)]
struct State {
    current: Option<Arc<Record>>,
    binding_value: Option<Value>,
    disposed: bool,
    server_instructions: String,
    disposers: Disposers,
    sends: Option<Sends>,
    reconnect_timer: Option<tokio::task::JoinHandle<()>>,
    failed_attempts: u64,
    closure_failure: Option<CloseResult>,
    checking_credentials: Option<Task>,
    credentials_dirty: bool,
    settling: Option<Task>,
}

/// The supervisor of one instance (`startConnection`'s closure).
pub struct Supervisor {
    ctx: Context,
    config: Config,
    policy: ReconnectPolicy,
    status: Arc<StatusCell>,
    binding: Arc<Binding>,
    label: String,
    lifetime: AbortSignal,
    pub readiness: Readiness,
    loader: Option<Arc<ToolLoader>>,
    state: Mutex<State>,
    sync_lock: Arc<tokio::sync::Mutex<()>>,
    me: Weak<Supervisor>,
}

fn same(a: &Option<Arc<Record>>, b: &Arc<Record>) -> bool {
    a.as_ref().is_some_and(|a| Arc::ptr_eq(a, b))
}

impl Supervisor {
    fn diagnostic(&self, error: &ErrorValue, operation: &str) -> String {
        self.binding.diagnostic(error, operation)
    }

    fn is_current(&self, record: &Arc<Record>) -> bool {
        let state = self.state.lock().unwrap();
        !state.disposed && same(&state.current, record) && !record.wire.lifetime.aborted()
    }

    fn is_stopped(&self) -> bool {
        let state = self.state.lock().unwrap();
        state.disposed || state.closure_failure.is_some()
    }

    fn set_settling(&self, task: Task) {
        self.state.lock().unwrap().settling = Some(task);
    }

    fn stop_timers(&self) {
        if let Some(timer) = self.state.lock().unwrap().reconnect_timer.take() {
            timer.abort();
        }
    }

    fn tool_count(&self) -> usize {
        match &self.loader {
            Some(loader) => loader.size(),
            None => self.state.lock().unwrap().disposers.len(),
        }
    }

    /// `clearTools()`.
    fn clear_tools(&self) {
        let disposers = {
            let mut state = self.state.lock().unwrap();
            state.sends = None;
            state.server_instructions.clear();
            std::mem::take(&mut state.disposers)
        };
        for (_, dispose) in disposers {
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dispose())).is_err() {
                let error = ErrorValue::plain("tool cleanup panicked");
                let failure = CloseResult {
                    cleanup_error: Some(self.diagnostic(&error, "tool cleanup")),
                    ..self.status.closure()
                };
                self.state.lock().unwrap().closure_failure = Some(failure.clone());
                self.status.record_closure(failure);
                self.ctx.warn(format!("{}: tool cleanup failed: {}", self.label, self.diagnostic(&error, "tool cleanup")));
            }
        }
    }

    /// `close(record, reason)`: true when closure is confirmed and clean.
    async fn close(&self, record: &Arc<Record>, reason: Option<ErrorValue>) -> bool {
        let result = record.wire.close(reason).await;
        let (failure, disposed) = {
            let mut state = self.state.lock().unwrap();
            if !result.clean() && state.closure_failure.is_none() {
                state.closure_failure = Some(result.clone());
            }
            (state.closure_failure.clone(), state.disposed)
        };
        self.status.record_closure(failure.clone().unwrap_or(result));
        if let Some(failure) = &failure {
            if !disposed {
                let message = failure.cleanup_error.clone().unwrap_or_default();
                self.status.update(Status::Failed {
                    reason: "unclosed-generation",
                    last_error: Some(message.clone()),
                });
                self.readiness.resolve(Some(ErrorValue::plain(message)));
            }
        }
        failure.is_none()
    }

    /// `enqueueSync(record)`.
    async fn enqueue_sync(self: &Arc<Self>, record: &Arc<Record>) -> Result<(), ErrorValue> {
        let _turn = self.sync_lock.clone().lock_owned().await;
        if !self.is_current(record) {
            return Ok(());
        }
        let this = self.clone();
        let target = record.clone();
        record
            .wire
            .run(
                move |signal| async move {
                    let previous = this.state.lock().unwrap().disposers.clone();
                    let weak_record = Arc::downgrade(&target);
                    let recovery = {
                        let refusal_this = Arc::downgrade(&this);
                        let refusal_record = weak_record.clone();
                        let publish_this = Arc::downgrade(&this);
                        Recovery {
                            refusal: Arc::new(move |error| {
                                let (this, record) = (refusal_this.upgrade()?, refusal_record.upgrade()?);
                                this.refusal(&record, error)
                            }),
                            publish: Arc::new(move |sends| {
                                if let Some(this) = publish_this.upgrade() {
                                    this.state.lock().unwrap().sends = Some(sends);
                                }
                            }),
                        }
                    };
                    let redact: Option<Arc<dyn Fn(&str) -> String + Send + Sync>> = if this.binding.redacting() {
                        let binding = this.binding.clone();
                        Some(Arc::new(move |text: &str| binding.redact(text)))
                    } else {
                        None
                    };
                    let options = BridgeOptions {
                        server_name: this.config.server_name.clone(),
                        tool_call_timeout_ms: this.config.tool_call_timeout_ms,
                        signal,
                        redact,
                        loader: this.loader.clone(),
                        registrar: this.status.clone(),
                        recovery: Some(recovery),
                    };
                    let eligible_this = this.clone();
                    let eligible_record = target.clone();
                    let outcome = sync_tools(&target.wire.client, &this.ctx, &options, previous, move || {
                        eligible_this.is_current(&eligible_record)
                    })
                    .await;
                    match outcome {
                        Ok(disposers) => {
                            this.state.lock().unwrap().disposers = disposers;
                            Ok(())
                        }
                        Err((error, kept)) => {
                            if !kept.is_empty() || error.mark == Mark::Registration {
                                this.state.lock().unwrap().disposers = kept;
                            }
                            Err(error)
                        }
                    }
                },
                None,
            )
            .await
    }

    /// `scheduleReconnect(error, connectedAt)`.
    fn schedule_reconnect(self: &Arc<Self>, error: String, connected_at: Option<f64>) {
        if self.is_stopped() {
            return;
        }
        if !self.policy.enabled {
            let message = if connected_at.is_some() {
                "connection lost and reconnect is disabled — registered tools will fail until an HMR reload or Host restart"
            } else {
                "connection failed and reconnect is disabled — no tools were registered; reload the plugin or restart the Host to connect"
            };
            self.status.update(Status::Failed {
                reason: "reconnect-disabled",
                last_error: Some(error),
            });
            self.ctx.warn(format!("{}: {message}", self.label));
            return;
        }
        let attempts = {
            let mut state = self.state.lock().unwrap();
            if connected_at.is_some_and(|at| now_ms() - at >= self.policy.max_delay_ms) {
                state.failed_attempts = 0;
            }
            state.failed_attempts += 1;
            state.failed_attempts
        };
        if attempts as f64 > self.policy.max_attempts {
            let this = self.clone();
            Task::spawn(async move {
                let _turn = this.sync_lock.clone().lock_owned().await;
                this.clear_tools();
            });
            self.status.update(Status::Failed {
                reason: "gave-up",
                last_error: Some(error),
            });
            self.ctx.warn(format!(
                "{}: giving up after {} consecutive failed reconnect attempts — tools unregistered; reload the plugin or restart the Host to reconnect",
                self.label,
                crate::plugins::mcp::wire::js_json::number_text(self.policy.max_attempts)
            ));
            return;
        }
        let delay = self
            .policy
            .max_delay_ms
            .min(self.policy.initial_delay_ms * 2f64.powi(attempts as i32 - 1));
        let action = if connected_at.is_some() {
            "connection lost; reconnecting"
        } else {
            "connection failed; retrying"
        };
        let delay_text = crate::plugins::mcp::wire::js_json::number_text(delay);
        self.ctx.warn(format!(
            "{}: {action} in {delay_text}ms (attempt {attempts}/{})",
            self.label,
            crate::plugins::mcp::wire::js_json::number_text(self.policy.max_attempts)
        ));
        self.status.update(Status::Reconnecting {
            attempt: attempts,
            max_attempts: self.policy.max_attempts,
            next_retry_at_ms: now_ms() + delay,
            last_error: error,
        });
        let this = Arc::downgrade(self);
        let timer = runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(delay as u64)).await;
            let Some(this) = this.upgrade() else { return };
            let expired = {
                let mut state = this.state.lock().unwrap();
                state.reconnect_timer = None;
                state.current.clone()
            };
            let next = this.clone();
            this.set_settling(Task::spawn(async move {
                if let Some(expired) = expired {
                    next.release(&expired).await;
                }
                next.connect_generation().await;
            }));
        });
        self.state.lock().unwrap().reconnect_timer = Some(timer);
    }

    /// `lost(record, error, reason)`.
    fn lost(self: &Arc<Self>, record: &Arc<Record>, error: String, reason: Option<ErrorValue>) {
        if !self.is_current(record) || record.expired() {
            return;
        }
        self.state.lock().unwrap().current = None;
        let this = self.clone();
        let record = record.clone();
        self.set_settling(Task::spawn(async move {
            let confirmed = this.close(&record, reason).await;
            this.readiness.resolve(Some(ErrorValue::plain(error.clone())));
            if confirmed {
                this.schedule_reconnect(error, record.connected_at());
            }
        }));
    }

    /// `release(record)`: close a generation whose session expired.
    async fn release(&self, record: &Arc<Record>) {
        self.state.lock().unwrap().current = None;
        self.close(record, Some(ErrorValue::local(SESSION_EXPIRED, "MCP_CONNECTION_CLOSED"))).await;
    }

    /// `replacement()`: the outcome of the attempt that follows a lost connection.
    fn replacement(self: &Arc<Self>) -> Replacement {
        let (sender, receiver) = watch::channel(None);
        let sender = Arc::new(sender);
        let attempted = Arc::new(Mutex::new(false));
        let stop: Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>> = Arc::default();
        let settle = {
            let sender = sender.clone();
            let stop = stop.clone();
            let this = Arc::downgrade(self);
            Arc::new(move |connected: bool| {
                if let Some(stop) = stop.lock().unwrap().take() {
                    stop();
                }
                let sends = if connected {
                    this.upgrade().and_then(|this| this.state.lock().unwrap().sends.clone())
                } else {
                    None
                };
                sender.send_if_modified(|slot| {
                    if slot.is_none() {
                        *slot = Some(sends.clone());
                        true
                    } else {
                        false
                    }
                });
            })
        };
        let listener_settle = settle.clone();
        let dispose = self.status.on_change(Arc::new(move |next: &Status| match next {
            Status::Connecting { .. } => *attempted.lock().unwrap() = true,
            Status::Reconnecting { .. } if !*attempted.lock().unwrap() => {}
            other => listener_settle(matches!(other, Status::Connected { .. })),
        }));
        *stop.lock().unwrap() = Some(Box::new(dispose));
        let lifetime = self.lifetime.clone();
        let cancel = settle.clone();
        let mut watcher = receiver.clone();
        runtime::spawn(async move {
            tokio::select! {
                _ = lifetime.wait() => cancel(false),
                _ = watcher.wait_for(Option::is_some) => {}
            }
        });
        receiver
    }

    /// `refusal(record, error)`.
    fn refusal(&self, record: &Arc<Record>, error: &ErrorValue) -> Option<Replacement> {
        let expired = record.expired.lock().unwrap().clone()?;
        session_rejected(error).then_some(expired)
    }

    /// `requestCredentialRefresh()`.
    fn request_credential_refresh(self: &Arc<Self>) {
        if self.is_stopped() {
            return;
        }
        let start = {
            let mut state = self.state.lock().unwrap();
            state.credentials_dirty = true;
            state.checking_credentials.is_none()
        };
        if !start {
            return;
        }
        let this = self.clone();
        let task = Task::spawn(async move {
            let outcome = this.clone().check_credentials().await;
            if let Err(error) = outcome {
                if !this.state.lock().unwrap().disposed {
                    this.ctx.warn(format!(
                        "{}: credential refresh failed: {}",
                        this.label,
                        this.diagnostic(&error, "credential refresh")
                    ));
                }
            }
            let again = {
                let mut state = this.state.lock().unwrap();
                state.checking_credentials = None;
                state.credentials_dirty
            };
            if again {
                this.request_credential_refresh();
            }
        });
        let mut state = self.state.lock().unwrap();
        if state.checking_credentials.is_none() {
            state.checking_credentials = Some(task);
        }
    }

    async fn check_credentials(self: Arc<Self>) -> Result<(), ErrorValue> {
        loop {
            {
                let mut state = self.state.lock().unwrap();
                if !state.credentials_dirty || state.disposed || state.closure_failure.is_some() {
                    return Ok(());
                }
                state.credentials_dirty = false;
            }
            let next = match self.binding.resolve(&self.lifetime).await {
                Ok(config) => Some(config),
                Err(error) if matches!(error.mark, Mark::MissingTemplate | Mark::AuthorizationRequired(_)) => None,
                Err(error) => return Err(error),
            };
            let next_value = match &next {
                Some(config) => json!({"config": config.json}),
                None => json!({}),
            };
            let (record, attempt) = {
                let mut state = self.state.lock().unwrap();
                if state.disposed || state.binding_value.as_ref() == Some(&next_value) {
                    continue;
                }
                if let Some(timer) = state.reconnect_timer.take() {
                    timer.abort();
                }
                (state.current.take(), state.settling.clone())
            };
            if let Some(record) = record {
                self.close(&record, None).await;
            }
            if let Some(attempt) = attempt {
                attempt.wait().await;
            }
            drop(self.sync_lock.clone().lock_owned().await);
            self.stop_timers();
            self.clear_tools();
            if self.is_stopped() {
                self.readiness
                    .resolve(Some(ErrorValue::plain("MCP credential refresh cleanup is incomplete")));
                return Ok(());
            }
            {
                let mut state = self.state.lock().unwrap();
                state.failed_attempts = 0;
                state.binding_value = Some(next_value);
            }
            let this = self.clone();
            self.set_settling(Task::spawn(async move { this.connect_generation().await }));
        }
    }

    /// `connectGeneration()`.
    fn connect_generation(self: Arc<Self>) -> BoxFuture<'static, ()> {
        Box::pin(async move {
            if self.is_stopped() {
                return;
            }
            let slot: Arc<OnceLock<Weak<Record>>> = Arc::default();
            let refresh_this = Arc::downgrade(&self);
            let refresh_slot = slot.clone();
            let client = Client::new(ClientOptions {
                name: "dsh-mcp-client".into(),
                version: "0.0.1".into(),
                tools_changed: Some(Arc::new(move || {
                    let (Some(this), Some(record)) = (
                        refresh_this.upgrade(),
                        refresh_slot.get().and_then(Weak::upgrade),
                    ) else {
                        return;
                    };
                    runtime::spawn(async move { this.refresh_tools(record).await });
                })),
            });
            let binding = self.binding.clone();
            let wire = Generation::new(
                client.clone(),
                self.config.close_timeout_ms,
                Arc::new(move |error| binding.diagnostic(error, "cleanup")),
            );
            let record = Arc::new(Record {
                wire,
                connected_at: Mutex::new(None),
                expired: Mutex::new(None),
            });
            let _ = slot.set(Arc::downgrade(&record));
            let attempts = {
                let mut state = self.state.lock().unwrap();
                state.current = Some(record.clone());
                state.failed_attempts
            };
            self.status.opened();
            self.status.update(Status::Connecting { attempt: attempts });
            {
                let this = Arc::downgrade(&self);
                let target = Arc::downgrade(&record);
                client.set_on_close(Arc::new(move || {
                    let (Some(this), Some(record)) = (this.upgrade(), target.upgrade()) else { return };
                    if record.connected_at().is_some() {
                        this.lost(&record, "connection closed".into(), None);
                    }
                }));
            }
            {
                let this = Arc::downgrade(&self);
                let target = Arc::downgrade(&record);
                client.set_on_error(Arc::new(move |error| {
                    let (Some(this), Some(record)) = (this.upgrade(), target.upgrade()) else { return };
                    this.on_client_error(&record, error);
                }));
            }
            let outcome = self.clone().attempt(&record).await;
            if let Err(error) = outcome {
                {
                    let mut state = self.state.lock().unwrap();
                    if !same(&state.current, &record) {
                        return;
                    }
                    state.current = None;
                }
                let confirmed = self.close(&record, None).await;
                self.readiness.resolve(Some(if self.binding.redacting() {
                    ErrorValue::plain(self.diagnostic(&error, "startup"))
                } else {
                    error.clone()
                }));
                if self.state.lock().unwrap().disposed || !confirmed {
                    return;
                }
                if error.mark == Mark::MissingTemplate {
                    self.state.lock().unwrap().binding_value = Some(json!({}));
                    self.status.update(Status::WaitingCredentials {
                        last_error: self.diagnostic(&error, "credential resolution"),
                    });
                    return;
                }
                self.ctx.warn(format!(
                    "{}: connection attempt failed: {}",
                    self.label,
                    self.diagnostic(&error, "startup")
                ));
                let text = self.diagnostic(&error, "startup");
                self.schedule_reconnect(text, None);
            }
        })
    }

    fn on_client_error(self: &Arc<Self>, record: &Arc<Record>, error: ErrorValue) {
        let session = record.wire.client.transport().and_then(|transport| transport.session_id());
        if record.connected_at().is_some() && session.is_some() {
            if session_rejected(&error) {
                if !self.is_current(record) || record.expired() {
                    return;
                }
                *record.expired.lock().unwrap() = Some(self.replacement());
                self.schedule_reconnect("server session expired".into(), record.connected_at());
                let needs_timer = self.state.lock().unwrap().reconnect_timer.is_none();
                if needs_timer {
                    let this = self.clone();
                    let target = record.clone();
                    let timer = runtime::spawn(async move {
                        tokio::task::yield_now().await;
                        this.state.lock().unwrap().reconnect_timer = None;
                        let next = this.clone();
                        this.set_settling(Task::spawn(async move { next.release(&target).await }));
                    });
                    self.state.lock().unwrap().reconnect_timer = Some(timer);
                }
                return;
            }
            if event_stream_refused(&error) {
                let client = record.wire.client.clone();
                let wire = record.wire.clone();
                let timeout = self.config.tool_call_timeout_ms;
                runtime::spawn(async move {
                    let _ = wire
                        .run(
                            move |signal| async move {
                                client
                                    .ping(RequestOptions {
                                        timeout_ms: Some(timeout as u64),
                                        signal: Some(signal),
                                    })
                                    .await
                            },
                            None,
                        )
                        .await;
                });
            }
        }
        // OAuth failures (`oauthFailure`) cannot occur: OAuth configurations are refused.
    }

    async fn refresh_tools(self: Arc<Self>, record: Arc<Record>) {
        if !self.is_current(&record) {
            return;
        }
        match self.enqueue_sync(&record).await {
            Ok(()) => {
                if self.is_current(&record) && !record.expired() {
                    if let Some(connected_at) = record.connected_at() {
                        self.status.update(Status::Connected {
                            tool_count: self.tool_count(),
                            connected_at,
                        });
                    }
                }
            }
            Err(error) => {
                if error.mark == Mark::Registration {
                    self.lost(&record, self.diagnostic(&error, "tool synchronization"), None);
                } else if self.is_current(&record) && !record.expired() {
                    self.ctx.warn(format!(
                        "{}: tool re-sync failed: {}",
                        self.label,
                        self.diagnostic(&error, "tool synchronization")
                    ));
                }
            }
        }
    }

    /// The try-block of `connectGeneration`.
    async fn attempt(self: Arc<Self>, record: &Arc<Record>) -> Result<(), ErrorValue> {
        let started_at = now_ms();
        let startup = self.config.startup_timeout_ms;
        let remaining = move || startup.map(|budget| budget - (now_ms() - started_at));
        let binding = self.binding.clone();
        let resolved = record
            .wire
            .run(move |signal| async move { binding.resolve(&signal).await }, remaining())
            .await?;
        self.state.lock().unwrap().binding_value = Some(json!({"config": resolved.json}));
        record.wire.connect(&resolved, remaining()).await?;
        if !self.is_current(record) {
            return Ok(());
        }
        let text = record.wire.client.instructions().unwrap_or_default();
        let text = text.trim_end_matches(|c: char| crate::plugins::mcp::wire::js_trim(&c.to_string()).is_empty());
        let instructions = if text.is_empty() {
            String::new()
        } else {
            format!("### MCP server: {}\n\n{text}", self.config.server_name)
        };
        if instructions.len() as f64 > self.config.max_instruction_bytes {
            return Err(ErrorValue::local(
                format!(
                    "{}: server instructions exceed maxInstructionBytes ({})",
                    self.label,
                    crate::plugins::mcp::wire::js_json::number_text(self.config.max_instruction_bytes)
                ),
                "MCP_INSTRUCTIONS_TOO_LARGE",
            ));
        }
        let this = self.clone();
        let target = record.clone();
        let sync = runtime::spawn(async move { this.enqueue_sync(&target).await });
        let sync = async move { sync.await.unwrap_or_else(|error| Err(ErrorValue::plain(error.to_string()))) };
        match remaining() {
            None => sync.await?,
            Some(budget) => with_deadline(sync, budget, &format!("{}: startup timed out", self.label)).await?,
        }
        if !self.is_current(record) {
            return Ok(());
        }
        record.wire.assert_open()?;
        let connected_at = now_ms();
        let attempts = {
            let mut state = self.state.lock().unwrap();
            state.server_instructions = instructions;
            state.failed_attempts
        };
        *record.connected_at.lock().unwrap() = Some(connected_at);
        self.status.update(Status::Connected {
            tool_count: self.tool_count(),
            connected_at,
        });
        self.readiness.resolve(None);
        if attempts > 0 {
            self.ctx.warn(format!(
                "{}: reconnected and re-synced tools (attempt {attempts}/{})",
                self.label,
                crate::plugins::mcp::wire::js_json::number_text(self.policy.max_attempts)
            ));
        }
        Ok(())
    }

    /// `dispose()`.
    pub async fn dispose(self: Arc<Self>) {
        let record = {
            let mut state = self.state.lock().unwrap();
            state.disposed = true;
            state.current.take()
        };
        self.readiness.resolve(Some(ErrorValue::plain("MCP client disposed")));
        self.lifetime.abort(ErrorValue::plain("MCP client disposed"));
        self.stop_timers();
        if let Some(record) = record {
            self.close(&record, None).await;
        }
        let (settling, checking) = {
            let state = self.state.lock().unwrap();
            (state.settling.clone(), state.checking_credentials.clone())
        };
        let sync_lock = self.sync_lock.clone();
        let settled = async move {
            if let Some(task) = settling {
                task.wait().await;
            }
            drop(sync_lock.lock_owned().await);
            if let Some(task) = checking {
                task.wait().await;
            }
            Ok::<(), ErrorValue>(())
        };
        if let Err(error) = with_deadline(settled, self.config.close_timeout_ms, "MCP cleanup did not settle").await {
            let failure = CloseResult {
                cleanup_error: Some(self.diagnostic(&error, "cleanup")),
                ..self.status.closure()
            };
            let mut state = self.state.lock().unwrap();
            if state.closure_failure.is_none() {
                state.closure_failure = Some(failure);
            }
        }
        self.clear_tools();
        let result = self
            .state
            .lock()
            .unwrap()
            .closure_failure
            .clone()
            .unwrap_or_else(|| self.status.closure());
        self.status.record_closure(result.clone());
        self.status.update(Status::Closed { result: result.clone() });
        if !result.clean() {
            self.ctx.warn(format!("{}: cleanup incomplete", self.label));
        }
    }

    /// `resources.request(request, exec)`.
    async fn resource_request(self: Arc<Self>, request: ResourceRequest, exec: AbortSignal) -> Result<Value, ErrorValue> {
        let record = self.state.lock().unwrap().current.clone();
        let Some(record) = record.filter(|record| record.connected_at().is_some()) else {
            return Err(ErrorValue::tool(
                format!("{}: server is disconnected", self.label),
                "MCP_SERVER_UNAVAILABLE",
            ));
        };
        let client = record.wire.client.clone();
        let timeout = self.config.tool_call_timeout_ms;
        let method = request.method();
        let caller = exec.clone();
        let outcome = record
            .wire
            .run(
                move |signal| async move {
                    let options = RequestOptions {
                        timeout_ms: Some(timeout as u64),
                        signal: Some(AbortSignal::any(&[signal, caller])),
                    };
                    let listable = client.server_capabilities().and_then(|caps| caps.get("resources").cloned()).is_some();
                    match request {
                        ResourceRequest::List { cursor } => {
                            if listable {
                                client.list_resources(cursor, options).await
                            } else {
                                Ok(json!({"resources": []}))
                            }
                        }
                        ResourceRequest::Templates { cursor } => {
                            if listable {
                                client.list_resource_templates(cursor, options).await
                            } else {
                                Ok(json!({"resourceTemplates": []}))
                            }
                        }
                        ResourceRequest::Read { uri } => client.read_resource(&uri, options).await,
                    }
                },
                None,
            )
            .await;
        match outcome {
            Ok(value) => Ok(value),
            Err(error) => {
                exec.throw_if_aborted()?;
                if self.refusal(&record, &error).is_some() {
                    return Err(super::diagnostic::session_refused());
                }
                let binding = self.binding.clone();
                let redact = move |text: &str| binding.redact(text);
                let redactor: Option<&dyn Fn(&str) -> String> = if self.binding.redacting() { Some(&redact) } else { None };
                Err(mcp_request_error(&error, method, redactor))
            }
        }
    }
}

struct Resources(Weak<Supervisor>);

impl ResourceProvider for Resources {
    fn request(&self, request: ResourceRequest, signal: AbortSignal) -> BoxFuture<'static, Result<Value, ErrorValue>> {
        let supervisor = self.0.upgrade();
        Box::pin(async move {
            match supervisor {
                Some(supervisor) => supervisor.resource_request(request, signal).await,
                None => Err(ErrorValue::tool("MCP server is unloaded", "MCP_SERVER_UNAVAILABLE")),
            }
        })
    }
}

impl ServerContext for Supervisor {
    fn resources(&self) -> Arc<dyn ResourceProvider> {
        Arc::new(Resources(self.me.clone()))
    }

    fn instructions(&self) -> String {
        self.state.lock().unwrap().server_instructions.clone()
    }
}

/// `startConnection(ctx, config, policy, status)`: the first attempt starts
/// on the MCP thread right away.
pub fn start_connection(
    ctx: &Context,
    config: &Config,
    policy: ReconnectPolicy,
    status: Arc<StatusCell>,
) -> Result<Arc<Supervisor>, ErrorValue> {
    let binding = Binding::new(ctx, config)?;
    let loader = if config.on_demand {
        Some(
            ToolLoader::new(ctx, &config.server_name, config.catalog_description_max_length, status.clone())
                .map_err(ErrorValue::plain)?,
        )
    } else {
        None
    };
    let supervisor = Arc::new_cyclic(|me| Supervisor {
        ctx: ctx.clone(),
        config: config.clone(),
        policy,
        status,
        binding: binding.clone(),
        label: format!("mcp-client({})", config.server_name),
        lifetime: AbortSignal::new(),
        readiness: Readiness::new(),
        loader,
        state: Mutex::default(),
        sync_lock: Arc::new(tokio::sync::Mutex::new(())),
        me: me.clone(),
    });
    if !binding.refs.is_empty() {
        let weak = Arc::downgrade(&supervisor);
        let refs = binding.refs.clone();
        ctx.on::<ReferenceUpdated>(Arc::new(move |reference: &str| {
            if refs.contains(reference) {
                if let Some(supervisor) = weak.upgrade() {
                    runtime::spawn(async move { supervisor.request_credential_refresh() });
                }
            }
        }))
        .map_err(ErrorValue::plain)?;
    }
    let first = supervisor.clone();
    let task = Task::spawn(async move { first.connect_generation().await });
    supervisor.set_settling(task);
    Ok(supervisor)
}

/// Unused-field guard for the per-agent map the original keys by Agent.
#[allow(dead_code)]
type AgentMap = HashMap<String, Disposer>;
