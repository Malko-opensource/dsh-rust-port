//! Worker-to-Client RPC owners: `worker/bridge/runtime-rpc.ts` (`ClientRuntimeRouter`: synthetic
//! execution contexts, correlated `client-runtime/request`, `cancel`, `response-acknowledged`,
//! `session-closed`, Console subscriptions), `worker/bridge/source-rpc.ts` (`ClientSourceRouter`:
//! read-only script catalog requests) and `worker/bridge/session.ts`.
//!
//! [`ClientRealms`] is the seam a CDP client-realm projection (Runtime/Debugger/Console sessions,
//! not ported yet) calls. Replies are callbacks run after the hub lock is released, so a reply
//! may call back into the hub; a hub thread enforces `clientRuntimeTimeoutMs`.

use super::client_codec::{parse_client_runtime_command, parse_client_source_command, ClientConsoleEventFrame, ClientOutcome, ClientResponseFrame};
use super::buffer::INSPECTOR_PROTOCOL_VERSION;
use super::frames::SourceCapability;
use super::json::inspector_id;
use super::network_store::SourceDescriptor;
use super::server::Hub;
use super::source::{ActiveSource, SourceRegistry};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fmt;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

/// Work completed outside the hub lock (reply callbacks, listener calls).
pub(super) type Deferred = Box<dyn FnOnce() + Send>;

/// Completion of one Worker-to-Client request.
pub type RpcReply = Box<dyn FnOnce(Result<Value, ClientRpcError>) + Send>;

/// A failed Client request. `code` is set for a deliberate Client error
/// (`ClientRuntimeRemoteError` / `ClientSourceRemoteError`); transport, timeout and correlation
/// failures carry only the message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientRpcError {
    pub code: Option<String>,
    pub message: String,
}

impl ClientRpcError {
    fn local(message: impl Into<String>) -> Self {
        Self { code: None, message: message.into() }
    }
}

impl fmt::Display for ClientRpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

fn settle(reply: RpcReply, result: Result<Value, ClientRpcError>) -> Deferred {
    Box::new(move || reply(result))
}

/// `ClientRuntimeTarget`: one Client realm projected as a synthetic execution context.
#[derive(Clone, Debug, PartialEq)]
pub struct ClientRuntimeTarget {
    /// Negative and never reused within one hub.
    pub context_id: i64,
    /// `dsh-client:<sourceId>:<generation>`.
    pub unique_context_id: String,
    pub source: ActiveSource,
    /// The `client-runtime` capability origin.
    pub origin: String,
}

/// `ClientRuntimeTargetEvent`.
#[derive(Clone, Debug, PartialEq)]
pub enum ClientRuntimeTargetEvent {
    Opened(ClientRuntimeTarget),
    Closed(ClientRuntimeTarget),
}

pub type TargetListener = Arc<dyn Fn(&ClientRuntimeTargetEvent) + Send + Sync>;
/// Receives one validated `RuntimeConsoleBackendEvent` (`{ type: 'console-api' | 'exception', event }`).
pub type ConsoleListener = Arc<dyn Fn(Value) + Send + Sync>;

struct PendingRuntime {
    target: ClientRuntimeTarget,
    session_id: String,
    op: String,
    reply: RpcReply,
    deadline: Instant,
}

struct ConsoleSubscription {
    id: u64,
    context_id: i64,
    session_id: String,
    listener: ConsoleListener,
}

fn frame(tag: &str, source: &SourceDescriptor, session_id: &str, extra: Value) -> Value {
    let mut value = json!({
        "v": INSPECTOR_PROTOCOL_VERSION, "t": tag, "sourceId": source.source_id,
        "generation": source.generation, "sessionId": session_id,
    });
    if let (Some(map), Value::Object(extra)) = (value.as_object_mut(), extra) {
        map.extend(extra);
    }
    value
}

