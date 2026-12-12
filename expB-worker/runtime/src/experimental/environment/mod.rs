//! Port of `@deepseek-ai/dsh-environment` (`packages/experimental/environment`): the host-independent parts of the
//! execution environment service.
//!
//! Ported: the wire constants and limits, the definition hash both peers compute, the registry's configuration
//! validation (with zod's issue messages), handle admission, the registration bookkeeping and change notification of
//! [`EnvironmentRegistry`], the daemon's `auth` and `run` request validation, the length-prefixed frame reader
//! ([`FrameReader`]), error-frame description and truncation, and the daemon's `exec` process runner ([`exec`]).
//!
//! Not ported: the payload codec is `node:v8` structured-clone serialization, and a run ships a JavaScript
//! function's source text to Node worker threads; neither has a Rust counterpart without a JavaScript engine. The
//! host decides how frames are encoded; [`FrameReader`] and [`validate_frame`] work on decoded JSON values.

pub mod zod;

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Wire version checked by the `auth` request that opens every connection.
pub const ENVIRONMENT_PROTOCOL_VERSION: u32 = 3;
/// Smallest `maxFrameBytes` and `maxMessageBytes` a connection accepts.
pub const MIN_LIMIT_BYTES: u64 = 1024;
/// Bytes an error frame needs besides its name and message.
pub const ERROR_FRAME_FIELDS: u64 = 128;
/// The message a cancelled, partially received request is answered with.
pub const CANCELLED: &str = "Execution environment request cancelled by its caller";

/// Bounds applied to every frame, every message and to concurrently served requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RpcLimits {
    pub max_frame_bytes: u64,
    pub max_message_bytes: u64,
    pub max_pending: u64,
    pub cancel_grace_ms: u64,
}

/// Bounds a daemon applies until `auth` sets the host's limits.
pub const HANDSHAKE_LIMITS: RpcLimits = RpcLimits {
    max_frame_bytes: 64 * 1024,
    max_message_bytes: 64 * 1024,
    max_pending: 1,
    cancel_grace_ms: 10_000,
};

/// `definitionHash`: SHA-256 hex of `JSON.stringify([source, methods])`.
pub fn definition_hash(source: &str, methods: &[&str]) -> String {
    let text = serde_json::to_string(&(source, methods)).expect("strings serialize");
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The registry configuration (`EnvironmentRegistry.Config`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub max_frame_bytes: u64,
    pub max_message_bytes: u64,
    pub max_pending: u64,
    pub cancel_grace_ms: u64,
    pub kill_grace_ms: u64,
    pub connect_timeout_ms: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            max_frame_bytes: 1024 * 1024,
            max_message_bytes: 64 * 1024 * 1024,
            max_pending: 64,
            cancel_grace_ms: 10_000,
            kill_grace_ms: 2000,
            connect_timeout_ms: 30_000,
        }
    }
}

const CONFIG_FIELDS: [&str; 6] = [
    "maxFrameBytes",
    "maxMessageBytes",
    "maxPending",
    "cancelGraceMs",
    "killGraceMs",
    "connectTimeoutMs",
];

