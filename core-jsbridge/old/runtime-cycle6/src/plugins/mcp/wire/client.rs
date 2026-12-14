//! The part of the MCP SDK `Client` (@modelcontextprotocol/client 2.2.0)
//! the harness uses, with `versionNegotiation: { mode: 'auto' }`:
//!
//! - Era negotiation: a `server/discover` probe carrying the per-request
//!   `_meta` envelope, on a disposable sibling for stdio (its stderr
//!   discarded, reaped signal-first) and in place otherwise, classified as
//!   the SDK's `classifyProbeOutcome` does.
//! - Legacy era: `initialize` offering `2025-11-25`, then
//!   `notifications/initialized`; list changes arrive unsolicited.
//! - Modern era (`2026-07-28`): no handshake; every request and
//!   notification carries the envelope; results must carry `resultType`;
//!   list changes come through an auto-opened `subscriptions/listen`.
//! - Requests: numeric ids from 0, a default 60 s timeout, cancellation
//!   by `notifications/cancelled`, JSON-RPC errors as `ProtocolError`,
//!   closure as `SdkError CONNECTION_CLOSED`.
//!
//! Not ported (the harness never uses them): the response cache (the
//! harness's servers get `ttlMs: 0` behaviour), `input_required`
//! auto-fulfilment, elicitation/sampling/roots handlers, progress and
//! prompts. `Mcp-Param-*` mirroring reads the declarations of the last
//! `tools/list` (the SDK's cached tool definitions).
use super::error::{sdk_code, ErrorKind, ErrorValue};
use super::js_json::stringify;
use super::signal::AbortSignal;
use super::transport::{classify, Events, MessageClass, SendOptions, Transport, TransportEvent, TransportKind};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};

pub const MODERN_PROTOCOL_VERSION: &str = "2026-07-28";
/// `LATEST_PROTOCOL_VERSION`, the legacy `initialize` offer.
pub const LATEST_LEGACY_VERSION: &str = "2025-11-25";
/// `SUPPORTED_PROTOCOL_VERSIONS` (legacy era).
pub const LEGACY_VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05", "2024-10-07"];
/// `DEFAULT_REQUEST_TIMEOUT_MSEC`.
pub const DEFAULT_REQUEST_TIMEOUT_MS: u64 = 60_000;
/// `DEFAULT_LIST_MAX_PAGES`.
pub const LIST_MAX_PAGES: usize = 64;

pub const PROTOCOL_VERSION_META_KEY: &str = "io.modelcontextprotocol/protocolVersion";
pub const CLIENT_INFO_META_KEY: &str = "io.modelcontextprotocol/clientInfo";
pub const CLIENT_CAPABILITIES_META_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
pub const SERVER_INFO_META_KEY: &str = "io.modelcontextprotocol/serverInfo";
pub const SUBSCRIPTION_ID_META_KEY: &str = "io.modelcontextprotocol/subscriptionId";

/// Request methods each era defines (outbound era gate).
const LEGACY_ONLY: &[&str] = &["initialize", "ping", "logging/setLevel", "resources/subscribe", "resources/unsubscribe", "roots/list"];
const MODERN_ONLY: &[&str] = &["server/discover", "subscriptions/listen"];

pub type Callback = Arc<dyn Fn() + Send + Sync>;
pub type ErrorCallback = Arc<dyn Fn(ErrorValue) + Send + Sync>;

/// Per-request options (`RequestOptions`).
#[derive(Clone, Default)]
pub struct RequestOptions {
    pub timeout_ms: Option<u64>,
    pub signal: Option<AbortSignal>,
}

/// Constructor options the harness passes.
#[derive(Clone)]
pub struct ClientOptions {
    pub name: String,
    pub version: String,
    /// `listChanged.tools.onChanged` (`autoRefresh: false, debounceMs: 0`).
    pub tools_changed: Option<Callback>,
}

/// The settled era of one connection.
#[derive(Clone, Debug, PartialEq)]
pub enum Era {
    Legacy,
    Modern { version: String, discover: Value },
}

struct ListenEntry {
    /// The opening slot; `None` once the server acknowledged (the
    /// subscription stays registered until it closes, as the SDK's
    /// `_listenState` entry does).
    settle: Option<oneshot::Sender<Result<Value, ErrorValue>>>,
    /// `requestAbort`: closes the subscription's own request stream.
    abort: AbortSignal,
}

impl ListenEntry {
    /// `settle({ cause, error })`: the subscription closed.
    fn close(self, error: ErrorValue) {
        self.abort.abort(ErrorValue::named("AbortError", "This operation was aborted", ErrorKind::Plain));
        if let Some(settle) = self.settle {
            let _ = settle.send(Err(error));
        }
    }
}

#[derive(Default)]
struct Window {
    /// The probe id and its reply slot.
    pending: Option<(String, oneshot::Sender<ProbeReply>)>,
}

#[derive(Default)]
struct State {
    transport: Option<Arc<dyn Transport>>,
    pending: HashMap<i64, oneshot::Sender<Result<Value, ErrorValue>>>,
    next_id: i64,
    negotiated: Option<String>,
    capabilities: Option<Value>,
    server_version: Option<Value>,
    instructions: Option<String>,
    listens: HashMap<String, ListenEntry>,
    next_listen: u64,
    /// `x-mcp-header` declarations of the last listed tools (modern era).
    tool_headers: HashMap<String, Vec<super::param_headers::Declaration>>,
    list_changed: bool,
    window: Option<Window>,
}

struct Inner {
    options: ClientOptions,
    state: Mutex<State>,
    on_close: Mutex<Option<Callback>>,
    on_error: Mutex<Option<ErrorCallback>>,
}

/// The MCP client of one connection generation.
#[derive(Clone)]
pub struct Client(Arc<Inner>);

#[derive(Debug)]
enum ProbeReply {
    Result(Value),
    Rpc { code: i64, message: String, data: Option<Value> },
    Closed,
    Timeout,
    SendError(ErrorValue),
}

fn method_in_era(method: &str, modern: bool) -> bool {
    if modern {
        !LEGACY_ONLY.contains(&method)
    } else {
        !MODERN_ONLY.contains(&method) || method == "server/discover"
    }
}

