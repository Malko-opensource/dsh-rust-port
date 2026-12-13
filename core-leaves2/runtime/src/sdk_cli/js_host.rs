//! Local JavaScript plugins named by `file:` URL or path in a patch.
//!
//! The original loader imports such modules into its own Cordis context. The
//! Rust runtime keeps every service native: each module runs in one shared
//! Node.js child (`resources/sdk-cli-js-host.mjs`) as a [`JsPlugin`] mounted
//! by the same loader as native plugins. Its `inject` list becomes the
//! fiber's injections; its event handlers become native listeners; each
//! `ctx.<service>.<method>(...)` call reaches that service's
//! `ServiceBridge` in the plugin's own context. Frames are tagged with the
//! plugin and the invocation they belong to; the plugin's own stdout and
//! console output go to stderr. The executable is `$DSH_NODE` or `node`.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::AgentTurnStopping;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::Context;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::{mpsc, oneshot, watch};

const HOST: &str = include_str!("../../resources/sdk-cli-js-host.mjs");
/// Longest control frame accepted from the child.
const MAX_FRAME: u64 = 64 << 20;

type Reply = Result<Value, String>;

enum Waiter {
    Blocking(std::sync::mpsc::Sender<Reply>),
    Async(oneshot::Sender<Reply>),
}

impl Waiter {
    fn settle(self, reply: Reply) {
        match self {
            Waiter::Blocking(sender) => drop(sender.send(reply)),
            Waiter::Async(sender) => drop(sender.send(reply)),
        }
    }
}

pub(crate) struct JsHost {
    stdin: Mutex<ChildStdin>,
    child: Mutex<Child>,
    pending: Mutex<HashMap<u64, Waiter>>,
    next: AtomicU64,
    plugins: Mutex<HashMap<u64, Context>>,
    invocations: Mutex<HashMap<u64, AgentRef>>,
}

/// Whether a plugin row names a local module instead of a package.
pub(crate) fn is_local(name: &str) -> bool {
    name.starts_with("file:")
        || name.starts_with("./")
        || name.starts_with("../")
        || name.starts_with('/')
}