/// `ClientRuntimeRouter`.
pub struct ClientRuntimeRouter {
    timeout_ms: u64,
    targets: Vec<ClientRuntimeTarget>,
    pending: HashMap<String, PendingRuntime>,
    console: Vec<ConsoleSubscription>,
    listeners: Vec<(u64, TargetListener)>,
    next_context_id: i64,
    next_id: u64,
    closed: bool,
}

impl ClientRuntimeRouter {
    pub fn new(timeout_ms: u64) -> Self {
        Self {
            timeout_ms,
            targets: Vec::new(),
            pending: HashMap::new(),
            console: Vec::new(),
            listeners: Vec::new(),
            next_context_id: -1,
            next_id: 1,
            closed: false,
        }
    }

    pub fn targets(&self) -> Vec<ClientRuntimeTarget> {
        self.targets.clone()
    }

    /// `bySource`: the target of one still-active generation.
    pub fn by_source(&self, source: &SourceDescriptor) -> Option<ClientRuntimeTarget> {
        self.targets
            .iter()
            .find(|t| t.source.descriptor.source_id == source.source_id && t.source.descriptor.generation == source.generation)
            .cloned()
    }

    fn current(&self, target: &ClientRuntimeTarget) -> bool {
        self.targets.iter().any(|t| t.context_id == target.context_id)
    }