/// An abort reason as a request rejection: an `SdkError` stays itself,
/// anything else becomes `REQUEST_TIMEOUT` with `String(reason)`.
pub fn abort_rejection(reason: &ErrorValue) -> ErrorValue {
    if matches!(reason.kind, ErrorKind::Sdk { .. } | ErrorKind::SdkHttp { .. }) {
        reason.clone()
    } else {
        ErrorValue::sdk(sdk_code::REQUEST_TIMEOUT, reason.display())
    }
}

fn with_envelope(mut message: Map<String, Value>, envelope: Option<&Value>) -> Map<String, Value> {
    let Some(envelope) = envelope else { return message };
    let mut meta = envelope.as_object().cloned().unwrap_or_default();
    // Present params keep their place in the message (and `_meta` its place
    // in them); absent ones are appended, as the SDK's spreads do.
    let params = message.entry("params").or_insert_with(|| Value::Object(Map::new()));
    if !params.is_object() {
        *params = Value::Object(Map::new());
    }
    let params = params.as_object_mut().expect("object");
    if let Some(Value::Object(user)) = params.get("_meta") {
        for (key, value) in user {
            meta.insert(key.clone(), value.clone());
        }
    }
    params.insert("_meta".into(), Value::Object(meta));
    message
}

impl Client {
    pub fn new(options: ClientOptions) -> Self {
        Self(Arc::new(Inner {
            options,
            state: Mutex::default(),
            on_close: Mutex::default(),
            on_error: Mutex::default(),
        }))
    }

    pub fn set_on_close(&self, callback: Callback) {
        *self.0.on_close.lock().unwrap() = Some(callback);
    }

    pub fn set_on_error(&self, callback: ErrorCallback) {
        *self.0.on_error.lock().unwrap() = Some(callback);
    }

    fn report(&self, error: ErrorValue) {
        let callback = self.0.on_error.lock().unwrap().clone();
        if let Some(callback) = callback {
            callback(error);
        }
    }

    /// `client.transport` (the attached transport, until it closes).
    pub fn transport(&self) -> Option<Arc<dyn Transport>> {
        self.0.state.lock().unwrap().transport.clone()
    }

    pub fn server_capabilities(&self) -> Option<Value> {
        self.0.state.lock().unwrap().capabilities.clone()
    }

    pub fn server_version(&self) -> Option<Value> {
        self.0.state.lock().unwrap().server_version.clone()
    }

    pub fn instructions(&self) -> Option<String> {
        self.0.state.lock().unwrap().instructions.clone()
    }

    pub fn negotiated_version(&self) -> Option<String> {
        self.0.state.lock().unwrap().negotiated.clone()
    }

    fn capability(&self, name: &str) -> bool {
        self.server_capabilities()
            .and_then(|caps| caps.get(name).cloned())
            .is_some_and(|value| !value.is_null())
    }

    fn envelope(&self, version: &str) -> Value {
        json!({
            PROTOCOL_VERSION_META_KEY: version,
            CLIENT_INFO_META_KEY: {"name": self.0.options.name, "version": self.0.options.version},
            CLIENT_CAPABILITIES_META_KEY: {},
        })
    }

    fn outbound_envelope(&self) -> Option<Value> {
        let version = self.0.state.lock().unwrap().negotiated.clone()?;
        (version == MODERN_PROTOCOL_VERSION).then(|| self.envelope(&version))
    }

    fn reset_connection_state(&self) {
        let listens = {
            let mut state = self.0.state.lock().unwrap();
            state.negotiated = None;
            state.capabilities = None;
            state.server_version = None;
            state.instructions = None;
            state.list_changed = false;
            std::mem::take(&mut state.listens)
        };
        for (_, entry) in listens {
            entry.close(ErrorValue::sdk(
                sdk_code::CONNECTION_CLOSED,
                "subscriptions/listen: client reconnected or closed; subscription state from the previous connection was reset",
            ));
        }
    }

    // ---- event dispatch ----

    fn spawn_pump(&self, mut receiver: mpsc::UnboundedReceiver<TransportEvent>, observer: Option<Callback>) {
        let client = Arc::downgrade(&self.0);
        super::runtime::spawn(async move {
            while let Some(event) = receiver.recv().await {
                let is_close = matches!(event, TransportEvent::Close);
                if is_close {
                    if let Some(observer) = &observer {
                        observer();
                    }
                }
                let Some(inner) = client.upgrade() else { continue };
                Client(inner).dispatch(event);
                if is_close {
                    break;
                }
            }
        });
    }

    fn dispatch(&self, event: TransportEvent) {
        match event {
            TransportEvent::Message(message) => self.on_message(message),
            TransportEvent::Error(error) => {
                if self.0.state.lock().unwrap().window.is_none() {
                    self.report(error);
                }
            }
            TransportEvent::Close => self.on_transport_close(),
            TransportEvent::Flush(ack) => {
                let _ = ack.send(());
            }
        }
    }

    fn on_transport_close(&self) {
        let (pending, listens, in_window) = {
            let mut state = self.0.state.lock().unwrap();
            if let Some(window) = state.window.as_mut() {
                if let Some((_, reply)) = window.pending.take() {
                    let _ = reply.send(ProbeReply::Closed);
                }
                return;
            }
            let attached = state.transport.take().is_some();
            (
                std::mem::take(&mut state.pending),
                std::mem::take(&mut state.listens),
                !attached,
            )
        };
        if in_window {
            return;
        }
        for (_, entry) in listens {
            entry.close(ErrorValue::sdk(sdk_code::CONNECTION_CLOSED, "Connection closed"));
        }
        let callback = self.0.on_close.lock().unwrap().clone();
        if let Some(callback) = callback {
            callback();
        }
        for (_, reply) in pending {
            let _ = reply.send(Err(ErrorValue::sdk(sdk_code::CONNECTION_CLOSED, "Connection closed")));
        }
    }

    fn on_message(&self, message: Value) {
        // The probe window consumes only its own reply.
        {
            let mut state = self.0.state.lock().unwrap();
            if let Some(window) = state.window.as_mut() {
                let matches = window
                    .pending
                    .as_ref()
                    .is_some_and(|(id, _)| message.get("id") == Some(&Value::String(id.clone())));
                if matches && (message.get("result").is_some() || message.get("error").is_some()) {
                    let (_, reply) = window.pending.take().expect("probe slot");
                    let answer = match message.get("error") {
                        Some(error) => ProbeReply::Rpc {
                            code: error["code"].as_i64().unwrap_or_default(),
                            message: error["message"].as_str().unwrap_or_default().to_owned(),
                            data: error.get("data").cloned(),
                        },
                        None => ProbeReply::Result(message["result"].clone()),
                    };
                    let _ = reply.send(answer);
                }
                return;
            }
        }
        match classify(&message) {
            Some(MessageClass::Result) | Some(MessageClass::Error) => self.on_response(message),
            Some(MessageClass::Request) => self.on_request(message),
            Some(MessageClass::Notification) => self.on_notification(message),
            None => self.report(ErrorValue::plain(format!("Unknown message type: {}", stringify(&message)))),
        }
    }

