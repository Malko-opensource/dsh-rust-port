//! `mcp-manager` (packages/mcp/mcp-manager): one fleet of `mcp-client`
//! instances built from the configured `servers` entries and the entries
//! plugins register for their own lifetime (among them the
//! `@deepseek-ai/dsh-mcp-manager/server` row). Every change reconciles the
//! live instance set; the manager owns entry validation of its own fields,
//! instance lifecycle, the aggregated status registry, `restart`, `probe`,
//! `list` and `whenSettled`.
//!
//! Remote surface (the service bridge): `restart(name)` and `probe(name)`.
//! `watch` is [`McpServerManager::watch`] for host callers.
//!
//! Known differences: the host has no volatile config, so a changed
//! `servers` value reaches the manager only through
//! [`McpServerManager::reconfigure`] (the `internal/config` check plus the
//! `loader/volatile-update` reconcile), which no loader calls yet; `watch`
//! is not streamed over Remote (the bridge has no stream mode); OAuth entries
//! are refused by the client host, so `startAuthorization`,
//! `cancelAuthorization` and `signOut` are absent. Lifecycle operations run
//! on the manager's own worker thread because a mount waits for the
//! instance's first attempt (ask 23).
use super::client::config::{boolean, child, dict, fail, number, string, text, NumberRule, MAX_TIMER_DELAY_MS};
use super::client::generation::CloseResult;
use super::client::probe::ProbeOptions;
use super::client::status::Status;
use super::client::{McpClientHost, ServerInstance};
use super::wire::error::ErrorValue;
use super::wire::signal::AbortSignal;
use crate::plugin_host::events::Event;
use crate::plugin_host::{Context, Inject, Plugin, ServiceBridge};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::{mpsc, Arc, Mutex, Weak};
use tokio::sync::watch;

/// `McpManagedServerStatus`.
#[derive(Clone, Debug, PartialEq)]
pub enum ManagedStatus {
    Client(Status),
    Disabled,
    Load { last_error: String },
    Cleanup { result: CloseResult },
}

impl ManagedStatus {
    pub fn to_json(&self) -> Value {
        match self {
            ManagedStatus::Client(status) => status.to_json(),
            ManagedStatus::Disabled => json!({"state": "disabled"}),
            ManagedStatus::Load { last_error } => json!({"state": "failed", "reason": "load", "lastError": last_error}),
            ManagedStatus::Cleanup { result } => json!({"state": "failed", "reason": "cleanup", "result": result.to_json()}),
        }
    }

    fn first_attempt(&self) -> bool {
        matches!(self, ManagedStatus::Client(Status::Connecting { attempt: 0 }))
    }
}

/// `McpManagedServerView`.
#[derive(Clone, Debug, PartialEq)]
pub struct ServerView {
    pub name: String,
    pub configured: bool,
    pub status: ManagedStatus,
}

impl ServerView {
    pub fn to_json(&self) -> Value {
        json!({"name": self.name, "configured": self.configured, "status": self.status.to_json()})
    }
}

/// `mcp-manager/status` (parallel): a managed server's status changed.
pub struct StatusChanged;
impl Event for StatusChanged {
    const NAME: &'static str = "mcp-manager/status";
    type Listener = dyn Fn(&str, &Value) + Send + Sync;
}

/// Schemastery's union-of-constants spelling: `"a" | "b"`.
fn one_of(options: &[&str]) -> String {
    options.iter().map(|option| format!("\"{option}\"")).collect::<Vec<_>>().join(" | ")
}

/// A union's received value, JSON-spelled.
fn got(value: &Value) -> String {
    super::wire::js_json::stringify(value)
}

