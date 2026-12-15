//! birpc 4.2.0 over newline-delimited JSON on the bounded private control
//! channel (`rpc.ts` `createProcessRpc`), host end.
//!
//! Messages: a request `{m, a, t:'q', i?}` (no `i` for an event), a response
//! `{t:'s', i, r?}` or `{t:'s', i, e:{message}}`. Each incoming line must be a
//! JSON object no longer than `maxMessageBytes`; queued outgoing bytes are
//! bounded by the same limit. The first I/O error, peer closure or malformed
//! message closes the endpoint and is reported once with its kind.
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{mpsc, oneshot};

/// `'io' | 'closed' | 'protocol'`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureKind {
    Io,
    Closed,
    Protocol,
}

/// One message from the child.
#[derive(Debug)]
pub enum Incoming {
    /// A call (`id` set) or an event (`id` absent) of a host method.
    Call { id: Option<Value>, method: String, args: Vec<Value> },
    /// The endpoint closed; reported once.
    Failed { kind: FailureKind, message: String },
}

type Pending = HashMap<String, oneshot::Sender<Result<Value, String>>>;

struct Shared {
    closed: AtomicBool,
    queued: AtomicUsize,
    max: usize,
    next: AtomicU64,
    pending: Mutex<Pending>,
    outgoing: mpsc::UnboundedSender<Option<String>>,
    incoming: mpsc::UnboundedSender<Incoming>,
}

/// The host end: calls into the child and replies to its calls.
#[derive(Clone)]
pub struct Rpc {
    shared: Arc<Shared>,
}

impl Shared {
    fn fail(&self, kind: FailureKind, message: String) {
        if self.closed.swap(true, Ordering::SeqCst) {
            return;
        }
        self.reject_pending();
        let _ = self.outgoing.send(None);
        let _ = self.incoming.send(Incoming::Failed { kind, message });
    }

    fn reject_pending(&self) {
        let pending = std::mem::take(&mut *self.pending.lock().unwrap());
        for (_, waiter) in pending {
            let _ = waiter.send(Err("[birpc] rpc is closed, cannot call \"run\"".into()));
        }
    }

    fn post(&self, line: String) {
        if self.closed.load(Ordering::SeqCst) {
            return;
        }
        let bytes = line.len();
        // Reserve the bytes atomically, then check the reservation.
        if self.queued.fetch_add(bytes, Ordering::SeqCst) + bytes > self.max {
            self.queued.fetch_sub(bytes, Ordering::SeqCst);
            self.fail(FailureKind::Protocol, format!("control output exceeds {} queued bytes", self.max));
            return;
        }
        let _ = self.outgoing.send(Some(line));
    }
}

impl Rpc {
    /// Connect over `stream`; incoming calls and the closure arrive on the receiver.
    pub fn start(stream: super::process::ControlStream, max: usize) -> (Rpc, mpsc::UnboundedReceiver<Incoming>) {
        let (outgoing, mut lines) = mpsc::unbounded_channel::<Option<String>>();
        let (incoming, receiver) = mpsc::unbounded_channel();
        let shared = Arc::new(Shared {
            closed: AtomicBool::new(false),
            queued: AtomicUsize::new(0),
            max,
            next: AtomicU64::new(0),
            pending: Mutex::default(),
            outgoing,
            incoming,
        });
        let (mut read, mut write) = stream.into_split();
        let writer = Arc::downgrade(&shared);
        tokio::spawn(async move {
            while let Some(Some(line)) = lines.recv().await {
                let result = write.write_all(line.as_bytes()).await;
                let Some(shared) = writer.upgrade() else { break };
                shared.queued.fetch_sub(line.len(), Ordering::SeqCst);
                if let Err(error) = result {
                    shared.fail(FailureKind::Io, error.to_string());
                    break;
                }
            }
            // `$close()` destroys the endpoint.
            let _ = write.shutdown().await;
        });
        let reader = Arc::downgrade(&shared);
        tokio::spawn(async move {
            let mut buffer: Vec<u8> = Vec::new();
            let mut chunk = vec![0u8; 64 * 1024];
            loop {
                let read_result = read.read(&mut chunk).await;
                let Some(shared) = reader.upgrade() else { break };
                if shared.closed.load(Ordering::SeqCst) {
                    break;
                }
                let n = match read_result {
                    Ok(0) => {
                        if buffer.is_empty() {
                            shared.fail(FailureKind::Closed, "control channel ended before the program settled".into());
                        } else {
                            shared.fail(FailureKind::Protocol, "incomplete RPC message".into());
                        }
                        break;
                    }
                    Ok(n) => n,
                    Err(error) => {
                        shared.fail(FailureKind::Io, error.to_string());
                        break;
                    }
                };
                let mut start = 0;
                let data = &chunk[..n];
                let mut failed = false;
                while start <= data.len() {
                    let end = data[start..].iter().position(|b| *b == b'\n').map(|p| start + p);
                    let part = &data[start..end.unwrap_or(data.len())];
                    if buffer.is_empty() && !part.is_empty() && part[0] != b'{' {
                        shared.fail(FailureKind::Protocol, "control message is not a JSON object; the Node bootstrap may be from another release".into());
                        failed = true;
                        break;
                    }
                    if buffer.len() + part.len() > shared.max {
                        shared.fail(FailureKind::Protocol, format!("RPC message exceeds {} bytes", shared.max));
                        failed = true;
                        break;
                    }
                    buffer.extend_from_slice(part);
                    let Some(end) = end else { break };
                    let line = std::mem::take(&mut buffer);
                    start = end + 1;
                    if let Err(message) = Rpc::receive(&shared, &line) {
                        shared.fail(FailureKind::Protocol, message);
                        failed = true;
                        break;
                    }
                    if shared.closed.load(Ordering::SeqCst) {
                        failed = true;
                        break;
                    }
                }
                if failed {
                    break;
                }
            }
        });
        (Rpc { shared }, receiver)
    }