    fn on_response(&self, response: Value) {
        let id = &response["id"];
        if let Some(listen_id) = id.as_str() {
            let entry = self.0.state.lock().unwrap().listens.remove(listen_id);
            if let Some(entry) = entry {
                entry.close(match response.get("error") {
                    Some(error) => ErrorValue::protocol(
                        error["code"].as_i64().unwrap_or_default(),
                        error["message"].as_str().unwrap_or_default(),
                        error.get("data").cloned(),
                    ),
                    None => ErrorValue::sdk(
                        sdk_code::CONNECTION_CLOSED,
                        "subscriptions/listen: server closed the subscription gracefully before acknowledging",
                    ),
                });
                return;
            }
        }
        // `Number(response.id)` looked up among the integer ids: "1.5" or
        // "x" match no pending request.
        let numeric = match id {
            Value::Number(number) => number.as_f64(),
            Value::String(text) => {
                let units: Vec<u16> = text.encode_utf16().collect();
                Some(crate::scalar_ops::number_from_units(&units))
            }
            _ => None,
        }
        .filter(|f| f.is_finite() && f.fract() == 0.0 && f.abs() <= 9_007_199_254_740_991.0)
        .map(|f| f as i64);
        let handler = numeric.and_then(|id| self.0.state.lock().unwrap().pending.remove(&id));
        let Some(handler) = handler else {
            self.report(ErrorValue::plain(format!(
                "Received a response for an unknown message ID: {}",
                stringify(&response)
            )));
            return;
        };
        let outcome = match response.get("error") {
            Some(error) => Err(ErrorValue::protocol(
                error["code"].as_i64().unwrap_or_default(),
                error["message"].as_str().unwrap_or_default(),
                error.get("data").cloned(),
            )),
            None => Ok(response["result"].clone()),
        };
        let _ = handler.send(outcome);
    }

    fn on_request(&self, request: Value) {
        let (modern, transport) = {
            let state = self.0.state.lock().unwrap();
            (
                state.negotiated.as_deref() == Some(MODERN_PROTOCOL_VERSION),
                state.transport.clone(),
            )
        };
        let method = request["method"].as_str().unwrap_or_default().to_owned();
        if modern {
            self.report(ErrorValue::plain(format!(
                "Dropped inbound request '{method}': not servable on this connection's protocol era"
            )));
            return;
        }
        let Some(transport) = transport else { return };
        let reply = if method == "ping" {
            json!({"jsonrpc": "2.0", "id": request["id"], "result": {}})
        } else {
            json!({"jsonrpc": "2.0", "id": request["id"], "error": {"code": -32601, "message": "Method not found"}})
        };
        let client = self.clone();
        super::runtime::spawn(async move {
            if let Err(error) = transport.send(reply, SendOptions::default()).await {
                client.report(ErrorValue::plain(format!("Failed to send an error response: {}", error.display())));
            }
        });
    }

    fn on_notification(&self, notification: Value) {
        let method = notification["method"].as_str().unwrap_or_default();
        if method == "notifications/subscriptions/acknowledged" {
            let id = notification["params"]["_meta"][SUBSCRIPTION_ID_META_KEY].as_str().map(str::to_owned);
            if let Some(id) = id {
                let mut state = self.0.state.lock().unwrap();
                if let Some(entry) = state.listens.get_mut(&id) {
                    let honored = notification["params"]["notifications"].clone();
                    let honored = if honored.is_object() { honored } else { json!({}) };
                    if let Some(settle) = entry.settle.take() {
                        let _ = settle.send(Ok(honored));
                    }
                    return;
                }
            }
        }
        if method == "notifications/cancelled" {
            if let Some(id) = notification["params"]["requestId"].as_str() {
                let entry = self.0.state.lock().unwrap().listens.remove(id);
                if let Some(entry) = entry {
                    entry.close(ErrorValue::plain("subscriptions/listen: server cancelled the subscription"));
                    return;
                }
            }
        }
        if method == "notifications/tools/list_changed" && self.0.state.lock().unwrap().list_changed {
            if let Some(callback) = self.0.options.tools_changed.clone() {
                callback();
            }
        }
    }

    // ---- requests ----

    /// `client.request(...)` with the method's result validation.
    pub async fn request(&self, method: &str, params: Option<Value>, options: RequestOptions) -> Result<Value, ErrorValue> {
        self.request_with(method, params, options, Vec::new()).await
    }

