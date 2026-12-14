//! `worker/cdp/realm-sessions.ts` and the per-connection half of `worker/cdp/session.ts` for the
//! Host page target: each DevTools connection owns one realm session per visible Client
//! execution context (all Clients, or only the `clientSourceId` selection), with its own Client
//! Runtime and Client source session ids (`realms/client/index.ts` `openSession`). Every domain
//! adapter runs under the hub lock through a [`SessionCtx`]; Client replies re-enter through
//! [`SessionCtx::on_reply`] after the lock is released, so a reply may issue the next request.

use super::cdp_debugger::DebuggerState;
use super::cdp_dom::DomSession;
use super::cdp_runtime::{self, ObjectTable};
use super::console::ConsoleStore;
use super::cordis::CordisTreeStore;
use super::network_domain::NetworkSink;
use super::rpc::{ClientRpcError, ClientRuntimeRouter, ClientRuntimeTarget, ClientSourceRouter, Deferred, RpcReply};
use super::server::{Hub, SessionSink};
use super::source::SourceRegistry;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

/// One Client realm opened for one DevTools connection.
pub(super) struct RealmEntry {
    pub target: ClientRuntimeTarget,
    /// `ClientRuntimeSessionId` shared by this connection's Runtime and Console backends.
    pub runtime_session: String,
    /// `ClientSourceSessionId`.
    pub source_session: String,
    /// Active `client-console/enable` subscription.
    pub console: Option<u64>,
    pub announced: bool,
    /// `ClientScriptIdentity`: Client-local script key -> public Runtime script key.
    script_ids: HashMap<String, String>,
    /// `ClientSourceBackend.scripts`: public key -> Client-local key, filled by the catalog.
    pub local_keys: HashMap<String, String>,
    /// The loaded catalog (`listScripts`), descriptors already carrying public keys.
    pub catalog: Option<Vec<Value>>,
}

impl RealmEntry {
    fn new(target: ClientRuntimeTarget) -> Self {
        Self {
            target,
            runtime_session: uuid::Uuid::new_v4().to_string(),
            source_session: uuid::Uuid::new_v4().to_string(),
            console: None,
            announced: false,
            script_ids: HashMap::new(),
            local_keys: HashMap::new(),
            catalog: None,
        }
    }

    pub fn context_id(&self) -> i64 {
        self.target.context_id
    }

    pub fn supports(&self, capability: &str) -> bool {
        self.target.source.supports(capability)
    }

    /// `ClientScriptIdentity.toRuntime`.
    pub fn to_runtime(&mut self, local: &str) -> String {
        if let Some(key) = self.script_ids.get(local) {
            return key.clone();
        }
        let key = format!("client:{}:{}", self.target.context_id.unsigned_abs(), self.script_ids.len() + 1);
        self.script_ids.insert(local.into(), key.clone());
        key
    }
}

/// Everything one Host-target DevTools connection owns besides Network and diagnostics.
pub(super) struct CdpState {
    /// `InspectorRealmSessionSet.connectionId`, the namespace of Runtime object ids.
    pub connection_id: String,
    pub realms: Vec<RealmEntry>,
    pub runtime_enabled: bool,
    pub objects: ObjectTable,
    pub debugger: DebuggerState,
    pub dom: DomSession,
}

impl CdpState {
    pub fn new(cordis: &CordisTreeStore, selection: Option<&str>, targets: Vec<ClientRuntimeTarget>) -> Self {
        let realms = targets.into_iter().filter(|t| includes(selection, t)).map(RealmEntry::new).collect();
        Self {
            connection_id: uuid::Uuid::new_v4().to_string(),
            realms,
            runtime_enabled: false,
            objects: ObjectTable::default(),
            debugger: DebuggerState::default(),
            dom: DomSession::new(cordis, selection),
        }
    }

    pub fn realm(&self, context_id: i64) -> Option<&RealmEntry> {
        self.realms.iter().find(|r| r.context_id() == context_id)
    }

    pub fn realm_mut(&mut self, context_id: i64) -> Option<&mut RealmEntry> {
        self.realms.iter_mut().find(|r| r.context_id() == context_id)
    }

    pub fn by_unique(&self, unique: &str) -> Option<&RealmEntry> {
        self.realms.iter().find(|r| r.target.unique_context_id == unique)
    }