    pub(super) fn subscribe(&mut self, listener: TargetListener) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.listeners.push((id, listener));
        id
    }

    pub(super) fn unsubscribe(&mut self, id: u64) {
        self.listeners.retain(|(subscription, _)| *subscription != id);
    }

    fn emit(&self, event: ClientRuntimeTargetEvent) -> Vec<Deferred> {
        self.listeners
            .iter()
            .map(|(_, listener)| {
                let (listener, event) = (listener.clone(), event.clone());
                Box::new(move || listener(&event)) as Deferred
            })
            .collect()
    }

    /// `subscribeConsole`: `client-console/enable` for one DevTools session.
    pub(super) fn subscribe_console(
        &mut self,
        registry: &SourceRegistry,
        target: &ClientRuntimeTarget,
        session_id: &str,
        listener: ConsoleListener,
    ) -> Result<u64, String> {
        inspector_id(session_id, "sessionId")?;
        if !target.source.supports("client-console") {
            return Err("Client Console source did not declare Client Console".into());
        }
        if !registry.send(&target.source.descriptor, frame("client-console/enable", &target.source.descriptor, session_id, json!({})))? {
            return Err("Client Console source disconnected before enable".into());
        }
        let id = self.next_id;
        self.next_id += 1;
        self.console.push(ConsoleSubscription { id, context_id: target.context_id, session_id: session_id.into(), listener });
        Ok(id)
    }

    /// The disposer returned by `subscribeConsole`: `client-console/disable`.
    pub(super) fn unsubscribe_console(&mut self, registry: &SourceRegistry, id: u64) {
        let Some(index) = self.console.iter().position(|s| s.id == id) else { return };
        let subscription = self.console.remove(index);
        let Some(target) = self.targets.iter().find(|t| t.context_id == subscription.context_id) else { return };
        let disable = frame("client-console/disable", &target.source.descriptor, &subscription.session_id, json!({}));
        let _ = registry.send(&target.source.descriptor, disable);
    }

    /// `request`: one typed command in the target's active generation.
    pub(super) fn request(
        &mut self,
        registry: &SourceRegistry,
        target: &ClientRuntimeTarget,
        session_id: &str,
        command: Value,
        reply: RpcReply,
        now: Instant,
    ) -> Vec<Deferred> {
        if self.closed || !self.current(target) {
            return vec![settle(reply, Err(ClientRpcError::local("Client execution context is no longer available")))];
        }
        if let Err(message) = inspector_id(session_id, "sessionId").and_then(|_| parse_client_runtime_command(&command)) {
            return vec![settle(reply, Err(ClientRpcError::local(message)))];
        }
        let op = command.get("op").and_then(Value::as_str).unwrap_or("").to_string();
        let request_id = uuid::Uuid::new_v4().to_string();
        let deadline = now + Duration::from_millis(self.timeout_ms);
        self.pending.insert(
            request_id.clone(),
            PendingRuntime { target: target.clone(), session_id: session_id.into(), op, reply, deadline },
        );
        let request = frame(
            "client-runtime/request",
            &target.source.descriptor,
            session_id,
            json!({ "requestId": request_id, "command": command }),
        );
        match registry.send(&target.source.descriptor, request) {
            Ok(true) => Vec::new(),
            Ok(false) => self.reject(&request_id, ClientRpcError::local("Client execution context disconnected before dispatch")),
            Err(message) => self.reject(&request_id, ClientRpcError::local(message)),
        }
    }

    /// Expire requests past `clientRuntimeTimeoutMs`: cancel in the Client, reject the caller.
    pub(super) fn expire(&mut self, registry: &SourceRegistry, now: Instant) -> Vec<Deferred> {
        let expired: Vec<String> = self.pending.iter().filter(|(_, p)| p.deadline <= now).map(|(id, _)| id.clone()).collect();
        let mut deferred = Vec::new();
        for request_id in expired {
            let Some(pending) = self.pending.get(&request_id) else { continue };
            cancel(registry, &pending.target.source.descriptor, &pending.session_id, &request_id);
            let message = format!("Client Runtime {} timed out after {}ms", pending.op, self.timeout_ms);
            deferred.extend(self.reject(&request_id, ClientRpcError::local(message)));
        }
        deferred
    }

    pub(super) fn next_deadline(&self) -> Option<Instant> {
        self.pending.values().map(|p| p.deadline).min()
    }

    /// `closeTargetSession`: reject that session's work and tell the Client.
    pub(super) fn close_target_session(&mut self, registry: &SourceRegistry, target: &ClientRuntimeTarget, session_id: &str) -> Vec<Deferred> {
        let owned: Vec<String> = self
            .pending
            .iter()
            .filter(|(_, p)| p.target.context_id == target.context_id && p.session_id == session_id)
            .map(|(id, _)| id.clone())
            .collect();
        let mut deferred = Vec::new();
        for request_id in owned {
            deferred.extend(self.reject(&request_id, ClientRpcError::local("DevTools Runtime session closed")));
        }
        self.console.retain(|s| !(s.context_id == target.context_id && s.session_id == session_id));
        let closed = frame("client-runtime/session-closed", &target.source.descriptor, session_id, json!({}));
        let _ = registry.send(&target.source.descriptor, closed);
        deferred
    }

    /// Stop routing and reject every outstanding operation.
    pub(super) fn close(&mut self) -> Vec<Deferred> {
        if self.closed {
            return Vec::new();
        }
        self.closed = true;
        let ids: Vec<String> = self.pending.keys().cloned().collect();
        let mut deferred = Vec::new();
        for request_id in ids {
            deferred.extend(self.reject(&request_id, ClientRpcError::local("Client Runtime router closed")));
        }
        self.targets.clear();
        self.console.clear();
        self.listeners.clear();
        deferred
    }

    pub(super) fn open(&mut self, source: &ActiveSource) -> Vec<Deferred> {
        if self.closed {
            return Vec::new();
        }
        let origin = source.capabilities.iter().find_map(|c| match c {
            SourceCapability::ClientRuntime { origin } => Some(origin.clone()),
            _ => None,
        });
        let Some(origin) = origin else { return Vec::new() };
        let d = &source.descriptor;
        let target = ClientRuntimeTarget {
            context_id: self.next_context_id,
            unique_context_id: format!("dsh-client:{}:{}", d.source_id, d.generation),
            source: source.clone(),
            origin,
        };
        self.next_context_id -= 1;
        self.targets.retain(|t| t.source.descriptor.source_id != d.source_id);
        self.targets.push(target.clone());
        self.emit(ClientRuntimeTargetEvent::Opened(target))
    }

    pub(super) fn remove(&mut self, source: &ActiveSource, reason: &str) -> Vec<Deferred> {
        let d = &source.descriptor;
        let Some(index) = self
            .targets
            .iter()
            .position(|t| t.source.descriptor.source_id == d.source_id && t.source.descriptor.generation == d.generation)
        else {
            return Vec::new();
        };
        let target = self.targets.remove(index);
        let owned: Vec<String> =
            self.pending.iter().filter(|(_, p)| p.target.context_id == target.context_id).map(|(id, _)| id.clone()).collect();
        let mut deferred = Vec::new();
        for request_id in owned {
            let error = ClientRpcError::local(format!("Client execution context closed: {reason}"));
            deferred.extend(self.reject(&request_id, error));
        }
        self.console.retain(|s| s.context_id != target.context_id);
        deferred.extend(self.emit(ClientRuntimeTargetEvent::Closed(target)));
        deferred
    }

    pub(super) fn console_event(&self, source: &ActiveSource, frame: &ClientConsoleEventFrame) -> Vec<Deferred> {
        let Some(target) = self.by_source(&source.descriptor) else { return Vec::new() };
        self.console
            .iter()
            .filter(|s| s.context_id == target.context_id && s.session_id == frame.session_id)
            .map(|s| {
                let (listener, event) = (s.listener.clone(), frame.event.clone());
                Box::new(move || listener(event)) as Deferred
            })
            .collect()
    }

    /// `settle`: correlate one `client-runtime/response`, acknowledging or cancelling it.
    pub(super) fn settle(&mut self, registry: &SourceRegistry, source: &ActiveSource, frame: ClientResponseFrame) -> Vec<Deferred> {
        let d = &source.descriptor;
        let Some(pending) = self.pending.get(&frame.request_id) else {
            cancel(registry, d, &frame.session_id, &frame.request_id);
            return Vec::new();
        };
        let owner = &pending.target.source.descriptor;
        if owner.source_id != d.source_id || owner.generation != d.generation || pending.session_id != frame.session_id {
            cancel(registry, d, &frame.session_id, &frame.request_id);
            cancel(registry, owner, &pending.session_id, &frame.request_id);
            return self.reject(&frame.request_id, ClientRpcError::local("Client Runtime response correlation mismatch"));
        }
        let result = match frame.outcome {
            ClientOutcome::Err { code, message } => {
                acknowledge(registry, d, &frame.session_id, &frame.request_id);
                return self.reject(&frame.request_id, ClientRpcError { code: Some(code), message });
            }
            ClientOutcome::Ok(result) => result,
        };
        let op = result.get("op").and_then(Value::as_str).unwrap_or("");
        if op != pending.op {
            cancel(registry, d, &frame.session_id, &frame.request_id);
            let message = format!("Client Runtime response op {op} does not match {}", pending.op);
            return self.reject(&frame.request_id, ClientRpcError::local(message));
        }
        if !acknowledge(registry, d, &frame.session_id, &frame.request_id) {
            let error = ClientRpcError::local("Client execution context disconnected before acknowledgement");
            return self.reject(&frame.request_id, error);
        }
        match self.pending.remove(&frame.request_id) {
            Some(pending) => vec![settle(pending.reply, Ok(result))],
            None => Vec::new(),
        }
    }

    fn reject(&mut self, request_id: &str, error: ClientRpcError) -> Vec<Deferred> {
        match self.pending.remove(request_id) {
            Some(pending) => vec![settle(pending.reply, Err(error))],
            None => Vec::new(),
        }
    }
}

