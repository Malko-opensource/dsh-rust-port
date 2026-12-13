//! Connection status and cleanup results keyed by the owning Fiber
//! (status.ts). The cell survives reloads of that Fiber and stays readable
//! after final disposal, which detaches its observers.
use super::generation::CloseResult;
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::BoxFuture;
use crate::plugin_host::{Context, Fiber};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

/// `McpConnectionStatus`.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Closed { result: CloseResult },
    WaitingCredentials { last_error: String },
    WaitingAuthorization { reason: String, last_error: String },
    Connecting { attempt: u64 },
    Connected { tool_count: usize, connected_at: f64 },
    Reconnecting { attempt: u64, max_attempts: f64, next_retry_at_ms: f64, last_error: String },
    Failed { reason: &'static str, last_error: Option<String> },
}

impl Status {
    pub fn state(&self) -> &'static str {
        match self {
            Status::Closed { .. } => "closed",
            Status::WaitingCredentials { .. } => "waiting-credentials",
            Status::WaitingAuthorization { .. } => "waiting-authorization",
            Status::Connecting { .. } => "connecting",
            Status::Connected { .. } => "connected",
            Status::Reconnecting { .. } => "reconnecting",
            Status::Failed { .. } => "failed",
        }
    }

    pub fn to_json(&self) -> Value {
        let number = crate::plugins::mcp::client::js_number;
        match self {
            Status::Closed { result } => json!({"state": "closed", "result": result.to_json()}),
            Status::WaitingCredentials { last_error } => json!({"state": "waiting-credentials", "lastError": last_error}),
            Status::WaitingAuthorization { reason, last_error } => {
                json!({"state": "waiting-authorization", "reason": reason, "lastError": last_error})
            }
            Status::Connecting { attempt } => json!({"state": "connecting", "attempt": attempt}),
            Status::Connected { tool_count, connected_at } => {
                json!({"state": "connected", "toolCount": tool_count, "connectedAt": number(*connected_at)})
            }
            Status::Reconnecting { attempt, max_attempts, next_retry_at_ms, last_error } => json!({
                "state": "reconnecting",
                "attempt": attempt,
                "maxAttempts": number(*max_attempts),
                "nextRetryAtMs": number(*next_retry_at_ms),
                "lastError": last_error,
            }),
            Status::Failed { reason, last_error } => {
                let mut value = json!({"state": "failed", "reason": reason});
                if let Some(error) = last_error {
                    value["lastError"] = json!(error);
                }
                value
            }
        }
    }
}

pub type Listener = Arc<dyn Fn(&Status) + Send + Sync>;

/// Withdraws one registration; later calls do nothing (Cordis disposers
/// are idempotent).
pub type Disposer = Arc<dyn Fn() + Send + Sync>;

/// An idempotent [`Disposer`] from a one-shot closure.
pub fn once(dispose: impl FnOnce() + Send + 'static) -> Disposer {
    let slot: Mutex<Option<Box<dyn FnOnce() + Send>>> = Mutex::new(Some(Box::new(dispose)));
    Arc::new(move || {
        let taken = slot.lock().unwrap().take();
        if let Some(dispose) = taken {
            dispose();
        }
    })
}

/// `McpStatusCell`.
pub struct StatusCell {
    value: Mutex<Status>,
    close_result: Mutex<CloseResult>,
    listeners: Mutex<Vec<(u64, Listener)>>,
    next: Mutex<u64>,
    /// Live registrations by public tool name (definition identity in the original).
    registrations: Mutex<HashMap<String, usize>>,
    warn: Mutex<Arc<dyn Fn(&str) + Send + Sync>>,
}

impl StatusCell {
    fn new(warn: Arc<dyn Fn(&str) + Send + Sync>) -> Arc<Self> {
        Arc::new(Self {
            value: Mutex::new(Status::Connecting { attempt: 0 }),
            close_result: Mutex::new(CloseResult::confirmed()),
            listeners: Mutex::default(),
            next: Mutex::new(0),
            registrations: Mutex::default(),
            warn: Mutex::new(warn),
        })
    }

    pub fn current(&self) -> Status {
        self.value.lock().unwrap().clone()
    }

    pub fn closure(&self) -> CloseResult {
        self.close_result.lock().unwrap().clone()
    }

    /// Mark the next generation's closure as unconfirmed.
    pub fn opened(&self) {
        *self.close_result.lock().unwrap() = CloseResult::default();
    }

    pub fn record_closure(&self, result: CloseResult) {
        *self.close_result.lock().unwrap() = result;
    }

    pub fn detach(&self) {
        self.listeners.lock().unwrap().clear();
    }

    pub fn set_warning_sink(&self, warn: Arc<dyn Fn(&str) + Send + Sync>) {
        *self.warn.lock().unwrap() = warn;
    }