    fn receive(shared: &Shared, line: &[u8]) -> Result<(), String> {
        let message = parse_line(line)?;
        if message["t"] == "q" {
            let method = message["m"].as_str().unwrap_or_default().to_owned();
            let args = message["a"].as_array().cloned().unwrap_or_default();
            let id = message.get("i").filter(|id| !id.is_null() && *id != "").cloned();
            let _ = shared.incoming.send(Incoming::Call { id, method, args });
            return Ok(());
        }
        let key = id_key(&message["i"]);
        let waiter = shared.pending.lock().unwrap().remove(&key);
        if let Some(waiter) = waiter {
            let reply = match message.get("e").filter(|e| !e.is_null() && **e != Value::Bool(false)) {
                Some(error) => Err(match error.get("message") {
                    Some(Value::String(text)) => text.clone(),
                    Some(other) => js_string(other),
                    None => "undefined".into(),
                }),
                None => Ok(message.get("r").cloned().unwrap_or(Value::Null)),
            };
            let _ = waiter.send(reply);
        }
        Ok(())
    }

    /// Call a child method and await its reply.
    pub async fn call(&self, method: &str, args: Vec<Value>) -> Result<Value, String> {
        if self.closed() {
            return Err(format!("[birpc] rpc is closed, cannot call \"{method}\""));
        }
        let id = format!("h{}", self.shared.next.fetch_add(1, Ordering::SeqCst));
        let (sender, receiver) = oneshot::channel();
        self.shared.pending.lock().unwrap().insert(id.clone(), sender);
        // A closure racing the registration has already rejected the pending
        // map; withdraw the waiter instead of waiting forever.
        if self.closed() {
            self.shared.pending.lock().unwrap().remove(&id);
            return Err(format!("[birpc] rpc is closed, cannot call \"{method}\""));
        }
        self.shared.post(format!("{}\n", json!({"m": method, "a": args, "t": "q", "i": id})));
        receiver.await.unwrap_or_else(|_| Err(format!("[birpc] rpc is closed, cannot call \"{method}\"")))
    }

    /// Send a child method as an event (no reply).
    pub fn event(&self, method: &str, args: Vec<Value>) {
        self.shared.post(format!("{}\n", json!({"m": method, "a": args, "t": "q"})));
    }

    /// Answer one child call (ignored once closed).
    pub fn reply(&self, id: &Value, result: Result<Value, String>) {
        let message = match result {
            Ok(Value::Null) => json!({"t": "s", "i": id}),
            Ok(value) => json!({"t": "s", "i": id, "r": value}),
            Err(error) => json!({"t": "s", "i": id, "e": {"message": error}}),
        };
        self.shared.post(format!("{message}\n"));
    }

    /// `$close()`: destroy the endpoint and reject outstanding calls, without reporting.
    pub fn close(&self) {
        if self.shared.closed.swap(true, Ordering::SeqCst) {
            return;
        }
        self.shared.reject_pending();
        let _ = self.shared.outgoing.send(None);
    }

    /// Close the endpoint and report `kind` (a refused call closes it before birpc can answer).
    pub fn fail(&self, kind: FailureKind, message: String) {
        self.shared.fail(kind, message);
    }

    pub fn closed(&self) -> bool {
        self.shared.closed.load(Ordering::SeqCst)
    }
}

fn id_key(id: &Value) -> String {
    match id {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// `String(value)` for an error message that is not a string.
fn js_string(value: &Value) -> String {
    match value {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => crate::scalar_ops::number_text(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(_) => "[object Array]".into(),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// `JSON.parse(line)` of one message object. Lone UTF-16 surrogates, which
/// Rust strings cannot hold, become U+FFFD (known difference).
fn parse_line(line: &[u8]) -> Result<Value, String> {
    let text = std::str::from_utf8(line).map_err(|e| e.to_string())?;
    match serde_json::from_str::<Value>(text) {
        Ok(value) if value.is_object() => Ok(value),
        Ok(_) => Err("control message is not a JSON object".into()),
        Err(error) => {
            let replaced = replace_lone_surrogates(text);
            if replaced != text {
                if let Ok(value) = serde_json::from_str::<Value>(&replaced) {
                    if value.is_object() {
                        return Ok(value);
                    }
                }
            }
            Err(format!("{error}"))
        }
    }
}

fn replace_lone_surrogates(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let unit = |at: usize| -> Option<u16> {
        if at + 6 <= bytes.len() && bytes[at] == b'\\' && bytes[at + 1] == b'u' {
            u16::from_str_radix(std::str::from_utf8(&bytes[at + 2..at + 6]).ok()?, 16).ok()
        } else {
            None
        }
    };
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            if let Some(u) = unit(i) {
                if (0xd800..0xdc00).contains(&u) {
                    if unit(i + 6).is_some_and(|low| (0xdc00..0xe000).contains(&low)) {
                        out.push_str(&text[i..i + 12]);
                        i += 12;
                        continue;
                    }
                    out.push_str("\\ufffd");
                    i += 6;
                    continue;
                }
                if (0xdc00..0xe000).contains(&u) {
                    out.push_str("\\ufffd");
                    i += 6;
                    continue;
                }
            }
            // Copy the escape pair verbatim so an escaped backslash is not re-read.
            let next = text[i + 1..].chars().next().map_or(0, char::len_utf8);
            out.push_str(&text[i..i + 1 + next]);
            i += 1 + next;
            continue;
        }
        let c = text[i..].chars().next().expect("char");
        out.push(c);
        i += c.len_utf8();
    }
    out
}