fn cancel(registry: &SourceRegistry, source: &SourceDescriptor, session_id: &str, request_id: &str) {
    let _ = registry.send(source, frame("client-runtime/cancel", source, session_id, json!({ "requestId": request_id })));
}

fn acknowledge(registry: &SourceRegistry, source: &SourceDescriptor, session_id: &str, request_id: &str) -> bool {
    let ack = frame("client-runtime/response-acknowledged", source, session_id, json!({ "requestId": request_id }));
    registry.send(source, ack).unwrap_or(false)
}

struct PendingSource {
    source: SourceDescriptor,
    session_id: String,
    command: Value,
    reply: RpcReply,
    deadline: Instant,
}

/// `ClientSourceRouter`.
pub struct ClientSourceRouter {
    timeout_ms: u64,
    /// Maximum decoded bytes requested in one source-content response.
    pub chunk_bytes: u64,
    /// `maxClientSourceBytes`.
    pub max_content_bytes: u64,
    pending: HashMap<String, PendingSource>,
    closed: bool,
}

impl ClientSourceRouter {
    pub fn new(timeout_ms: u64, max_content_bytes: u64, max_frame_bytes: u64) -> Self {
        let chunk_bytes = (max_frame_bytes.saturating_sub(4_096) * 3 / 4).max(1);
        Self { timeout_ms, chunk_bytes, max_content_bytes, pending: HashMap::new(), closed: false }
    }