/// Issues of a strict limits object with the given fields (`configSchema`, and the `auth` request's `limits`).
fn limits_issues(value: &Value, fields: &[&str], prefix: &[&str]) -> Vec<zod::Issue> {
    let Some(object) = value.as_object() else {
        return vec![zod::invalid_type(
            prefix,
            "object",
            zod::received(Some(value)),
        )];
    };
    let mut issues = Vec::new();
    let mut types_ok = true;
    for field in fields {
        let path: Vec<&str> = prefix.iter().copied().chain([*field]).collect();
        let min =
            matches!(*field, "maxFrameBytes" | "maxMessageBytes").then_some(MIN_LIMIT_BYTES as f64);
        let field_issues = zod::positive_int(field, object.get(*field), min);
        for mut issue in field_issues {
            if issue["code"] == "invalid_type" {
                types_ok = false;
            }
            issue["path"] = serde_json::json!(path);
            issues.push(issue);
        }
    }
    let extra: Vec<String> = object
        .keys()
        .filter(|k| !fields.contains(&k.as_str()))
        .cloned()
        .collect();
    if !extra.is_empty() {
        let mut issue = zod::unrecognized_keys(&extra);
        issue["path"] = serde_json::json!(prefix);
        issues.push(issue);
        types_ok = false;
    }
    if types_ok {
        let frame = object["maxFrameBytes"].as_f64().unwrap_or(0.0);
        let message = object["maxMessageBytes"].as_f64().unwrap_or(0.0);
        if frame > message {
            let path: Vec<&str> = prefix.iter().copied().chain(["maxFrameBytes"]).collect();
            issues.push(zod::custom(
                &path,
                "maxFrameBytes must not exceed maxMessageBytes",
            ));
        }
    }
    issues
}

impl Config {
    /// `configSchema.parse(config)`: the validated configuration or the `ZodError` message.
    pub fn parse(value: &Value) -> Result<Config, String> {
        let issues = limits_issues(value, &CONFIG_FIELDS, &[]);
        if !issues.is_empty() {
            return Err(zod::message(&issues));
        }
        let get = |k: &str| value[k].as_f64().unwrap_or(0.0) as u64;
        Ok(Config {
            max_frame_bytes: get("maxFrameBytes"),
            max_message_bytes: get("maxMessageBytes"),
            max_pending: get("maxPending"),
            cancel_grace_ms: get("cancelGraceMs"),
            kill_grace_ms: get("killGraceMs"),
            connect_timeout_ms: get("connectTimeoutMs"),
        })
    }

    /// The limits functions read as `env.limits`.
    pub fn limits(&self) -> Value {
        serde_json::json!({ "maxMessageBytes": self.max_message_bytes })
    }
}

/// `EnvironmentHandle(value)`: a non-empty provider identifier, not interpreted.
pub fn environment_handle(value: &str) -> Result<String, String> {
    if value.encode_utf16().count() < 1 {
        return Err(zod::message(&[zod::too_small(&[], 1.0, true, "string")]));
    }
    Ok(value.to_string())
}

/// Failure classes of a run (`EnvironmentErrorCode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvironmentErrorCode {
    Unreachable,
    OutcomeUnknown,
    RequestRefused,
    RunFailed,
    InvalidResult,
    Disposed,
}

impl EnvironmentErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unreachable => "ENVIRONMENT_UNREACHABLE",
            Self::OutcomeUnknown => "ENVIRONMENT_OUTCOME_UNKNOWN",
            Self::RequestRefused => "ENVIRONMENT_REQUEST_REFUSED",
            Self::RunFailed => "ENVIRONMENT_RUN_FAILED",
            Self::InvalidResult => "ENVIRONMENT_INVALID_RESULT",
            Self::Disposed => "ENVIRONMENT_DISPOSED",
        }
    }
}

/// The name, message and string code of a remote error (`EnvironmentRemoteFailure`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteFailure {
    pub name: String,
    pub message: String,
    pub code: Option<String>,
}

/// `EnvironmentError`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvironmentError {
    pub message: String,
    pub code: EnvironmentErrorCode,
    pub remote: Option<RemoteFailure>,
}

impl std::fmt::Display for EnvironmentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for EnvironmentError {}

/// Shorten an error frame's name or message for a frame of `max_frame_bytes` (`RpcPeer.post`): texts longer than
/// `floor((maxFrameBytes - 128) / 4)` UTF-16 units keep their start and end with an ellipsis.
pub fn cut_error_text(text: &str, max_frame_bytes: u64) -> String {
    let room = (max_frame_bytes.saturating_sub(ERROR_FRAME_FIELDS) / 4) as usize;
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() <= room {
        return text.to_string();
    }
    let mut kept = String::from_utf16_lossy(&units[..room.saturating_sub(1)]);
    kept.push('\u{2026}');
    kept
}