fn module_path(name: &str) -> String {
    match name.strip_prefix("file://") {
        Some(path) => percent_decode(path),
        None => name.to_owned(),
    }
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(value) = u8::from_str_radix(&text[i + 1..i + 3], 16) {
                out.push(value);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn reply_of(message: &Value) -> Reply {
    match message["error"].as_str() {
        Some(error) => Err(error.to_owned()),
        None => Ok(message["result"].clone()),
    }
}

impl JsHost {
    /// Start the Node.js child; must run inside the Tokio runtime.
    pub fn start() -> Result<Arc<Self>, String> {
        let node = std::env::var("DSH_NODE").unwrap_or_else(|_| "node".into());
        let mut child = Command::new(&node)
            .args(["--input-type=module", "-e", HOST])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("local plugins need Node.js ({node}): {e}"))?;
        let stdin = child.stdin.take().ok_or("js host stdin")?;
        let stdout = child.stdout.take().ok_or("js host stdout")?;
        let host = Arc::new(Self {
            stdin: Mutex::new(stdin),
            child: Mutex::new(child),
            pending: Mutex::default(),
            next: AtomicU64::new(0),
            plugins: Mutex::default(),
            invocations: Mutex::default(),
        });
        let (calls, mut receive) = mpsc::unbounded_channel::<Value>();
        let reader = Arc::downgrade(&host);
        std::thread::spawn(move || {
            let mut stdout = BufReader::new(stdout);
            let mut line = Vec::new();
            loop {
                line.clear();
                match (&mut stdout).take(MAX_FRAME).read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) if !line.ends_with(b"\n") => {
                        eprintln!("dsh: local plugin host sent an oversized or truncated frame");
                        break;
                    }
                    Ok(_) => {}
                }
                let Some(host) = reader.upgrade() else { break };
                let Ok(message) = serde_json::from_slice::<Value>(&line) else {
                    continue;
                };
                match message["type"].as_str() {
                    Some("done") => {
                        let id = message["id"].as_u64().unwrap_or_default();
                        let waiter = host.pending.lock().unwrap().remove(&id);
                        if let Some(waiter) = waiter {
                            waiter.settle(reply_of(&message));
                        }
                    }
                    Some("call") if message["invocation"].is_null() => {
                        let _ = host.send(&json!({
                            "type": "reply",
                            "id": message["id"],
                            "error": "services are unavailable while a plugin loads",
                        }));
                    }
                    Some("call") => drop(calls.send(message)),
                    _ => {}
                }
            }
            if let Some(host) = reader.upgrade() {
                let waiters: Vec<Waiter> = host
                    .pending
                    .lock()
                    .unwrap()
                    .drain()
                    .map(|(_, w)| w)
                    .collect();
                for waiter in waiters {
                    waiter.settle(Err("local plugin host exited".to_owned()));
                }
            }
        });
        let dispatcher = Arc::downgrade(&host);
        tokio::spawn(async move {
            while let Some(frame) = receive.recv().await {
                let Some(host) = dispatcher.upgrade() else {
                    break;
                };
                tokio::spawn(async move { host.serve_call(frame).await });
            }
        });
        Ok(host)
    }

    fn send(&self, frame: &Value) -> Result<(), String> {
        let mut line = frame.to_string();
        line.push('\n');
        let mut stdin = self.stdin.lock().unwrap();
        stdin
            .write_all(line.as_bytes())
            .and_then(|()| stdin.flush())
            .map_err(|e| e.to_string())
    }

    /// One request answered while the caller blocks (import and apply).
    fn request_blocking(&self, mut frame: Value) -> Reply {
        let id = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        frame["id"] = id.into();
        let (sender, receiver) = std::sync::mpsc::channel();
        self.pending
            .lock()
            .unwrap()
            .insert(id, Waiter::Blocking(sender));
        self.send(&frame)?;
        receiver
            .recv()
            .map_err(|_| "local plugin host exited".to_owned())?
    }

    async fn request(&self, id: u64, frame: Value) -> Reply {
        let receiver = self.start_request(id, frame)?;
        receiver
            .await
            .map_err(|_| "local plugin host exited".to_owned())?
    }

    /// Register the waiter and write the frame now, so later frames about
    /// the same request (an abort) follow it on the wire.
    fn start_request(&self, id: u64, frame: Value) -> Result<oneshot::Receiver<Reply>, String> {
        let (sender, receiver) = oneshot::channel();
        self.pending
            .lock()
            .unwrap()
            .insert(id, Waiter::Async(sender));
        if let Err(error) = self.send(&frame) {
            self.pending.lock().unwrap().remove(&id);
            return Err(error);
        }
        Ok(receiver)
    }

    async fn serve_call(&self, frame: Value) {
        let plugin = frame["plugin"].as_u64().unwrap_or_default();
        let invocation = frame["invocation"].as_u64().unwrap_or_default();
        let service = frame["service"].as_str().unwrap_or_default().to_owned();
        let method = frame["method"].as_str().unwrap_or_default().to_owned();
        let args = frame["args"].as_array().cloned().unwrap_or_default();
        let ctx = self.plugins.lock().unwrap().get(&plugin).cloned();
        let target = ctx.and_then(|ctx| ctx.bridge(&service).map(|bridge| (ctx, bridge)));
        let result = match target {
            Some((ctx, bridge)) => bridge.call(ctx, method.clone(), args).await,
            None => Err(format!(
                "service {service}.{method} is not available in the Rust runtime"
            )),
        };
        let agent = self.invocations.lock().unwrap().get(&invocation).cloned();
        let mut reply = match result {
            Ok(result) => json!({"type": "reply", "id": frame["id"], "result": result}),
            Err(error) => json!({"type": "reply", "id": frame["id"], "error": error}),
        };
        if let Some(messages) = agent.and_then(|agent| agent.messages().ok()) {
            reply["messages"] = Value::Array(messages);
        }
        if let Err(error) = self.send(&reply) {
            eprintln!("dsh: local plugin host: {error}");
        }
    }

    async fn hook(
        &self,
        plugin: u64,
        event: &str,
        agent: AgentRef,
        payload: Value,
        signal: Option<watch::Receiver<bool>>,
    ) -> Result<(), String> {
        let id = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        self.invocations.lock().unwrap().insert(id, agent.clone());
        let snapshot = json!({
            "id": agent.id(),
            "header": agent.header(),
            "messages": agent.messages().unwrap_or_default(),
        });
        let frame = json!({"type": "hook", "id": id, "plugin": plugin, "event": event, "agent": snapshot, "payload": payload});
        // The handler's `signal` aborts when the Rust signal fires; the
        // dispatched handler is still awaited to its end. The hook frame is
        // written before any abort frame, so an already-fired signal still
        // reaches the handler.
        let started = self.start_request(id, frame);
        let request = async move {
            started?
                .await
                .map_err(|_| "local plugin host exited".to_owned())?
        };
        tokio::pin!(request);
        let result = match signal {
            Some(mut signal) => {
                tokio::select! {
                    biased;
                    result = &mut request => result,
                    _ = async { signal.wait_for(|fired| *fired).await.is_ok() } => {
                        let reason = agent.cancel_cause();
                        let _ = self.send(&json!({"type": "abort", "id": id, "reason": reason}));
                        request.await
                    }
                }
            }
            None => request.await,
        };
        self.invocations.lock().unwrap().remove(&id);
        result.map(drop)
    }

    /// Import a module and describe it as a plugin.
    pub fn import(self: &Arc<Self>, name: &str) -> Result<Arc<dyn Plugin>, String> {
        let index = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        let described = self.request_blocking(
            json!({"type": "import", "plugin": index, "path": module_path(name)}),
        )?;
        let inject = described["inject"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        Ok(Arc::new(JsPlugin {
            host: self.clone(),
            index,
            name: name.to_owned(),
            inject: Inject {
                required: inject,
                optional: Vec::new(),
            },
        }))
    }
}