    /// `request` with extra transport headers (`Mcp-Param-*` mirroring).
    async fn request_with(
        &self,
        method: &str,
        params: Option<Value>,
        options: RequestOptions,
        headers: Vec<(String, String)>,
    ) -> Result<Value, ErrorValue> {
        let (transport, id, outbound, receiver, modern) = {
            let mut state = self.0.state.lock().unwrap();
            let modern = state.negotiated.as_deref() == Some(MODERN_PROTOCOL_VERSION);
            let era_modern = state.negotiated.is_some() && modern;
            let bootstrap = state.negotiated.is_none() && (method == "initialize" || method == "server/discover");
            if !bootstrap && !method_in_era(method, era_modern) {
                let era = if era_modern { MODERN_PROTOCOL_VERSION } else { "2025-11-25" };
                return Err(ErrorValue::sdk(
                    sdk_code::METHOD_NOT_SUPPORTED,
                    format!("Method '{method}' is not supported by the negotiated protocol version (wire era {era})"),
                ));
            }
            let Some(transport) = state.transport.clone() else {
                return Err(ErrorValue::plain("Not connected"));
            };
            if let Some(reason) = options.signal.as_ref().and_then(AbortSignal::reason) {
                return Err(abort_rejection(&reason));
            }
            let id = state.next_id;
            state.next_id += 1;
            let (sender, receiver) = oneshot::channel();
            state.pending.insert(id, sender);
            let mut message = Map::new();
            message.insert("method".into(), Value::String(method.to_owned()));
            if let Some(params) = params {
                message.insert("params".into(), params);
            }
            message.insert("jsonrpc".into(), Value::String("2.0".into()));
            message.insert("id".into(), Value::from(id));
            (transport, id, message, receiver, modern)
        };
        let envelope = if modern { self.outbound_envelope() } else { None };
        let outbound = Value::Object(with_envelope(outbound, envelope.as_ref()));
        // A modern request on a per-request-stream transport is cancelled by
        // aborting its own exchange, never by `notifications/cancelled`.
        let request_abort = (modern && transport.per_request_stream()).then(AbortSignal::new);
        {
            // `send` starts at the call, as the SDK's unawaited send does.
            let sending = transport.send(
                outbound,
                SendOptions {
                    headers,
                    request_signal: request_abort.clone(),
                    ..SendOptions::default()
                },
            );
            let client = self.clone();
            super::runtime::spawn(async move {
                if let Err(error) = sending.await {
                    let slot = client.0.state.lock().unwrap().pending.remove(&id);
                    if let Some(slot) = slot {
                        let _ = slot.send(Err(error));
                    }
                }
            });
        }
        let timeout = options.timeout_ms.unwrap_or(DEFAULT_REQUEST_TIMEOUT_MS);
        let signal = options.signal.clone().unwrap_or_default();
        let outcome = tokio::select! {
            answer = receiver => match answer {
                Ok(answer) => answer,
                Err(_) => Err(ErrorValue::sdk(sdk_code::CONNECTION_CLOSED, "Connection closed")),
            },
            _ = tokio::time::sleep(Duration::from_millis(timeout)) => {
                let reason = ErrorValue::sdk(sdk_code::REQUEST_TIMEOUT, "Request timed out");
                return Err(self.cancel(id, method, &transport, request_abort.as_ref(), reason));
            }
            reason = signal.wait() => {
                return Err(self.cancel(id, method, &transport, request_abort.as_ref(), reason));
            }
        };
        let raw = outcome?;
        decode_result(method, raw, modern)
    }

    fn cancel(
        &self,
        id: i64,
        method: &str,
        transport: &Arc<dyn Transport>,
        request_abort: Option<&AbortSignal>,
        reason: ErrorValue,
    ) -> ErrorValue {
        let removed = self.0.state.lock().unwrap().pending.remove(&id).is_some();
        if let Some(abort) = request_abort {
            if removed {
                abort.abort(ErrorValue::named("AbortError", "This operation was aborted", ErrorKind::Plain));
            }
        } else if removed && method != "initialize" {
            let mut message = Map::new();
            message.insert("jsonrpc".into(), json!("2.0"));
            message.insert("method".into(), json!("notifications/cancelled"));
            message.insert("params".into(), json!({"requestId": id, "reason": reason.display()}));
            let envelope = self.outbound_envelope();
            let message = Value::Object(with_envelope(message, envelope.as_ref()));
            let sending = transport.send(message, SendOptions::default());
            let client = self.clone();
            super::runtime::spawn(async move {
                if let Err(error) = sending.await {
                    client.report(ErrorValue::plain(format!("Failed to send cancellation: {}", error.display())));
                }
            });
        }
        abort_rejection(&reason)
    }

    /// `client.notification(...)`.
    pub async fn notification(&self, method: &str, params: Option<Value>) -> Result<(), ErrorValue> {
        let transport = self
            .transport()
            .ok_or_else(|| ErrorValue::sdk(sdk_code::NOT_CONNECTED, "Not connected"))?;
        let mut message = Map::new();
        message.insert("jsonrpc".into(), json!("2.0"));
        message.insert("method".into(), Value::String(method.to_owned()));
        if let Some(params) = params {
            message.insert("params".into(), params);
        }
        let envelope = self.outbound_envelope();
        transport
            .send(Value::Object(with_envelope(message, envelope.as_ref())), SendOptions::default())
            .await
    }

    async fn list_all(&self, method: &str, key: &str, options: RequestOptions) -> Result<Value, ErrorValue> {
        let mut acc = self.request(method, None, options.clone()).await?;
        let mut cursor = acc.get("nextCursor").and_then(Value::as_str).map(str::to_owned);
        let mut previous = acc[key].clone();
        let mut pages = 1;
        while let Some(current) = cursor.clone() {
            if pages >= LIST_MAX_PAGES {
                return Err(ErrorValue::sdk(
                    sdk_code::LIST_PAGINATION_EXCEEDED,
                    format!("{method}: exceeded listMaxPages ({LIST_MAX_PAGES}); server pagination did not terminate"),
                ));
            }
            let page = self.request(method, Some(json!({"cursor": current})), options.clone()).await?;
            let next = page.get("nextCursor").and_then(Value::as_str).map(str::to_owned);
            if next.as_deref() == Some(current.as_str()) && stringify(&page[key]) == stringify(&previous) {
                break;
            }
            if let (Some(items), Some(more)) = (acc[key].as_array_mut(), page[key].as_array()) {
                items.extend(more.iter().cloned());
            }
            previous = page[key].clone();
            cursor = next;
            pages += 1;
        }
        if let Some(object) = acc.as_object_mut() {
            object.shift_remove("nextCursor");
        }
        Ok(acc)
    }

    /// `client.listTools(undefined, { cacheMode: 'refresh', signal })`.
    pub async fn list_tools(&self, options: RequestOptions) -> Result<Value, ErrorValue> {
        if !self.capability("tools") {
            return Ok(json!({"tools": []}));
        }
        let mut listing = self.list_all("tools/list", "tools", options).await?;
        self.exclude_header_tools(&mut listing);
        Ok(listing)
    }

    /// `_excludeInvalidXMcpHeaderTools`: on a modern non-stdio connection a
    /// tool whose `x-mcp-header` declarations violate SEP-2243 is excluded
    /// with the SDK's warning; the valid declarations of every listed tool
    /// are kept for `callTool`'s `Mcp-Param-*` mirroring.
    fn exclude_header_tools(&self, listing: &mut Value) {
        let modern = self.negotiated_version().as_deref() == Some(MODERN_PROTOCOL_VERSION);
        if !modern {
            return;
        }
        let stdio = self.transport().is_some_and(|transport| transport.kind() == TransportKind::Stdio);
        let mut declarations = HashMap::new();
        if let Some(tools) = listing.get_mut("tools").and_then(Value::as_array_mut) {
            tools.retain(|tool| {
                let name = tool["name"].as_str().unwrap_or_default().to_owned();
                match super::param_headers::scan(&tool["inputSchema"]) {
                    Ok(found) => {
                        declarations.insert(name, found);
                        true
                    }
                    Err(reason) if !stdio => {
                        eprintln!("[mcp-sdk] excluding tool '{name}' from tools/list: invalid x-mcp-header declaration \u{2014} {reason}");
                        false
                    }
                    Err(_) => true,
                }
            });
        }
        self.0.state.lock().unwrap().tool_headers = declarations;
    }