    /// `request`: one read-only catalog operation against an active Client generation.
    pub(super) fn request(
        &mut self,
        registry: &SourceRegistry,
        source: &SourceDescriptor,
        session_id: &str,
        command: Value,
        reply: RpcReply,
        now: Instant,
    ) -> Vec<Deferred> {
        if self.closed {
            return vec![settle(reply, Err(ClientRpcError::local("Client source router is closed")))];
        }
        if let Err(message) = inspector_id(session_id, "sessionId").and_then(|_| parse_client_source_command(&command)) {
            return vec![settle(reply, Err(ClientRpcError::local(message)))];
        }
        let request_id = uuid::Uuid::new_v4().to_string();
        let deadline = now + Duration::from_millis(self.timeout_ms);
        let request = frame("client-sources/request", source, session_id, json!({ "requestId": request_id, "command": command }));
        self.pending.insert(
            request_id.clone(),
            PendingSource { source: source.clone(), session_id: session_id.into(), command, reply, deadline },
        );
        match registry.send(source, request) {
            Ok(true) => Vec::new(),
            Ok(false) => self.reject(&request_id, ClientRpcError::local("Client source disconnected before dispatch")),
            Err(message) => self.reject(&request_id, ClientRpcError::local(message)),
        }
    }

    pub(super) fn expire(&mut self, now: Instant) -> Vec<Deferred> {
        let expired: Vec<String> = self.pending.iter().filter(|(_, p)| p.deadline <= now).map(|(id, _)| id.clone()).collect();
        let mut deferred = Vec::new();
        for request_id in expired {
            let op = self.pending.get(&request_id).and_then(|p| p.command.get("op")).and_then(Value::as_str).unwrap_or("").to_string();
            let message = format!("Client source {op} timed out after {}ms", self.timeout_ms);
            deferred.extend(self.reject(&request_id, ClientRpcError::local(message)));
        }
        deferred
    }

    pub(super) fn next_deadline(&self) -> Option<Instant> {
        self.pending.values().map(|p| p.deadline).min()
    }

    /// `closeSession`: reject that session's work and send `client-sources/session-closed`.
    pub(super) fn close_session(&mut self, registry: &SourceRegistry, source: &SourceDescriptor, session_id: &str) -> Vec<Deferred> {
        let owned: Vec<String> = self
            .pending
            .iter()
            .filter(|(_, p)| same_generation(&p.source, source) && p.session_id == session_id)
            .map(|(id, _)| id.clone())
            .collect();
        let mut deferred = Vec::new();
        for request_id in owned {
            deferred.extend(self.reject(&request_id, ClientRpcError::local("DevTools source session closed")));
        }
        let _ = registry.send(source, frame("client-sources/session-closed", source, session_id, json!({})));
        deferred
    }

