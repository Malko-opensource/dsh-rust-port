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
//!
//! Bridged events: `agent/created`, `agent/turn-stopping`, `llm/stream` and
//! `tools/result`. A plugin that listens to any other event is refused when
//! it applies. Besides the service bridges, these host surfaces are served
//! here:
//! - `agent.ctx.plugin(def)` mounts `def` as a [`JsPlugin`] in the hook
//!   agent's scope (its registrations are that agent's);
//! - `commands.find(agent, name)` answers synchronously from the agent's
//!   command view sent with each hook and refreshed with each reply; a found
//!   definition registered again (`{ ...found, name }`) reuses its handler;
//! - `commands.register(def)` during apply registers into the native
//!   registry under the plugin's fiber; a JavaScript handler runs in Node.
//! - `tools.register(def)` during apply registers a [`JsTool`] (its
//!   `output.schema` is the handler's output schema); the body, the
//!   original pipeline's value snapshot/validation and `output.render` run
//!   in Node. A plugin that cannot resolve `@deepseek-ai/dsh-tools` gets the
//!   original's helpers bundled as `resources/sdk-cli-dsh-tools.js`.
//! - `tools/result` listeners run synchronously while the pipeline waits;
//!   `exec.agent.cancel(..)` they call is applied when they return (it is
//!   refused anywhere else).
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentCreated, AgentTurnStopping};
use crate::plugin_host::registries::commands::{
    CommandDefinition, CommandHandler, CommandInvocation, CommandResult, Commands,
};
use crate::plugin_host::registries::llm::{
    BoxStream, ChunkStream, GenerateOptions, LlmStream, StreamNext,
};
use crate::plugin_host::registries::tools::{
    ToolDefinition, ToolErrorInfo, ToolExecution, ToolHandler, ToolInvocation, ToolOutcome,
    ToolScope, Tools, ToolsResult,
};
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, Effect, FiberState};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};
use crate::agent_inbox_driver::CancelCause;
use tokio::sync::{mpsc, oneshot, watch};

const HOST: &str = include_str!("../../resources/sdk-cli-js-host.mjs");
/// The original's tool-definition helpers (`@deepseek-ai/dsh-tools`
/// src/schema.ts, bundled with its tsdown; see the patch notes).
const DSH_TOOLS: &str = include_str!("../../resources/sdk-cli-dsh-tools.js");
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

/// An applied plugin: its context, and whether it injects `commands` (its
/// hooks then carry the agent's command view).
struct Mounted {
    ctx: Context,
    commands: bool,
}

/// A hook or command invocation running in Node.
#[derive(Clone)]
struct Invoked {
    plugin: u64,
    agent: AgentRef,
}

