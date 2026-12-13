//! The transport seam of the MCP SDK (`Transport`): a started channel that
//! delivers JSON-RPC messages, errors and its closure, in order, on one
//! event stream.
use super::error::ErrorValue;
use super::BoxFuture;
use serde_json::{Map, Value};
use tokio::sync::mpsc;

/// One transport event (`onmessage`, `onerror`, `onclose`).
#[derive(Debug)]
pub enum TransportEvent {
    Message(Value),
    Error(ErrorValue),
    Close,
    /// Acknowledged once every earlier event was dispatched: a transport
    /// awaits it to report an error before rejecting the send (the SDK's
    /// synchronous `onerror` ahead of the rejection).
    Flush(tokio::sync::oneshot::Sender<()>),
}

/// Report `error` on `events` and wait until the client dispatched it.
pub async fn report_and_flush(events: &Events, error: ErrorValue) {
    let _ = events.send(TransportEvent::Error(error));
    let (ack, done) = tokio::sync::oneshot::channel();
    if events.send(TransportEvent::Flush(ack)).is_ok() {
        let _ = done.await;
    }
}

/// The schema failure of a JSON-RPC message (`JSONRPCMessageSchema.parse`).
/// Known difference: Zod's issue list is summarized, and the rejected
/// payload is never embedded (it may echo a resolved credential).
pub fn invalid_message_error() -> ErrorValue {
    ErrorValue::named(
        "ZodError",
        "Invalid JSON-RPC message: the value matches no JSON-RPC request, notification, result or error shape",
        super::error::ErrorKind::Plain,
    )
}

pub type Events = mpsc::UnboundedSender<TransportEvent>;

/// What negotiation treats the transport as (`detectProbeTransportKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportKind {
    Stdio,
    Http,
}

/// Per-send options (`TransportSendOptions`).
#[derive(Clone, Default)]
pub struct SendOptions {
    /// Extra request headers (`Mcp-Param-*` mirroring) for HTTP.
    pub headers: Vec<(String, String)>,
    /// `requestSignal`: aborts this request's own HTTP exchange and stream.
    pub request_signal: Option<super::signal::AbortSignal>,
    /// `onRequestStreamEnd`: the request's stream ended without a reply.
    pub on_request_stream_end: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
}

pub trait Transport: Send + Sync {
    fn kind(&self) -> TransportKind;
    /// Start the channel; events go to `events` from here on.
    fn start(&self, events: Events) -> BoxFuture<'static, Result<(), ErrorValue>>;
    /// Send one message.
    fn send(&self, message: Value, options: SendOptions) -> BoxFuture<'static, Result<(), ErrorValue>>;
    /// Close the channel; repeated calls share the first closure.
    fn close(&self) -> BoxFuture<'static, Result<(), ErrorValue>>;
    /// The Streamable HTTP session id, once issued.
    fn session_id(&self) -> Option<String> {
        None
    }
    /// Record the negotiated protocol version (HTTP header).
    fn set_protocol_version(&self, _version: &str) {}
    /// A disposable sibling of this transport for the negotiation probe
    /// (the SDK's stdio sibling flow); `None` probes in place.
    fn probe_sibling(&self) -> Option<std::sync::Arc<dyn Transport>> {
        None
    }
    /// Reap a probe sibling (`_dispose`): signal-first teardown.
    fn dispose(&self) -> BoxFuture<'static, ()> {
        let closing = self.close();
        Box::pin(async move {
            let _ = closing.await;
        })
    }
    /// Fires once `close()` was first called (the SDK wraps the session
    /// transport's `close` while a sibling probes).
    fn close_requested(&self) -> super::signal::AbortSignal {
        super::signal::AbortSignal::new()
    }
    /// Whether the transport has a per-request stream (`hasPerRequestStream`).
    fn per_request_stream(&self) -> bool {
        false
    }
}

/// Inbound message classes (`isJSONRPCRequest`, …).
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum MessageClass {
    Request,
    Notification,
    Result,
    Error,
}

fn is_request_id(value: &Value) -> bool {
    match value {
        Value::String(_) => true,
        Value::Number(number) => number.is_i64() || number.is_u64() || number.as_f64().is_some_and(|f| f.fract() == 0.0),
        _ => false,
    }
}