/// `ServerEntrySchema(input)`: one resolved entry as JSON (defaults filled).
pub fn resolve_entry(input: &Value, path: &[String]) -> Result<Value, String> {
    let empty = Map::new();
    let object = match input {
        Value::Object(map) => map,
        Value::Null => &empty,
        other => return Err(fail(path, format!("expected object but got {}", text(Some(other))))),
    };
    let mut out = Map::new();
    if let Some(oauth) = object.get("oauth").filter(|value| !value.is_null()) {
        out.insert("oauth".into(), oauth.clone());
    }
    let transport = match object.get("transport").filter(|value| !value.is_null()) {
        None => return Err(fail(&child(path, "transport"), "missing required value")),
        Some(Value::String(value)) if value == "stdio" || value == "streamable-http" => value.clone(),
        Some(other) => return Err(fail(&child(path, "transport"), format!("expected {} but got {}", one_of(&["stdio", "streamable-http"]), got(other)))),
    };
    out.insert("transport".into(), json!(transport));
    out.insert("command".into(), json!(string(object, "command", path, false, Some(""))?));
    let args = match object.get("args").filter(|value| !value.is_null()) {
        None => Vec::new(),
        Some(Value::Array(items)) => items
            .iter()
            .enumerate()
            .map(|(index, item)| match item {
                Value::String(value) => Ok(json!(value)),
                other => Err(fail(&child(path, &format!("args[{index}]")), format!("expected string but got {}", text(Some(other))))),
            })
            .collect::<Result<Vec<_>, _>>()?,
        Some(other) => return Err(fail(&child(path, "args"), format!("expected array but got {}", text(Some(other))))),
    };
    out.insert("args".into(), Value::Array(args));
    let as_object = |pairs: Vec<(String, String)>| Value::Object(pairs.into_iter().map(|(k, v)| (k, json!(v))).collect());
    out.insert("env".into(), as_object(dict(object, "env", path)?));
    out.insert("cwd".into(), json!(string(object, "cwd", path, false, Some(""))?));
    out.insert("url".into(), json!(string(object, "url", path, false, Some(""))?));
    out.insert("headers".into(), as_object(dict(object, "headers", path)?));
    out.insert("enabled".into(), json!(boolean(object, "enabled", path, true)?));
    let plain = || NumberRule { min: None, max: None, step: None };
    let budget = || NumberRule { min: Some(1.0), max: Some(MAX_TIMER_DELAY_MS), step: None };
    if let Some(ms) = number(object, "toolCallTimeoutMs", path, plain(), None)? {
        out.insert("toolCallTimeoutMs".into(), super::client::js_number(ms));
    }
    let startup = number(object, "startupTimeoutMs", path, budget(), Some(30_000.0))?.unwrap_or(30_000.0);
    out.insert("startupTimeoutMs".into(), super::client::js_number(startup));
    if let Some(ms) = number(object, "closeTimeoutMs", path, budget(), None)? {
        out.insert("closeTimeoutMs".into(), super::client::js_number(ms));
    }
    if let Some(reconnect) = object.get("reconnect").filter(|value| !value.is_null()) {
        out.insert("reconnect".into(), reconnect.clone());
    }
    let loading = match object.get("toolLoading").filter(|value| !value.is_null()) {
        None => "eager".to_owned(),
        Some(Value::String(value)) if value == "eager" || value == "on-demand" => value.clone(),
        Some(other) => return Err(fail(&child(path, "toolLoading"), format!("expected {} but got {}", one_of(&["eager", "on-demand"]), got(other)))),
    };
    out.insert("toolLoading".into(), json!(loading));
    Ok(Value::Object(out))
}

struct Record {
    entry: Value,
    instance: Option<ServerInstance>,
    probes: Vec<AbortSignal>,
    failure: Option<CloseResult>,
    retired: bool,
    detach: Option<Box<dyn FnOnce() + Send>>,
}

impl Record {
    fn new(entry: Value) -> Self {
        Record { entry, instance: None, probes: Vec::new(), failure: None, retired: false, detach: None }
    }
}

#[derive(Default)]
struct State {
    configured: Vec<(String, Value)>,
    registrations: Vec<(String, Value)>,
    instances: Vec<(String, Arc<Mutex<Record>>)>,
    statuses: BTreeMap<String, ManagedStatus>,
    stopped: bool,
}

impl State {
    /// Configured entries in document order, then registered entries.
    fn entries(&self) -> Vec<(String, Value)> {
        self.configured.iter().chain(self.registrations.iter()).cloned().collect()
    }
    fn entry(&self, name: &str) -> Option<Value> {
        self.entries().into_iter().find(|(n, _)| n == name).map(|(_, entry)| entry)
    }
    fn record(&self, name: &str) -> Option<Arc<Mutex<Record>>> {
        self.instances.iter().find(|(n, _)| n == name).map(|(_, record)| record.clone())
    }
    fn remove_record(&mut self, name: &str, record: &Arc<Mutex<Record>>) {
        self.instances.retain(|(n, r)| !(n == name && Arc::ptr_eq(r, record)));
    }
}

type Operation = Box<dyn FnOnce() + Send>;

/// `McpServerManager` (`ctx.mcpManager`).
pub struct McpServerManager {
    ctx: Context,
    host: Arc<McpClientHost>,
    state: Mutex<State>,
    revision: watch::Sender<u64>,
    queue: Mutex<Option<mpsc::Sender<Operation>>>,
    worker: Mutex<Option<std::thread::JoinHandle<()>>>,
    /// The host thread, for the worker's host calls (thread policy).
    route: HostRoute,
    me: Weak<McpServerManager>,
}

/// The manager's `@Remote` methods, called with typert positional arguments.
struct ManagerBridge(Weak<McpServerManager>);

impl ServiceBridge for ManagerBridge {
    fn call(&self, _caller: Context, method: String, args: Vec<Value>) -> crate::plugin_host::BoxFuture<'static, Result<Value, String>> {
        let manager = self.0.upgrade();
        Box::pin(async move {
            let manager = manager.ok_or("mcp-manager: the manager is disposed")?;
            let name = || -> Result<String, String> {
                args.first().and_then(Value::as_str).map(str::to_owned).ok_or_else(|| format!("{method}: argument 0 must be a string"))
            };
            match method.as_str() {
                "restart" => manager.restart(&name()?).await.map(|()| Value::Null),
                // `probeFromClient(name, signal)`: the bridge carries no caller signal.
                "probe" => manager.probe(&name()?, ProbeOptions::default()).await,
                _ => Err(format!("{method}() is not available to JavaScript plugins")),
            }
        })
    }
}