    pub(super) fn close(&mut self) -> Vec<Deferred> {
        if self.closed {
            return Vec::new();
        }
        self.closed = true;
        let ids: Vec<String> = self.pending.keys().cloned().collect();
        let mut deferred = Vec::new();
        for request_id in ids {
            deferred.extend(self.reject(&request_id, ClientRpcError::local("Client source router closed")));
        }
        deferred
    }

    pub(super) fn source_closed(&mut self, source: &ActiveSource, reason: &str) -> Vec<Deferred> {
        let owned: Vec<String> =
            self.pending.iter().filter(|(_, p)| same_generation(&p.source, &source.descriptor)).map(|(id, _)| id.clone()).collect();
        let mut deferred = Vec::new();
        for request_id in owned {
            deferred.extend(self.reject(&request_id, ClientRpcError::local(format!("Client source closed: {reason}"))));
        }
        deferred
    }

    pub(super) fn settle(&mut self, source: &ActiveSource, frame: ClientResponseFrame) -> Vec<Deferred> {
        let Some(pending) = self.pending.get(&frame.request_id) else { return Vec::new() };
        if !same_generation(&pending.source, &source.descriptor) || pending.session_id != frame.session_id {
            return self.reject(&frame.request_id, ClientRpcError::local("Client source response correlation mismatch"));
        }
        let result = match frame.outcome {
            ClientOutcome::Err { code, message } => {
                return self.reject(&frame.request_id, ClientRpcError { code: Some(code), message });
            }
            ClientOutcome::Ok(result) => result,
        };
        if !matches_command(&pending.command, &result) {
            return self.reject(&frame.request_id, ClientRpcError::local("Client source response does not match its request"));
        }
        match self.pending.remove(&frame.request_id) {
            Some(pending) => vec![settle(pending.reply, Ok(result))],
            None => Vec::new(),
        }
    }

    fn reject(&mut self, request_id: &str, error: ClientRpcError) -> Vec<Deferred> {
        match self.pending.remove(request_id) {
            Some(pending) => vec![settle(pending.reply, Err(error))],
            None => Vec::new(),
        }
    }
}

fn same_generation(a: &SourceDescriptor, b: &SourceDescriptor) -> bool {
    a.source_id == b.source_id && a.generation == b.generation
}

/// `matchesCommand`.
fn matches_command(command: &Value, result: &Value) -> bool {
    if command.get("op") != result.get("op") {
        return false;
    }
    if command.get("op").and_then(Value::as_str) == Some("list-scripts") {
        return true;
    }
    result.get("scriptKey") == command.get("scriptKey")
        && result.get("content") == command.get("content")
        && (result.get("available") != Some(&Value::Bool(true)) || result.get("offset") == command.get("offset"))
}

/// The routers and the registry they send through, borrowed together under the hub lock.
pub(super) struct RpcParts<'a> {
    pub registry: &'a SourceRegistry,
    pub runtime: &'a mut ClientRuntimeRouter,
    pub sources: &'a mut ClientSourceRouter,
}

/// The Rust API a later CDP client-realm projection calls (the original realms and
/// `worker/cdp/realm-sessions.ts` used the two routers directly). Cheap to clone.
#[derive(Clone)]
pub struct ClientRealms {
    pub(super) hub: Arc<Hub>,
}

impl ClientRealms {
    /// Active Client execution contexts in admission order.
    pub fn runtime_targets(&self) -> Vec<ClientRuntimeTarget> {
        self.hub.with_rpc(|parts| (parts.runtime.targets(), Vec::new()))
    }

    /// The Client execution context of one still-active source generation.
    pub fn runtime_target(&self, source: &SourceDescriptor) -> Option<ClientRuntimeTarget> {
        self.hub.with_rpc(|parts| (parts.runtime.by_source(source), Vec::new()))
    }

    /// Observe context admission and removal; returns the subscription id.
    pub fn subscribe_targets(&self, listener: TargetListener) -> u64 {
        self.hub.with_rpc(|parts| (parts.runtime.subscribe(listener), Vec::new()))
    }