    /// `onChange(callback)`; returns the disposer.
    pub fn on_change(self: &Arc<Self>, callback: Listener) -> impl FnOnce() + Send + 'static {
        let id = {
            let mut next = self.next.lock().unwrap();
            *next += 1;
            *next
        };
        self.listeners.lock().unwrap().push((id, callback));
        let cell = Arc::downgrade(self);
        move || {
            if let Some(cell) = cell.upgrade() {
                cell.listeners.lock().unwrap().retain(|(existing, _)| *existing != id);
            }
        }
    }

    /// `update(next)`: publish and notify; a panicking observer is contained.
    pub fn update(&self, next: Status) {
        *self.value.lock().unwrap() = next.clone();
        let listeners: Vec<Listener> = self.listeners.lock().unwrap().iter().map(|(_, l)| l.clone()).collect();
        for listener in listeners {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener(&next)));
            if outcome.is_err() {
                let warn = self.warn.lock().unwrap().clone();
                warn("an onChange status observer failed");
            }
        }
    }

    /// `registers(definition)`.
    pub fn registers(&self, name: &str) -> bool {
        self.registrations.lock().unwrap().contains_key(name)
    }

    /// `register(ctx, definition)`: register through `ctx`'s tool registry
    /// and record it while it stays registered.
    pub fn register(
        self: &Arc<Self>,
        ctx: &Context,
        definition: ToolDefinition,
        handler: Arc<dyn ToolHandler>,
    ) -> Result<Disposer, String> {
        let tools = ctx.get::<Tools>("tools").ok_or("tools service is not available")?;
        let name = definition.name.clone();
        // Known difference (ask 24): the registry has no agent scopes, so a
        // tool of an agent-scoped instance is registered globally and its
        // handler refuses calls from every other agent.
        let handler = match ctx.receiver() {
            Some(agent) => Arc::new(ScopedHandler::new(handler, Allowed::Agent(agent.to_owned()))) as Arc<dyn ToolHandler>,
            None => handler,
        };
        let effect = tools.register(ctx, definition, Some(handler))?;
        *self.registrations.lock().unwrap().entry(name.clone()).or_default() += 1;
        let cell = Arc::downgrade(self);
        let record = ctx.effect({
            let cell = cell.clone();
            let name = name.clone();
            move || release(&cell, &name)
        })?;
        Ok(once(move || {
            effect.dispose();
            record.dispose();
        }))
    }
}

fn release(cell: &Weak<StatusCell>, name: &str) {
    if let Some(cell) = cell.upgrade() {
        let mut registrations = cell.registrations.lock().unwrap();
        if let Some(count) = registrations.get_mut(name) {
            *count -= 1;
            if *count == 0 {
                registrations.remove(name);
            }
        }
    }
}

static CELLS: Mutex<Vec<(Weak<Fiber>, Arc<StatusCell>)>> = Mutex::new(Vec::new());

/// `registerStatusCell(fiber, warn)`.
pub fn register_status_cell(fiber: &Arc<Fiber>, warn: Arc<dyn Fn(&str) + Send + Sync>) -> Arc<StatusCell> {
    let mut cells = CELLS.lock().unwrap();
    cells.retain(|(owner, _)| owner.strong_count() > 0);
    if let Some((_, cell)) = cells.iter().find(|(owner, _)| std::ptr::eq(owner.as_ptr(), Arc::as_ptr(fiber))) {
        cell.set_warning_sink(warn);
        return cell.clone();
    }
    let cell = StatusCell::new(warn);
    cells.push((Arc::downgrade(fiber), cell.clone()));
    cell
}

/// `connectionStatusIn(fiber)`.
pub fn connection_status_in(fiber: &Arc<Fiber>) -> Option<Arc<StatusCell>> {
    CELLS
        .lock()
        .unwrap()
        .iter()
        .find(|(owner, _)| std::ptr::eq(owner.as_ptr(), Arc::as_ptr(fiber)))
        .map(|(_, cell)| cell.clone())
}

/// Which agents may call a globally registered tool (ask 24).
#[derive(Clone)]
pub enum Allowed {
    /// The one agent whose scope registered it.
    Agent(String),
    /// The agents that loaded it (on-demand tools), one entry per load.
    Agents(Arc<Mutex<Vec<String>>>),
}

impl Allowed {
    fn admits(&self, agent: &str) -> bool {
        match self {
            Allowed::Agent(owner) => owner == agent,
            Allowed::Agents(holders) => holders.lock().unwrap().iter().any(|holder| holder == agent),
        }
    }
}

/// A handler that answers other agents as the registry answers a name it
/// does not hold (`unknown tool "<name>"`, `ToolNotFoundError`
/// `UNKNOWN_TOOL`): in the original the tool is absent from their scope.
pub struct ScopedHandler {
    inner: Arc<dyn ToolHandler>,
    allowed: Allowed,
}

impl ScopedHandler {
    pub fn new(inner: Arc<dyn ToolHandler>, allowed: Allowed) -> Self {
        Self { inner, allowed }
    }
}

impl ToolHandler for ScopedHandler {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        if !self.allowed.admits(&call.agent.id()) {
            let name = call.name.clone();
            return Box::pin(async move {
                ToolOutcome::failure(
                    format!("unknown tool \"{name}\""),
                    Some(crate::plugin_host::registries::tools::ToolErrorInfo {
                        name: "ToolNotFoundError".into(),
                        code: "UNKNOWN_TOOL".into(),
                        reason: None,
                    }),
                )
            });
        }
        self.inner.execute(call)
    }
}