/// One public registration snapshot (`EnvironmentInfo`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvironmentInfo {
    pub handle: String,
    pub display_name: String,
}

/// Identifies one registration; disposing an old registration never removes a replacement with the same handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registration(u64);

type Listener = Box<dyn FnMut(&[EnvironmentInfo]) -> Result<(), String>>;

/// Registration bookkeeping of `EnvironmentRegistry`: providers contribute a handle, a display name and their
/// transport `T`; listeners hear `environments/change` after `list()` reflects it.
pub struct EnvironmentRegistry<T> {
    config: Config,
    registrations: Vec<(Registration, EnvironmentInfo, T)>,
    listeners: Vec<Listener>,
    next: u64,
    /// The `warn` lines a failing listener produced (`ctx.logger.warn`).
    pub warnings: Vec<String>,
}

impl<T> EnvironmentRegistry<T> {
    pub fn new(config: Config) -> Self {
        EnvironmentRegistry {
            config,
            registrations: Vec::new(),
            listeners: Vec::new(),
            next: 1,
            warnings: Vec::new(),
        }
    }

    /// Validate a configuration value and build the registry, as the constructor does.
    pub fn from_config(value: &Value) -> Result<Self, String> {
        Config::parse(value).map(Self::new)
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// `ctx.on('environments/change', listener)`.
    pub fn on_change(
        &mut self,
        listener: impl FnMut(&[EnvironmentInfo]) -> Result<(), String> + 'static,
    ) {
        self.listeners.push(Box::new(listener));
    }

    /// `register(info, transport)`; fails when the handle is registered already.
    pub fn register(
        &mut self,
        info: EnvironmentInfo,
        transport: T,
    ) -> Result<Registration, String> {
        if self
            .registrations
            .iter()
            .any(|(_, i, _)| i.handle == info.handle)
        {
            return Err(format!(
                "Environment \"{}\" is already registered",
                info.handle
            ));
        }
        let id = Registration(self.next);
        self.next += 1;
        self.registrations.push((id, info, transport));
        self.changed();
        Ok(id)
    }

    /// The disposer `register` returns: removes that registration and returns its transport, which the caller
    /// closes; later calls, and calls after a replacement registered the same handle, do nothing.
    pub fn unregister(&mut self, registration: Registration) -> Option<T> {
        let index = self
            .registrations
            .iter()
            .position(|(id, _, _)| *id == registration)?;
        let (_, _, transport) = self.registrations.remove(index);
        self.changed();
        Some(transport)
    }

    fn changed(&mut self) {
        let list = self.list();
        for listener in &mut self.listeners {
            if let Err(error) = listener(&list) {
                self.warnings
                    .push(format!("An environments/change listener failed: {error}"));
            }
        }
    }

    /// `list()`: public metadata, in registration order.
    pub fn list(&self) -> Vec<EnvironmentInfo> {
        self.registrations
            .iter()
            .map(|(_, info, _)| info.clone())
            .collect()
    }

    /// `get(handle)`.
    pub fn get(&self, handle: &str) -> Result<EnvironmentInfo, EnvironmentError> {
        self.registration(handle).map(|(info, _)| info.clone())
    }

    /// The current registration's transport, for opening a connection; the same error as `get` otherwise.
    pub fn registration(&self, handle: &str) -> Result<(&EnvironmentInfo, &T), EnvironmentError> {
        if let Some((_, info, transport)) = self
            .registrations
            .iter()
            .find(|(_, i, _)| i.handle == handle)
        {
            return Ok((info, transport));
        }
        let names: Vec<&str> = self
            .registrations
            .iter()
            .map(|(_, i, _)| i.handle.as_str())
            .collect();
        Err(EnvironmentError {
            message: format!(
                "Environment \"{handle}\" is not registered; registered: {}",
                if names.is_empty() {
                    "none".to_string()
                } else {
                    names.join(", ")
                }
            ),
            code: EnvironmentErrorCode::Unreachable,
            remote: None,
        })
    }
}

/// The daemon's answer to a valid `auth` request: the agreed mechanism, the connection limits and the kill grace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub mechanism: String,
    pub limits: RpcLimits,
    pub kill_grace_ms: u64,
}