    pub fn unsubscribe_targets(&self, id: u64) {
        self.hub.with_rpc(|parts| (parts.runtime.unsubscribe(id), Vec::new()))
    }

    /// Send one `ClientRuntimeCommand` (validated with the original codec) for a DevTools
    /// Runtime session; `reply` runs exactly once.
    pub fn runtime_request(&self, target: &ClientRuntimeTarget, session_id: &str, command: Value, reply: RpcReply) {
        self.hub.with_rpc(|parts| ((), parts.runtime.request(parts.registry, target, session_id, command, reply, Instant::now())));
    }

    /// [`Self::runtime_request`] waiting for its reply.
    pub fn runtime_request_blocking(&self, target: &ClientRuntimeTarget, session_id: &str, command: Value) -> Result<Value, ClientRpcError> {
        let (tx, rx) = mpsc::channel();
        self.runtime_request(target, session_id, command, Box::new(move |result| {
            let _ = tx.send(result);
        }));
        rx.recv().unwrap_or_else(|_| Err(ClientRpcError::local("Client Runtime router closed")))
    }

    /// Forward Console events for one session; returns the id passed to
    /// [`Self::unsubscribe_console`].
    pub fn subscribe_console(&self, target: &ClientRuntimeTarget, session_id: &str, listener: ConsoleListener) -> Result<u64, String> {
        self.hub.with_rpc(|parts| (parts.runtime.subscribe_console(parts.registry, target, session_id, listener), Vec::new()))
    }

    pub fn unsubscribe_console(&self, id: u64) {
        self.hub.with_rpc(|parts| (parts.runtime.unsubscribe_console(parts.registry, id), Vec::new()))
    }

    /// A DevTools Runtime session closed: reject its work, send `client-runtime/session-closed`.
    pub fn close_runtime_session(&self, target: &ClientRuntimeTarget, session_id: &str) {
        self.hub.with_rpc(|parts| ((), parts.runtime.close_target_session(parts.registry, target, session_id)));
    }

    /// Send one `ClientSourceCommand` to a Client that declared `client-sources`.
    pub fn source_request(&self, source: &SourceDescriptor, session_id: &str, command: Value, reply: RpcReply) {
        self.hub.with_rpc(|parts| {
            let undeclared = parts.registry.active(&source.source_id).is_some_and(|a| {
                a.descriptor.generation == source.generation && !a.supports("client-sources")
            });
            if undeclared {
                let error = ClientRpcError::local("Client source did not declare Client Sources");
                return ((), vec![settle(reply, Err(error))]);
            }
            ((), parts.sources.request(parts.registry, source, session_id, command, reply, Instant::now()))
        });
    }

    /// [`Self::source_request`] waiting for its reply.
    pub fn source_request_blocking(&self, source: &SourceDescriptor, session_id: &str, command: Value) -> Result<Value, ClientRpcError> {
        let (tx, rx) = mpsc::channel();
        self.source_request(source, session_id, command, Box::new(move |result| {
            let _ = tx.send(result);
        }));
        rx.recv().unwrap_or_else(|_| Err(ClientRpcError::local("Client source router closed")))
    }

    /// A DevTools source session closed.
    pub fn close_source_session(&self, source: &SourceDescriptor, session_id: &str) {
        self.hub.with_rpc(|parts| ((), parts.sources.close_session(parts.registry, source, session_id)));
    }

    /// Open `client-console/enable` subscriptions across every DevTools session.
    #[cfg(test)]
    pub(crate) fn console_subscription_count(&self) -> usize {
        self.hub.with_rpc(|parts| (parts.runtime.console.len(), Vec::new()))
    }

    /// Decoded bytes to request per content chunk, and the per-script content bound.
    pub fn source_chunk_limits(&self) -> (u64, u64) {
        self.hub.with_rpc(|parts| ((parts.sources.chunk_bytes, parts.sources.max_content_bytes), Vec::new()))
    }
}