    /// `bySource`: the realm of one active Client generation.
    pub fn by_source(&self, source_id: &str, generation: &str) -> Option<&RealmEntry> {
        self.realms
            .iter()
            .find(|r| r.target.source.descriptor.source_id == source_id && r.target.source.descriptor.generation == generation)
    }
}

/// `InspectorRealmSessionSet.includes`.
fn includes(selection: Option<&str>, target: &ClientRuntimeTarget) -> bool {
    selection.map_or(true, |id| target.source.descriptor.source_id == id)
}

/// One DevTools connection's state plus the hub parts its domains use, borrowed under the hub
/// lock. Work queued in `deferred` (Client replies, listener calls) runs after the lock is
/// released.
pub(super) struct SessionCtx<'a> {
    pub id: u64,
    pub hub: Weak<Hub>,
    pub sink: &'a Arc<SessionSink>,
    pub selection: Option<&'a str>,
    pub state: &'a mut CdpState,
    pub registry: &'a SourceRegistry,
    pub runtime: &'a mut ClientRuntimeRouter,
    pub sources: &'a mut ClientSourceRouter,
    pub console: &'a mut ConsoleStore,
    pub target_id: &'a str,
    pub deferred: Vec<Deferred>,
}

/// Completion of an operation whose reply arrives later.
pub(super) type Then = Box<dyn FnOnce(&mut SessionCtx<'_>, Result<Value, ClientRpcError>) + Send>;

impl SessionCtx<'_> {
    pub fn event(&self, method: &str, params: Value) {
        self.sink.send_event(method, params);
    }

    /// Send the CDP response for `id` (`respondToCdpRequest`).
    pub fn respond(&self, id: u64, result: Result<Value, String>) {
        let envelope = match result {
            Ok(result) => json!({ "id": id, "result": result }),
            Err(message) => super::cdp::cdp_error(id, -32000, &message),
        };
        self.sink.send_json(&envelope);
    }

    /// A Client reply routed back into this connection after the hub lock is released. Nothing
    /// runs when the connection closed meanwhile (its pending work was rejected at close).
    pub fn on_reply(&self, then: Then) -> RpcReply {
        let (hub, session) = (self.hub.clone(), self.id);
        Box::new(move |result| {
            let Some(hub) = hub.upgrade() else { return };
            hub.with_session(session, move |ctx| then(ctx, result));
        })
    }

    /// [`Self::on_reply`] that answers CDP request `id` with `project`'s result.
    pub fn reply(
        &self,
        id: u64,
        project: impl FnOnce(&mut SessionCtx<'_>, Value) -> Result<Value, String> + Send + 'static,
    ) -> RpcReply {
        self.on_reply(Box::new(move |ctx, result| {
            let response = result.map_err(|e| e.message).and_then(|value| project(ctx, value));
            ctx.respond(id, response);
        }))
    }

    /// Send one Client Runtime command for a realm of this connection.
    pub fn runtime_request(&mut self, context_id: i64, command: Value, reply: RpcReply) {
        let Some(entry) = self.state.realm(context_id) else {
            let error = ClientRpcError { code: None, message: "Client execution context is no longer available".into() };
            self.deferred.push(Box::new(move || reply(Err(error))));
            return;
        };
        let (target, session) = (entry.target.clone(), entry.runtime_session.clone());
        let now = std::time::Instant::now();
        let deferred = self.runtime.request(self.registry, &target, &session, command, reply, now);
        self.deferred.extend(deferred);
    }

    /// Send one Client source command for a realm of this connection.
    pub fn source_request(&mut self, context_id: i64, command: Value, reply: RpcReply) {
        let Some(entry) = self.state.realm(context_id) else {
            let error = ClientRpcError { code: None, message: "Client source session is closed".into() };
            self.deferred.push(Box::new(move || reply(Err(error))));
            return;
        };
        let (source, session) = (entry.target.source.descriptor.clone(), entry.source_session.clone());
        let now = std::time::Instant::now();
        let deferred = self.sources.request(self.registry, &source, &session, command, reply, now);
        self.deferred.extend(deferred);
    }
}

/// `Promise.all` over Client replies: `done` runs once with the first failure, if any.
pub(super) struct Join {
    remaining: usize,
    error: Option<String>,
    done: Option<Box<dyn FnOnce(&mut SessionCtx<'_>, Option<String>) + Send>>,
}

pub(super) type JoinRef = Arc<Mutex<Join>>;

impl Join {
    /// A join of `count` parts; with none, `done` runs now.
    pub fn start(
        ctx: &mut SessionCtx<'_>,
        count: usize,
        done: impl FnOnce(&mut SessionCtx<'_>, Option<String>) + Send + 'static,
    ) -> JoinRef {
        let join = Arc::new(Mutex::new(Join { remaining: count, error: None, done: Some(Box::new(done)) }));
        if count == 0 {
            let done = join.lock().ok().and_then(|mut j| j.done.take());
            if let Some(done) = done {
                done(ctx, None);
            }
        }
        join
    }

    /// One part settled.
    pub fn settle(join: &JoinRef, ctx: &mut SessionCtx<'_>, error: Option<String>) {
        let finished = match join.lock() {
            Ok(mut join) => {
                join.remaining = join.remaining.saturating_sub(1);
                if join.error.is_none() {
                    join.error = error;
                }
                if join.remaining == 0 {
                    join.done.take().map(|done| (done, join.error.take()))
                } else {
                    None
                }
            }
            Err(_) => None,
        };
        if let Some((done, error)) = finished {
            done(ctx, error);
        }
    }
}

/// A Client execution context was admitted: open its realm session for this connection
/// (`receiveRealm('opened')` in every domain).
pub(super) fn target_opened(ctx: &mut SessionCtx<'_>, target: &ClientRuntimeTarget) {
    if !includes(ctx.selection, target) || ctx.state.realm(target.context_id).is_some() {
        return;
    }
    ctx.state.realms.push(RealmEntry::new(target.clone()));
    if ctx.state.runtime_enabled {
        // The Client Runtime backend enables without a round trip.
        if cdp_runtime::attach_console(ctx, target.context_id).is_err() {
            close_realm(ctx, target.context_id);
            return;
        }
        cdp_runtime::announce(ctx, target.context_id);
    }
    if ctx.state.debugger.enabled {
        super::cdp_debugger::publish_catalog(ctx, target.context_id, None);
    }
}

/// A Client execution context was removed: release everything this connection held for it.
pub(super) fn target_closed(ctx: &mut SessionCtx<'_>, context_id: i64) {
    if ctx.state.realm(context_id).is_none() {
        return;
    }
    cdp_runtime::realm_closed(ctx, context_id);
    ctx.state.debugger.scripts.remove_realm(context_id);
    close_realm(ctx, context_id);
}

/// `InspectorRealmSession.close`: Console, Sources and Runtime sessions of one realm.
fn close_realm(ctx: &mut SessionCtx<'_>, context_id: i64) {
    let Some(index) = ctx.state.realms.iter().position(|r| r.context_id() == context_id) else { return };
    let entry = ctx.state.realms.remove(index);
    close_entry(ctx.registry, ctx.runtime, ctx.sources, &entry, &mut ctx.deferred);
}

fn close_entry(
    registry: &SourceRegistry,
    runtime: &mut ClientRuntimeRouter,
    sources: &mut ClientSourceRouter,
    entry: &RealmEntry,
    deferred: &mut Vec<Deferred>,
) {
    if let Some(id) = entry.console {
        runtime.unsubscribe_console(registry, id);
    }
    if entry.supports("client-sources") {
        deferred.extend(sources.close_session(registry, &entry.target.source.descriptor, &entry.source_session));
    }
    deferred.extend(runtime.close_target_session(registry, &entry.target, &entry.runtime_session));
}

/// `CdpSession.close` for the realm half: Console subscriptions first (`runtime.close()`), then
/// every realm session (`realms.close()`), rejecting that connection's pending Client work.
pub(super) fn close_session(
    state: CdpState,
    registry: &SourceRegistry,
    runtime: &mut ClientRuntimeRouter,
    sources: &mut ClientSourceRouter,
) -> Vec<Deferred> {
    let mut deferred = Vec::new();
    let mut realms = state.realms;
    for entry in &mut realms {
        if let Some(id) = entry.console.take() {
            runtime.unsubscribe_console(registry, id);
        }
    }
    for entry in &realms {
        close_entry(registry, runtime, sources, entry, &mut deferred);
    }
    deferred
}