/// The daemon's `auth` handler: validate the request, check the protocol version and pick the first accepted
/// mechanism the host offers.
pub fn authenticate(params: &Value, accepted: &[&str]) -> Result<Session, String> {
    let mut issues = Vec::new();
    match params.as_object() {
        None => issues.push(zod::invalid_type(
            &[],
            "object",
            zod::received(Some(params)),
        )),
        Some(object) => {
            if !object.get("protocol").is_some_and(Value::is_number) {
                issues.push(zod::invalid_type(
                    &["protocol"],
                    "number",
                    zod::received(object.get("protocol")),
                ));
            }
            match object.get("mechanisms") {
                Some(Value::Array(items)) => {
                    for (i, item) in items.iter().enumerate() {
                        if !item.is_string() {
                            let mut issue = zod::invalid_type(
                                &["mechanisms"],
                                "string",
                                zod::received(Some(item)),
                            );
                            issue["path"] = serde_json::json!(["mechanisms", i]);
                            issues.push(issue);
                        }
                    }
                }
                other => issues.push(zod::invalid_type(
                    &["mechanisms"],
                    "array",
                    zod::received(other),
                )),
            }
            match object.get("limits") {
                Some(limits) => {
                    issues.extend(limits_issues(limits, &CONFIG_FIELDS[..5], &["limits"]))
                }
                None => issues.push(zod::invalid_type(&["limits"], "object", "undefined")),
            }
            let extra: Vec<String> = object
                .keys()
                .filter(|k| !["protocol", "mechanisms", "limits"].contains(&k.as_str()))
                .cloned()
                .collect();
            if !extra.is_empty() {
                issues.push(zod::unrecognized_keys(&extra));
            }
        }
    }
    if !issues.is_empty() {
        return Err(zod::message(&issues));
    }
    let protocol = params["protocol"].as_f64().unwrap_or(f64::NAN);
    if protocol != ENVIRONMENT_PROTOCOL_VERSION as f64 {
        return Err(format!(
            "Execution environment daemon speaks protocol {ENVIRONMENT_PROTOCOL_VERSION}; the host speaks {}",
            crate::scalar_ops::number_text(protocol)
        ));
    }
    let offered: Vec<&str> = params["mechanisms"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let Some(mechanism) = accepted.iter().find(|m| offered.contains(m)) else {
        return Err(format!(
            "Execution environment daemon accepts {}; the host offered {}",
            accepted.join(", "),
            offered.join(", ")
        ));
    };
    let get = |k: &str| params["limits"][k].as_f64().unwrap_or(0.0) as u64;
    Ok(Session {
        mechanism: mechanism.to_string(),
        limits: RpcLimits {
            max_frame_bytes: get("maxFrameBytes"),
            max_message_bytes: get("maxMessageBytes"),
            max_pending: get("maxPending"),
            cancel_grace_ms: get("cancelGraceMs"),
        },
        kill_grace_ms: get("killGraceMs"),
    })
}

/// Whether a `run` request's `hash` has the form the daemon accepts (`/^[0-9a-f]{64}$/`).
pub fn valid_run_hash(hash: &str) -> bool {
    hash.len() == 64
        && hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The daemon's `admit`: resolve a run's definition from the ones a connection holds, checking a supplied
/// definition against its hash.
pub fn admit_definition<'a>(
    hash: &str,
    supplied: Option<(&'a str, &'a [&'a str])>,
    known: impl Fn(&str) -> Option<(String, Vec<String>)>,
) -> Result<(String, Vec<String>), String> {
    match supplied {
        None => known(hash).ok_or_else(|| {
            format!("Execution environment connection holds no definition with hash {hash}")
        }),
        Some((source, methods)) => {
            if definition_hash(source, methods) != hash {
                return Err(format!(
                    "Execution environment definition does not match its hash {hash}"
                ));
            }
            Ok((
                source.to_string(),
                methods.iter().map(|m| m.to_string()).collect(),
            ))
        }
    }
}

/// Validate a decoded frame against `frameSchema` (`request`, `result`, `error`, `cancel`, `part`); `part` data is
/// a byte array (integers 0..=255), the JSON stand-in for the original's `Uint8Array`.
pub fn validate_frame(frame: &Value) -> Result<(), String> {
    let object = frame
        .as_object()
        .ok_or_else(|| "Execution environment frame is not an object".to_string())?;
    let positive = |k: &str| {
        object
            .get(k)
            .and_then(Value::as_f64)
            .is_some_and(|n| n > 0.0 && n.fract() == 0.0 && n <= 9_007_199_254_740_991.0)
    };
    let keys: Vec<&str> = object.keys().map(String::as_str).collect();
    let exact = |expected: &[&str]| {
        keys.len() == expected.len() && expected.iter().all(|k| object.contains_key(*k))
    };
    let ok = match object.get("type").and_then(Value::as_str) {
        Some("request") => {
            exact(&["type", "id", "method", "params"])
                && positive("id")
                && object["method"].is_string()
        }
        Some("result") => exact(&["type", "id", "value"]) && positive("id"),
        Some("error") => {
            exact(&["type", "id", "error"])
                && positive("id")
                && object["error"].as_object().is_some_and(|e| {
                    e.get("name").is_some_and(Value::is_string)
                        && e.get("message").is_some_and(Value::is_string)
                        && e.get("code").is_none_or(Value::is_string)
                        && e.keys()
                            .all(|k| ["name", "message", "code"].contains(&k.as_str()))
                })
        }
        Some("cancel") => exact(&["type", "id"]) && positive("id"),
        Some("part") => {
            exact(&["type", "id", "reply", "size", "data"])
                && positive("id")
                && positive("size")
                && object["reply"].is_boolean()
                && object["data"].as_array().is_some_and(|bytes| {
                    // `z.instanceof(Uint8Array)`: in this JSON form, integers 0..=255 only.
                    bytes.iter().all(|b| b.as_u64().is_some_and(|n| n <= 255))
                })
        }
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err("Execution environment peer sent an invalid frame".to_string())
    }
}

/// Reads length-prefixed frames (4-byte big-endian payload length) from arbitrary chunks, with the checks of
/// `RpcPeer.read` and `frameSize`.
#[derive(Debug, Default)]
pub struct FrameReader {
    header: [u8; 4],
    header_bytes: usize,
    size: usize,
    payload: Vec<u8>,
    frames: u64,
}

impl FrameReader {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feed one chunk; returns the payloads it completed, or the error that closes the peer.
    pub fn push(&mut self, chunk: &[u8], max_frame_bytes: u64) -> Result<Vec<Vec<u8>>, String> {
        let mut out = Vec::new();
        let mut offset = 0;
        while offset < chunk.len() {
            if self.header_bytes < 4 {
                let count = (4 - self.header_bytes).min(chunk.len() - offset);
                self.header[self.header_bytes..self.header_bytes + count]
                    .copy_from_slice(&chunk[offset..offset + count]);
                self.header_bytes += count;
                offset += count;
                if self.header_bytes == 4 {
                    if self.frames == 0 && self.header[0] == 0x7b {
                        return Err(format!("Execution environment peer sent newline-delimited JSON, which protocol 2 and earlier use; this peer speaks protocol {ENVIRONMENT_PROTOCOL_VERSION}"));
                    }
                    let size = u32::from_be_bytes(self.header) as u64;
                    if size == 0 || size > max_frame_bytes {
                        return Err(format!("Execution environment peer sent a frame of {size} bytes; frames hold 1 to {max_frame_bytes} bytes"));
                    }
                    self.size = size as usize;
                }
            } else {
                let count = (self.size - self.payload.len()).min(chunk.len() - offset);
                self.payload
                    .extend_from_slice(&chunk[offset..offset + count]);
                offset += count;
                if self.payload.len() == self.size {
                    out.push(std::mem::take(&mut self.payload));
                    self.header_bytes = 0;
                    self.frames += 1;
                }
            }
        }
        Ok(out)
    }

    /// The end of the stream: an error when it ended inside a frame.
    pub fn end(&self) -> Result<(), String> {
        if self.header_bytes > 0 {
            Err("Execution environment peer disconnected during a frame; the outcome of pending requests is unknown".into())
        } else {
            Ok(())
        }
    }
}

/// Prefix a payload with its 4-byte big-endian length (`RpcPeer.write`).
pub fn frame(payload: &[u8]) -> Vec<u8> {
    let mut out = (payload.len() as u32).to_be_bytes().to_vec();
    out.extend_from_slice(payload);
    out
}

/// `EnvironmentExecResult`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecResult {
    pub exit_code: Option<i32>,
    pub signal: Option<String>,
    pub stdout: String,
    pub stderr: String,
}

/// Options of the daemon's `env.exec`.
#[derive(Clone, Debug, Default)]
pub struct ExecOptions {
    pub cwd: Option<String>,
    pub input: Option<String>,
    pub max_bytes: u64,
    pub kill_grace_ms: u64,
    /// Cancellation: set to stop the process tree (SIGTERM, then SIGKILL after `kill_grace_ms`).
    pub cancel: Option<ExecCancel>,
}

/// An exec's cancellation (`AbortSignal`): `cancel` wakes every exec listening on it at once.
#[derive(Clone, Default, Debug)]
pub struct ExecCancel(Arc<(Mutex<bool>, std::sync::Condvar)>);

impl ExecCancel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        let mut cancelled = self.0 .0.lock().unwrap_or_else(|e| e.into_inner());
        *cancelled = true;
        self.0 .1.notify_all();
    }

    pub fn is_cancelled(&self) -> bool {
        *self.0 .0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// The daemon's `exec`: run `argv` with piped stdio, its own process group on POSIX, and a shared stdout+stderr
/// byte limit that kills the group when exceeded.
pub fn exec(argv: &[&str], options: &ExecOptions) -> Result<ExecResult, String> {
    let Some((command, args)) = argv.split_first() else {
        return Err("exec requires a command".into());
    };
    if options.cancel.as_ref().is_some_and(ExecCancel::is_cancelled) {
        return Err("This operation was aborted".into());
    }
    let mut cmd = Command::new(command);
    cmd.args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(cwd) = &options.cwd {
        cmd.current_dir(cwd);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = cmd.spawn().map_err(|e| spawn_error(command, &e))?;
    let pid = child.id();
    let input = options.input.clone().unwrap_or_default();
    let mut stdin = child.stdin.take().expect("piped stdin");
    std::thread::spawn(move || {
        // EPIPE from a child that exits without reading stdin is not an exec failure.
        let _ = stdin.write_all(input.as_bytes());
    });
    let total = Arc::new(std::sync::atomic::AtomicU64::new(0));
    // The first failure wins (`failure ??= ...`): the output limit or the abort.
    let failure: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let fail = |failure: &Mutex<Option<String>>, message: String| {
        let mut slot = failure.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_none() {
            *slot = Some(message);
        }
    };
    let reader = |mut stream: Box<dyn Read + Send>| {
        let total = Arc::clone(&total);
        let failure = Arc::clone(&failure);
        let max = options.max_bytes;
        std::thread::spawn(move || {
            let mut kept = Vec::new();
            let mut buf = [0u8; 65536];
            loop {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if failure.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
                            continue;
                        }
                        let now = total.fetch_add(n as u64, Ordering::SeqCst) + n as u64;
                        if now > max {
                            fail(&failure, format!("exec output exceeds {max} bytes"));
                            signal_tree(pid, true);
                            continue;
                        }
                        kept.extend_from_slice(&buf[..n]);
                    }
                }
            }
            kept
        })
    };
    let stdout = reader(Box::new(child.stdout.take().expect("piped stdout")));
    let stderr = reader(Box::new(child.stderr.take().expect("piped stderr")));
    // The abort listener stays registered until `close` (the child exited and both pipes closed). It waits on the
    // cancellation's condition with the close flag, both changed under the cancellation's lock, so a cancellation
    // before close always fails the exec and none after it does. Its escalation runs on its own timer, so a
    // descendant holding a pipe open is still killed after the grace period.
    let closed = Arc::new(AtomicBool::new(false));
    let watcher = options.cancel.clone().map(|cancel| {
        let closed = Arc::clone(&closed);
        let failure = Arc::clone(&failure);
        let grace = Duration::from_millis(options.kill_grace_ms);
        std::thread::spawn(move || -> Option<std::thread::JoinHandle<()>> {
            let (lock, condition) = &*cancel.0;
            let mut cancelled = lock.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if *cancelled {
                    fail(&failure, "This operation was aborted".into());
                    drop(cancelled);
                    signal_tree(pid, false);
                    return Some(std::thread::spawn(move || {
                        std::thread::sleep(grace);
                        signal_tree(pid, true);
                    }));
                }
                if closed.load(Ordering::SeqCst) {
                    return None;
                }
                cancelled = condition
                    .wait(cancelled)
                    .unwrap_or_else(|e| e.into_inner());
            }
        })
    });
    let status = child.wait().map_err(|e| e.to_string());
    let out = stdout.join().unwrap_or_default();
    let err = stderr.join().unwrap_or_default();
    // `close`: remove the listener.
    if let Some(cancel) = &options.cancel {
        let _held = cancel.0 .0.lock().unwrap_or_else(|e| e.into_inner());
        closed.store(true, Ordering::SeqCst);
        cancel.0 .1.notify_all();
    }
    // `finally { await escalation }`.
    if let Some(escalation) = watcher.and_then(|w| w.join().ok().flatten()) {
        let _ = escalation.join();
    }
    let status = status?;
    if let Some(message) = failure.lock().unwrap_or_else(|e| e.into_inner()).take() {
        return Err(message);
    }
    Ok(ExecResult {
        exit_code: status.code(),
        signal: exit_signal(&status),
        stdout: String::from_utf8_lossy(&out).into_owned(),
        stderr: String::from_utf8_lossy(&err).into_owned(),
    })
}