pub(crate) struct JsHost {
    stdin: Mutex<ChildStdin>,
    child: Mutex<Child>,
    pending: Mutex<HashMap<u64, Waiter>>,
    next: AtomicU64,
    plugins: Mutex<HashMap<u64, Mounted>>,
    invocations: Mutex<HashMap<u64, Invoked>>,
    /// Handlers of definitions `commands.find` showed, by token.
    natives: Mutex<HashMap<String, Weak<CommandHandler>>>,
    /// Commands and tools registered, by plugin and key.
    registrations: Mutex<HashMap<(u64, u64), Effect>>,
    /// Open `llm/stream` bridges: downstream pulls by call id.
    streams: Mutex<HashMap<u64, mpsc::UnboundedSender<u64>>>,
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

/// The hosts whose plugins replaced `Date.now`, while they keep it replaced
/// (one per process in the product; tests run several hosts).
static DATE_NOW: Mutex<Vec<Weak<JsHost>>> = Mutex::new(Vec::new());

/// Record whether `host`'s `Date.now` is replaced; each host changes only
/// its own entry.
fn set_clock(host: &Arc<JsHost>, replaced: bool) {
    let mut hosts = DATE_NOW.lock().unwrap();
    hosts.retain(|entry| entry.strong_count() > 0 && !std::ptr::eq(entry.as_ptr(), Arc::as_ptr(host)));
    if replaced {
        hosts.push(Arc::downgrade(host));
    }
}

/// `Date.now()` of the process as the original's packages see it: a local
/// plugin's replacement while one is installed (the snapshot clock pins),
/// else `None` (read the system clock). A replacement that throws or
/// returns a non-number is reported on stderr and the system clock is read
/// (callers of the Rust clock cannot fail). Must not run on the host's
/// stdout reader thread.
pub(crate) fn date_now() -> Option<f64> {
    // The lock is released before the round trip: the reader thread takes
    // it for `clock` frames while this thread waits for Node.
    let host = {
        let hosts = DATE_NOW.lock().unwrap();
        hosts.iter().find_map(Weak::upgrade)
    }?;
    host.date_now()
}

impl JsHost {
    /// This host's `Date.now()`; `None` when it fails or is not a number.
    fn date_now(&self) -> Option<f64> {
        match self.request_blocking(json!({"type": "now"})) {
            Ok(Value::Number(now)) => now.as_f64(),
            Ok(other) => {
                eprintln!("dsh: local plugin host: the replaced Date.now() returned {other}, not a number; using the system clock");
                None
            }
            Err(error) => {
                eprintln!("dsh: local plugin host: the replaced Date.now() failed: {error}; using the system clock");
                None
            }
        }
    }
}

/// The helpers bundle in the execution world, written once per content.
fn dsh_tools_path() -> Result<std::path::PathBuf, String> {
    static PATH: std::sync::OnceLock<Result<std::path::PathBuf, String>> = std::sync::OnceLock::new();
    PATH.get_or_init(|| {
        use sha2::Digest;
        let digest = sha2::Sha256::digest(DSH_TOOLS.as_bytes());
        let tag: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
        let dir = std::env::temp_dir().join(format!("dsh-sdk-cli-js-host-{tag}"));
        let file = dir.join("dsh-tools.js");
        if std::fs::read(&file).is_ok_and(|bytes| bytes == DSH_TOOLS.as_bytes()) {
            return Ok(file);
        }
        let fail = |e: std::io::Error| format!("{}: {e}", file.display());
        std::fs::create_dir_all(&dir).map_err(fail)?;
        let staging = tempfile::NamedTempFile::new_in(&dir).map_err(fail)?;
        std::fs::write(staging.path(), DSH_TOOLS).map_err(fail)?;
        staging.persist(&file).map_err(|e| fail(e.error))?;
        Ok(file)
    })
    .clone()
}

/// `AgentCancelCause` as JavaScript passes it.
fn cancel_cause(value: &Value) -> Result<CancelCause, String> {
    match value["kind"].as_str() {
        Some("user") => Ok(CancelCause::User),
        Some("parent") => Ok(CancelCause::Parent),
        Some("disposed") => Ok(CancelCause::Disposed),
        Some("hook") => match value["reason"].as_str() {
            Some(reason) => Ok(CancelCause::Hook {
                reason: reason.to_owned(),
            }),
            None => Err("agent.cancel(): a hook cause needs a string reason".to_owned()),
        },
        _ => Err(format!("agent.cancel(): unknown cause {value}")),
    }
}

/// The execution a JavaScript listener or tool body sees.
fn exec_snapshot(exec: &ToolExecution) -> Value {
    let mut value = json!({
        "callId": exec.call_id,
        "rootCallId": exec.root_call_id,
        "name": exec.name,
        "arguments": exec.arguments,
        "aborted": *exec.signal.borrow(),
    });
    if let Some(parent) = &exec.parent {
        value["parent"] = parent.clone().into();
    }
    value
}

fn agent_snapshot(agent: &AgentRef) -> Value {
    json!({
        "id": agent.id(),
        "header": agent.header(),
        "messages": agent.messages().unwrap_or_default(),
    })
}

fn reply_of(message: &Value) -> Reply {
    match message["error"].as_str() {
        Some(error) => Err(error.to_owned()),
        None => Ok(message["result"].clone()),
    }
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

/// `normalizeResult` of packages/interaction/commands: a handler's value
/// as a [`CommandResult`].
fn command_result(command: &str, value: &Value) -> Result<CommandResult, String> {
    if !value.is_object() || value.get("kind").is_none() {
        return Err(format!(
            "command \"{command}\" handler must return a CommandResult"
        ));
    }
    match value["kind"].as_str() {
        Some("success") => {
            let text = match value.get("text") {
                None | Some(Value::Null) => None,
                Some(Value::String(text)) => Some(text.clone()),
                Some(_) => {
                    return Err(format!(
                        "command \"{command}\" success text must be a string when supplied"
                    ))
                }
            };
            let source_event_seq = match value.get("sourceEventSeq") {
                None | Some(Value::Null) => None,
                Some(seq) => Some(seq.as_u64().filter(|seq| *seq < 1 << 53).ok_or_else(|| {
                    format!("command \"{command}\" success sourceEventSeq must be a non-negative safe integer when supplied")
                })?),
            };
            Ok(CommandResult::Success {
                text,
                source_event_seq,
            })
        }
        Some("error") => match value["text"].as_str() {
            Some(text) if !text.trim().is_empty() => Ok(CommandResult::Error {
                text: text.to_owned(),
            }),
            _ => Err(format!(
                "command \"{command}\" error text must be a non-empty string"
            )),
        },
        _ => Err(format!(
            "command \"{command}\" returned unknown result kind \"{}\"",
            match &value["kind"] {
                Value::String(kind) => kind.clone(),
                other => other.to_string(),
            }
        )),
    }
}

impl JsHost {
    /// Start the Node.js child; must run inside the Tokio runtime.
    pub fn start() -> Result<Arc<Self>, String> {
        let node = std::env::var("DSH_NODE").unwrap_or_else(|_| "node".into());
        let mut command = Command::new(&node);
        // Without the helpers a plugin's tools.register() fails loudly.
        match dsh_tools_path() {
            Ok(path) => drop(command.env("DSH_JS_HOST_DSH_TOOLS", path)),
            Err(error) => eprintln!("dsh: local plugin host: dsh-tools helpers: {error}"),
        }
        let mut child = command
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
            natives: Mutex::default(),
            registrations: Mutex::default(),
            streams: Mutex::default(),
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
                    Some("clock") => set_clock(&host, message["replaced"] == true),
                    Some("call") if message["invocation"].is_null() => {
                        let _ = host.send(&json!({
                            "type": "reply",
                            "id": message["id"],
                            "error": "services are unavailable while a plugin loads",
                        }));
                    }
                    // Host state: handled on the runtime thread.
                    Some("call" | "unregister") => drop(calls.send(message)),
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
                if frame["type"] == "unregister" {
                    host.unregister(&frame);
                    continue;
                }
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

    fn mint(&self) -> u64 {
        self.next.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// One request answered while the caller blocks (import and apply).
    fn request_blocking(&self, mut frame: Value) -> Reply {
        let id = self.mint();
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

    async fn serve_call(self: Arc<Self>, frame: Value) {
        let plugin = frame["plugin"].as_u64().unwrap_or_default();
        let invocation = frame["invocation"].as_u64().unwrap_or_default();
        let service = frame["service"].as_str().unwrap_or_default().to_owned();
        let method = frame["method"].as_str().unwrap_or_default().to_owned();
        let args = frame["args"].as_array().cloned().unwrap_or_default();
        let result = match service.as_str() {
            "$agent" => self.agent_context_call(invocation, &method, &args),
            // The stream's consumer answers a downstream pull.
            "$stream" => {
                let stream = args.first().and_then(Value::as_u64).unwrap_or_default();
                let sender = self.streams.lock().unwrap().get(&stream).cloned();
                match (sender, frame["id"].as_u64()) {
                    (Some(sender), Some(id)) if method == "next" && sender.send(id).is_ok() => {
                        return
                    }
                    _ => Err("llm/stream: the downstream has ended".to_owned()),
                }
            }
            _ => {
                let ctx = self
                    .plugins
                    .lock()
                    .unwrap()
                    .get(&plugin)
                    .map(|mounted| mounted.ctx.clone());
                let target = ctx.and_then(|ctx| ctx.bridge(&service).map(|bridge| (ctx, bridge)));
                match target {
                    Some((ctx, bridge)) => bridge.call(ctx, method.clone(), args).await,
                    None => Err(format!(
                        "service {service}.{method} is not available in the Rust runtime"
                    )),
                }
            }
        };
        let invoked = self.invocations.lock().unwrap().get(&invocation).cloned();
        let mut reply = match result {
            Ok(result) => json!({"type": "reply", "id": frame["id"], "result": result}),
            Err(error) => json!({"type": "reply", "id": frame["id"], "error": error}),
        };
        if let Some(invoked) = invoked {
            if let Ok(messages) = invoked.agent.messages() {
                reply["messages"] = Value::Array(messages);
            }
            if let Some(view) = self.command_view(invoked.plugin, &invoked.agent) {
                reply["commands"] = view;
            }
        }
        if let Err(error) = self.send(&reply) {
            eprintln!("dsh: local plugin host: {error}");
        }
    }

    /// `agent.ctx.<method>(...)` on the running hook's agent.
    fn agent_context_call(
        self: &Arc<Self>,
        invocation: u64,
        method: &str,
        args: &[Value],
    ) -> Result<Value, String> {
        if method != "plugin" {
            return Err(format!(
                "agent.ctx.{method}() is not bridged to JavaScript plugins yet"
            ));
        }
        let invoked = self
            .invocations
            .lock()
            .unwrap()
            .get(&invocation)
            .cloned()
            .ok_or("agent.ctx.plugin() is bridged only inside an agent hook")?;
        let agent = invoked.agent;
        if args.first().and_then(Value::as_str) != Some(agent.id().as_str()) {
            return Err(
                "agent.ctx.plugin() is bridged only for the agent of the running hook".into(),
            );
        }
        let described = args.get(1).cloned().unwrap_or(Value::Null);
        let token = args
            .get(2)
            .and_then(Value::as_u64)
            .ok_or("agent.ctx.plugin() needs a plugin definition")?;
        let name = described["name"]
            .as_str()
            .unwrap_or("anonymous")
            .to_owned();
        let plugin = Arc::new(JsPlugin {
            host: self.clone(),
            index: self.mint(),
            name: name.clone(),
            inject: Inject {
                required: strings(&described["inject"]),
                optional: Vec::new(),
            },
            define: Some(token),
        });
        // The plugin applies now (its apply runs in Node while this thread
        // waits, as at load), unless an injection is still missing.
        let fiber = agent
            .context()
            .plugin(plugin, json!({}), Default::default())?;
        match fiber.state() {
            FiberState::Failed => Err(fiber
                .error()
                .unwrap_or_else(|| format!("plugin {name} failed to apply"))),
            _ => Ok(Value::Null),
        }
    }

    /// Run a plugin's `tools/result` listeners for one settled call. They
    /// run synchronously, as the original's emit does: this thread waits
    /// for Node (its stdout reader settles the waiter), then applies their
    /// `agent.cancel` calls in order and reports their failures.
    fn emit_tools_result(&self, plugin: u64, exec: &ToolExecution, outcome: &ToolOutcome) {
        let ctx = self
            .plugins
            .lock()
            .unwrap()
            .get(&plugin)
            .map(|mounted| mounted.ctx.clone());
        let Some(ctx) = ctx else { return };
        let mut result = json!({"content": outcome.content, "isError": outcome.is_error});
        if let Some(value) = &outcome.value {
            result["value"] = value.clone();
        }
        if let Some(meta) = &outcome.meta {
            result["meta"] = meta.clone();
        }
        if let Some(error) = &outcome.error {
            result["error"] = json!({"message": error.message});
            if let Some(info) = &error.info {
                result["error"]["info"] = json!({"name": info.name, "code": info.code});
            }
        }
        let mut frame = json!({
            "type": "emit",
            "event": "tools/result",
            "plugin": plugin,
            "exec": exec_snapshot(exec),
            "result": result,
        });
        if let Some(agent) = &exec.agent {
            frame["agent"] = agent_snapshot(agent);
            if let Some(view) = self.command_view(plugin, agent) {
                frame["commands"] = view;
            }
        }
        let reply = match self.request_blocking(frame) {
            Ok(reply) => reply,
            Err(error) => {
                ctx.warn(format!("tools/result listener failed: {error}"));
                return;
            }
        };
        for effect in reply["effects"].as_array().into_iter().flatten() {
            let applied = match &exec.agent {
                Some(agent) if effect["agent"].as_str() == Some(agent.id().as_str()) => {
                    cancel_cause(&effect["cancel"])
                        .and_then(|cause| agent.cancel(cause, effect["keepInbox"] == true))
                }
                _ => Err("agent.cancel() is bridged only for the agent of the call".to_owned()),
            };
            if let Err(error) = applied {
                ctx.warn(format!("tools/result listener failed: {error}"));
            }
        }
        for error in reply["errors"].as_array().into_iter().flatten() {
            ctx.warn(format!(
                "tool \"{}\" ({}): tools/result observer failed: {}",
                exec.name,
                exec.call_id,
                error.as_str().unwrap_or_default()
            ));
        }
    }

    /// Register the tools a plugin's apply registered.
    fn register_tools(
        self: &Arc<Self>,
        ctx: &Context,
        plugin: u64,
        registered: &[Value],
    ) -> Result<(), String> {
        if registered.is_empty() {
            return Ok(());
        }
        let tools = ctx
            .get::<Tools>("tools")
            .ok_or("tools.register() needs the tools service")?;
        for entry in registered {
            let key = entry["key"].as_u64().unwrap_or_default();
            let name = entry["name"].as_str().unwrap_or_default().to_owned();
            let definition = ToolDefinition {
                name: name.clone(),
                description: entry["description"].as_str().unwrap_or_default().to_owned(),
                parameters: entry["parameters"].clone(),
                defer_loading: entry["deferLoading"] == true,
            };
            let handler: Arc<dyn ToolHandler> = Arc::new(JsTool {
                host: Arc::downgrade(self),
                plugin,
                key,
                name,
                output_schema: entry.get("outputSchema").cloned(),
            });
            let effect = tools.register(ctx, definition, Some(handler))?;
            self.registrations
                .lock()
                .unwrap()
                .insert((plugin, key), effect);
        }
        Ok(())
    }

    /// The commands `agent` sees, as `commands.find` returns them (the
    /// handler is a token). `None` when the plugin does not inject
    /// `commands`.
    fn command_view(&self, plugin: u64, agent: &AgentRef) -> Option<Value> {
        let ctx = {
            let plugins = self.plugins.lock().unwrap();
            let mounted = plugins.get(&plugin)?;
            if !mounted.commands {
                return None;
            }
            mounted.ctx.clone()
        };
        let commands = ctx.get::<Commands>("commands")?;
        let id = agent.id();
        let mut natives = self.natives.lock().unwrap();
        natives.retain(|_, handler| handler.strong_count() > 0);
        let view = commands
            .list_for(agent)
            .iter()
            .filter_map(|descriptor| descriptor["name"].as_str())
            .filter_map(|name| commands.find_for(name, Some(&id)))
            .map(|definition| {
                let token = format!("{:p}", Arc::as_ptr(&definition.handler) as *const ());
                natives
                    .entry(token.clone())
                    .or_insert_with(|| Arc::downgrade(&definition.handler));
                let mut value = json!({
                    "name": definition.name,
                    "description": definition.description,
                    "handler": token,
                });
                if let Some(id) = &definition.definition_id {
                    value["definitionId"] = id.clone().into();
                }
                if !definition.record_input {
                    value["recordInput"] = false.into();
                }
                if definition.accepts_attachments {
                    value["input"] = json!({"attachments": true});
                }
                value
            })
            .collect();
        Some(Value::Array(view))
    }

    /// A command's disposer ran in Node before its plugin unloaded.
    fn unregister(&self, frame: &Value) {
        let key = (
            frame["plugin"].as_u64().unwrap_or_default(),
            frame["key"].as_u64().unwrap_or_default(),
        );
        let effect = self.registrations.lock().unwrap().remove(&key);
        if let Some(effect) = effect {
            effect.dispose();
        }
    }

    /// Run one hook or command invocation in Node for `agent`; `signal`
    /// aborts the handler's `signal`. The handler is awaited to its end.
    async fn invoke(
        &self,
        plugin: u64,
        mut frame: Value,
        agent: AgentRef,
        payload: Value,
        signal: Option<watch::Receiver<bool>>,
    ) -> Reply {
        let id = self.mint();
        self.invocations.lock().unwrap().insert(
            id,
            Invoked {
                plugin,
                agent: agent.clone(),
            },
        );
        frame["id"] = id.into();
        frame["plugin"] = plugin.into();
        frame["agent"] = agent_snapshot(&agent);
        frame["payload"] = payload;
        if let Some(view) = self.command_view(plugin, &agent) {
            frame["commands"] = view;
        }
        // The frame is written before any abort frame, so an already-fired
        // signal still reaches the handler.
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
        result
    }

    async fn hook(
        &self,
        plugin: u64,
        event: &str,
        agent: AgentRef,
        payload: Value,
        signal: Option<watch::Receiver<bool>>,
    ) -> Result<(), String> {
        let frame = json!({"type": "hook", "event": event});
        self.invoke(plugin, frame, agent, payload, signal)
            .await
            .map(drop)
    }

    /// The registry handler that runs a JavaScript command handler.
    fn js_command(self: &Arc<Self>, plugin: u64, key: u64, name: String) -> Arc<CommandHandler> {
        let host = self.clone();
        Arc::new(move |invocation: CommandInvocation| {
            let host = host.clone();
            let name = name.clone();
            Box::pin(async move {
                let frame = json!({"type": "command", "key": key, "name": name});
                let payload = json!({
                    "commandId": invocation.command_id,
                    "rawInput": invocation.raw_input,
                    "attachments": invocation.attachments,
                });
                let value = host
                    .invoke(
                        plugin,
                        frame,
                        invocation.agent,
                        payload,
                        Some(invocation.signal),
                    )
                    .await?;
                command_result(&name, &value)
            }) as BoxFuture<'static, Result<CommandResult, String>>
        })
    }

    /// Register the commands a plugin's apply registered.
    fn register_commands(
        self: &Arc<Self>,
        ctx: &Context,
        plugin: u64,
        registered: &[Value],
    ) -> Result<(), String> {
        if registered.is_empty() {
            return Ok(());
        }
        let commands = ctx
            .get::<Commands>("commands")
            .ok_or("commands.register() needs the commands service")?;
        for entry in registered {
            let key = entry["key"].as_u64().unwrap_or_default();
            let name = entry["name"].as_str().unwrap_or_default().to_owned();
            let handler = match entry["native"].as_str() {
                Some(token) => self
                    .natives
                    .lock()
                    .unwrap()
                    .get(token)
                    .and_then(Weak::upgrade)
                    .ok_or_else(|| {
                        format!("command \"{name}\": its native handler is no longer registered")
                    })?,
                None => self.js_command(plugin, key, name.clone()),
            };
            let definition = CommandDefinition {
                definition_id: entry["definitionId"].as_str().map(str::to_owned),
                name,
                description: entry["description"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                accepts_attachments: entry["attachments"] == true,
                record_input: entry["recordInput"].as_bool().unwrap_or(true),
                handler,
            };
            let effect = commands.register(ctx, definition)?;
            self.registrations
                .lock()
                .unwrap()
                .insert((plugin, key), effect);
        }
        Ok(())
    }

    /// Import a module and describe it as a plugin.
    pub fn import(self: &Arc<Self>, name: &str) -> Result<Arc<dyn Plugin>, String> {
        let index = self.mint();
        let described = self.request_blocking(
            json!({"type": "import", "plugin": index, "path": module_path(name)}),
        )?;
        Ok(Arc::new(JsPlugin {
            host: self.clone(),
            index,
            name: name.to_owned(),
            inject: Inject {
                required: strings(&described["inject"]),
                optional: Vec::new(),
            },
            define: None,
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

/// The downstream of one bridged `llm/stream` call.
enum Downstream {
    Pending(StreamNext),
    Open(BoxStream),
    Done,
}

/// One `llm/stream` call through a JavaScript plugin's handlers. Each pull
/// asks Node for the next chunk; while it waits, Node's pulls of the
/// downstream are answered here, so the downstream runs in the consumer's
/// task (and async context).
struct JsStream {
    host: Arc<JsHost>,
    plugin: u64,
    id: u64,
    options: Option<Value>,
    downstream: Downstream,
    pulls: mpsc::UnboundedReceiver<u64>,
    /// The pull request awaiting Node, if any (its waiter is dropped with
    /// the stream).
    outstanding: Option<u64>,
    finished: bool,
}

impl JsStream {
    fn open(host: &Arc<JsHost>, plugin: u64, options: &GenerateOptions, next: StreamNext) -> Self {
        let id = host.mint();
        let (sender, pulls) = mpsc::unbounded_channel();
        host.streams.lock().unwrap().insert(id, sender);
        let mut body = options.body.clone();
        if let Some(object) = body.as_object_mut() {
            object
                .entry("provider")
                .or_insert_with(|| options.provider.clone().into());
            object
                .entry("model")
                .or_insert_with(|| options.model.clone().into());
        }
        Self {
            host: host.clone(),
            plugin,
            id,
            options: Some(body),
            downstream: Downstream::Pending(next),
            pulls,
            outstanding: None,
            finished: false,
        }
    }

    fn finish(&mut self) {
        self.finished = true;
        self.host.streams.lock().unwrap().remove(&self.id);
    }

    /// Answer one downstream pull from Node.
    async fn serve_downstream(&mut self, call: u64) {
        let stream = match std::mem::replace(&mut self.downstream, Downstream::Done) {
            Downstream::Pending(next) => Some(next()),
            Downstream::Open(stream) => Some(stream),
            Downstream::Done => None,
        };
        let chunk = match stream {
            Some(mut stream) => {
                let chunk = stream.next().await;
                if chunk.is_some() {
                    self.downstream = Downstream::Open(stream);
                }
                chunk
            }
            None => None,
        };
        let reply = json!({"type": "reply", "id": call, "result": chunk.unwrap_or(Value::Null)});
        if let Err(error) = self.host.send(&reply) {
            eprintln!("dsh: local plugin host: {error}");
        }
    }
}

impl ChunkStream for JsStream {
    fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
        Box::pin(async move {
            if self.finished {
                return None;
            }
            let id = self.host.mint();
            let mut frame =
                json!({"type": "pull", "id": id, "plugin": self.plugin, "stream": self.id});
            if let Some(options) = self.options.take() {
                frame["options"] = options;
            }
            self.outstanding = Some(id);
            let reply = match self.host.start_request(id, frame) {
                Err(error) => Err(error),
                Ok(mut receiver) => loop {
                    tokio::select! {
                        reply = &mut receiver => {
                            break reply.unwrap_or_else(|_| Err("local plugin host exited".to_owned()));
                        }
                        Some(call) = self.pulls.recv() => self.serve_downstream(call).await,
                    }
                },
            };
            self.outstanding = None;
            match reply {
                Ok(Value::Null) => {
                    self.finish();
                    None
                }
                Ok(chunk) => Some(chunk),
                Err(error) => {
                    self.finish();
                    // A throwing listener throws out of the stream.
                    Some(crate::plugin_host::registries::llm::thrown_chunk(&format!(
                        "llm/stream listener failed: {error}"
                    )))
                }
            }
        })
    }
}

impl Drop for JsStream {
    fn drop(&mut self) {
        if let Some(id) = self.outstanding.take() {
            self.host.pending.lock().unwrap().remove(&id);
        }
        if !self.finished {
            self.host.streams.lock().unwrap().remove(&self.id);
            let _ = self
                .host
                .send(&json!({"type": "close", "stream": self.id}));
        }
    }
}

pub(crate) struct JsPlugin {
    host: Arc<JsHost>,
    index: u64,
    name: String,
    inject: Inject,
    /// Token of a scoped plugin's apply (`agent.ctx.plugin(...)`).
    define: Option<u64>,
}

impl Plugin for JsPlugin {
    fn name(&self) -> &str {
        &self.name
    }
    fn inject(&self) -> Inject {
        self.inject.clone()
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let index = self.index;
        self.host.plugins.lock().unwrap().insert(
            index,
            Mounted {
                ctx: ctx.clone(),
                commands: self.inject.required.iter().any(|name| name == "commands"),
            },
        );
        let host = Arc::downgrade(&self.host);
        ctx.effect_async(move || {
            Box::pin(async move {
                let Some(host) = host.upgrade() else { return };
                host.plugins.lock().unwrap().remove(&index);
                // Its commands left the registry with the fiber's effects.
                host.registrations
                    .lock()
                    .unwrap()
                    .retain(|(plugin, _), _| *plugin != index);
                // The JavaScript side runs this activation's effects; the
                // unload settles when it acknowledges them.
                let id = host.mint();
                let frame = json!({"type": "unload", "plugin": index, "id": id});
                if let Err(error) = host.request(id, frame).await {
                    eprintln!("dsh: local plugin host: unload: {error}");
                }
            })
        })?;
        let mut frame = json!({"type": "apply", "plugin": index, "config": config});
        if let Some(token) = self.define {
            frame["define"] = token.into();
        }
        let applied = self.host.request_blocking(frame)?;
        for event in applied["events"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            match event {
                "agent/created" => {
                    let host = self.host.clone();
                    ctx.on::<AgentCreated>(Arc::new(move |agent: AgentRef| {
                        let host = host.clone();
                        Box::pin(async move {
                            host.hook(index, "agent/created", agent, json!({}), None)
                                .await
                        })
                    }))?;
                }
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
                "tools/result" => {
                    let host = Arc::downgrade(&self.host);
                    ctx.on::<ToolsResult>(Arc::new(
                        move |exec: &ToolExecution, outcome: &ToolOutcome| {
                            if let Some(host) = host.upgrade() {
                                host.emit_tools_result(index, exec, outcome);
                            }
                        },
                    ))?;
                }
                "llm/stream" => {
                    let host = self.host.clone();
                    ctx.on::<LlmStream>(Arc::new(
                        move |options: Arc<GenerateOptions>, next: StreamNext| -> BoxStream {
                            Box::new(JsStream::open(&host, index, &options, next))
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
        let registered = applied["commands"].as_array().cloned().unwrap_or_default();
        self.host.register_commands(ctx, index, &registered)?;
        let registered = applied["tools"].as_array().cloned().unwrap_or_default();
        self.host.register_tools(ctx, index, &registered)
    }
}

/// A tool a JavaScript plugin registered: its body runs in Node.
struct JsTool {
    host: Weak<JsHost>,
    plugin: u64,
    key: u64,
    name: String,
    output_schema: Option<Value>,
}

impl JsTool {
    fn run(&self, call: ToolInvocation, exec: Value) -> BoxFuture<'static, ToolOutcome> {
        let host = self.host.upgrade();
        let (plugin, key, name) = (self.plugin, self.key, self.name.clone());
        Box::pin(async move {
            let Some(host) = host else {
                return ToolOutcome::failure("local plugin host exited", None);
            };
            let frame = json!({"type": "tool", "key": key, "name": &name});
            let signal: Signal = call.signal.clone();
            match host.invoke(plugin, frame, call.agent, exec, Some(signal)).await {
                Ok(reply) => match reply.get("error") {
                    Some(error) => ToolOutcome::failure(
                        error["message"].as_str().unwrap_or_default(),
                        error.get("info").map(|info| ToolErrorInfo {
                            name: info["name"].as_str().unwrap_or_default().to_owned(),
                            code: info["code"].as_str().unwrap_or_default().to_owned(),
                            reason: None,
                        }),
                    ),
                    None => match reply["content"].as_array() {
                        Some(content) => ToolOutcome::success(content.clone(), reply["value"].clone()),
                        None => ToolOutcome::failure(
                            format!("tool \"{name}\": the local plugin host returned no content"),
                            None,
                        ),
                    },
                },
                Err(error) => ToolOutcome::failure(error, None),
            }
        })
    }
}

impl ToolHandler for JsTool {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let exec = json!({
            "callId": call.call_id,
            "rootCallId": call.root_call_id(),
            "name": call.name,
            "arguments": call.arguments,
        });
        self.run(call, exec)
    }
    fn execute_in(&self, call: ToolInvocation, scope: ToolScope) -> BoxFuture<'static, ToolOutcome> {
        let exec = exec_snapshot(&scope.exec);
        self.run(call, exec)
    }
    fn output_schema(&self) -> Option<Value> {
        self.output_schema.clone()
    }
}

#[cfg(test)]
#[path = "js_host_tests.rs"]
mod tests;