/// One `watch(signal)` subscription: the current list first, then the
/// complete list again after each status or entry change (coalesced), until
/// the subscriber's signal aborts or the manager stops.
pub struct Watch {
    manager: Weak<McpServerManager>,
    revisions: watch::Receiver<u64>,
    signal: AbortSignal,
    dirty: bool,
}

impl Watch {
    /// The next list, or `None` once the stream ended.
    pub async fn next(&mut self) -> Option<Vec<ServerView>> {
        loop {
            {
                let manager = self.manager.upgrade()?;
                if self.signal.aborted() || manager.state.lock().unwrap().stopped {
                    return None;
                }
                if self.dirty {
                    self.dirty = false;
                    let _ = self.revisions.borrow_and_update();
                    return Some(manager.list());
                }
            }
            tokio::select! {
                changed = self.revisions.changed() => {
                    if changed.is_err() {
                        return None;
                    }
                    self.dirty = true;
                }
                _ = self.signal.wait() => {}
            }
        }
    }
}

fn record_fresh(entry: &Value) -> Arc<Mutex<Record>> {
    Arc::new(Mutex::new(Record::new(entry.clone())))
}

impl McpServerManager {
    fn me(&self) -> Arc<McpServerManager> {
        self.me.upgrade().expect("manager alive")
    }

    /// `list()`.
    pub fn list(&self) -> Vec<ServerView> {
        let state = self.state.lock().unwrap();
        let entries = state.entries();
        let mut names: Vec<String> = entries.iter().map(|(name, _)| name.clone()).collect();
        for (name, _) in &state.instances {
            if !names.contains(name) {
                names.push(name.clone());
            }
        }
        names
            .into_iter()
            .map(|name| ServerView {
                configured: entries.iter().any(|(n, _)| *n == name),
                status: Self::current_status(&state, &name, &entries),
                name,
            })
            .collect()
    }

    fn current_status(state: &State, name: &str, entries: &[(String, Value)]) -> ManagedStatus {
        if let Some(status) = state.statuses.get(name) {
            return status.clone();
        }
        let enabled = entries.iter().find(|(n, _)| n == name).is_some_and(|(_, entry)| entry["enabled"] == json!(true));
        if enabled {
            ManagedStatus::Client(Status::Connecting { attempt: 0 })
        } else {
            ManagedStatus::Disabled
        }
    }

