//! The hub endpoint (`worker/bridge/endpoint.ts`, `worker/server.ts`, `host/bridge/controller.ts`,
//! and the `/inspector/devtools` asset rules of `host/plugin.ts`) on std threads: one loopback
//! listener, discovery JSON, the Host page target, proxied client targets, the token-guarded
//! `/ingest` Client source socket (`acceptIngest`), the pump that moves Host observations into
//! the stores, and the deadline thread of the Client RPC owners.

use super::admission::{self, AdmissionRequest, Decision, InspectorAdmission, Transport};
use super::buffer::{InspectorSourceBufferOptions, INSPECTOR_PROTOCOL_VERSION};
use super::capture::{self, CaptureLimits};
use super::cdp::{self, parse_cdp_request, PRODUCT, TARGET_TITLE};
use super::client_bridge::{ClientAttachment, ClientCdpBridge};
use super::config::{resolve_inspector_options, InspectorOptions, InspectorSpec};
use super::console::ConsoleStore;
use super::buffer::max_state_payload_bytes;
use super::cordis::{CordisTreeProducer, CordisTreeStore, FiberRecord, CORDIS_TREE_TOPIC};
use super::frames::{utf16_prefix, SourceOpenFrame, SourceToWorkerFrame};
use super::json::{inspector_id, monotonic_ms};
use super::network_domain::{NetworkDomain, NetworkSink};
use super::network_store::{IngestedRecord, NetworkStore, SourceDescriptor};
use super::query::{QueryRouter, QueryTransport};
use super::realm_sessions::{self, CdpState, SessionCtx};
use super::rpc::{ClientRealms, ClientRuntimeRouter, ClientSourceRouter, Deferred, RpcParts};
use super::source::{
    ConnectionId, HostSource, RecordConsumer, RegistryOutput, SourceConnection, SourceEvent, SourceRegistry,
};
use super::ws::{self, Message, ReadError};
use super::InspectorService;
use base64::Engine;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Condvar, Mutex, OnceLock, RwLock, Weak};
use std::thread;
use std::time::{Duration, Instant};

pub const DEVTOOLS_PATH: &str = "/inspector/devtools";
/// `INSPECTOR_CLIENT_QUERY`.
pub const CLIENT_QUERY: &str = "clientSourceId";
const MAX_HEAD_BYTES: usize = 16 * 1024;
/// Absolute deadline for a complete request head, however slowly it trickles in.
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
/// Concurrent accepted connections; the next one is refused with 503.
pub const MAX_CONNECTIONS: usize = 64;

/// Addresses and Client bootstrap of a bound hub (`InspectorEndpoint`).
#[derive(Clone, Debug, PartialEq)]
pub struct InspectorEndpoint {
    pub http_url: String,
    pub web_socket_debugger_url: String,
    pub devtools_frontend_url: String,
    /// `InspectorClientBootstrap`, injected as `__DSH_INSPECTOR__` by the client step.
    pub client: Value,
}

pub(super) enum Outbound {
    Text(String),
    Pong(Vec<u8>),
    /// Close frame; `None` sends an empty close payload (echo of a peer close without code).
    Close(Option<u16>, String),
    /// Stop the writer without a close frame (the socket is already cut).
    Abort,
}

/// Fixed charge per queued entry, so zero-length entries (an empty Pong) still consume budget.
pub const OUTBOUND_ENTRY_COST: usize = super::config::OUTBOUND_ENTRY_CHARGE as usize;

impl Outbound {
    fn queued_bytes(&self) -> usize {
        OUTBOUND_ENTRY_COST
            + match self {
                Outbound::Text(text) => text.len(),
                Outbound::Pong(payload) => payload.len(),
                Outbound::Close(_, reason) => reason.len(),
                Outbound::Abort => 0,
            }
    }

    fn close(code: u16, reason: &str) -> Self {
        Outbound::Close(Some(code), reason.into())
    }
}

/// Per-connection outbound queue bounded in serialized bytes plus [`OUTBOUND_ENTRY_COST`] per
/// entry. Sending never blocks: a reader that lets more than `maxSessionOutboundBytes` pile up
/// is disconnected instead, so neither the pump nor a call site waits on a slow socket and
/// journal eviction is not defeated. Close and Abort entries are charged but never refused.
pub(super) struct SessionSink {
    tx: Mutex<Sender<Outbound>>,
    queued: Arc<AtomicUsize>,
    budget: usize,
    overflowed: AtomicBool,
    socket: TcpStream,
}

impl SessionSink {
    pub(super) fn new(tx: Sender<Outbound>, queued: Arc<AtomicUsize>, budget: usize, socket: TcpStream) -> Self {
        Self { tx: Mutex::new(tx), queued, budget, overflowed: AtomicBool::new(false), socket }
    }

    pub(super) fn send(&self, message: Outbound) {
        if self.overflowed.load(Ordering::SeqCst) {
            return;
        }
        let size = message.queued_bytes();
        let after = self.queued.fetch_add(size, Ordering::SeqCst) + size;
        let control = matches!(message, Outbound::Close(..) | Outbound::Abort);
        if !control && after > self.budget {
            self.queued.fetch_sub(size, Ordering::SeqCst);
            self.overflow();
            return;
        }
        let sent = self.tx.lock().map(|tx| tx.send(message).is_ok()).unwrap_or(false);
        if !sent {
            self.queued.fetch_sub(size, Ordering::SeqCst);
        }
    }

    /// Cut the connection: the reader loop sees EOF and detaches the session; the writer stops.
    fn overflow(&self) {
        if self.overflowed.swap(true, Ordering::SeqCst) {
            return;
        }
        cut(&self.socket);
        let abort = Outbound::Abort;
        self.queued.fetch_add(abort.queued_bytes(), Ordering::SeqCst);
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(abort);
        }
    }

    #[cfg(test)]
    pub(super) fn overflowed(&self) -> bool {
        self.overflowed.load(Ordering::SeqCst)
    }

    #[cfg(test)]
    pub(super) fn queued(&self) -> usize {
        self.queued.load(Ordering::SeqCst)
    }

    fn text(&self, value: &Value) {
        self.send(Outbound::Text(value.to_string()));
    }

    /// Queue one CDP message (response or event).
    pub(super) fn send_json(&self, value: &Value) {
        self.text(value);
    }
}

impl NetworkSink for SessionSink {
    fn send_event(&self, method: &str, params: Value) {
        self.text(&json!({ "method": method, "params": params }));
    }
}

/// One Host-target DevTools connection.
pub(super) struct Session {
    sink: Arc<SessionSink>,
    diagnostics: bool,
    selection: Option<String>,
    /// Realm sessions, Runtime objects, Debugger scripts and the Cordis DOM.
    cdp: CdpState,
}

struct HubInner {
    registry: SourceRegistry,
    network: NetworkDomain,
    console: ConsoleStore,
    cordis: CordisTreeStore,
    sessions: HashMap<u64, Session>,
    queries: QueryRouter,
    runtime: ClientRuntimeRouter,
    client_sources: ClientSourceRouter,
    /// Open `/ingest` carriers, disconnected with `Client ingest endpoint stopped` on shutdown.
    ingest: HashMap<ConnectionId, Arc<IngestConnection>>,
}

/// The record consumers (`[networkStore, cordisTrees]`, plus the Host console ring, which
/// only Host records feed: Client Console arrives as `client-console/event`, not records).
struct Stores<'a> {
    network: &'a mut NetworkDomain,
    console: &'a mut ConsoleStore,
    cordis: &'a mut CordisTreeStore,
    events: StoreEvents,
}

/// What the stores report back to sessions after one registry call: Host console lines and
/// Cordis store changes (`snapshot-changed` / `source-disconnected`).
#[derive(Default)]
struct StoreEvents {
    console: Vec<Value>,
    cordis_changed: bool,
    disconnected: Vec<SourceDescriptor>,
}