impl Drop for JsHost {
    fn drop(&mut self) {
        let mut child = self.child.lock().unwrap();
        let _ = child.kill();
        let _ = child.wait();
    }
}

pub(crate) struct JsPlugin {
    host: Arc<JsHost>,
    index: u64,
    name: String,
    inject: Inject,
}

impl Plugin for JsPlugin {
    fn name(&self) -> &str {
        &self.name
    }
    fn inject(&self) -> Inject {
        self.inject.clone()
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        self.host
            .plugins
            .lock()
            .unwrap()
            .insert(self.index, ctx.clone());
        let host = Arc::downgrade(&self.host);
        let index = self.index;
        ctx.effect_async(move || {
            Box::pin(async move {
                let Some(host) = host.upgrade() else { return };
                host.plugins.lock().unwrap().remove(&index);
                // The JavaScript side runs this activation's effects; the
                // unload settles when it acknowledges them.
                let id = host.next.fetch_add(1, Ordering::Relaxed) + 1;
                let frame = json!({"type": "unload", "plugin": index, "id": id});
                if let Err(error) = host.request(id, frame).await {
                    eprintln!("dsh: local plugin host: unload: {error}");
                }
            })
        })?;
        let applied = self
            .host
            .request_blocking(json!({"type": "apply", "plugin": self.index, "config": config}))?;
        for event in applied["events"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            match event {
                "agent/turn-stopping" => {
                    let host = self.host.clone();
                    ctx.on::<AgentTurnStopping>(Arc::new(
                        move |agent: AgentRef, turn: u64, signal| {
                            let host = host.clone();
                            Box::pin(async move {
                                host.hook(
                                    index,
                                    "agent/turn-stopping",
                                    agent,
                                    json!({"turn": turn}),
                                    Some(signal),
                                )
                                .await
                            })
                        },
                    ))?;
                }
                // Refuse the plugin instead of applying it without the listener:
                // a dropped listener changes behaviour silently (a known
                // difference must fail loudly).
                other => {
                    return Err(format!(
                        "listener for \"{other}\" is not bridged to JavaScript plugins yet"
                    ))
                }
            }
        }
        Ok(())
    }
}