    /// `client.callTool({ name, arguments }, options)` (no output validator:
    /// the bridge passes a definition without `outputSchema`).
    pub async fn call_tool(&self, name: &str, arguments: Value, options: RequestOptions) -> Result<Value, ErrorValue> {
        let modern = self.negotiated_version().as_deref() == Some(MODERN_PROTOCOL_VERSION);
        let headers = if modern {
            let declarations = self.0.state.lock().unwrap().tool_headers.get(name).cloned().unwrap_or_default();
            super::param_headers::build_headers(&declarations, &arguments)
        } else {
            Vec::new()
        };
        self.request_with("tools/call", Some(json!({"name": name, "arguments": arguments})), options, headers)
            .await
    }

    pub async fn list_resources(&self, cursor: Option<String>, options: RequestOptions) -> Result<Value, ErrorValue> {
        if !self.capability("resources") {
            return Ok(json!({"resources": []}));
        }
        match cursor {
            Some(cursor) => self.request("resources/list", Some(json!({"cursor": cursor})), options).await,
            None => self.list_all("resources/list", "resources", options).await,
        }
    }

    pub async fn list_resource_templates(&self, cursor: Option<String>, options: RequestOptions) -> Result<Value, ErrorValue> {
        if !self.capability("resources") {
            return Ok(json!({"resourceTemplates": []}));
        }
        match cursor {
            Some(cursor) => {
                self.request("resources/templates/list", Some(json!({"cursor": cursor})), options)
                    .await
            }
            None => self.list_all("resources/templates/list", "resourceTemplates", options).await,
        }
    }

    pub async fn read_resource(&self, uri: &str, options: RequestOptions) -> Result<Value, ErrorValue> {
        self.request("resources/read", Some(json!({"uri": uri})), options).await
    }

    pub async fn ping(&self, options: RequestOptions) -> Result<Value, ErrorValue> {
        self.request("ping", None, options).await
    }

    /// `client.close()`: close the transport, then reset connection state.
    pub async fn close(&self) -> Result<(), ErrorValue> {
        let transport = self.transport();
        let outcome = match transport {
            Some(transport) => transport.close().await,
            None => Ok(()),
        };
        self.reset_connection_state();
        outcome
    }

    // ---- connect ----

    /// `client.connect(transport, { signal, timeout })` in `auto` mode.
    /// `observer` is the transport's own pre-set close handler, which sees
    /// every closure of the session transport.
    pub async fn connect(
        &self,
        transport: Arc<dyn Transport>,
        timeout_ms: Option<u64>,
        signal: Option<AbortSignal>,
        observer: Option<Callback>,
    ) -> Result<(), ErrorValue> {
        self.reset_connection_state();
        let probe_timeout = timeout_ms.unwrap_or(DEFAULT_REQUEST_TIMEOUT_MS);
        let (sender, receiver) = mpsc::unbounded_channel();
        let negotiated = match transport.probe_sibling() {
            Some(sibling) if transport.kind() == TransportKind::Stdio => {
                self.negotiate_via_sibling(&transport, sibling, probe_timeout).await
            }
            _ => {
                self.0.state.lock().unwrap().window = Some(Window::default());
                self.spawn_pump(receiver, observer.clone());
                let started = transport.start(sender.clone()).await;
                let outcome = match started {
                    Ok(()) => self.negotiate_in_place(&transport, &sender, probe_timeout).await,
                    Err(error) => Err(error),
                };
                self.0.state.lock().unwrap().window = None;
                outcome.map(|era| (era, true))
            }
        };
        let (era, started) = match negotiated {
            Ok(value) => value,
            Err(error) => {
                self.0.state.lock().unwrap().window = None;
                let _ = transport.close().await;
                return Err(error);
            }
        };
        // Protocol.connect: attach, then start (a pass-through after an in-place probe).
        self.0.state.lock().unwrap().transport = Some(transport.clone());
        if !started {
            let (sender, receiver) = mpsc::unbounded_channel();
            self.spawn_pump(receiver, observer);
            if let Err(error) = transport.start(sender).await {
                self.0.state.lock().unwrap().transport = None;
                return Err(error);
            }
        }
        match era {
            Era::Legacy => self.legacy_handshake(&transport, timeout_ms, signal).await,
            Era::Modern { version, discover } => {
                {
                    let mut state = self.0.state.lock().unwrap();
                    state.capabilities = discover.get("capabilities").cloned();
                    state.server_version = discover["_meta"]
                        .get(SERVER_INFO_META_KEY)
                        .filter(|info| info["name"].is_string() && info["version"].is_string())
                        .cloned();
                    state.instructions = discover.get("instructions").and_then(Value::as_str).map(str::to_owned);
                    state.negotiated = Some(version.clone());
                }
                transport.set_protocol_version(&version);
                let wanted = self.0.options.tools_changed.is_some()
                    && self.server_capabilities().is_some_and(|caps| caps["tools"]["listChanged"] == Value::Bool(true));
                if wanted {
                    self.0.state.lock().unwrap().list_changed = true;
                    let ack_signal = AbortSignal::new();
                    if let Some(signal) = &signal {
                        if let Some(reason) = signal.reason() {
                            ack_signal.abort(reason);
                        }
                    }
                    let outcome = self.listen(json!({"toolsListChanged": true}), timeout_ms, signal.clone()).await;
                    if let Err(error) = outcome {
                        if signal.as_ref().is_some_and(AbortSignal::aborted) {
                            let _ = self.close().await;
                            return Err(error);
                        }
                        self.report(error);
                    }
                }
                Ok(())
            }
        }
    }