impl<'a> Stores<'a> {
    fn new(network: &'a mut NetworkDomain, console: &'a mut ConsoleStore, cordis: &'a mut CordisTreeStore) -> Self {
        Self { network, console, cordis, events: StoreEvents::default() }
    }
}

impl RecordConsumer for Stores<'_> {
    fn replace(&mut self, source: &SourceDescriptor, records: &[IngestedRecord]) -> Result<(), String> {
        self.network.replace(source, records);
        let changed = self.cordis.replace(source, records)?;
        self.events.cordis_changed |= changed;
        Ok(())
    }

    fn append(&mut self, source: &SourceDescriptor, records: &[IngestedRecord]) -> Result<(), String> {
        self.network.append(source, records);
        if source.kind == "host" {
            self.events.console.extend(self.console.append(records));
        }
        let changed = self.cordis.append(source, records)?;
        self.events.cordis_changed |= changed;
        Ok(())
    }

    fn close(&mut self, source: &SourceDescriptor, reason: &str) {
        self.network.close_source(source, reason);
        if self.cordis.close(source, reason) {
            self.events.cordis_changed = true;
            self.events.disconnected.push(source.clone());
        }
    }
}

/// The Host's in-process carrier (the original Host `MessagePort`).
struct HostConnection {
    source: Arc<HostSource>,
}

/// Connection id of the Host carrier; `/ingest` carriers count from 1.
const HOST_CONNECTION: ConnectionId = 0;

impl SourceConnection for HostConnection {
    fn id(&self) -> ConnectionId {
        HOST_CONNECTION
    }

    fn kind(&self) -> &'static str {
        "host"
    }

    /// `source/accepted` and `append-acknowledged` need no credit in process; a
    /// `source/resnapshot` makes the pump send a replacement next.
    fn send(&self, frame: Value) {
        if frame.get("t").and_then(Value::as_str) == Some("source/resnapshot") {
            self.source.request_replacement();
        }
    }

    /// The in-process Host cannot be cut off; a rejected Host batch is dropped.
    fn close(&self, _code: u16, _reason: &str) {}
}

/// One `/ingest` socket (`acceptIngest`'s `SourceConnection` and query transport). Sends queue
/// into the bounded `SessionSink` and stop once a close was requested.
pub(super) struct IngestConnection {
    id: ConnectionId,
    sink: Arc<SessionSink>,
    closed: AtomicBool,
}

impl IngestConnection {
    fn send_frame(&self, frame: &Value) {
        if !self.closed.load(Ordering::SeqCst) {
            self.sink.text(frame);
        }
    }

    /// Close once; the reason is cut to 123 code units as the original did.
    fn finish(&self, code: Option<u16>, reason: &str) {
        if !self.closed.swap(true, Ordering::SeqCst) {
            self.sink.send(Outbound::Close(code, utf16_prefix(reason, 123)));
        }
    }

    fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }
}

impl SourceConnection for IngestConnection {
    fn id(&self) -> ConnectionId {
        self.id
    }

    fn kind(&self) -> &'static str {
        "client"
    }

    fn send(&self, frame: Value) {
        self.send_frame(&frame);
    }

    fn close(&self, code: u16, reason: &str) {
        self.finish(Some(code), reason);
    }
}

impl QueryTransport for IngestConnection {
    fn send(&self, frame: Value) {
        self.send_frame(&frame);
    }

    fn close(&self, code: u16, reason: &str) {
        self.finish(Some(code), reason);
    }
}

fn run(deferred: Vec<Deferred>) {
    for work in deferred {
        work();
    }
}

/// Shared hub state.
pub struct Hub {
    /// Lets reply callbacks re-enter the hub without keeping it alive.
    weak: Weak<Hub>,
    spec: InspectorSpec,
    target_id: String,
    client_token: String,
    host: Arc<HostSource>,
    host_connection: Arc<dyn SourceConnection>,
    inner: Mutex<HubInner>,
    rpc_wake: Mutex<bool>,
    rpc_signal: Condvar,
    bridge: RwLock<Option<Arc<dyn ClientCdpBridge>>>,
    admission: RwLock<Option<Arc<dyn InspectorAdmission>>>,
    cordis_producer: Mutex<CordisTreeProducer>,
    fiber_publisher: Mutex<Option<Arc<super::fiber_hook::FiberPublisher>>>,
    /// This hub's capture installation, stopped and awaited by its own shutdown even after a
    /// later inspector took the routing slot.
    capture_lifetime: Mutex<Option<Arc<capture::Lifetime>>>,
    address: OnceLock<SocketAddr>,
    stopping: AtomicBool,
    next_session: AtomicU64,
    streams: Mutex<HashMap<u64, TcpStream>>,
    next_connection: AtomicU64,
    connections: Arc<AtomicUsize>,
    live_threads: Arc<AtomicUsize>,
}

impl Hub {
    pub fn target_id(&self) -> &str {
        &self.target_id
    }