    /// Observe list changes (the `watch` stream's wake-up).
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.revision.subscribe()
    }

    fn changed(&self) {
        self.revision.send_modify(|revision| *revision += 1);
    }

    /// `watch(signal)`.
    pub fn watch(&self, signal: AbortSignal) -> Watch {
        Watch { manager: self.me.clone(), revisions: self.subscribe(), signal, dirty: true }
    }

    /// A changed `servers` value: the `internal/config` check (a name a
    /// plugin registered is refused, every entry validated) and then the
    /// `loader/volatile-update` reconcile, which rebuilds only changed
    /// entries. Nothing changes when the check fails.
    pub fn reconfigure(&self, servers: &Value) -> Result<(), String> {
        let servers = match servers {
            Value::Null => Map::new(),
            Value::Object(map) => map.clone(),
            other => return Err(format!("$.servers expected object but got {}", text(Some(other)))),
        };
        let mut configured = Vec::new();
        for (name, entry) in crate::entry_yaml::ordered_fields(&servers) {
            configured.push((name.clone(), resolve_entry(entry, &["servers".to_owned(), name.clone()])?));
        }
        {
            let mut state = self.state.lock().unwrap();
            if state.stopped {
                return Err("mcp-manager: the manager is disposed".into());
            }
            if let Some((taken, _)) = configured.iter().find(|(name, _)| state.registrations.iter().any(|(n, _)| n == name)) {
                return Err(format!("servers.{taken}: a plugin already registers this server name \u{2014} rename the entry key"));
            }
            let entries: Vec<(String, Value)> = configured.iter().chain(state.registrations.iter()).cloned().collect();
            self.validate_entries(&entries)?;
            state.configured = configured;
        }
        drop(self.entries_changed("config reconcile"));
        Ok(())
    }

    /// `whenSettled(signal)`: wait until no listed server is in its first
    /// connection attempt; returns those still pending when `signal` or
    /// manager disposal ended the wait.
    pub async fn when_settled(&self, signal: AbortSignal) -> Vec<String> {
        let mut revisions = self.subscribe();
        loop {
            let pending: Vec<String> =
                self.list().into_iter().filter(|view| view.status.first_attempt()).map(|view| view.name).collect();
            if pending.is_empty() || signal.aborted() || self.state.lock().unwrap().stopped {
                return pending;
            }
            tokio::select! {
                changed = revisions.changed() => if changed.is_err() { return pending },
                _ = signal.wait() => {}
            }
        }
    }

    /// `register(name, entry)`: contribute one server for `ctx`'s lifetime.
    pub fn register(&self, ctx: &Context, name: &str, entry: &Value) -> Result<(), String> {
        let mut input = entry.as_object().cloned().unwrap_or_default();
        input.insert("enabled".into(), json!(true));
        let resolved = resolve_entry(&Value::Object(input), &[])?;
        {
            let mut state = self.state.lock().unwrap();
            if state.stopped {
                return Err("mcp-manager: the manager is disposed".into());
            }
            if state.entries().iter().any(|(n, _)| n == name) {
                return Err(format!("mcp-manager: server \"{name}\" is already configured or registered"));
            }
            let mut entries = state.entries();
            entries.push((name.to_owned(), resolved.clone()));
            self.validate_entries(&entries)?;
            state.registrations.push((name.to_owned(), resolved));
        }
        self.entries_changed(&format!("registration of \"{name}\""));
        let me = self.me.clone();
        let owned = name.to_owned();
        ctx.effect_async(move || {
            Box::pin(async move {
                let Some(manager) = me.upgrade() else { return };
                let stopped = {
                    let mut state = manager.state.lock().unwrap();
                    state.registrations.retain(|(n, _)| *n != owned);
                    state.stopped
                };
                if !stopped {
                    let done = manager.entries_changed(&format!("removal of \"{owned}\""));
                    let _ = done.await;
                }
            })
        })?;
        Ok(())
    }

    /// `restart(name)`.
    pub async fn restart(&self, name: &str) -> Result<(), String> {
        let name = name.to_owned();
        self.enqueue(move |manager| {
            if manager.state.lock().unwrap().entry(&name).is_none() {
                return Err(format!("mcp-manager: unknown server \"{name}\" — it is neither configured nor registered"));
            }
            manager.remount(&name)
        })
        .await
    }

    /// `probe(name, options)`.
    pub async fn probe(&self, name: &str, options: ProbeOptions) -> Result<Value, String> {
        let lifetime = AbortSignal::new();
        let record = self.record_for(name, Some(&lifetime))?;
        let entry = record.lock().unwrap().entry.clone();
        let config = self.client_config(name, &entry)?;
        let signal = match &options.signal {
            Some(signal) => AbortSignal::any(&[lifetime.clone(), signal.clone()]),
            None => lifetime.clone(),
        };
        let outcome = self.host.probe(&config, ProbeOptions { signal: Some(signal), ..options }).await;
        record.lock().unwrap().probes.retain(|probe| !probe.same(&lifetime));
        let result = outcome.map_err(|error: ErrorValue| error.message)?;
        let closure = CloseResult {
            close_confirmed: result["closeConfirmed"] == json!(true),
            cleanup_error: result.get("cleanupError").and_then(Value::as_str).map(str::to_owned),
        };
        if !closure.clean() {
            let retained = Self::retain_cleanup_failure(&record, closure);
            self.set_status(name, ManagedStatus::Cleanup { result: retained });
        }
        Ok(result)
    }

    /// The record a probe runs against; `probe` joins its probes in the same
    /// critical section that checked it is not retired.
    fn record_for(&self, name: &str, probe: Option<&AbortSignal>) -> Result<Arc<Mutex<Record>>, String> {
        let mut state = self.state.lock().unwrap();
        if state.stopped {
            return Err("mcp-manager: the manager is disposed".into());
        }
        let Some(entry) = state.entry(name) else {
            return Err(format!("mcp-manager: unknown server \"{name}\""));
        };
        let record = match state.record(name) {
            Some(record) => record,
            None => {
                let record = record_fresh(&entry);
                state.instances.push((name.to_owned(), record.clone()));
                record
            }
        };
        let guard = record.lock().unwrap();
        if guard.retired || guard.entry != entry {
            return Err(format!("mcp-manager: configuration for \"{name}\" is changing"));
        }
        if guard.failure.is_some() {
            return Err(format!("mcp-manager: cleanup for \"{name}\" is incomplete; restart the Host"));
        }
        let mut guard = guard;
        if let Some(probe) = probe {
            guard.probes.push(probe.clone());
        }
        drop(guard);
        Ok(record)
    }

    fn retire(record: &Arc<Mutex<Record>>) {
        let detach = {
            let mut guard = record.lock().unwrap();
            guard.retired = true;
            for probe in &guard.probes {
                probe.abort(ErrorValue::named("AbortError", "This operation was aborted", super::wire::error::ErrorKind::Plain));
            }
            guard.detach.take()
        };
        if let Some(detach) = detach {
            detach();
        }
    }

    fn stop(&self) {
        let records: Vec<_> = {
            let mut state = self.state.lock().unwrap();
            state.stopped = true;
            state.instances.iter().map(|(_, record)| record.clone()).collect()
        };
        for record in &records {
            Self::retire(record);
        }
        self.changed();
    }

    /// Retire records whose entry changed or disappeared, then queue reconciliation.
    fn entries_changed(&self, what: &str) -> tokio::sync::oneshot::Receiver<()> {
        let records: Vec<_> = {
            let state = self.state.lock().unwrap();
            state
                .instances
                .iter()
                .filter(|(name, record)| state.entry(name).as_ref() != Some(&record.lock().unwrap().entry))
                .map(|(_, record)| record.clone())
                .collect()
        };
        for record in &records {
            Self::retire(record);
        }
        self.changed();
        self.schedule(|manager| manager.reconcile_once(), what.to_owned())
    }

    /// Queue one lifecycle operation and contain its failure.
    fn schedule(
        &self,
        operation: impl FnOnce(&Arc<McpServerManager>) -> Result<(), String> + Send + 'static,
        what: String,
    ) -> tokio::sync::oneshot::Receiver<()> {
        let (done, receiver) = tokio::sync::oneshot::channel();
        // The operation reports its own failure from the worker; the warning
        // itself is written on the host thread.
        let report = {
            let ctx = self.ctx.clone();
            let route = self.route.clone();
            move |error: String| {
                route.post(move || {
                    ctx.warn(format!("mcp-manager: {what} failed"));
                    ctx.warn(error);
                })
            }
        };
        let me = self.me();
        let job: Operation = Box::new(move || {
            let outcome = if me.state.lock().unwrap().stopped {
                Err("mcp-manager: the manager is disposed".to_owned())
            } else {
                operation(&me)
            };
            if let Err(error) = outcome {
                report(error);
            }
            let _ = done.send(());
        });
        let queued = self.queue.lock().unwrap().as_ref().map(|queue| queue.send(job));
        if let Some(Err(mpsc::SendError(job))) = queued {
            // The worker is gone: run the job's disposed branch here.
            job();
        }
        receiver
    }

    /// Serialize one operation behind every queued predecessor.
    fn enqueue<T: Send + 'static>(
        &self,
        operation: impl FnOnce(&Arc<McpServerManager>) -> Result<T, String> + Send + 'static,
    ) -> impl std::future::Future<Output = Result<T, String>> + Send + 'static {
        let (sender, receiver) = tokio::sync::oneshot::channel();
        let me = self.me();
        let queued = self.queue.lock().unwrap().as_ref().map(|queue| {
            queue.send(Box::new(move || {
                let outcome = if me.state.lock().unwrap().stopped {
                    Err("mcp-manager: the manager is disposed".to_owned())
                } else {
                    operation(&me)
                };
                let _ = sender.send(outcome);
            }) as Operation)
        });
        async move {
            if !matches!(queued, Some(Ok(()))) {
                return Err("mcp-manager: the manager is disposed".into());
            }
            receiver.await.unwrap_or_else(|_| Err("mcp-manager: the manager is disposed".into()))
        }
    }

    /// `reconcileOnce()`, on the worker thread.
    fn reconcile_once(self: &Arc<Self>) -> Result<(), String> {
        let (entries, records) = {
            let state = self.state.lock().unwrap();
            (state.entries(), state.instances.clone())
        };
        for (name, record) in &records {
            let keep = {
                let guard = record.lock().unwrap();
                !guard.retired && entries.iter().any(|(n, entry)| n == name && *entry == guard.entry)
            };
            if !keep {
                self.unmount(name, record);
            }
        }
        {
            let mut state = self.state.lock().unwrap();
            let names: Vec<String> = state.statuses.keys().cloned().collect();
            for name in names {
                if state.entry(&name).is_none() && state.record(&name).is_none() {
                    state.statuses.remove(&name);
                }
            }
        }
        self.changed();
        for (name, entry) in entries {
            let record = self.state.lock().unwrap().record(&name);
            if let Some(record) = &record {
                let guard = record.lock().unwrap();
                if guard.retired || guard.failure.is_some() {
                    continue;
                }
            }
            if entry["enabled"] != json!(true) {
                self.set_status(&name, ManagedStatus::Disabled);
                continue;
            }
            if record.as_ref().is_some_and(|record| record.lock().unwrap().instance.is_some()) {
                continue;
            }
            self.mount(&name, &entry, record);
        }
        Ok(())
    }

    fn remount(self: &Arc<Self>, name: &str) -> Result<(), String> {
        // Bound first: an `if let` scrutinee's guard would live through `unmount`.
        let current = self.state.lock().unwrap().record(name);
        if let Some(record) = current {
            if !self.unmount(name, &record) {
                return Err(format!("mcp-manager: cleanup for \"{name}\" is incomplete; restart the Host"));
            }
        }
        let (entry, stopped) = {
            let state = self.state.lock().unwrap();
            (state.entry(name), state.stopped)
        };
        let Some(entry) = entry.filter(|_| !stopped) else { return Ok(()) };
        if entry["enabled"] != json!(true) {
            self.set_status(name, ManagedStatus::Disabled);
            return Ok(());
        }
        self.mount(name, &entry, None);
        Ok(())
    }

    fn mount(self: &Arc<Self>, name: &str, entry: &Value, existing: Option<Arc<Mutex<Record>>>) {
        {
            let state = self.state.lock().unwrap();
            if state.stopped || state.entry(name).as_ref() != Some(entry) {
                return;
            }
        }
        let record = existing.unwrap_or_else(|| record_fresh(entry));
        {
            let mut state = self.state.lock().unwrap();
            if state.record(name).is_none_or(|current| !Arc::ptr_eq(&current, &record)) {
                state.instances.retain(|(n, _)| n != name);
                state.instances.push((name.to_owned(), record.clone()));
            }
        }
        self.set_status(name, ManagedStatus::Client(Status::Connecting { attempt: 0 }));
        let mounted = self.client_config(name, entry).and_then(|config| self.host.mount(&config));
        let instance = match mounted {
            Ok(instance) => instance,
            Err(error) => {
                let retired = record.lock().unwrap().retired;
                // Each guard is dropped before `unmount`, which takes both locks.
                let stopped = self.state.lock().unwrap().stopped;
                if !retired && !stopped && self.unmount(name, &record) {
                    self.set_status(name, ManagedStatus::Load { last_error: format!("Error: {error}") });
                }
                return;
            }
        };
        let cell = instance.status();
        record.lock().unwrap().instance = Some(instance);
        let Some(cell) = cell else {
            // Activation failed: the fiber holds the error.
            let error = record.lock().unwrap().instance.as_ref().and_then(|i| i.fiber.error()).unwrap_or_default();
            let retired = record.lock().unwrap().retired;
            if !retired && self.unmount(name, &record) {
                self.set_status(name, ManagedStatus::Load { last_error: format!("Error: {error}") });
            }
            return;
        };
        if record.lock().unwrap().retired {
            return;
        }
        let weak = Arc::downgrade(self);
        let target = Arc::downgrade(&record);
        let server = name.to_owned();
        let watched = cell.clone();
        let publish = Arc::new(move || {
            let (Some(manager), Some(record)) = (weak.upgrade(), target.upgrade()) else { return };
            if record.lock().unwrap().retired {
                return;
            }
            let status = watched.current();
            if matches!(status, Status::Failed { reason: "unclosed-generation", .. }) {
                let had_failure = record.lock().unwrap().failure.is_some();
                let result = Self::retain_cleanup_failure(&record, watched.closure());
                manager.set_status(&server, if had_failure { ManagedStatus::Cleanup { result } } else { ManagedStatus::Client(status) });
            } else if record.lock().unwrap().failure.is_none() {
                manager.set_status(&server, ManagedStatus::Client(status));
            }
        });
        let listener = publish.clone();
        let detach = cell.on_change(Arc::new(move |_: &Status| listener()));
        record.lock().unwrap().detach = Some(Box::new(detach));
        publish();
    }

    fn unmount(&self, name: &str, record: &Arc<Mutex<Record>>) -> bool {
        if !self.close_record(name, record) {
            return false;
        }
        self.state.lock().unwrap().remove_record(name, record);
        true
    }

    fn close_record(&self, name: &str, record: &Arc<Mutex<Record>>) -> bool {
        Self::retire(record);
        let instance = record.lock().unwrap().instance.take();
        if let Some(instance) = instance {
            let host = self.host.clone();
            // Disposal is host work: it runs on the host thread.
            let closure = self.route.run_async(move || async move { host.dispose(&instance).await }).unwrap_or(None);
            if let Some(closure) = closure.filter(|closure| !closure.clean()) {
                Self::retain_cleanup_failure(record, closure);
            }
        }
        let failure = record.lock().unwrap().failure.clone();
        if let Some(result) = failure {
            self.set_status(name, ManagedStatus::Cleanup { result });
            return false;
        }
        true
    }

    /// Retain the first cleanup diagnostic and every unconfirmed closure.
    fn retain_cleanup_failure(record: &Arc<Mutex<Record>>, result: CloseResult) -> CloseResult {
        let mut guard = record.lock().unwrap();
        let previous = guard.failure.clone();
        let merged = CloseResult {
            close_confirmed: result.close_confirmed && previous.as_ref().is_none_or(|p| p.close_confirmed),
            cleanup_error: previous.and_then(|p| p.cleanup_error).or(result.cleanup_error),
        };
        guard.failure = Some(merged.clone());
        merged
    }

    /// Publish a changed status for a configured, registered or retained server.
    fn set_status(&self, name: &str, status: ManagedStatus) {
        {
            let mut state = self.state.lock().unwrap();
            if state.entry(name).is_none() && state.record(name).is_none() {
                return;
            }
            if state.statuses.get(name) == Some(&status) {
                return;
            }
            state.statuses.insert(name.to_owned(), status.clone());
            if state.stopped {
                return;
            }
        }
        self.changed();
        let json = status.to_json();
        // Listeners are host state: they run on the host thread.
        let ctx = self.ctx.clone();
        let name = name.to_owned();
        self.route.post(move || {
            for listener in ctx.listeners::<StatusChanged>() {
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener(&name, &json))).is_err() {
                    ctx.warn(format!("mcp-manager: a mcp-manager/status listener failed for \"{name}\""));
                }
            }
        });
    }

    /// `validateEntries(entries)`.
    fn validate_entries(&self, entries: &[(String, Value)]) -> Result<(), String> {
        for (name, entry) in entries {
            let path = format!("servers.{name}");
            self.client_config(name, entry)?;
            if entry.get("oauth").is_some() && entry["transport"] != "streamable-http" {
                return Err(format!("{path}: OAuth requires streamable-http"));
            }
            let empty = |key: &str| match &entry[key] {
                Value::String(text) => text.is_empty(),
                Value::Array(items) => items.is_empty(),
                Value::Object(map) => map.is_empty(),
                _ => true,
            };
            if entry["transport"] == "stdio" {
                if empty("command") {
                    return Err(format!("{path}: a stdio server requires \"command\""));
                }
                for field in ["url", "headers"] {
                    if !empty(field) {
                        return Err(format!("{path}: \"{field}\" is not a stdio field — remove it or set transport: streamable-http"));
                    }
                }
            } else {
                if empty("url") {
                    return Err(format!("{path}: a streamable-http server requires \"url\""));
                }
                for field in ["command", "args", "env", "cwd"] {
                    if !empty(field) {
                        return Err(format!(
                            "{path}: \"{field}\" is not a streamable-http field — remove it or set transport: stdio"
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    /// `clientConfig(name, entry)`: the entry through the client host.
    fn client_config(&self, name: &str, entry: &Value) -> Result<super::client::config::Config, String> {
        let mut config = Map::new();
        config.insert("transport".into(), entry["transport"].clone());
        if entry["transport"] == "stdio" {
            for key in ["command", "args", "env", "cwd"] {
                config.insert(key.into(), entry[key].clone());
            }
        } else {
            if let Some(oauth) = entry.get("oauth") {
                config.insert("oauth".into(), oauth.clone());
            }
            config.insert("url".into(), entry["url"].clone());
            config.insert("headers".into(), entry["headers"].clone());
        }
        config.insert("serverName".into(), json!(name));
        config.insert("failOnStartupError".into(), json!(false));
        config.insert("expandTemplates".into(), json!(true));
        for key in ["closeTimeoutMs", "toolCallTimeoutMs"] {
            if let Some(value) = entry.get(key) {
                config.insert(key.into(), value.clone());
            }
        }
        config.insert("startupTimeoutMs".into(), entry["startupTimeoutMs"].clone());
        if let Some(reconnect) = entry.get("reconnect") {
            config.insert("reconnect".into(), reconnect.clone());
        }
        config.insert("toolLoading".into(), entry["toolLoading"].clone());
        self.host.validate(&Value::Object(config), &["servers".to_owned(), name.to_owned()])
    }

    /// Teardown, in the original's order: stop (retire records, cancel
    /// probes), await the queue tail, then unmount every instance. It runs
    /// as an asynchronous disposer awaiting each instance's own scoped
    /// cleanup, so it never blocks the runtime that cleanup needs, and a
    /// mount that was in flight has published its instance before the
    /// snapshot is taken. The worker thread ends once its queue closes.
    async fn shutdown(self: Arc<Self>) {
        self.stop();
        // The tail never rejects: a stopped manager settles every operation.
        let _ = self.enqueue(|_| Ok(())).await;
        self.queue.lock().unwrap().take();
        drop(self.worker.lock().unwrap().take());
        let records: Vec<_> = self.state.lock().unwrap().instances.clone();
        for (name, record) in records {
            Self::retire(&record);
            let instance = record.lock().unwrap().instance.take();
            if let Some(instance) = instance {
                if let Some(closure) = self.host.dispose(&instance).await.filter(|closure| !closure.clean()) {
                    Self::retain_cleanup_failure(&record, closure);
                }
            }
            let failure = record.lock().unwrap().failure.clone();
            match failure {
                Some(result) => self.set_status(&name, ManagedStatus::Cleanup { result }),
                None => self.state.lock().unwrap().remove_record(&name, &record),
            }
        }
    }
}

/// The `mcp-manager` plugin.
pub struct McpManagerPlugin;

impl Plugin for McpManagerPlugin {
    fn name(&self) -> &str {
        "mcp-manager"
    }

    fn inject(&self) -> Inject {
        Inject::required(&["tools"])
    }

    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let servers = match config.get("servers").filter(|value| !value.is_null()) {
            None => Map::new(),
            Some(Value::Object(map)) => map.clone(),
            Some(other) => return Err(format!("$.servers expected object but got {}", text(Some(other)))),
        };
        let mut configured = Vec::new();
        for (name, entry) in crate::entry_yaml::ordered_fields(&servers) {
            configured.push((name.clone(), resolve_entry(entry, &["servers".to_owned(), name.clone()])?));
        }
        let host = McpClientHost::provide(ctx)?;
        let (sender, receiver) = mpsc::channel::<Operation>();
        let worker = std::thread::Builder::new()
            .name("dsh-mcp-manager".into())
            .spawn(move || {
                for operation in receiver {
                    operation();
                }
            })
            .map_err(|error| error.to_string())?;
        let manager = Arc::new_cyclic(|me| McpServerManager {
            ctx: ctx.clone(),
            host,
            state: Mutex::new(State { configured, ..State::default() }),
            revision: watch::channel(0).0,
            queue: Mutex::new(Some(sender)),
            worker: Mutex::new(Some(worker)),
            route: HostRoute::of(ctx),
            me: me.clone(),
        });
        let entries = manager.state.lock().unwrap().entries();
        manager.validate_entries(&entries)?;
        {
            let manager = manager.clone();
            ctx.effect_async(move || Box::pin(manager.shutdown()))?;
        }
        ctx.provide("mcpManager", manager.clone(), Some(Arc::new(ManagerBridge(Arc::downgrade(&manager)))))?;
        drop(manager.schedule(|manager| manager.reconcile_once(), "initial reconcile".into()));
        Ok(())
    }
}

/// `@deepseek-ai/dsh-mcp-manager/server`: one managed server as its own row.
pub struct McpServerRowPlugin;

impl Plugin for McpServerRowPlugin {
    fn name(&self) -> &str {
        "mcp-manager-server"
    }

    fn inject(&self) -> Inject {
        Inject::required(&["mcpManager"])
    }

    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let Some(object) = config.as_object() else {
            return Err(format!("expected object but got {}", text(Some(&config))));
        };
        let server = string(object, "serverName", &[], true, None)?.unwrap_or_default();
        if object.get("enabled").is_some_and(|value| !value.is_null()) {
            return Err(fail(&["enabled".to_owned()], format!("expected nullable but got {}", text(object.get("enabled")))));
        }
        let mut entry = object.clone();
        entry.shift_remove("serverName");
        resolve_entry(&Value::Object(entry.clone()), &[])?;
        let manager = ctx.get::<McpServerManager>("mcpManager").ok_or("mcpManager service is not available")?;
        manager.register(ctx, &server, &Value::Object(entry))
    }
}

// ------------------------------------------------------------ host route

/// The thread policy for the MCP helper threads (the manager's worker): host
/// state (fibers, listeners, warnings, disposal) is touched only on the host
/// thread, reached through the host's `hostMailbox`. A host without one (a
/// test root, a bare embedding) runs the call where it is.
#[derive(Clone, Default)]
pub struct HostRoute(Option<crate::mailbox::Mailbox>);

impl HostRoute {
    /// Read on the host thread (at `apply`), used from any thread after.
    pub fn of(ctx: &Context) -> Self {
        HostRoute(ctx.get::<crate::mailbox::Mailbox>("hostMailbox").map(|mailbox| (*mailbox).clone()))
    }

    /// Whether the host composes a mailbox (host work must then reach it).
    pub fn has_host(&self) -> bool {
        self.0.is_some()
    }

    fn remote(&self) -> Option<&crate::mailbox::Mailbox> {
        self.0.as_ref().filter(|_| !crate::host_thread::is_host_thread())
    }

    /// Run `job` on the host thread and wait for its answer.
    pub fn run<T: Send + 'static>(&self, job: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
        match self.remote() {
            Some(mailbox) => mailbox.request(move |_| job()).wait().map_err(|error| error.to_string()),
            None => Ok(job()),
        }
    }

    /// Run `job` on the host thread and await its answer without blocking
    /// the calling runtime (the MCP thread).
    pub async fn run_await<T: Send + 'static>(&self, job: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
        match self.remote() {
            Some(mailbox) => mailbox.request(move |_| job()).await.map_err(|error| error.to_string()),
            None => Ok(job()),
        }
    }

    /// Queue `job` for the host thread without waiting.
    pub fn post(&self, job: impl FnOnce() + Send + 'static) {
        match self.remote() {
            Some(mailbox) => {
                if let Err(error) = mailbox.post(move |_| job()) {
                    eprintln!("dsh: mcp: {error}");
                }
            }
            None => job(),
        }
    }

    /// Run host work that awaits (a disposal) on the host thread and wait for
    /// it; without a mailbox, on a current-thread runtime here (the caller is
    /// a helper thread, never inside a runtime).
    pub fn run_async<T, Fut>(&self, job: impl FnOnce() -> Fut + Send + 'static) -> Result<T, String>
    where
        T: Send + 'static,
        Fut: std::future::Future<Output = T> + 'static,
    {
        match self.remote() {
            Some(mailbox) => mailbox.request_async(move |_| job()).wait().map_err(|error| error.to_string()),
            None => tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| error.to_string())
                .map(|runtime| runtime.block_on(job())),
        }
    }
}