    async fn legacy_handshake(
        &self,
        transport: &Arc<dyn Transport>,
        timeout_ms: Option<u64>,
        signal: Option<AbortSignal>,
    ) -> Result<(), ErrorValue> {
        let outcome: Result<(), ErrorValue> = async {
            let result = self
                .request(
                    "initialize",
                    Some(json!({
                        "protocolVersion": LATEST_LEGACY_VERSION,
                        "capabilities": {},
                        "clientInfo": {"name": self.0.options.name, "version": self.0.options.version},
                    })),
                    RequestOptions { timeout_ms, signal },
                )
                .await?;
            let version = result["protocolVersion"].as_str().unwrap_or_default().to_owned();
            if !LEGACY_VERSIONS.contains(&version.as_str()) {
                return Err(ErrorValue::plain(format!(
                    "Server's protocol version is not supported: {}",
                    js_display(&result["protocolVersion"])
                )));
            }
            {
                let mut state = self.0.state.lock().unwrap();
                state.capabilities = result.get("capabilities").cloned();
                state.server_version = result.get("serverInfo").cloned();
                state.instructions = result.get("instructions").and_then(Value::as_str).map(str::to_owned);
            }
            transport.set_protocol_version(&version);
            self.notification("notifications/initialized", None).await?;
            let mut state = self.0.state.lock().unwrap();
            state.negotiated = Some(version);
            state.list_changed = self.0.options.tools_changed.is_some()
                && state
                    .capabilities
                    .as_ref()
                    .is_some_and(|caps| caps["tools"]["listChanged"] == Value::Bool(true));
            Ok(())
        }
        .await;
        if outcome.is_err() {
            let client = self.clone();
            super::runtime::spawn(async move {
                let _ = client.close().await;
            });
        }
        outcome
    }

    /// `client.listen(filter, { timeout, signal })`; resolves with the
    /// honored filter once the server acknowledges.
    pub async fn listen(&self, filter: Value, timeout_ms: Option<u64>, signal: Option<AbortSignal>) -> Result<Value, ErrorValue> {
        let transport = self
            .transport()
            .ok_or_else(|| ErrorValue::sdk(sdk_code::NOT_CONNECTED, "Not connected"))?;
        if let Some(reason) = signal.as_ref().and_then(AbortSignal::reason) {
            return Err(abort_rejection(&reason));
        }
        let request_abort = AbortSignal::new();
        let subscription_closed = request_abort.clone();
        let (id, receiver) = {
            let mut state = self.0.state.lock().unwrap();
            let id = format!("listen:{}", state.next_listen);
            state.next_listen += 1;
            let (sender, receiver) = oneshot::channel();
            state.listens.insert(
                id.clone(),
                ListenEntry {
                    settle: Some(sender),
                    abort: request_abort.clone(),
                },
            );
            (id, receiver)
        };
        let envelope = self.outbound_envelope().unwrap_or_else(|| json!({}));
        let message = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "subscriptions/listen",
            "params": {"_meta": envelope, "notifications": filter},
        });
        {
            let client = self.clone();
            let id = id.clone();
            let ended = {
                let client = Arc::downgrade(&self.0);
                let id = id.clone();
                Arc::new(move || {
                    if let Some(inner) = client.upgrade() {
                        let entry = inner.state.lock().unwrap().listens.remove(&id);
                        if let Some(entry) = entry {
                            entry.close(ErrorValue::plain("subscriptions/listen: stream ended"));
                        }
                    }
                }) as Arc<dyn Fn() + Send + Sync>
            };
            let options = SendOptions {
                request_signal: Some(request_abort),
                on_request_stream_end: Some(ended),
                ..SendOptions::default()
            };
            super::runtime::spawn(async move {
                if let Err(error) = transport.send(message, options).await {
                    let entry = client.0.state.lock().unwrap().listens.remove(&id);
                    if let Some(entry) = entry {
                        entry.close(error);
                    }
                }
            });
        }
        let timeout = timeout_ms.unwrap_or(DEFAULT_REQUEST_TIMEOUT_MS);
        let signal = signal.unwrap_or_default();
        let outcome = tokio::select! {
            answer = receiver => answer.unwrap_or_else(|_| Err(ErrorValue::sdk(sdk_code::CONNECTION_CLOSED, "subscriptions/listen closed before the server acknowledged"))),
            _ = tokio::time::sleep(Duration::from_millis(timeout)) => {
                self.teardown_listen(&id);
                Err(ErrorValue::sdk(sdk_code::REQUEST_TIMEOUT, "subscriptions/listen ack timed out"))
            }
            reason = signal.wait() => {
                self.teardown_listen(&id);
                Err(reason)
            }
        };
        if outcome.is_ok() {
            // The SDK keeps the caller's abort listener until the
            // subscription closes: a later abort still tears it down.
            let client = self.clone();
            let closed = subscription_closed;
            super::runtime::spawn(async move {
                tokio::select! {
                    _ = signal.wait() => client.teardown_listen(&id),
                    _ = closed.wait() => {}
                }
            });
        }
        outcome
    }

    fn teardown_listen(&self, id: &str) {
        let entry = self.0.state.lock().unwrap().listens.remove(id);
        if let Some(entry) = entry {
            entry.close(ErrorValue::plain("subscriptions/listen: closed locally"));
        }
        let client = self.clone();
        let id = id.to_owned();
        super::runtime::spawn(async move {
            let _ = client.notification("notifications/cancelled", Some(json!({"requestId": id}))).await;
        });
    }

    // ---- negotiation ----

    fn probe_request(&self, id: &str, version: &str) -> Value {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "server/discover",
            "params": {"_meta": self.envelope(version)},
        })
    }

    async fn exchange(&self, transport: &Arc<dyn Transport>, id: String, message: Value, timeout_ms: u64) -> ProbeReply {
        let (sender, receiver) = oneshot::channel();
        {
            let mut state = self.0.state.lock().unwrap();
            if let Some(window) = state.window.as_mut() {
                window.pending = Some((id, sender));
            }
        }
        let send = transport.send(message, SendOptions::default());
        let sent = super::runtime::spawn(send);
        tokio::select! {
            reply = receiver => reply.unwrap_or(ProbeReply::Closed),
            _ = tokio::time::sleep(Duration::from_millis(timeout_ms)) => ProbeReply::Timeout,
            sent = async {
                match sent.await {
                    Ok(Err(error)) => error,
                    _ => std::future::pending::<ErrorValue>().await,
                }
            } => ProbeReply::SendError(sent),
        }
    }

    async fn probe(&self, transport: &Arc<dyn Transport>, timeout_ms: u64, kind: TransportKind, disposable: bool) -> Result<Era, ErrorValue> {
        let mut requested = MODERN_PROTOCOL_VERSION.to_owned();
        let mut corrective_used = false;
        let mut counter = 0;
        loop {
            counter += 1;
            let id = format!("server-discover-probe-{counter}");
            let message = self.probe_request(&id, &requested);
            let reply = self.exchange(transport, id, message, timeout_ms).await;
            let closed = matches!(reply, ProbeReply::Closed);
            match classify_probe(reply, kind, &requested, timeout_ms) {
                Verdict::Modern { version, discover } => return Ok(Era::Modern { version, discover }),
                Verdict::Corrective { version, error } => {
                    if corrective_used {
                        return Err(error);
                    }
                    corrective_used = true;
                    requested = version;
                }
                Verdict::Legacy => {
                    if closed && !disposable {
                        return Err(ErrorValue::sdk(
                            sdk_code::ERA_NEGOTIATION_FAILED,
                            "Version negotiation failed: the connection closed during the server/discover probe (this transport probed in place — the disposable sibling probe requires the SDK's base StdioClientTransport)",
                        ));
                    }
                    return Ok(Era::Legacy);
                }
                Verdict::Error(error) => return Err(error),
            }
        }
    }

    async fn negotiate_in_place(&self, transport: &Arc<dyn Transport>, _events: &Events, timeout_ms: u64) -> Result<Era, ErrorValue> {
        self.probe(transport, timeout_ms, transport.kind(), false).await
    }

    async fn negotiate_via_sibling(
        &self,
        session: &Arc<dyn Transport>,
        sibling: Arc<dyn Transport>,
        timeout_ms: u64,
    ) -> Result<(Era, bool), ErrorValue> {
        let probe_client = Client::new(self.0.options.clone());
        probe_client.0.state.lock().unwrap().window = Some(Window::default());
        let (sender, receiver) = mpsc::unbounded_channel();
        probe_client.spawn_pump(receiver, None);
        let closed = session_close_signal(session);
        let negotiated = async {
            sibling.start(sender).await?;
            probe_client.probe(&sibling, timeout_ms, TransportKind::Stdio, true).await
        };
        let outcome = tokio::select! {
            outcome = negotiated => Some(outcome),
            _ = closed.wait() => None,
        };
        sibling.dispose().await;
        let caller_closed = || {
            ErrorValue::sdk(
                sdk_code::ERA_NEGOTIATION_FAILED,
                "Version negotiation failed: the transport was closed during the server/discover probe",
            )
        };
        if closed.aborted() {
            return Err(caller_closed());
        }
        match outcome {
            Some(outcome) => outcome.map(|era| (era, false)),
            None => Err(caller_closed()),
        }
    }
}