fn only_keys(object: &Map<String, Value>, keys: &[&str]) -> bool {
    object.keys().all(|key| keys.contains(&key.as_str()))
}

fn params_ok(object: &Map<String, Value>) -> bool {
    match object.get("params") {
        None => true,
        Some(Value::Object(params)) => match params.get("_meta") {
            None | Some(Value::Object(_)) => true,
            _ => false,
        },
        _ => false,
    }
}

/// `JSONRPCMessageSchema.parse`: the strict JSON-RPC 2.0 shapes.
pub fn classify(message: &Value) -> Option<MessageClass> {
    let object = message.as_object()?;
    if object.get("jsonrpc") != Some(&Value::String("2.0".into())) {
        return None;
    }
    let method = object.get("method").map(Value::is_string);
    if method == Some(true) {
        if let Some(id) = object.get("id") {
            if is_request_id(id) && only_keys(object, &["jsonrpc", "id", "method", "params"]) && params_ok(object) {
                return Some(MessageClass::Request);
            }
            return None;
        }
        if only_keys(object, &["jsonrpc", "method", "params"]) && params_ok(object) {
            return Some(MessageClass::Notification);
        }
        return None;
    }
    if let Some(result) = object.get("result") {
        let id_ok = object.get("id").is_some_and(is_request_id);
        let meta_ok = match result.get("_meta") {
            None => true,
            Some(meta) => meta.is_object(),
        };
        if id_ok && result.is_object() && meta_ok && only_keys(object, &["jsonrpc", "id", "result"]) {
            return Some(MessageClass::Result);
        }
        return None;
    }
    if let Some(error) = object.get("error") {
        let id_ok = object.get("id").is_none_or(is_request_id);
        let error_ok = error.as_object().is_some_and(|error| {
            error.get("code").and_then(Value::as_f64).is_some_and(|code| code.fract() == 0.0)
                && error.get("message").is_some_and(Value::is_string)
        });
        if id_ok && error_ok && only_keys(object, &["jsonrpc", "id", "error"]) {
            return Some(MessageClass::Error);
        }
    }
    None
}

/// `ReadBuffer` of the stdio transports: newline-framed messages, a
/// trailing `\r` stripped, unparsable lines skipped, schema failures
/// reported, and a 10 MiB cap.
pub struct ReadBuffer {
    buffer: Vec<u8>,
    max: usize,
}

pub const STDIO_DEFAULT_MAX_BUFFER_SIZE: usize = 10 * 1024 * 1024;

impl Default for ReadBuffer {
    fn default() -> Self {
        Self {
            buffer: Vec::new(),
            max: STDIO_DEFAULT_MAX_BUFFER_SIZE,
        }
    }
}

impl ReadBuffer {
    pub fn append(&mut self, chunk: &[u8]) -> Result<(), ErrorValue> {
        if self.buffer.len() + chunk.len() > self.max {
            self.buffer.clear();
            return Err(ErrorValue::plain(format!(
                "ReadBuffer exceeded maximum size of {} bytes",
                self.max
            )));
        }
        self.buffer.extend_from_slice(chunk);
        Ok(())
    }

    /// The next message: `Ok(None)` when no complete line is buffered,
    /// `Err` for a line that is JSON but not a JSON-RPC message.
    pub fn read_message(&mut self) -> Result<Option<Value>, ErrorValue> {
        loop {
            let Some(index) = self.buffer.iter().position(|byte| *byte == b'\n') else {
                return Ok(None);
            };
            let line: Vec<u8> = self.buffer.drain(..=index).collect();
            let text = String::from_utf8_lossy(&line[..line.len() - 1]).into_owned();
            let text = text.strip_suffix('\r').unwrap_or(&text);
            let Ok(value) = serde_json::from_str::<Value>(text) else {
                continue;
            };
            if classify(&value).is_none() {
                return Err(invalid_message_error());
            }
            return Ok(Some(value));
        }
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
    }
}

/// `JSON.stringify(message) + "\n"`.
pub fn serialize(message: &Value) -> String {
    let mut line = super::js_json::stringify(message);
    line.push('\n');
    line
}