    pub(crate) fn host_source(&self) -> &Arc<HostSource> {
        &self.host
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HubInner> {
        self.inner.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Forget and shut down one tracked connection.
    fn untrack(&self, connection: u64) {
        let tracked = self.streams.lock().ok().and_then(|mut s| s.remove(&connection));
        if let Some(tracked) = tracked {
            cut(&tracked);
        }
    }

    /// Accepted connections currently holding a slot.
    #[cfg(test)]
    pub(crate) fn connection_count(&self) -> usize {
        self.connections.load(Ordering::SeqCst)
    }

    /// Open CDP sessions (Host target).
    #[cfg(test)]
    pub(crate) fn session_count(&self) -> usize {
        self.lock().sessions.len()
    }

    fn admission(&self) -> Option<Arc<dyn InspectorAdmission>> {
        self.admission.read().ok().and_then(|a| a.clone())
    }

    pub(crate) fn cordis_tree(&self) -> Value {
        self.lock().cordis.read_tree(None)
    }

    pub(crate) fn network_call(&self, session: u64, method: &str, params: &Map<String, Value>) -> Result<Value, String> {
        let mut inner = self.lock();
        let sink: Arc<dyn NetworkSink> = match inner.sessions.get(&session) {
            Some(s) => s.sink.clone(),
            None => return Err("inspector: session closed".into()),
        };
        inner.network.handle(method, params, session, sink)
    }

    pub(crate) fn set_diagnostics(&self, session: u64, enabled: bool) -> Value {
        let mut inner = self.lock();
        let selection = match inner.sessions.get_mut(&session) {
            Some(s) => {
                s.diagnostics = enabled;
                s.selection.clone()
            }
            None => None,
        };
        inner.registry.describe(selection.as_deref())
    }

    pub(crate) fn visible_sources(&self, session: u64) -> Value {
        let inner = self.lock();
        let selection = inner.sessions.get(&session).and_then(|s| s.selection.clone());
        inner.registry.describe(selection.as_deref())
    }

    pub(crate) fn visible_tree(&self, session: u64) -> Value {
        let inner = self.lock();
        let selection = inner.sessions.get(&session).and_then(|s| s.selection.clone());
        inner.cordis.read_tree(selection.as_deref())
    }

    /// Move one Host frame through the registry into every store, then notify sessions.
    fn ingest_host(&self, frame: SourceToWorkerFrame) {
        let deferred = {
            let mut guard = self.lock();
            let inner = &mut *guard;
            let mut stores = Stores::new(&mut inner.network, &mut inner.console, &mut inner.cordis);
            let mut out = RegistryOutput::default();
            inner.registry.receive_trusted(&self.host_connection, frame, &mut stores, &mut out);
            let events = stores.events;
            self.deliver(inner, out, events)
        };
        run(deferred);
    }

    /// One decoded `/ingest` frame: the query peer first, then the source registry.
    fn ingest_client(&self, connection: &Arc<IngestConnection>, value: Value) {
        let deferred = {
            let mut guard = self.lock();
            if self.stopping.load(Ordering::SeqCst) {
                return;
            }
            let inner = &mut *guard;
            let cordis = &inner.cordis;
            if inner.queries.receive(connection.id, &value, || cordis.read_tree(None)) {
                return;
            }
            let carrier: Arc<dyn SourceConnection> = connection.clone();
            let mut stores = Stores::new(&mut inner.network, &mut inner.console, &mut inner.cordis);
            let mut out = RegistryOutput::default();
            inner.registry.receive(&carrier, &value, &mut stores, &mut out);
            let events = stores.events;
            self.deliver(inner, out, events)
        };
        run(deferred);
    }

    /// A carrier closed: revoke its query peer, then close every generation it carried.
    fn disconnect_carrier(&self, inner: &mut HubInner, connection: ConnectionId, reason: &str) -> Vec<Deferred> {
        inner.queries.close_peer(connection);
        let mut stores = Stores::new(&mut inner.network, &mut inner.console, &mut inner.cordis);
        let mut out = RegistryOutput::default();
        inner.registry.disconnect(connection, reason, &mut stores, &mut out);
        let events = stores.events;
        self.deliver(inner, out, events)
    }

    /// Deliver Cordis store changes to every connection's DOM, registry events in order (query
    /// admission, Client RPC owners, each connection's realm sessions), Host console lines to
    /// Runtime sessions, and `DSHInspector.sourcesChanged` to diagnostic sessions.
    fn deliver(&self, inner: &mut HubInner, out: RegistryOutput, events: StoreEvents) -> Vec<Deferred> {
        let mut deferred = Vec::new();
        if events.cordis_changed {
            for session in inner.sessions.values_mut() {
                session.cdp.dom.store_changed(&inner.cordis, &events.disconnected, &session.sink);
            }
        }
        for event in out.events {
            match event {
                SourceEvent::Opened { source, connection } => {
                    let d = &source.descriptor;
                    inner.queries.accept(connection, &d.source_id, &d.generation);
                    deferred.extend(inner.runtime.open(&source));
                    if let Some(target) = inner.runtime.by_source(d) {
                        deferred.extend(self.each_session(inner, |ctx| realm_sessions::target_opened(ctx, &target)));
                    }
                }
                SourceEvent::Closed { source, reason } => {
                    let target = inner.runtime.by_source(&source.descriptor);
                    deferred.extend(inner.runtime.remove(&source, &reason));
                    deferred.extend(inner.client_sources.source_closed(&source, &reason));
                    inner.queries.disconnect(&source.descriptor);
                    if let Some(target) = target {
                        deferred.extend(self.each_session(inner, |ctx| realm_sessions::target_closed(ctx, target.context_id)));
                    }
                }
                SourceEvent::RuntimeResponse { source, frame } => {
                    deferred.extend(inner.runtime.settle(&inner.registry, &source, frame));
                }
                SourceEvent::ConsoleEvent { source, frame } => deferred.extend(inner.runtime.console_event(&source, &frame)),
                SourceEvent::SourcesResponse { source, frame } => deferred.extend(inner.client_sources.settle(&source, frame)),
            }
        }
        for session in inner.sessions.values() {
            if session.cdp.runtime_enabled {
                for params in &events.console {
                    session.sink.send_event("Runtime.consoleAPICalled", params.clone());
                }
            }
        }
        if out.status_changed {
            for session in inner.sessions.values().filter(|s| s.diagnostics) {
                let sources = inner.registry.describe(session.selection.as_deref());
                session.sink.send_event("DSHInspector.sourcesChanged", json!({ "sources": sources }));
            }
        }
        deferred
    }

    /// Run `f` over every connection's realm state (context admission and removal).
    fn each_session(&self, inner: &mut HubInner, mut f: impl FnMut(&mut SessionCtx<'_>)) -> Vec<Deferred> {
        let mut deferred = Vec::new();
        let ids: Vec<u64> = inner.sessions.keys().copied().collect();
        for id in ids {
            if let Some(mut ctx) = self.session_ctx(inner, id) {
                f(&mut ctx);
                deferred.append(&mut ctx.deferred);
            }
        }
        deferred
    }

    fn session_ctx<'a>(&'a self, inner: &'a mut HubInner, id: u64) -> Option<SessionCtx<'a>> {
        let session = inner.sessions.get_mut(&id)?;
        Some(SessionCtx {
            id,
            hub: self.weak.clone(),
            sink: &session.sink,
            selection: session.selection.as_deref(),
            state: &mut session.cdp,
            registry: &inner.registry,
            runtime: &mut inner.runtime,
            sources: &mut inner.client_sources,
            console: &mut inner.console,
            target_id: &self.target_id,
            deferred: Vec::new(),
        })
    }

    /// Run `f` over one connection's realm domains under the hub lock, then the Client work it
    /// queued; `None` once the connection closed.
    pub(super) fn with_session<R>(&self, id: u64, f: impl FnOnce(&mut SessionCtx<'_>) -> R) -> Option<R> {
        let (result, deferred) = {
            let mut guard = self.lock();
            let mut ctx = self.session_ctx(&mut guard, id)?;
            let result = f(&mut ctx);
            (result, std::mem::take(&mut ctx.deferred))
        };
        run(deferred);
        self.wake_timer();
        Some(result)
    }

    /// Run `f` over the Client RPC owners under the hub lock, then its deferred replies.
    pub(super) fn with_rpc<R>(&self, f: impl FnOnce(&mut RpcParts<'_>) -> (R, Vec<Deferred>)) -> R {
        let (result, deferred) = {
            let mut guard = self.lock();
            let inner = &mut *guard;
            let mut parts =
                RpcParts { registry: &inner.registry, runtime: &mut inner.runtime, sources: &mut inner.client_sources };
            f(&mut parts)
        };
        run(deferred);
        self.wake_timer();
        result
    }

    fn wake_timer(&self) {
        if let Ok(mut woken) = self.rpc_wake.lock() {
            *woken = true;
        }
        self.rpc_signal.notify_all();
    }

    /// Expire overdue Client requests; returns the next deadline.
    fn expire_rpc(&self, now: Instant) -> Option<Instant> {
        let (deferred, next) = {
            let mut guard = self.lock();
            let inner = &mut *guard;
            let mut deferred = inner.runtime.expire(&inner.registry, now);
            deferred.extend(inner.client_sources.expire(now));
            let next = [inner.runtime.next_deadline(), inner.client_sources.next_deadline()].into_iter().flatten().min();
            (deferred, next)
        };
        run(deferred);
        next
    }

    fn port(&self) -> u16 {
        self.address.get().map(|a| a.port()).unwrap_or(0)
    }

    fn page_url(&self, id: &str) -> String {
        format!("ws://{}:{}/devtools/page/{id}", self.spec.host, self.port())
    }

    fn frontend_url(&self, id: &str) -> String {
        format!(
            "devtools://devtools/bundled/devtools_app.html?ws={}:{}/devtools/page/{id}&panel=elements&noJavaScriptCompletion=true",
            self.spec.host,
            self.port()
        )
    }

    fn targets(&self) -> Value {
        let mut list = vec![json!({
            "id": self.target_id, "type": "page", "title": TARGET_TITLE,
            "description": "Experimental cross-realm Inspector target", "url": "dsh://host",
            "webSocketDebuggerUrl": self.page_url(&self.target_id),
            "devtoolsFrontendUrl": self.frontend_url(&self.target_id),
        })];
        if let Some(bridge) = self.bridge() {
            for target in bridge.targets() {
                list.push(json!({
                    "id": target.id, "type": "page", "title": target.title,
                    "description": "dsh Client renderer (WebView2)", "url": target.url,
                    "webSocketDebuggerUrl": self.page_url(&target.id),
                    "devtoolsFrontendUrl": self.frontend_url(&target.id),
                }));
            }
        }
        Value::Array(list)
    }

    fn bridge(&self) -> Option<Arc<dyn ClientCdpBridge>> {
        self.bridge.read().ok().and_then(|b| b.clone())
    }

    /// `authorizedClient`: the random subprotocol token plus a loopback or configured origin.
    pub fn authorized_client(&self, headers: &[(String, String)]) -> bool {
        let protocols = header(headers, "sec-websocket-protocol").unwrap_or("");
        if !protocols.split(',').map(str::trim).any(|p| p == self.client_token) {
            return false;
        }
        let Some(origin) = header(headers, "origin") else { return true };
        if self.spec.client_origins.iter().any(|o| o == origin) {
            return true;
        }
        match url::Url::parse(origin) {
            Ok(url) => matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]" | "::1")),
            Err(_) => false,
        }
    }
}

/// Running inspector owner (`InspectorHandle`).
pub struct InspectorHandle {
    hub: Arc<Hub>,
    pub endpoint: InspectorEndpoint,
    closed: OnceLock<Result<(), String>>,
}

impl InspectorHandle {
    /// The `inspector` service (`ctx.inspector`).
    pub fn service(&self) -> InspectorService {
        InspectorService { hub: self.hub.clone() }
    }

    /// Install the shell's client-realm bridge (Windows WebView2).
    pub fn set_client_bridge(&self, bridge: Option<Arc<dyn ClientCdpBridge>>) {
        if let Ok(mut slot) = self.hub.bridge.write() {
            *slot = bridge;
        }
    }

    pub fn client_token(&self) -> &str {
        &self.hub.client_token
    }

    /// Install the application's admission for the DevTools routes. Without one they answer
    /// 503; with one only an admitted `owner` principal is served.
    pub fn set_admission(&self, admission: Option<Arc<dyn InspectorAdmission>>) {
        if let Ok(mut slot) = self.hub.admission.write() {
            *slot = admission;
        }
    }

    #[cfg(test)]
    pub(crate) fn hub(&self) -> &Arc<Hub> {
        &self.hub
    }

    /// The Worker-to-Client RPC seam (Client Runtime contexts, Console, Sources).
    pub fn client_realms(&self) -> ClientRealms {
        ClientRealms { hub: self.hub.clone() }
    }

    /// Stop capture, close sockets and wait up to `stopTimeoutMs` for every hub thread.
    pub fn close(&self) -> Result<(), String> {
        self.closed.get_or_init(|| shutdown(&self.hub)).clone()
    }

    /// Publish the inspected root's current fibers now (the first Host Cordis tree); an
    /// empty tree when the host gave no root.
    pub(super) fn publish_current_fibers(&self) -> Result<(), String> {
        let publisher = self.hub.fiber_publisher.lock().ok().and_then(|slot| slot.clone());
        match publisher {
            Some(publisher) => publisher.publish(&self.hub),
            None => self.service().publish_fibers(&[]),
        }
    }
}

impl Drop for InspectorHandle {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

/// Node's `socket.destroy()` for a socket other threads may be blocked on: shut it down and,
/// on Windows, cancel the reads and writes pending on it. Winsock's `shutdown` leaves a
/// blocked `recv` or `send` waiting (POSIX wakes it with EOF or EPIPE), so a reader would
/// never see the cut. A `recv` started after the shutdown fails at once on both.
fn cut(socket: &TcpStream) {
    let _ = socket.shutdown(Shutdown::Both);
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawSocket;
        // SAFETY: the socket stays open for the borrow. CancelIoEx with no OVERLAPPED cancels
        // the I/O any thread has pending on the socket's file object, which every `try_clone`
        // duplicate shares; it touches no memory of ours.
        unsafe {
            windows_sys::Win32::System::IO::CancelIoEx(
                socket.as_raw_socket() as usize as windows_sys::Win32::Foundation::HANDLE,
                std::ptr::null(),
            );
        }
    }
}

fn shutdown(hub: &Arc<Hub>) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_millis(hub.spec.stop_timeout_ms);
    {
        // The stop flag shares the lock ingest frames take, so no source opens after this.
        let _guard = hub.lock();
        hub.stopping.store(true, Ordering::SeqCst);
    }
    // `network.stop()`: end body captures and await registered drains on the same clock; an
    // expired drain fails `close()` after the rest of the teardown.
    let lifetime = hub.capture_lifetime.lock().ok().and_then(|mut slot| slot.take());
    let captures = match lifetime {
        Some(lifetime) => capture::uninstall(&lifetime, deadline),
        None => Ok(()),
    };
    if let Some(publisher) = hub.fiber_publisher.lock().ok().and_then(|mut slot| slot.take()) {
        super::fiber_hook::uninstall(&publisher);
    }
    hub.host.close();
    if let Some(address) = hub.address.get() {
        let _ = TcpStream::connect_timeout(address, Duration::from_millis(200));
    }
    let mut deferred = Vec::new();
    {
        let mut guard = hub.lock();
        let inner = &mut *guard;
        let carriers: Vec<ConnectionId> = inner.ingest.drain().map(|(id, _)| id).collect();
        for connection in carriers {
            deferred.extend(hub.disconnect_carrier(inner, connection, "Client ingest endpoint stopped"));
        }
    }
    if let Ok(mut streams) = hub.streams.lock() {
        for (_, stream) in streams.drain() {
            cut(&stream);
        }
    }
    {
        let mut guard = hub.lock();
        let inner = &mut *guard;
        inner.sessions.clear();
        inner.network.close();
        deferred.extend(inner.runtime.close());
        deferred.extend(inner.client_sources.close());
        let mut stores = Stores::new(&mut inner.network, &mut inner.console, &mut inner.cordis);
        let mut out = RegistryOutput::default();
        inner.registry.close(&mut stores, &mut out);
        deferred.extend(hub.deliver(inner, out, StoreEvents::default()));
        inner.queries.close();
    }
    run(deferred);
    hub.wake_timer();
    while hub.live_threads.load(Ordering::SeqCst) > 0 {
        if Instant::now() >= deadline {
            return Err("inspector: shutdown exceeded stopTimeoutMs".into());
        }
        thread::sleep(Duration::from_millis(5));
    }
    captures
}

struct ThreadGuard(Arc<AtomicUsize>);
impl Drop for ThreadGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Spawn a counted hub thread; `false` when the OS refused the thread.
pub(super) fn spawn(hub: &Arc<Hub>, work: impl FnOnce() + Send + 'static) -> bool {
    hub.live_threads.fetch_add(1, Ordering::SeqCst);
    let guard = ThreadGuard(hub.live_threads.clone());
    // On spawn failure the closure, and with it the guard, is dropped: that is the decrement.
    thread::Builder::new()
        .name("dsh-inspector".into())
        .spawn(move || {
            let _guard = guard;
            work();
        })
        .is_ok()
}

fn random_token() -> String {
    let mut bytes = uuid::Uuid::new_v4().into_bytes().to_vec();
    bytes.extend_from_slice(&uuid::Uuid::new_v4().into_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn bind(host: &str, start: u64) -> Result<TcpListener, String> {
    let mut candidate = start;
    loop {
        match TcpListener::bind((host, candidate as u16)) {
            Ok(listener) => return Ok(listener),
            Err(error) if error.kind() == io::ErrorKind::AddrInUse && candidate != 0 => {
                if candidate == 65_535 {
                    return Err(format!("inspector: no available port from {start} through 65535"));
                }
                candidate += 1;
            }
            Err(error) => return Err(format!("inspector: {error}")),
        }
    }
}

/// `startInspector`: resolve options, bind loopback, start the pump, install the hooks.
pub fn start_inspector_with_options(options: &InspectorOptions) -> Result<InspectorHandle, String> {
    launch(options, None, None, None)
}

/// Start with the admission and client bridge in place before the listener accepts anything.
pub(crate) fn launch(
    options: &InspectorOptions,
    admission: Option<Arc<dyn InspectorAdmission>>,
    bridge: Option<Arc<dyn ClientCdpBridge>>,
    fibers: Option<Weak<dyn super::fiber_hook::FiberSource>>,
) -> Result<InspectorHandle, String> {
    let spec = resolve_inspector_options(options)?;
    let descriptor = SourceDescriptor {
        source_id: inspector_id(&format!("host-{}", uuid::Uuid::new_v4()), "sourceId")?,
        generation: uuid::Uuid::new_v4().to_string(),
        kind: "host".into(),
        label: "Host".into(),
        time_origin_ms: super::json::time_origin_ms(),
    };
    let host = Arc::new(HostSource::new(descriptor.clone(), InspectorSourceBufferOptions {
        topics: vec!["*".into()],
        max_queued_records: spec.max_queued_records as usize,
        max_queued_bytes: spec.max_queued_bytes as usize,
        max_records_per_frame: spec.max_source_records_per_frame as usize,
        max_frame_bytes: spec.max_source_frame_bytes as usize,
    }));
    let registry = SourceRegistry::new(spec.max_source_frame_bytes as usize, spec.max_source_records_per_frame as usize);
    let host_connection: Arc<dyn SourceConnection> = Arc::new(HostConnection { source: host.clone() });
    let hub = Arc::new_cyclic(|weak| Hub {
        weak: weak.clone(),
        target_id: uuid::Uuid::new_v4().to_string(),
        client_token: format!("dsh-inspector-v{INSPECTOR_PROTOCOL_VERSION}-{}", random_token()),
        host,
        host_connection,
        inner: Mutex::new(HubInner {
            registry,
            network: NetworkDomain::new(NetworkStore::new(spec.max_retained_requests as usize, spec.max_journal_bytes as usize)),
            console: ConsoleStore::default(),
            cordis: CordisTreeStore::new(spec.max_cordis_nodes, spec.max_disconnected_cordis_trees),
            sessions: HashMap::new(),
            queries: QueryRouter::new(spec.max_source_frame_bytes as usize),
            runtime: ClientRuntimeRouter::new(spec.client_runtime_timeout_ms),
            client_sources: ClientSourceRouter::new(
                spec.client_runtime_timeout_ms,
                spec.max_client_source_bytes,
                spec.max_source_frame_bytes,
            ),
            ingest: HashMap::new(),
        }),
        rpc_wake: Mutex::new(false),
        rpc_signal: Condvar::new(),
        bridge: RwLock::new(bridge),
        admission: RwLock::new(admission),
        cordis_producer: Mutex::new(CordisTreeProducer::new(
            spec.max_cordis_nodes,
            usize::try_from(max_state_payload_bytes(spec.max_source_frame_bytes).max(0)).unwrap_or(0),
        )),
        fiber_publisher: Mutex::new(None),
        capture_lifetime: Mutex::new(None),
        address: OnceLock::new(),
        stopping: AtomicBool::new(false),
        next_session: AtomicU64::new(1),
        streams: Mutex::new(HashMap::new()),
        next_connection: AtomicU64::new(1),
        connections: Arc::new(AtomicUsize::new(0)),
        live_threads: Arc::new(AtomicUsize::new(0)),
        spec,
    });
    // The Host source opens through the registry like any carrier (`source/open`, topics `*`).
    hub.ingest_host(SourceToWorkerFrame::Open(SourceOpenFrame { source: descriptor, capabilities: Vec::new(), topics: vec!["*".into()] }));
    let listener = bind(&hub.spec.host, hub.spec.port)?;
    let address = listener.local_addr().map_err(|e| format!("inspector: {e}"))?;
    let _ = hub.address.set(address);

    let (ready_tx, ready_rx) = mpsc::channel::<()>();
    let accept_hub = hub.clone();
    let accepting = spawn(&hub, move || {
        let _ = ready_tx.send(());
        for stream in listener.incoming() {
            if accept_hub.stopping.load(Ordering::SeqCst) {
                break;
            }
            let Ok(stream) = stream else { continue };
            if accept_hub.connections.load(Ordering::SeqCst) >= MAX_CONNECTIONS {
                // A fresh socket's send buffer takes this without blocking the accept loop.
                let _ = stream.set_nonblocking(true);
                let mut refused = &stream;
                let _ = refused.write_all(b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
                let _ = stream.shutdown(Shutdown::Both);
                continue;
            }
            let slot = ThreadGuard(accept_hub.connections.clone());
            accept_hub.connections.fetch_add(1, Ordering::SeqCst);
            let connection = accept_hub.next_connection.fetch_add(1, Ordering::SeqCst);
            // The stop check and the registration share the lock shutdown drains under, so a
            // connection is either refused here or shut down by `shutdown`.
            let registered = match (stream.try_clone(), accept_hub.streams.lock()) {
                (Ok(clone), Ok(mut streams)) if !accept_hub.stopping.load(Ordering::SeqCst) => {
                    streams.insert(connection, clone);
                    true
                }
                _ => false,
            };
            if !registered {
                let _ = stream.shutdown(Shutdown::Both);
                continue;
            }
            let connection_hub = accept_hub.clone();
            let started = spawn(&accept_hub, move || {
                let _slot = slot;
                handle_connection(connection_hub.clone(), stream);
                connection_hub.untrack(connection);
            });
            if !started {
                accept_hub.untrack(connection);
            }
        }
    });
    let pump_hub = hub.clone();
    let pumping = spawn(&hub, move || loop {
        if let Some(replacement) = pump_hub.host.take_replacement() {
            pump_hub.ingest_host(SourceToWorkerFrame::Replace(replacement));
        }
        match pump_hub.host.next_batch(Duration::from_millis(100)) {
            Ok(Some(frame)) => pump_hub.ingest_host(SourceToWorkerFrame::Append(frame)),
            Ok(None) if pump_hub.stopping.load(Ordering::SeqCst) => break,
            Ok(None) => {}
            Err(()) => break,
        }
    });
    // Deadlines of Worker-to-Client requests (`clientRuntimeTimeoutMs`).
    let timer_hub = hub.clone();
    let timing = spawn(&hub, move || loop {
        if timer_hub.stopping.load(Ordering::SeqCst) {
            break;
        }
        let next = timer_hub.expire_rpc(Instant::now());
        let idle = Duration::from_millis(100);
        let wait = next.map(|d| d.saturating_duration_since(Instant::now())).unwrap_or(idle).min(idle);
        let Ok(mut woken) = timer_hub.rpc_wake.lock() else { break };
        if !*woken {
            woken = match timer_hub.rpc_signal.wait_timeout(woken, wait) {
                Ok((guard, _)) => guard,
                Err(_) => break,
            };
        }
        *woken = false;
    });
    let handle = InspectorHandle { endpoint: endpoint(&hub), hub, closed: OnceLock::new() };
    if !(accepting && pumping && timing) {
        let _ = handle.close();
        return Err("inspector: a hub thread could not start".into());
    }
    if ready_rx.recv_timeout(Duration::from_millis(handle.hub.spec.startup_timeout_ms)).is_err() {
        let _ = handle.close();
        return Err("inspector: hub did not become ready before startupTimeoutMs".into());
    }
    let spec = &handle.hub.spec;
    let limits = spec.capture_fetch.then_some(CaptureLimits {
        max_request_body_bytes: spec.max_request_body_bytes,
        max_response_body_bytes: spec.max_response_body_bytes,
        max_chunk_bytes: spec.max_body_chunk_bytes,
    });
    let lifetime = capture::install(handle.hub.host.clone(), limits);
    if let Ok(mut slot) = handle.hub.capture_lifetime.lock() {
        *slot = Some(lifetime);
    }
    if let Some(source) = fibers {
        match super::fiber_hook::install(&handle.hub, source) {
            Ok(publisher) => {
                if let Ok(mut slot) = handle.hub.fiber_publisher.lock() {
                    *slot = Some(publisher);
                }
            }
            Err(error) => {
                let _ = handle.close();
                return Err(error);
            }
        }
    }
    Ok(handle)
}

fn endpoint(hub: &Hub) -> InspectorEndpoint {
    let spec = &hub.spec;
    let authority = format!("{}:{}", spec.host, hub.port());
    InspectorEndpoint {
        http_url: format!("http://{authority}/"),
        web_socket_debugger_url: hub.page_url(&hub.target_id),
        devtools_frontend_url: hub.frontend_url(&hub.target_id),
        client: json!({
            "endpoint": format!("ws://{authority}/ingest"), "protocol": hub.client_token,
            "maxQueuedRecords": spec.max_queued_records, "maxQueuedBytes": spec.max_queued_bytes,
            "maxRecordsPerFrame": spec.max_source_records_per_frame, "maxFrameBytes": spec.max_source_frame_bytes,
            "reconnectBaseMs": spec.client_reconnect_base_ms, "reconnectMaxMs": spec.client_reconnect_max_ms,
            "queryTimeoutMs": spec.query_timeout_ms, "maxRuntimeObjectsPerSession": spec.max_client_runtime_objects,
            "maxRuntimePropertiesPerResult": spec.max_client_runtime_properties,
            "maxClientSourceBytes": spec.max_client_source_bytes, "maxCordisNodes": spec.max_cordis_nodes,
        }),
    }
}

impl InspectorService {
    /// Publish the Host composition tree as retained `cordis/tree` state.
    /// Publish the Host Cordis tree built from the plugin runtime's fibers (call on every
    /// plugin fiber change; the original collector re-snapshotted on fiber events).
    pub fn publish_fibers(&self, fibers: &[FiberRecord]) -> Result<(), String> {
        let snapshot = self.hub.cordis_producer.lock().map_err(|_| "inspector: Cordis producer poisoned")?.snapshot(fibers)?;
        self.set_host_tree(snapshot)
    }

    pub fn set_host_tree(&self, snapshot: Value) -> Result<(), String> {
        super::cordis::parse_cordis_tree_snapshot(&snapshot, self.hub.spec.max_cordis_nodes)?;
        self.hub.host.set_state(CORDIS_TREE_TOPIC, snapshot, monotonic_ms())
    }
}

struct Head {
    method: String,
    target: String,
    version: String,
    headers: Vec<(String, String)>,
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
}

#[cfg(test)]
pub(super) fn read_head_for_test(stream: &mut TcpStream, deadline: Instant) -> Option<(String, String)> {
    read_head(stream, deadline).map(|head| (head.method, head.target))
}

/// Read the request head byte by byte (early WebSocket bytes stay in the socket) under one
/// absolute deadline.
fn read_head(stream: &mut TcpStream, deadline: Instant) -> Option<Head> {
    let mut data = Vec::new();
    let mut byte = [0u8; 1];
    while !data.ends_with(b"\r\n\r\n") {
        let left = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
        stream.set_read_timeout(Some(left)).ok()?;
        if data.len() >= MAX_HEAD_BYTES || stream.read(&mut byte).ok()? == 0 {
            return None;
        }
        data.push(byte[0]);
    }
    let text = String::from_utf8(data).ok()?;
    let mut lines = text.split("\r\n");
    let mut request = lines.next()?.split(' ');
    let method = request.next()?.to_string();
    let target = request.next()?.to_string();
    let version = request.next()?.to_string();
    let headers = combine_headers(
        lines
            .filter_map(|line| line.split_once(':'))
            .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string())),
    );
    Some(Head { method, target, version, headers })
}

/// Node's `IncomingMessage.headers`: a repeated field keeps its first value for the
/// single-valued names, `cookie` joins with `; `, and every other name (including
/// `Sec-WebSocket-Protocol` and `Origin`) joins its field lines with `, `.
fn combine_headers(fields: impl Iterator<Item = (String, String)>) -> Vec<(String, String)> {
    const FIRST_ONLY: [&str; 18] = [
        "age", "authorization", "content-length", "content-type", "etag", "expires", "from", "host",
        "if-modified-since", "if-unmodified-since", "last-modified", "location", "max-forwards",
        "proxy-authorization", "referer", "retry-after", "server", "user-agent",
    ];
    let mut out: Vec<(String, String)> = Vec::new();
    for (name, value) in fields {
        match out.iter_mut().find(|(k, _)| *k == name) {
            None => out.push((name, value)),
            Some(_) if FIRST_ONLY.contains(&name.as_str()) => {}
            Some((_, existing)) => {
                existing.push_str(if name == "cookie" { "; " } else { ", " });
                existing.push_str(&value);
            }
        }
    }
    out
}

#[cfg(test)]
pub(super) fn combine_headers_for_test(fields: &[(&str, &str)]) -> Vec<(String, String)> {
    combine_headers(fields.iter().map(|(k, v)| (k.to_string(), v.to_string())))
}

fn respond(stream: &mut TcpStream, status: &str, headers: &[(&str, String)], body: &[u8], head_only: bool) {
    let mut out = format!("HTTP/1.1 {status}\r\n");
    for (name, value) in headers {
        out.push_str(&format!("{name}: {value}\r\n"));
    }
    out.push_str(&format!("Content-Length: {}\r\nConnection: close\r\n\r\n", body.len()));
    let _ = stream.write_all(out.as_bytes());
    if !head_only {
        let _ = stream.write_all(body);
    }
    let _ = stream.flush();
}

fn handle_connection(hub: Arc<Hub>, mut stream: TcpStream) {
    let Some(head) = read_head(&mut stream, Instant::now() + HANDSHAKE_TIMEOUT) else { return };
    let _ = stream.set_read_timeout(None);
    let Ok(url) = url::Url::parse(&format!("http://inspector.invalid{}", head.target)) else { return };
    let path = url.path().to_string();
    let upgrade = header(&head.headers, "upgrade").is_some_and(|u| u.eq_ignore_ascii_case("websocket"));
    if path == DEVTOOLS_PATH || path.starts_with(&format!("{DEVTOOLS_PATH}/")) {
        // The WebServer destroys an upgrade with no registered route before authorizing it.
        if upgrade && path != format!("{DEVTOOLS_PATH}/cdp") {
            let _ = stream.shutdown(Shutdown::Both);
            return;
        }
        let head_only = head.method == "HEAD";
        // Admission and the owner check precede redirects, file reads, selector parsing and
        // upgrades, as the original WebServer `auth: 'required'` route plus handler did.
        let request = AdmissionRequest {
            method: &head.method,
            target: &head.target,
            headers: &head.headers,
            transport: if upgrade { Transport::Upgrade } else { Transport::Http },
            remote: stream.peer_addr().ok(),
        };
        let admission = hub.admission();
        match (admission::decide(admission.as_deref(), &request), upgrade) {
            (Decision::Serve, true) => {
                let selection = match read_client_selection(&url) {
                    Ok(selection) => selection,
                    Err(_) => {
                        // Invalid selectors must not open an unfiltered connection.
                        let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
                        return;
                    }
                };
                if accept_upgrade(&mut stream, &head) {
                    host_session(hub, stream, selection);
                }
            }
            (Decision::Serve, false) => serve_devtools(&hub, &mut stream, &head, &url),
            (Decision::Deny(status), true) => {
                // The WebServer's upgrade denial (`webserver/src/index.ts`).
                let reason = admission::reason(status);
                let body = reason.to_lowercase();
                let line = format!(
                    "HTTP/1.1 {status} {reason}\r\nConnection: close\r\nCache-Control: no-store\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(line.as_bytes());
            }
            (Decision::Deny(status), false) => {
                // The WebServer's HTTP denial: `no-store` and a status-specific body.
                let status_line = format!("{status} {}", admission::reason(status));
                let body = admission::http_denial_body(status);
                respond(&mut stream, &status_line, &[("Cache-Control", "no-store".into())], body.as_bytes(), head_only);
            }
            (Decision::NotOwner, true) => {
                let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nConnection: close\r\nCache-Control: no-store\r\nContent-Length: 0\r\n\r\n");
            }
            (Decision::NotOwner, false) => {
                respond(&mut stream, "403 Forbidden", &[("Cache-Control", "no-store".into())], b"forbidden", head_only);
            }
        }
        return;
    }
    if upgrade {
        if path == format!("/devtools/page/{}", hub.target_id) {
            let selection = match read_client_selection(&url) {
                Ok(selection) => selection,
                Err(_) => {
                    let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
                    return;
                }
            };
            if accept_upgrade(&mut stream, &head) {
                host_session(hub, stream, selection);
            }
            return;
        }
        if path == "/ingest" {
            if !hub.authorized_client(&head.headers) {
                let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
                return;
            }
            // `ws` selects the first offered subprotocol: the token a Client offers alone.
            if accept_upgrade(&mut stream, &head) {
                ingest_session(hub, stream);
            }
            return;
        }
        if let Some(id) = path.strip_prefix("/devtools/page/") {
            let bridge = hub.bridge();
            let known = bridge.as_ref().is_some_and(|b| b.targets().iter().any(|t| t.id == id));
            if let (true, Some(bridge)) = (known, bridge) {
                let id = id.to_string();
                if accept_upgrade(&mut stream, &head) {
                    client_session(hub, stream, bridge, &id);
                }
                return;
            }
        }
        let _ = stream.shutdown(Shutdown::Both);
        return;
    }
    if path == "/json" || path == "/json/list" {
        let body = hub.targets().to_string();
        respond(&mut stream, "200 OK", &[("Content-Type", "application/json; charset=utf-8".into())], body.as_bytes(), false);
        return;
    }
    if path == "/json/version" {
        let body = json!({
            "Browser": PRODUCT, "Protocol-Version": "1.3", "webSocketDebuggerUrl": hub.page_url(&hub.target_id),
        })
        .to_string();
        respond(&mut stream, "200 OK", &[("Content-Type", "application/json; charset=utf-8".into())], body.as_bytes(), false);
        return;
    }
    respond(&mut stream, "404 Not Found", &[("Content-Type", "text/plain; charset=utf-8".into())], b"not found", false);
}

/// `readInspectorClientSelection`: absent -> all Clients; repeated or invalid -> error.
pub fn read_client_selection(url: &url::Url) -> Result<Option<String>, String> {
    let values: Vec<String> = url.query_pairs().filter(|(k, _)| k == CLIENT_QUERY).map(|(_, v)| v.into_owned()).collect();
    match values.as_slice() {
        [] => Ok(None),
        [one] => inspector_id(one, CLIENT_QUERY).map(Some),
        _ => Err("Inspector Client selection must occur once".into()),
    }
}

fn accept_upgrade(stream: &mut TcpStream, head: &Head) -> bool {
    let refuse = |stream: &mut TcpStream, status: &str, extra: &str| {
        let refusal = format!("HTTP/1.1 {status}\r\nConnection: close\r\n{extra}Content-Length: 0\r\n\r\n");
        let _ = stream.write_all(refusal.as_bytes());
        false
    };
    let key = match ws::validate_upgrade(&head.method, &head.version, |name| header(&head.headers, name)) {
        Ok(key) => key,
        Err((status, extra)) => return refuse(stream, status, extra),
    };
    let Ok(protocol) = ws::select_subprotocol(header(&head.headers, "sec-websocket-protocol")) else {
        return refuse(stream, "400 Bad Request", "");
    };
    let mut response = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n",
        ws::accept_key(key)
    );
    if let Some(protocol) = protocol {
        response.push_str(&format!("Sec-WebSocket-Protocol: {protocol}\r\n"));
    }
    response.push_str("\r\n");
    stream.write_all(response.as_bytes()).is_ok()
}

/// Start the writer thread for one socket; returns its queue and a channel that disconnects
/// when the writer has exited.
fn writer(hub: &Arc<Hub>, stream: &TcpStream) -> Option<(Arc<SessionSink>, mpsc::Receiver<()>)> {
    let mut out = stream.try_clone().ok()?;
    let socket = stream.try_clone().ok()?;
    let (tx, rx) = mpsc::channel::<Outbound>();
    let queued = Arc::new(AtomicUsize::new(0));
    let drained = queued.clone();
    let (done_tx, done_rx) = mpsc::channel::<()>();
    spawn(hub, move || {
        let _done = done_tx;
        for message in rx {
            let size = message.queued_bytes();
            let written = match message {
                Outbound::Text(text) => ws::write_text(&mut out, &text),
                Outbound::Pong(payload) => ws::write_pong(&mut out, &payload),
                Outbound::Close(code, reason) => {
                    let _ = ws::write_close(&mut out, code, &reason, false);
                    let _ = out.shutdown(Shutdown::Both);
                    break;
                }
                Outbound::Abort => break,
            };
            drained.fetch_sub(size, Ordering::SeqCst);
            if written.is_err() {
                break;
            }
        }
    });
    let budget = usize::try_from(hub.spec.max_session_outbound_bytes).unwrap_or(usize::MAX);
    Some((Arc::new(SessionSink::new(tx, queued, budget, socket)), done_rx))
}

fn host_session(hub: Arc<Hub>, mut stream: TcpStream, selection: Option<String>) {
    let Some((sink, writer_done)) = writer(&hub, &stream) else { return };
    let id = hub.next_session.fetch_add(1, Ordering::SeqCst);
    {
        let mut guard = hub.lock();
        let inner = &mut *guard;
        let cdp = CdpState::new(&inner.cordis, selection.as_deref(), inner.runtime.targets());
        inner.sessions.insert(id, Session { sink: sink.clone(), diagnostics: false, selection, cdp });
    }
    let mut reader = ws::MessageReader::new(hub.spec.max_source_frame_bytes, true);
    loop {
        match reader.next(&mut stream) {
            Ok(Message::Text(text)) => {
                if !host_frame(&hub, id, &sink, text.as_bytes()) {
                    break;
                }
            }
            Ok(Message::Binary(bytes)) => {
                if !host_frame(&hub, id, &sink, &bytes) {
                    break;
                }
            }
            Ok(Message::Ping(payload)) => sink.send(Outbound::Pong(payload)),
            Ok(Message::Pong) => {}
            Ok(Message::Close(code, reason)) => {
                // `ws` echoes the peer's close code and reason (an empty payload stays empty).
                sink.send(Outbound::Close(code, reason));
                break;
            }
            Err(ReadError::Protocol(code, reason)) => {
                sink.send(Outbound::close(code, reason));
                break;
            }
            Err(ReadError::Io(_)) => break,
        }
    }
    // `CdpSession.close`: Network, then every realm session (pending Client work is rejected;
    // the Client hears `client-console/disable` and the `session-closed` frames).
    let deferred = {
        let mut guard = hub.lock();
        let inner = &mut *guard;
        inner.network.detach(id);
        match inner.sessions.remove(&id) {
            Some(session) => {
                realm_sessions::close_session(session.cdp, &inner.registry, &mut inner.runtime, &mut inner.client_sources)
            }
            None => Vec::new(),
        }
    };
    run(deferred);
    hub.wake_timer();
    // Ends the writer even when the peer vanished without a close frame.
    sink.send(Outbound::close(1000, ""));
    await_writer(&hub, &writer_done);
}

/// `acceptIngest`: one Client source socket. Frames are read with the source-frame payload
/// bound; each JSON frame goes to the query peer first, then the registry. Non-JSON closes
/// with 1008; any close disconnects every generation this socket carried.
fn ingest_session(hub: Arc<Hub>, mut stream: TcpStream) {
    let Some((sink, writer_done)) = writer(&hub, &stream) else { return };
    let id = hub.next_session.fetch_add(1, Ordering::SeqCst);
    let connection = Arc::new(IngestConnection { id, sink: sink.clone(), closed: AtomicBool::new(false) });
    let registered = {
        let mut inner = hub.lock();
        let open = !hub.stopping.load(Ordering::SeqCst);
        if open {
            inner.queries.open(id, connection.clone());
            inner.ingest.insert(id, connection.clone());
        }
        open
    };
    let mut reader = ws::MessageReader::new(hub.spec.max_source_frame_bytes, true);
    while registered && !connection.is_closed() {
        let bytes = match reader.next(&mut stream) {
            Ok(Message::Text(text)) => text.into_bytes(),
            Ok(Message::Binary(bytes)) => bytes,
            Ok(Message::Ping(payload)) => {
                sink.send(Outbound::Pong(payload));
                continue;
            }
            Ok(Message::Pong) => continue,
            Ok(Message::Close(code, reason)) => {
                // `ws` echoes the peer's close code and reason (an empty payload stays empty).
                connection.finish(code, &reason);
                break;
            }
            Err(ReadError::Protocol(code, reason)) => {
                connection.finish(Some(code), reason);
                break;
            }
            Err(ReadError::Io(_)) => break,
        };
        match super::json::parse_wire_json(&String::from_utf8_lossy(&bytes)) {
            Ok(value) => hub.ingest_client(&connection, value),
            Err(_) => connection.finish(Some(1008), "source frame must be JSON"),
        }
    }
    let deferred = {
        let mut guard = hub.lock();
        let inner = &mut *guard;
        match inner.ingest.remove(&id) {
            Some(_) => hub.disconnect_carrier(inner, id, "Client source disconnected"),
            None => Vec::new(),
        }
    };
    run(deferred);
    // Ends the writer even when the peer vanished without a close frame.
    connection.finish(Some(1000), "");
    await_writer(&hub, &writer_done);
}

/// Let the writer flush its close frame before the connection's socket is shut down; a peer
/// that does not read is cut after `stopTimeoutMs`.
fn await_writer(hub: &Hub, done: &mpsc::Receiver<()>) {
    let _ = done.recv_timeout(Duration::from_millis(hub.spec.stop_timeout_ms));
}

/// One CDP frame; `false` closes this connection only (as the original `transport.close()`).
fn host_frame(hub: &Hub, session: u64, sink: &SessionSink, bytes: &[u8]) -> bool {
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else {
        sink.send(Outbound::close(1008, "CDP frame must be JSON"));
        return false;
    };
    match parse_cdp_request(&value) {
        Ok(request) => {
            if let Some(response) = cdp::dispatch(hub, session, &request) {
                sink.text(&response);
            }
            true
        }
        Err(_) => {
            sink.send(Outbound::close(1008, "invalid CDP request"));
            false
        }
    }
}

fn client_session(hub: Arc<Hub>, mut stream: TcpStream, bridge: Arc<dyn ClientCdpBridge>, target: &str) {
    let Some((sink, writer_done)) = writer(&hub, &stream) else { return };
    let events = sink.clone();
    let attachment: Arc<dyn ClientAttachment> =
        match bridge.attach(target, Arc::new(move |event: String| events.send(Outbound::Text(event)))) {
            Ok(attachment) => attachment,
            Err(reason) => {
                sink.send(Outbound::Close(Some(1011), reason));
                await_writer(&hub, &writer_done);
                return;
            }
        };
    let mut reader = ws::MessageReader::new(hub.spec.max_source_frame_bytes, true);
    loop {
        let bytes = match reader.next(&mut stream) {
            Ok(Message::Text(text)) => text.into_bytes(),
            Ok(Message::Binary(bytes)) => bytes,
            Ok(Message::Ping(payload)) => {
                sink.send(Outbound::Pong(payload));
                continue;
            }
            Ok(Message::Pong) => continue,
            Ok(Message::Close(code, reason)) => {
                // `ws` echoes the peer's close code and reason (an empty payload stays empty).
                sink.send(Outbound::Close(code, reason));
                break;
            }
            Err(ReadError::Protocol(code, reason)) => {
                sink.send(Outbound::close(code, reason));
                break;
            }
            Err(ReadError::Io(_)) => break,
        };
        let request = serde_json::from_slice::<Value>(&bytes).map_err(|_| ()).and_then(|v| parse_cdp_request(&v).map_err(|_| ()));
        let Ok(request) = request else {
            sink.send(Outbound::close(1008, "invalid CDP request"));
            break;
        };
        let reply_sink = sink.clone();
        let (id, session) = (request.id, request.session_id.clone());
        let params = Value::Object(request.params).to_string();
        attachment.call(request.session_id.as_deref(), &request.method, &params, Box::new(move |result| {
            let session_field = session.map(|s| format!(",\"sessionId\":{}", Value::String(s))).unwrap_or_default();
            let text = match result {
                Ok(result) => format!("{{\"id\":{id},\"result\":{result}{session_field}}}"),
                Err(message) => {
                    let error = json!({ "code": -32000, "message": message });
                    format!("{{\"id\":{id},\"error\":{error}{session_field}}}")
                }
            };
            reply_sink.send(Outbound::Text(text));
        }));
    }
    attachment.detach();
    sink.send(Outbound::close(1000, ""));
    await_writer(&hub, &writer_done);
}

/// The `/inspector/devtools` rules of the original Host route, served from the built frontend.
fn serve_devtools(hub: &Hub, stream: &mut TcpStream, head: &Head, url: &url::Url) {
    if head.method != "GET" && head.method != "HEAD" {
        respond(stream, "405 Method Not Allowed", &[("Allow", "GET, HEAD".into())], b"", false);
        return;
    }
    let search = url.query().map(|q| format!("?{q}")).unwrap_or_default();
    let path = url.path();
    if path == DEVTOOLS_PATH || path == format!("{DEVTOOLS_PATH}/") {
        let prefix = if path == DEVTOOLS_PATH { "devtools/" } else { "" };
        respond(stream, "302 Found", &[("Location", format!("{prefix}devtools_app.html{search}"))], b"", false);
        return;
    }
    let head_only = head.method == "HEAD";
    let file = hub.spec.devtools_assets_dir.as_deref().and_then(|root| asset_path(root, &path[DEVTOOLS_PATH.len()..]));
    match file.and_then(|f| std::fs::read(&f).ok().map(|bytes| (f, bytes))) {
        Some((file, bytes)) => respond(
            stream,
            "200 OK",
            &[("Content-Type", content_type(&file).into()), ("X-Content-Type-Options", "nosniff".into())],
            &bytes,
            head_only,
        ),
        None => respond(stream, "404 Not Found", &[], b"", head_only),
    }
}

/// Map a URL path under the prefix to a file inside `root`; traversal and hidden escapes fail.
pub fn asset_path(root: &Path, encoded: &str) -> Option<PathBuf> {
    let decoded = percent_decode(encoded)?;
    if decoded.contains('\0') || decoded.contains('\\') {
        return None;
    }
    let relative = Path::new(decoded.trim_start_matches('/'));
    if relative.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    // Containment is checked on the resolved file, so a symlink or junction under the root
    // cannot lead outside it.
    let root = root.canonicalize().ok()?;
    let path = root.join(relative).canonicalize().ok()?;
    (path.starts_with(&root) && path.is_file()).then_some(path)
}

fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "avif" => "image/avif",
        "wasm" => "application/wasm",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}