/// The session transport's caller-close signal (the SDK wraps
/// `sessionTransport.close` while the sibling probes).
fn session_close_signal(transport: &Arc<dyn Transport>) -> AbortSignal {
    transport_close_requested(transport)
}

/// Every transport reports when its `close()` was first called.
pub fn transport_close_requested(transport: &Arc<dyn Transport>) -> AbortSignal {
    transport.close_requested()
}

fn js_display(value: &Value) -> String {
    match value {
        Value::Null => "null".into(),
        Value::String(text) => text.clone(),
        Value::Object(_) => "[object Object]".into(),
        other => stringify(other),
    }
}

enum Verdict {
    Modern { version: String, discover: Value },
    Corrective { version: String, error: ErrorValue },
    Legacy,
    Error(ErrorValue),
}

fn unsupported_version_error(supported: &[String], requested: &str, message: Option<&str>) -> ErrorValue {
    let text = message
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Unsupported protocol version: {requested} (supported: {})", supported.join(", ")));
    ErrorValue::protocol(
        -32022,
        text,
        Some(json!({"supported": supported, "requested": requested})),
    )
}

fn classify_rpc(code: i64, message: &str, data: Option<&Value>, requested: &str) -> Verdict {
    if code == -32022 {
        let supported: Option<Vec<String>> = data
            .and_then(|data| data.get("supported"))
            .and_then(Value::as_array)
            .filter(|list| !list.is_empty() && list.iter().all(Value::is_string))
            .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect());
        let Some(supported) = supported else { return Verdict::Legacy };
        let asked = data
            .and_then(|data| data.get("requested"))
            .and_then(Value::as_str)
            .unwrap_or(requested);
        let error = unsupported_version_error(&supported, asked, Some(message));
        let modern: Vec<&String> = supported.iter().filter(|version| version.as_str() >= MODERN_PROTOCOL_VERSION).collect();
        if supported.iter().any(|version| version == MODERN_PROTOCOL_VERSION) {
            return Verdict::Corrective {
                version: MODERN_PROTOCOL_VERSION.into(),
                error,
            };
        }
        if !modern.is_empty() {
            return Verdict::Error(error);
        }
        return Verdict::Legacy;
    }
    Verdict::Legacy
}

fn valid_discover(result: &Value) -> Option<Vec<String>> {
    super::shape::discover_result(result).ok()?;
    let versions = result.get("supportedVersions")?.as_array()?;
    Some(versions.iter().filter_map(Value::as_str).map(str::to_owned).collect())
}