fn spawn_error(command: &str, error: &std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::NotFound {
        format!("spawn {command} ENOENT")
    } else {
        format!("spawn {command} {error}")
    }
}

#[cfg(unix)]
fn signal_tree(pid: u32, kill: bool) {
    // ESRCH: the whole group already exited, which is the outcome the signal asks for.
    unsafe {
        libc::kill(
            -(pid as i32),
            if kill { libc::SIGKILL } else { libc::SIGTERM },
        );
    }
}

/// Windows: `child.kill(signal)` terminates the direct child only, as Node does there.
#[cfg(not(unix))]
fn signal_tree(pid: u32, _kill: bool) {
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/F"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(unix)]
fn exit_signal(status: &std::process::ExitStatus) -> Option<String> {
    use std::os::unix::process::ExitStatusExt;
    status.signal().map(|s| {
        match s {
            libc::SIGTERM => "SIGTERM",
            libc::SIGKILL => "SIGKILL",
            libc::SIGINT => "SIGINT",
            libc::SIGHUP => "SIGHUP",
            libc::SIGABRT => "SIGABRT",
            libc::SIGSEGV => "SIGSEGV",
            libc::SIGPIPE => "SIGPIPE",
            _ => return format!("SIG{s}"),
        }
        .to_string()
    })
}

#[cfg(not(unix))]
fn exit_signal(_status: &std::process::ExitStatus) -> Option<String> {
    None
}

#[cfg(test)]
mod tests;