fn classify_probe(reply: ProbeReply, kind: TransportKind, requested: &str, timeout_ms: u64) -> Verdict {
    match reply {
        ProbeReply::Result(result) => match valid_discover(&result) {
            None => Verdict::Legacy,
            Some(supported) if supported.iter().any(|version| version == MODERN_PROTOCOL_VERSION) => {
                let mut discover = result;
                if let Some(object) = discover.as_object_mut() {
                    object.shift_remove("resultType");
                }
                Verdict::Modern {
                    version: MODERN_PROTOCOL_VERSION.into(),
                    discover,
                }
            }
            Some(_) => Verdict::Legacy,
        },
        ProbeReply::Rpc { code, message, data } => classify_rpc(code, &message, data.as_ref(), requested),
        ProbeReply::Closed => match kind {
            TransportKind::Stdio => Verdict::Legacy,
            TransportKind::Http => network_failure(ErrorValue::plain("Connection closed during the version negotiation probe")),
        },
        ProbeReply::Timeout => match kind {
            TransportKind::Stdio => Verdict::Legacy,
            TransportKind::Http => Verdict::Error(ErrorValue::sdk(
                sdk_code::REQUEST_TIMEOUT,
                format!("Version negotiation probe timed out after {timeout_ms}ms"),
            )),
        },
        ProbeReply::SendError(error) => match &error.kind {
            ErrorKind::Unauthorized => Verdict::Error(error),
            ErrorKind::SdkHttp { status, status_text, text, .. } => {
                let (status, status_text, text) = (*status, status_text.clone(), text.clone());
                if status == 401 || status == 403 {
                    let denial = status == 403;
                    return Verdict::Error(ErrorValue::sdk_http(
                        if denial { sdk_code::CLIENT_HTTP_FORBIDDEN } else { sdk_code::CLIENT_HTTP_AUTHENTICATION },
                        if denial {
                            "Version negotiation failed: the server denied access (HTTP 403)"
                        } else {
                            "Version negotiation failed: the server requires authorization (HTTP 401)"
                        },
                        status,
                        &status_text,
                        text,
                    ));
                }
                if status >= 500 {
                    return Verdict::Error(ErrorValue::sdk_http(
                        sdk_code::ERA_NEGOTIATION_FAILED,
                        format!("Version negotiation failed: the server answered the probe with HTTP {status}"),
                        status,
                        &status_text,
                        text,
                    ));
                }
                let body = text.and_then(|text| serde_json::from_str::<Value>(&text).ok());
                match body.as_ref().and_then(|body| body.get("error")).filter(|error| error["code"].is_number()) {
                    Some(error) => classify_rpc(
                        error["code"].as_i64().unwrap_or_default(),
                        error["message"].as_str().unwrap_or_default(),
                        error.get("data"),
                        requested,
                    ),
                    None => Verdict::Legacy,
                }
            }
            _ => network_failure(error),
        },
    }
}

fn network_failure(error: ErrorValue) -> Verdict {
    let text = if error.is_error() { error.message.clone() } else { error.display() };
    Verdict::Error(
        ErrorValue::sdk(
            sdk_code::ERA_NEGOTIATION_FAILED,
            format!("Version negotiation probe failed: {text}"),
        )
        .with_cause(error),
    )
}

/// Decode and validate one result as the era codec and the method's result
/// schema do. Messages follow the SDK's shape; Zod's issue text is
/// approximated.
pub fn decode_result(method: &str, raw: Value, modern: bool) -> Result<Value, ErrorValue> {
    let invalid = |detail: &str| {
        ErrorValue::sdk(sdk_code::INVALID_RESULT, format!("Invalid result for {method}: {detail}"))
    };
    let mut result = raw;
    if modern {
        let Some(object) = result.as_object_mut() else {
            return Err(invalid("not an object"));
        };
        match object.get("resultType") {
            None => {
                return Err(invalid(
                    "missing required resultType — servers implementing protocol revision 2026-07-28 MUST include it (the absent-means-complete bridge applies only to earlier-revision servers)",
                ))
            }
            Some(Value::String(kind)) if kind == "complete" => {}
            Some(Value::String(kind)) => {
                return Err(ErrorValue::sdk(
                    sdk_code::UNSUPPORTED_RESULT_TYPE,
                    format!("Unsupported result type '{kind}' for {method}"),
                ))
            }
            Some(_) => return Err(invalid("non-string resultType")),
        }
        object.shift_remove("resultType");
    } else if let Some(object) = result.as_object_mut() {
        object.shift_remove("resultType");
    }
    let Some(object) = result.as_object() else {
        return Err(invalid("expected object"));
    };
    use super::shape;
    let list = |key: &str, item: &dyn Fn(&Value, &str) -> Result<(), shape::Issue>| -> Result<(), shape::Issue> {
        if modern {
            shape::cacheable(object)?;
        }
        match object.get(key) {
            Some(Value::Array(items)) => {
                for (index, value) in items.iter().enumerate() {
                    item(value, &format!("{key}.{index}"))?;
                }
                Ok(())
            }
            _ => Err(format!("{key}: Invalid input")),
        }
    };
    let checked = match method {
        "initialize" => shape::initialize_result(&result),
        "tools/list" => list("tools", &|tool, path| shape::tool(tool, path, modern)),
        "resources/list" => list("resources", &shape::resource),
        "resources/templates/list" => list("resourceTemplates", &shape::resource_template),
        "resources/read" => list("contents", &shape::resource_contents),
        "tools/call" => {
            if let Some(content) = object.get("content") {
                if !content.is_array() {
                    return Err(invalid("content: Invalid input"));
                }
            } else if modern {
                // The modern wire schema requires `content`: no default.
                return Err(invalid("content: Invalid input"));
            } else {
                // `CallToolResultWireSchema` (2025): another result family
                // (`task`, `inputRequests`, `requestState`) never defaults
                // into an empty success; any other body gains `content: []`
                // (`normalizeContentlessToolResult`), its other keys kept.
                if let Some(key) = ["task", "inputRequests", "requestState"].into_iter().find(|key| object.contains_key(*key)) {
                    return Err(invalid(&format!(
                        "[\n  {{\n    \"code\": \"custom\",\n    \"message\": \"content is required when the body carries '{key}' \u{2014} another result family cannot default into an empty tools/call success\",\n    \"path\": []\n  }}\n]"
                    )));
                }
                let mut defaulted = result.clone();
                defaulted["content"] = json!([]);
                let defaulted_object = defaulted.as_object().expect("object");
                shape::call_tool_result(defaulted_object, modern).map_err(|detail| invalid(&detail))?;
                let mut ordered = defaulted.clone();
                shape::call_tool_result_order(&mut ordered);
                return Ok(ordered);
            }
            shape::call_tool_result(object, modern)
        }
        _ => Ok(()),
    };
    checked.map_err(|detail| invalid(&detail))?;
    if modern {
        let mut ordered = result.clone();
        shape::modern_resource_order(method, &mut ordered);
        if method == "tools/call" {
            shape::call_tool_result_order(&mut ordered);
        }
        if let Some(cursor) = ordered.get("nextCursor") {
            if !cursor.is_string() {
                return Err(invalid("nextCursor: Invalid input"));
            }
        }
        return Ok(ordered);
    }
    if let Some(cursor) = object.get("nextCursor") {
        if !cursor.is_string() {
            return Err(invalid("nextCursor: Invalid input"));
        }
    }
    if method == "tools/call" {
        let mut ordered = result.clone();
        shape::call_tool_result_order(&mut ordered);
        return Ok(ordered);
    }
    Ok(result)
}
