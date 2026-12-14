//! Helper lifecycle protocol of `src/native-runtime.ts`.
//!
//! One Host process launches `dsh-cua-windows.exe --serve` and reads its
//! readiness frame from stdout; each Agent then opens the announced named
//! pipe, sends `hello` with its limits, and receives `ready` before operation
//! frames pass through unchanged. Closing writes `{"type":"close"}` and waits
//! for the helper's `{"type":"closed"}` acknowledgement.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, Weak};
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

use super::config::WindowsCuaConfig;
use crate::experimental::cua::native_error::NativeError;

/// Readiness frames are bounded before parsing.
pub const READINESS_LIMIT: usize = 8192;
/// The private cleanup acknowledgement, fixed encoding.
pub const CLOSED_FRAME: &[u8] = b"{\"type\":\"closed\"}\n";
/// The private close request.
pub const CLOSE_FRAME: &[u8] = b"{\"type\":\"close\"}\n";

/// The helper's stdout readiness (`Started`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    pub runtime_key: String,
    pub instance_id: String,
    pub endpoint: String,
    pub launcher_id: String,
}

fn non_empty<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    object
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// `Ready` (and the extra `Started` fields): `type:'ready'`, `protocol:1`.
fn ready_fields(value: &Value) -> Option<(&Map<String, Value>, &str, &str)> {
    let object = value.as_object()?;
    (object.get("type")?.as_str()? == "ready" && object.get("protocol")?.as_f64()? == 1.0)
        .then_some(())?;
    Some((
        object,
        non_empty(object, "runtimeKey")?,
        non_empty(object, "instanceId")?,
    ))
}

/// Accumulates the first newline-terminated frame (`firstFrame`).
#[derive(Default, Debug)]
pub struct FirstFrame {
    bytes: Vec<u8>,
}

impl FirstFrame {
    /// Feed one chunk. Returns the parsed frame and the bytes after it once complete.
    ///
    /// # Errors
    /// `NATIVE_PROTOCOL` for an oversized or invalid frame.
    pub fn push(&mut self, chunk: &[u8]) -> Result<Option<(Value, Vec<u8>)>, NativeError> {
        let newline = chunk.iter().position(|&b| b == b'\n');
        let size = newline.map_or(chunk.len(), |n| n + 1);
        if self.bytes.len() + size > READINESS_LIMIT {
            return Err(NativeError::new(
                "NATIVE_PROTOCOL",
                "Native readiness exceeded its byte limit",
            ));
        }
        self.bytes.extend_from_slice(&chunk[..size]);
        if newline.is_none() {
            return Ok(None);
        }
        let line = &self.bytes[..self.bytes.len() - 1];
        let value = std::str::from_utf8(line)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(text).ok())
            .ok_or_else(|| NativeError::new("NATIVE_PROTOCOL", "Invalid native readiness frame"))?;
        Ok(Some((value, chunk[size..].to_vec())))
    }
}

/// Read the first frame from a blocking reader.
///
/// # Errors
/// `NATIVE_EOF`, `NATIVE_IO` and the [`FirstFrame`] refusals.
pub fn read_first_frame<R: Read>(reader: &mut R) -> Result<(Value, Vec<u8>), NativeError> {
    let mut frame = FirstFrame::default();
    let mut buffer = [0u8; 4096];
    loop {
        let count = reader
            .read(&mut buffer)
            .map_err(|e| NativeError::new("NATIVE_IO", &e.to_string()))?;
        if count == 0 {
            return Err(NativeError::new(
                "NATIVE_EOF",
                "Helper ended before native readiness",
            ));
        }
        if let Some(done) = frame.push(&buffer[..count])? {
            return Ok(done);
        }
    }
}

/// Validate the helper's stdout readiness against the launch identity.
///
/// # Errors
/// `NATIVE_PROTOCOL` for another identity or trailing output.
pub fn admit_started(
    value: &Value,
    rest: &[u8],
    key: &str,
    instance_id: &str,
) -> Result<Started, NativeError> {
    let invalid = || NativeError::new("NATIVE_PROTOCOL", "Invalid native readiness frame");
    let (object, runtime, instance) = ready_fields(value).ok_or_else(invalid)?;
    let endpoint = non_empty(object, "endpoint").ok_or_else(invalid)?;
    let launcher = non_empty(object, "launcherId").ok_or_else(invalid)?;
    if runtime != key || launcher != instance_id || !rest.is_empty() {
        return Err(NativeError::new(
            "NATIVE_PROTOCOL",
            "Windows helper readiness has another identity or unexpected output",
        ));
    }
    Ok(Started {
        runtime_key: runtime.into(),
        instance_id: instance.into(),
        endpoint: endpoint.into(),
        launcher_id: launcher.into(),
    })
}

/// The Agent's `hello` frame.
pub fn hello_frame(started: &Started, config: &WindowsCuaConfig) -> Vec<u8> {
    let mut limits = Map::new();
    limits.insert("maxRequestBytes".into(), config.max_request_bytes.into());
    limits.insert("maxResponseBytes".into(), config.max_response_bytes.into());
    limits.insert("axTimeoutMs".into(), config.ax_timeout_ms.into());
    limits.insert(
        "textEventIntervalMs".into(),
        crate::experimental::cua::coordinates::js_number(config.text_event_interval_ms),
    );
    limits.insert(
        "screenshotTimeoutMs".into(),
        config.screenshot_timeout_ms.into(),
    );
    limits.insert("timeoutMs".into(), config.timeout_ms.into());
    limits.insert("graceMs".into(), config.grace_ms.into());
    limits.insert("pollIntervalMs".into(), config.poll_interval_ms.into());
    // The provider passes its operation timeout as the launch wait.
    limits.insert("launchWaitMs".into(), config.timeout_ms.into());
    limits.insert("maxClickHoldMs".into(), config.max_click_hold_ms.into());
    if let Some(max) = config.max_diff_notifications {
        limits.insert("maxDiffNotifications".into(), max.into());
    }
    let mut frame = serde_json::to_vec(&json!({
        "type": "hello", "protocol": 1, "runtimeKey": started.runtime_key, "config": limits,
    }))
    .expect("JSON");
    frame.push(b'\n');
    frame
}

/// Validate the pipe's `ready` answer to `hello`.
///
/// # Errors
/// Schema refusal or `NATIVE_PROTOCOL` for another helper instance.
pub fn admit_pipe_ready(value: &Value, started: &Started) -> Result<(), NativeError> {
    let (_, runtime, instance) = ready_fields(value)
        .ok_or_else(|| NativeError::new("NATIVE_PROTOCOL", "Invalid native readiness frame"))?;
    if runtime != started.runtime_key || instance != started.instance_id {
        return Err(NativeError::new(
            "NATIVE_PROTOCOL",
            "Windows pipe belongs to another helper instance",
        ));
    }
    Ok(())
}

/// Run the Agent handshake without a deadline (tests only; production uses [`WindowsChannel::open`]).
#[cfg(test)]
fn handshake<S: Read + Write>(
    stream: &mut S,
    started: &Started,
    config: &WindowsCuaConfig,
) -> Result<Vec<u8>, NativeError> {
    stream
        .write_all(&hello_frame(started, config))
        .and_then(|()| stream.flush())
        .map_err(|e| NativeError::new("NATIVE_IO", &e.to_string()))?;
    let (value, rest) = read_first_frame(stream)?;
    admit_pipe_ready(&value, started)?;
    Ok(rest)
}

/// What one received chunk means for the Agent connection (`receive` in `WindowsChannel`).
#[derive(Debug, PartialEq, Eq)]
pub enum ChunkVerdict {
    /// Forward the chunk to the operation parser (only while not closing).
    Forward,
    /// The cleanup acknowledgement arrived while closing.
    Acknowledged,
    /// A cleanup acknowledgement arrived while the Agent was active.
    Unexpected,
}

/// Recognizes `{"type":"closed"}` frames across fragments without buffering payloads.
#[derive(Debug)]
pub struct ClosedScanner {
    prefix: Option<Vec<u8>>,
}

impl Default for ClosedScanner {
    fn default() -> Self {
        Self {
            prefix: Some(Vec::new()),
        }
    }
}

impl ClosedScanner {
    pub fn receive(&mut self, chunk: &[u8], closing: bool) -> ChunkVerdict {
        let mut acknowledged = false;
        let mut offset = 0;
        while offset < chunk.len() {
            let newline = chunk[offset..]
                .iter()
                .position(|&b| b == b'\n')
                .map(|i| offset + i);
            let end = newline.map_or(chunk.len(), |n| n + 1);
            let piece = &chunk[offset..end];
            self.prefix = match self.prefix.take() {
                Some(mut prefix) if prefix.len() + piece.len() <= CLOSED_FRAME.len() => {
                    prefix.extend_from_slice(piece);
                    Some(prefix)
                }
                _ => None,
            };
            if newline.is_some() {
                if self.prefix.as_deref() == Some(CLOSED_FRAME) {
                    if !closing {
                        return ChunkVerdict::Unexpected;
                    }
                    acknowledged = true;
                }
                self.prefix = Some(Vec::new());
            }
            offset = end;
        }
        if acknowledged {
            ChunkVerdict::Acknowledged
        } else {
            ChunkVerdict::Forward
        }
    }
}

/// Bytes of helper stderr retained for startup diagnostics (the collected tail).
pub const STDERR_LIMIT: usize = 65_536;

fn connect_timeout() -> NativeError {
    NativeError::new(
        "NATIVE_CONNECT_TIMEOUT",
        "Windows helper did not become ready before connectTimeoutMs; check helper diagnostics and Windows application-control policy",
    )
}

/// `apply` refuses a relative `helperPath` override before any resolution.
///
/// # Errors
/// `NATIVE_CONFIG` for a relative path.
pub fn require_absolute_helper(path: &Path) -> Result<(), NativeError> {
    if path.is_absolute() {
        Ok(())
    } else {
        Err(NativeError::new(
            "NATIVE_CONFIG",
            "Windows CUA helperPath must be absolute",
        ))
    }
}

/// Startup cancellation (`this.startup` of the original): set by `close` or disposal.
#[derive(Clone, Default)]
pub struct StartupSignal(Arc<AtomicBool>);

impl StartupSignal {
    pub fn abort(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    pub fn aborted(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

fn startup_closed() -> NativeError {
    NativeError::new("NATIVE_CLOSED", "Computer Use is shutting down")
}

/// Stream the helper's SHA-256 runtime key on its own thread. The caller returns
/// at `deadline` or on `signal` even while an open or read is blocked; the reader
/// stops at its next chunk.
///
/// # Errors
/// `NATIVE_IO`, `NATIVE_CONNECT_TIMEOUT`, or `NATIVE_CLOSED` when aborted.
pub fn stream_runtime_key(
    path: &Path,
    deadline: Instant,
    signal: &StartupSignal,
) -> Result<String, NativeError> {
    use sha2::{Digest, Sha256};
    let (done, finished) = mpsc::channel();
    let stop = Arc::new(AtomicBool::new(false));
    let (path, stopping) = (path.to_owned(), Arc::clone(&stop));
    std::thread::spawn(move || {
        let io = |e: std::io::Error| NativeError::new("NATIVE_IO", &e.to_string());
        let outcome = (|| {
            let mut file = std::fs::File::open(&path).map_err(io)?;
            let mut digest = Sha256::new();
            let mut buffer = vec![0u8; 64 * 1024];
            loop {
                if stopping.load(Ordering::SeqCst) {
                    return Err(connect_timeout());
                }
                let count = file.read(&mut buffer).map_err(io)?;
                if count == 0 {
                    break;
                }
                digest.update(&buffer[..count]);
            }
            Ok(digest
                .finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>())
        })();
        let _ = done.send(outcome);
    });
    let outcome = loop {
        if signal.aborted() {
            break Err(startup_closed());
        }
        let now = Instant::now();
        if now >= deadline {
            break Err(connect_timeout());
        }
        match finished.recv_timeout((deadline - now).min(Duration::from_millis(10))) {
            Ok(outcome) => break outcome,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                break Err(NativeError::new("NATIVE_IO", "Runtime key reader stopped"))
            }
        }
    };
    stop.store(true, Ordering::SeqCst);
    // An EOF that lands after expiry or abort must not lead to a spawn.
    if outcome.is_ok() {
        if signal.aborted() {
            return Err(startup_closed());
        }
        if Instant::now() >= deadline {
            return Err(connect_timeout());
        }
    }
    outcome
}

/// Drain a stream on its own thread, keeping only its last `limit` bytes.
/// The receiver yields once when the stream ends.
fn drain_tail<R: Read + Send + 'static>(
    mut reader: R,
    limit: usize,
) -> (Arc<Mutex<Vec<u8>>>, mpsc::Receiver<()>) {
    let tail = Arc::new(Mutex::new(Vec::new()));
    let (done, ended) = mpsc::channel();
    let writing = Arc::clone(&tail);
    std::thread::spawn(move || {
        let mut buffer = [0u8; 8192];
        while let Ok(count) = reader.read(&mut buffer) {
            if count == 0 {
                break;
            }
            let mut tail = writing.lock().expect("stderr tail");
            tail.extend_from_slice(&buffer[..count]);
            if tail.len() > limit {
                let excess = tail.len() - limit;
                tail.drain(..excess);
            }
        }
        let _ = done.send(());
    });
    (tail, ended)
}

/// Process-level failure shared with the Agent channels of one helper.
#[derive(Default)]
struct HelperState {
    error: Option<NativeError>,
    channels: Vec<Weak<ChannelShared>>,
    stopping: bool,
}

/// The shared helper process of one Host.
pub struct WindowsHelper {
    child: Arc<Mutex<Child>>,
    state: Arc<Mutex<HelperState>>,
    pub started: Started,
    pub log_path: std::path::PathBuf,
}

fn helper_failed(state: &Mutex<HelperState>, child: &Mutex<Child>, error: NativeError) {
    let channels = {
        let mut state = state.lock().expect("helper state");
        if state.stopping {
            return;
        }
        state.error.get_or_insert(error.clone());
        std::mem::take(&mut state.channels)
    };
    for channel in channels.iter().filter_map(Weak::upgrade) {
        channel.destroy(error.clone());
    }
    let _ = child.lock().expect("helper child").kill();
}

impl WindowsHelper {
    /// Launch `--serve` and wait for its readiness. `connectTimeoutMs` is armed
    /// before hashing and stays active through exit and cleanup; stderr is
    /// drained concurrently into a bounded tail; stdout stays monitored after
    /// readiness, and unsolicited output or a process exit closes every Agent.
    ///
    /// # Errors
    /// `NATIVE_CONFIG`, launch, readiness, identity and deadline failures; the child is killed on failure.
    pub fn start(
        helper_path: &Path,
        cwd: &Path,
        config: &WindowsCuaConfig,
        signal: &StartupSignal,
    ) -> Result<Self, NativeError> {
        let deadline = Instant::now() + Duration::from_millis(config.connect_timeout_ms);
        require_absolute_helper(helper_path)?;
        let io = |e: std::io::Error| NativeError::new("NATIVE_IO", &e.to_string());
        let helper_path = dunce::canonicalize(helper_path).map_err(io)?;
        let log_path = helper_path.with_file_name("dsh-cua-windows.log");
        let key = stream_runtime_key(&helper_path, deadline, signal)?;
        // `this.startup.signal.throwIfAborted()` before spawn.
        if signal.aborted() {
            return Err(startup_closed());
        }
        if Instant::now() >= deadline {
            return Err(connect_timeout());
        }
        let instance_id = uuid::Uuid::new_v4().simple().to_string();
        let mut child = Command::new(&helper_path)
            .args([
                "--serve".to_owned(),
                "--instance-id".into(),
                instance_id.clone(),
                "--runtime-key".into(),
                key.clone(),
                "--connect-timeout-ms".into(),
                config.connect_timeout_ms.to_string(),
                "--grace-ms".into(),
                config.grace_ms.to_string(),
            ])
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(io)?;
        let (stderr, stderr_ended) =
            drain_tail(child.stderr.take().expect("piped stderr"), STDERR_LIMIT);
        let mut stdout = child.stdout.take().expect("piped stdout");
        let child = Arc::new(Mutex::new(child));
        let state = Arc::new(Mutex::new(HelperState::default()));
        let (sender, receiver) = mpsc::channel();
        let (watch_state, watch_child) = (Arc::clone(&state), Arc::clone(&child));
        std::thread::spawn(move || {
            let first = read_first_frame(&mut stdout);
            let admitted = first.is_ok();
            let _ = sender.send(first);
            if !admitted {
                return;
            }
            // `handle.stdout.on('data')` after readiness.
            let mut buffer = [0u8; 1024];
            if matches!(stdout.read(&mut buffer), Ok(count) if count > 0) {
                helper_failed(
                    &watch_state,
                    &watch_child,
                    NativeError::new(
                        "NATIVE_PROTOCOL",
                        "Windows helper wrote unsolicited readiness data",
                    ),
                );
            }
        });
        let exited = |child: &Mutex<Child>| {
            child
                .lock()
                .expect("helper child")
                .try_wait()
                .ok()
                .flatten()
        };
        let exit_failure = |status: std::process::ExitStatus| {
            // Join the stderr tail within the remaining startup time; the startup signal
            // stays observed while an inherited stderr writer keeps the pipe open.
            loop {
                if signal.aborted() {
                    return startup_closed();
                }
                let slice = deadline
                    .saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(10));
                match stderr_ended.recv_timeout(slice) {
                    // The startup timer aborts the outstanding stderr wait
                    // (`native-runtime.ts:129`).
                    Err(mpsc::RecvTimeoutError::Timeout) if slice.is_zero() => {
                        return connect_timeout();
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    _ => break,
                }
            }
            let text = String::from_utf8_lossy(&stderr.lock().expect("stderr tail"))
                .trim()
                .to_owned();
            NativeError::new(
                "NATIVE_EXITED",
                &format!(
                    "Windows helper exited before readiness ({}): {}. Check Windows application-control policy and helper signing.",
                    status.code().map_or("null".into(), |c| c.to_string()),
                    if text.is_empty() { "no diagnostic output" } else { &text },
                ),
            )
        };
        // The startup signal is observed while waiting and checked again before the ready
        // helper is published (`native-runtime.ts:155`).
        let outcome = loop {
            if signal.aborted() {
                break Err(startup_closed());
            }
            let slice = deadline
                .saturating_duration_since(Instant::now())
                .min(Duration::from_millis(10));
            match receiver.recv_timeout(slice) {
                Ok(Ok((value, rest))) => {
                    break admit_started(&value, &rest, &key, &instance_id).and_then(|started| {
                        if signal.aborted() {
                            Err(startup_closed())
                        } else {
                            Ok(started)
                        }
                    })
                }
                Ok(Err(error)) if error.code == "NATIVE_EOF" => {
                    // EOF can precede process settlement and its final stderr.
                    break loop {
                        if signal.aborted() {
                            break Err(startup_closed());
                        }
                        if let Some(status) = exited(&child) {
                            break Err(exit_failure(status));
                        }
                        if Instant::now() >= deadline {
                            break Err(connect_timeout());
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    };
                }
                Ok(Err(error)) => break Err(error),
                Err(_) => {
                    if let Some(status) = exited(&child) {
                        break Err(exit_failure(status));
                    }
                    if Instant::now() >= deadline {
                        break Err(connect_timeout());
                    }
                }
            }
        };
        match outcome {
            Ok(started) => {
                let (watch_state, watch_child) = (Arc::clone(&state), Arc::clone(&child));
                std::thread::spawn(move || loop {
                    if watch_state.lock().expect("helper state").stopping {
                        return;
                    }
                    let status = watch_child.lock().expect("helper child").try_wait();
                    match status {
                        Ok(Some(status)) => {
                            helper_failed(
                                &watch_state,
                                &watch_child,
                                NativeError::new(
                                    "NATIVE_EXITED",
                                    &format!(
                                        "Windows helper stopped ({}, {}); select applications again",
                                        status.code().map_or("null".into(), |c| c.to_string()),
                                        "null"
                                    ),
                                ),
                            );
                            return;
                        }
                        Ok(None) => std::thread::sleep(Duration::from_millis(50)),
                        Err(_) => return,
                    }
                });
                Ok(Self {
                    child,
                    state,
                    started,
                    log_path,
                })
            }
            Err(error) => {
                let mut child = child.lock().expect("helper child");
                let _ = child.kill();
                let _ = child.wait();
                Err(error)
            }
        }
    }

    /// The process-level failure that closed this helper's Agents, if any.
    pub fn error(&self) -> Option<NativeError> {
        self.state.lock().expect("helper state").error.clone()
    }

    /// Register an admitted Agent channel so process failures close it.
    pub fn track(&self, channel: &WindowsChannel) {
        let mut state = self.state.lock().expect("helper state");
        match state.error.clone() {
            Some(error) => {
                drop(state);
                channel.shared.destroy(error);
            }
            None => state.channels.push(Arc::downgrade(&channel.shared)),
        }
    }

    /// Close stdin (the helper's parent-closure signal) and wait up to `grace` before killing.
    ///
    /// # Errors
    /// Process wait or kill failures.
    pub fn stop(self, grace: Duration) -> std::io::Result<std::process::ExitStatus> {
        self.state.lock().expect("helper state").stopping = true;
        drop(self.child.lock().expect("helper child").stdin.take());
        let deadline = Instant::now() + grace;
        let exited = loop {
            let mut child = self.child.lock().expect("helper child");
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) if Instant::now() >= deadline => {
                    break child.kill().and_then(|()| child.wait());
                }
                Ok(None) => {}
                Err(error) => break Err(error),
            }
            drop(child);
            std::thread::sleep(Duration::from_millis(10));
        };
        // Finalization (`native-runtime.ts:176`): every tracked Agent connection is destroyed,
        // since Agent pipes connect to the shared service independently of this launcher.
        let error = NativeError::new(
            "NATIVE_CLOSED",
            "Windows helper closed; select applications again",
        );
        let channels = {
            let mut state = self.state.lock().expect("helper state");
            let error = state.error.get_or_insert(error).clone();
            (error, std::mem::take(&mut state.channels))
        };
        for channel in channels.1.iter().filter_map(Weak::upgrade) {
            channel.destroy(channels.0.clone());
        }
        exited
    }
}

/// Agent connection state (`WindowsChannel`).
#[derive(Default)]
struct ChannelState {
    closing: bool,
    acknowledged: bool,
    ended: bool,
    error: Option<NativeError>,
}

/// Shutdown state shared by one owned pipe transport's halves.
struct TransportControl {
    shut: AtomicBool,
    in_flight: AtomicUsize,
    /// Cancels I/O blocked on the owned handle; safe to repeat.
    interrupt: Box<dyn Fn() + Send + Sync>,
    /// Closes the owned handle once in-flight I/O has returned, so the peer sees a
    /// disconnect even while the transport's halves are still referenced (`socket.destroy`).
    release: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl TransportControl {
    fn guard<T>(&self, op: impl FnOnce() -> std::io::Result<T>) -> std::io::Result<T> {
        let closed = || {
            std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "Windows pipe transport is closed",
            )
        };
        if self.shut.load(Ordering::SeqCst) {
            return Err(closed());
        }
        self.in_flight.fetch_add(1, Ordering::SeqCst);
        let outcome = if self.shut.load(Ordering::SeqCst) {
            Err(closed())
        } else {
            op()
        };
        self.in_flight.fetch_sub(1, Ordering::SeqCst);
        if self.shut.load(Ordering::SeqCst) {
            // The last operation to leave a shut transport completes its pending release.
            self.release_if_drained();
            return Err(closed());
        }
        outcome
    }

    /// Run the pending release once the transport is shut and no I/O is in flight. `shut`
    /// is set before any caller checks, and `guard` re-checks it after entering, so no
    /// operation can start on the handle once the count was seen at zero.
    fn release_if_drained(&self) {
        if !self.shut.load(Ordering::SeqCst) || self.in_flight.load(Ordering::SeqCst) > 0 {
            return;
        }
        let release = self.release.lock().expect("transport release").take();
        if let Some(release) = release {
            release();
        }
    }
}

/// Lasting shutdown of an owned pipe transport (`socket.destroy`): every later
/// read and write fails, and I/O already blocked is interrupted until it returns,
/// so a shutdown racing between two operations cannot leave the next one blocked.
#[derive(Clone)]
pub struct PipeShutdown {
    control: Arc<TransportControl>,
}

impl PipeShutdown {
    pub fn shutdown(&self) {
        if self.control.shut.swap(true, Ordering::SeqCst) {
            return;
        }
        (self.control.interrupt)();
        let control = Arc::clone(&self.control);
        std::thread::spawn(move || {
            let until = Instant::now() + Duration::from_secs(30);
            while control.in_flight.load(Ordering::SeqCst) > 0 && Instant::now() < until {
                (control.interrupt)();
                std::thread::sleep(Duration::from_millis(5));
            }
            // Never close a handle under I/O that has not returned: if some is still in
            // flight, the last operation to return completes the release instead.
            control.release_if_drained();
        });
    }

    pub fn is_shut(&self) -> bool {
        self.control.shut.load(Ordering::SeqCst)
    }
}

/// The read half of an owned pipe transport.
pub struct PipeReader {
    inner: Box<dyn Read + Send>,
    control: Arc<TransportControl>,
}

impl Read for PipeReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let inner = &mut self.inner;
        self.control.guard(|| inner.read(buf))
    }
}

/// The write half of an owned pipe transport.
pub struct PipeWriter {
    inner: Box<dyn Write + Send>,
    control: Arc<TransportControl>,
}

impl Write for PipeWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let inner = &mut self.inner;
        self.control.guard(|| inner.write(buf))
    }
    fn flush(&mut self) -> std::io::Result<()> {
        let inner = &mut self.inner;
        self.control.guard(|| inner.flush())
    }
}

/// Wrap owned stream halves and a repeatable interrupt into one transport.
pub fn pipe_transport(
    reader: impl Read + Send + 'static,
    writer: impl Write + Send + 'static,
    interrupt: impl Fn() + Send + Sync + 'static,
) -> (PipeReader, PipeWriter, PipeShutdown) {
    pipe_transport_releasing(reader, writer, interrupt, || {})
}

/// [`pipe_transport`] with `release`, run once by the first shutdown after in-flight I/O
/// returned: it closes the underlying handle.
pub fn pipe_transport_releasing(
    reader: impl Read + Send + 'static,
    writer: impl Write + Send + 'static,
    interrupt: impl Fn() + Send + Sync + 'static,
    release: impl FnOnce() + Send + 'static,
) -> (PipeReader, PipeWriter, PipeShutdown) {
    let control = Arc::new(TransportControl {
        shut: AtomicBool::new(false),
        in_flight: AtomicUsize::new(0),
        interrupt: Box::new(interrupt),
        release: Mutex::new(Some(Box::new(release))),
    });
    (
        PipeReader {
            inner: Box::new(reader),
            control: Arc::clone(&control),
        },
        PipeWriter {
            inner: Box::new(writer),
            control: Arc::clone(&control),
        },
        PipeShutdown { control },
    )
}

struct ChannelShared {
    state: Mutex<ChannelState>,
    changed: Condvar,
    transport: PipeShutdown,
    writer: Mutex<PipeWriter>,
}

impl ChannelShared {
    /// `socket.destroy(error)`.
    fn destroy(&self, error: NativeError) {
        {
            let mut state = self.state.lock().expect("channel state");
            state.error.get_or_insert(error);
            state.closing = true;
        }
        self.transport.shutdown();
        self.changed.notify_all();
    }
}

/// One Agent's admitted pipe: forwards operation bytes until `close`, then
/// waits for `{"type":"closed"}`; EOF without it is a cleanup failure.
pub struct WindowsChannel {
    shared: Arc<ChannelShared>,
    grace: Duration,
}

/// Operation bytes received after admission (the channel's `stdout`).
pub struct ChannelReader {
    chunks: mpsc::Receiver<Vec<u8>>,
    shared: Arc<ChannelShared>,
    pending: Vec<u8>,
}

impl Read for ChannelReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.pending.is_empty() {
            match self.chunks.recv() {
                Ok(chunk) => self.pending = chunk,
                Err(_) => {
                    let state = self.shared.state.lock().expect("channel state");
                    return match (&state.error, state.closing) {
                        (Some(error), _) => Err(std::io::Error::other(error.message.clone())),
                        _ => Ok(0),
                    };
                }
            }
        }
        let count = buf.len().min(self.pending.len());
        buf[..count].copy_from_slice(&self.pending[..count]);
        self.pending.drain(..count);
        Ok(count)
    }
}

/// Operation writes (the channel's `stdin`); refused once closing.
pub struct ChannelWriter {
    shared: Arc<ChannelShared>,
}

impl Write for ChannelWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.shared.state.lock().expect("channel state").closing {
            return Err(std::io::Error::other(
                "NATIVE_CLOSED: Native connection is closing",
            ));
        }
        self.shared
            .writer
            .lock()
            .expect("channel writer")
            .write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.shared.writer.lock().expect("channel writer").flush()
    }
}

impl WindowsChannel {
    /// Admit one Agent over an opened pipe. `connectTimeoutMs` (as `deadline`)
    /// covers the hello write and the ready read; expiry closes the transport
    /// and reports `NATIVE_CONNECT_TIMEOUT`.
    ///
    /// # Errors
    /// Handshake, identity and deadline failures.
    pub fn open(
        mut reader: PipeReader,
        mut writer: PipeWriter,
        transport: PipeShutdown,
        started: &Started,
        config: &WindowsCuaConfig,
        deadline: Instant,
    ) -> Result<(Self, ChannelReader, ChannelWriter), NativeError> {
        let (cancel_watchdog, watchdog) = mpsc::channel::<()>();
        let timed_out = Arc::new(AtomicBool::new(false));
        let (watch_transport, watch_timed_out) = (transport.clone(), Arc::clone(&timed_out));
        // The shutdown is lasting, so expiry between the hello write and the ready
        // read still fails the next operation instead of leaving it blocked.
        std::thread::spawn(move || {
            if let Err(mpsc::RecvTimeoutError::Timeout) =
                watchdog.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            {
                watch_timed_out.store(true, Ordering::SeqCst);
                watch_transport.shutdown();
            }
        });
        let handshake = writer
            .write_all(&hello_frame(started, config))
            .and_then(|()| writer.flush())
            .map_err(|e| NativeError::new("NATIVE_IO", &e.to_string()))
            .and_then(|()| read_first_frame(&mut reader))
            .and_then(|(value, rest)| admit_pipe_ready(&value, started).map(|()| rest));
        let _ = cancel_watchdog.send(());
        let rest = match handshake {
            Ok(rest) if !timed_out.load(Ordering::SeqCst) => rest,
            outcome => {
                transport.shutdown();
                return Err(match outcome {
                    Err(error) if !timed_out.load(Ordering::SeqCst) => error,
                    _ => NativeError::new(
                        "NATIVE_CONNECT_TIMEOUT",
                        "Windows native connection exceeded connectTimeoutMs; check helper diagnostics and Windows application-control policy",
                    ),
                });
            }
        };
        let shared = Arc::new(ChannelShared {
            state: Mutex::new(ChannelState::default()),
            changed: Condvar::new(),
            transport,
            writer: Mutex::new(writer),
        });
        let (sender, chunks) = mpsc::sync_channel::<Vec<u8>>(16);
        let reading = Arc::clone(&shared);
        std::thread::spawn(move || {
            let mut scanner = ClosedScanner::default();
            let mut receive = |chunk: &[u8]| -> bool {
                let closing = reading.state.lock().expect("channel state").closing;
                match scanner.receive(chunk, closing) {
                    ChunkVerdict::Unexpected => {
                        reading.destroy(NativeError::new(
                            "NATIVE_PROTOCOL",
                            "Unexpected Windows cleanup acknowledgement",
                        ));
                        false
                    }
                    ChunkVerdict::Acknowledged => {
                        reading.state.lock().expect("channel state").acknowledged = true;
                        true
                    }
                    ChunkVerdict::Forward => {
                        // A consumer that stops draining must not hold the reader: once the
                        // channel closes (or is destroyed), pending operation bytes are dropped
                        // and the reader keeps scanning for the cleanup acknowledgement.
                        let mut pending = chunk.to_vec();
                        loop {
                            match sender.try_send(pending) {
                                Ok(()) => return true,
                                Err(mpsc::TrySendError::Disconnected(_)) => return false,
                                Err(mpsc::TrySendError::Full(chunk)) => pending = chunk,
                            }
                            let state = reading.state.lock().expect("channel state");
                            if state.closing || state.error.is_some() {
                                return true;
                            }
                            let _ = reading
                                .changed
                                .wait_timeout(state, Duration::from_millis(10))
                                .expect("channel state");
                        }
                    }
                }
            };
            let mut open = rest.is_empty() || receive(&rest);
            let mut buffer = vec![0u8; 64 * 1024];
            while open {
                match reader.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(count) => open = receive(&buffer[..count]),
                }
            }
            reading.state.lock().expect("channel state").ended = true;
            reading.changed.notify_all();
        });
        let channel = Self {
            shared: Arc::clone(&shared),
            grace: Duration::from_millis(config.grace_ms),
        };
        let reader = ChannelReader {
            chunks,
            shared: Arc::clone(&shared),
            pending: Vec::new(),
        };
        Ok((channel, reader, ChannelWriter { shared }))
    }

    /// Stop writes and request native cleanup; the pipe is destroyed after `graceMs` without acknowledgement.
    /// The grace watchdog is armed before the close frame is written, and the write runs on its
    /// own thread, so a congested writer can neither block `close` nor delay the grace period.
    pub fn close(&self) {
        {
            let mut state = self.shared.state.lock().expect("channel state");
            if state.closing {
                return;
            }
            state.closing = true;
        }
        self.shared.changed.notify_all();
        let deadline = Instant::now() + self.grace;
        let watching = Arc::clone(&self.shared);
        std::thread::spawn(move || {
            let mut state = watching.state.lock().expect("channel state");
            while !state.ended && !state.acknowledged {
                let wait = deadline.saturating_duration_since(Instant::now());
                if wait.is_zero() {
                    drop(state);
                    watching.destroy(NativeError::new(
                        "NATIVE_CLEANUP",
                        "Windows pipe did not acknowledge cleanup",
                    ));
                    return;
                }
                state = watching
                    .changed
                    .wait_timeout(state, wait)
                    .expect("channel state")
                    .0;
            }
            drop(state);
            watching.transport.shutdown();
        });
        let writing = Arc::clone(&self.shared);
        std::thread::spawn(move || {
            let written = {
                let mut writer = writing.writer.lock().expect("channel writer");
                writer.write_all(CLOSE_FRAME).and_then(|()| writer.flush())
            };
            if written.is_err() && !writing.transport.is_shut() {
                writing.destroy(NativeError::new(
                    "NATIVE_IO",
                    "Writing the Windows close request failed",
                ));
            }
        });
    }

    /// `waitForClose`: completes after the pipe ends; only the native cleanup frame counts as success.
    ///
    /// # Errors
    /// `NATIVE_CLEANUP` when the pipe ended without acknowledgement.
    pub fn wait_for_close(&self) -> Result<(), NativeError> {
        let mut state = self.shared.state.lock().expect("channel state");
        while !state.ended {
            state = self.shared.changed.wait(state).expect("channel state");
        }
        if state.acknowledged {
            Ok(())
        } else {
            Err(NativeError::new(
                "NATIVE_CLEANUP",
                "Windows pipe ended without native cleanup acknowledgement",
            ))
        }
    }

    /// The failure that destroyed this pipe, if any.
    pub fn error(&self) -> Option<NativeError> {
        self.shared
            .state
            .lock()
            .expect("channel state")
            .error
            .clone()
    }
}

/// Whether `endpoint` names a local named pipe (`\\.\pipe\<name>`, no further separators).
pub fn is_local_pipe_name(endpoint: &str) -> bool {
    endpoint
        .strip_prefix(r"\\.\pipe\")
        .is_some_and(|name| !name.is_empty() && !name.contains(['\\', '/', '\0']))
}

/// Open the helper's named pipe for overlapped (duplex) I/O; refuses other namespaces and
/// any handle that is not a pipe before writing. Use the handle only through [`owned_pipe`]:
/// overlapped handles need per-operation `OVERLAPPED` state.
///
/// # Errors
/// Invalid endpoint, open failure, or a non-pipe handle.
#[cfg(windows)]
pub fn connect_pipe(endpoint: &str) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileType, FILE_FLAG_OVERLAPPED, FILE_TYPE_PIPE,
    };
    if !is_local_pipe_name(endpoint) {
        return Err(std::io::Error::other(
            "Windows helper announced a non-pipe endpoint",
        ));
    }
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(FILE_FLAG_OVERLAPPED)
        .open(endpoint)?;
    // SAFETY: the handle is owned by `file` and valid for this call.
    if unsafe { GetFileType(file.as_raw_handle() as _) } != FILE_TYPE_PIPE {
        return Err(std::io::Error::other(
            "Windows helper endpoint is not a named pipe",
        ));
    }
    Ok(file)
}

/// Overlapped I/O on a pipe handle opened with `FILE_FLAG_OVERLAPPED`: a pending read on
/// one half does not serialize a write on the other, unlike synchronous handle I/O.
#[cfg(windows)]
mod overlapped {
    use std::fs::File;
    use std::os::windows::io::AsRawHandle;
    use std::sync::Arc;

    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_BROKEN_PIPE, ERROR_HANDLE_EOF, ERROR_IO_PENDING,
        ERROR_PIPE_NOT_CONNECTED, HANDLE,
    };
    use windows_sys::Win32::Storage::FileSystem::{ReadFile, WriteFile};
    use windows_sys::Win32::System::Threading::CreateEventW;
    use windows_sys::Win32::System::IO::{GetOverlappedResult, OVERLAPPED};

    /// A manual-reset event owned by one half; each half has its own.
    struct Event(HANDLE);
    // SAFETY: an event handle may be used and closed from any thread.
    unsafe impl Send for Event {}
    impl Drop for Event {
        fn drop(&mut self) {
            // SAFETY: the event was created by `Half::new` and is closed once.
            unsafe { CloseHandle(self.0) };
        }
    }

    /// The pipe handle: halves use the raw value inside the transport's in-flight guard;
    /// `release` closes it by dropping the file.
    pub(super) struct PipeHandle {
        pub(super) raw: usize,
        pub(super) file: std::sync::Mutex<Option<File>>,
    }

    impl PipeHandle {
        pub(super) fn new(file: File) -> Self {
            Self {
                raw: file.as_raw_handle() as usize,
                file: std::sync::Mutex::new(Some(file)),
            }
        }
    }

    pub(super) struct Half {
        handle: Arc<PipeHandle>,
        event: Event,
    }

    impl Half {
        pub(super) fn new(handle: Arc<PipeHandle>) -> std::io::Result<Self> {
            // SAFETY: default security, manual reset, initially unsignaled, unnamed.
            let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
            if event.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            Ok(Self {
                handle,
                event: Event(event),
            })
        }

        /// Issue one overlapped operation and wait for its completion. `CancelIoEx` on the
        /// handle completes it with `ERROR_OPERATION_ABORTED`.
        fn complete(
            &mut self,
            start: impl FnOnce(HANDLE, *mut OVERLAPPED) -> i32,
            eof_is_zero: bool,
        ) -> std::io::Result<usize> {
            if self
                .handle
                .file
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .is_none()
            {
                return Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe));
            }
            let handle = self.handle.raw as HANDLE;
            // SAFETY: OVERLAPPED is plain data; all-zero is its documented initial state.
            let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
            overlapped.hEvent = self.event.0;
            let eof = |code: u32| {
                eof_is_zero
                    && matches!(
                        code,
                        ERROR_BROKEN_PIPE | ERROR_HANDLE_EOF | ERROR_PIPE_NOT_CONNECTED
                    )
            };
            if start(handle, &mut overlapped) == 0 {
                // SAFETY: reads the calling thread's last error.
                let code = unsafe { GetLastError() };
                if eof(code) {
                    return Ok(0);
                }
                if code != ERROR_IO_PENDING {
                    return Err(std::io::Error::from_raw_os_error(code as i32));
                }
            }
            let mut transferred = 0u32;
            // SAFETY: `overlapped` and the caller's buffer outlive the operation: this call
            // waits (bWait = TRUE) until the operation completes or is cancelled.
            if unsafe { GetOverlappedResult(handle, &overlapped, &mut transferred, 1) } == 0 {
                // SAFETY: reads the calling thread's last error.
                let code = unsafe { GetLastError() };
                if eof(code) {
                    return Ok(0);
                }
                return Err(std::io::Error::from_raw_os_error(code as i32));
            }
            Ok(transferred as usize)
        }
    }

    impl std::io::Read for Half {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
            let ptr = buf.as_mut_ptr();
            // SAFETY: `ptr` is valid for `len` bytes until `complete` returns.
            self.complete(
                |handle, overlapped| unsafe {
                    ReadFile(handle, ptr, len, std::ptr::null_mut(), overlapped)
                },
                true,
            )
        }
    }

    impl std::io::Write for Half {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
            let ptr = buf.as_ptr();
            // SAFETY: `ptr` is valid for `len` bytes until `complete` returns.
            self.complete(
                |handle, overlapped| unsafe {
                    WriteFile(handle, ptr, len, std::ptr::null_mut(), overlapped)
                },
                false,
            )
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
}

/// Own an opened pipe (from [`connect_pipe`]) as a transport. Both halves issue overlapped
/// I/O with their own event, so a pending read never blocks a write. The interrupt cancels
/// I/O pending on the handle (`CancelIoEx`), and [`PipeShutdown`] repeats it until in-flight
/// operations return, then closes the handle so the shared service sees the disconnect
/// even while the channel is still referenced.
///
/// # Errors
/// Event creation failures.
#[cfg(windows)]
pub fn owned_pipe(file: std::fs::File) -> std::io::Result<(PipeReader, PipeWriter, PipeShutdown)> {
    let handle = Arc::new(overlapped::PipeHandle::new(file));
    let reader = overlapped::Half::new(Arc::clone(&handle))?;
    let writer = overlapped::Half::new(Arc::clone(&handle))?;
    let (interrupting, releasing) = (Arc::clone(&handle), handle);
    Ok(pipe_transport_releasing(
        reader,
        writer,
        move || {
            // Cancel under the lock that `release` takes the file with, and only while the
            // file is still owned: the handle value cannot be closed (and reused) meanwhile.
            let file = interrupting
                .file
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(file) = file.as_ref() {
                use std::os::windows::io::AsRawHandle;
                // SAFETY: `file` is open while the guard is held; CancelIoEx only cancels
                // I/O pending on it.
                unsafe {
                    windows_sys::Win32::System::IO::CancelIoEx(
                        file.as_raw_handle() as _,
                        std::ptr::null(),
                    );
                }
            }
        },
        move || {
            drop(
                releasing
                    .file
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .take(),
            );
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started() -> Started {
        Started {
            runtime_key: "key".into(),
            instance_id: "inst".into(),
            endpoint: r"\\.\pipe\x".into(),
            launcher_id: "inst".into(),
        }
    }

    #[test]
    fn admits_only_the_launched_identity() {
        let value = json!({"type": "ready", "protocol": 1, "endpoint": r"\\.\pipe\x", "pid": 4,
            "runtimeKey": "key", "instanceId": "inst", "launcherId": "inst"});
        assert_eq!(
            admit_started(&value, b"", "key", "inst").unwrap(),
            started()
        );
        assert_eq!(
            admit_started(&value, b"extra", "key", "inst")
                .unwrap_err()
                .message,
            "NATIVE_PROTOCOL: Windows helper readiness has another identity or unexpected output"
        );
        assert!(admit_started(&value, b"", "other", "inst").is_err());
        assert!(admit_started(&value, b"", "key", "other").is_err());
    }

    #[test]
    fn bounds_and_splits_the_first_frame() {
        let mut frame = FirstFrame::default();
        assert_eq!(frame.push(b"{\"a\"").unwrap(), None);
        assert_eq!(
            frame.push(b":1}\n{\"id\"").unwrap(),
            Some((json!({"a": 1}), b"{\"id\"".to_vec()))
        );
        let mut frame = FirstFrame::default();
        assert_eq!(
            frame.push(&[b'x'; 8193]).unwrap_err().message,
            "NATIVE_PROTOCOL: Native readiness exceeded its byte limit"
        );
        let mut frame = FirstFrame::default();
        assert_eq!(
            frame.push(&[255, 10]).unwrap_err().message,
            "NATIVE_PROTOCOL: Invalid native readiness frame"
        );
        assert_eq!(
            read_first_frame(&mut &b"{}"[..]).unwrap_err().code,
            "NATIVE_EOF"
        );
    }

    #[test]
    fn sends_hello_with_optional_diff_limit_and_checks_the_instance() {
        let mut config = WindowsCuaConfig::default();
        let hello: Value = serde_json::from_slice(&hello_frame(&started(), &config)).unwrap();
        assert_eq!(hello["type"], "hello");
        assert!(hello["config"].get("maxDiffNotifications").is_none());
        assert_eq!(hello["config"]["launchWaitMs"], 60_000);
        config.max_diff_notifications = Some(7);
        let hello: Value = serde_json::from_slice(&hello_frame(&started(), &config)).unwrap();
        assert_eq!(hello["config"]["maxDiffNotifications"], 7);
        let keys: Vec<_> = hello["config"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        assert_eq!(
            keys,
            [
                "maxRequestBytes",
                "maxResponseBytes",
                "axTimeoutMs",
                "textEventIntervalMs",
                "screenshotTimeoutMs",
                "timeoutMs",
                "graceMs",
                "pollIntervalMs",
                "launchWaitMs",
                "maxClickHoldMs",
                "maxDiffNotifications"
            ]
        );
        assert!(admit_pipe_ready(&json!({"type": "ready", "protocol": 1, "runtimeKey": "key", "instanceId": "inst", "extra": true}), &started()).is_ok());
        assert_eq!(
            admit_pipe_ready(&json!({"type": "ready", "protocol": 1, "runtimeKey": "key", "instanceId": "other"}), &started()).unwrap_err().message,
            "NATIVE_PROTOCOL: Windows pipe belongs to another helper instance"
        );
    }

    #[cfg(unix)]
    #[test]
    fn handshakes_over_a_stream_and_keeps_early_bytes() {
        let (mut agent, mut helper) = std::os::unix::net::UnixStream::pair().unwrap();
        let server = std::thread::spawn(move || {
            let (hello, _) = read_first_frame(&mut helper).unwrap();
            assert_eq!(hello["type"], "hello");
            helper.write_all(b"{\"type\":\"ready\",\"protocol\":1,\"runtimeKey\":\"key\",\"instanceId\":\"inst\"}\n{\"id\":\"early\",\"result\":true}\n").unwrap();
        });
        let rest = handshake(&mut agent, &started(), &WindowsCuaConfig::default()).unwrap();
        server.join().unwrap();
        assert_eq!(rest, b"{\"id\":\"early\",\"result\":true}\n");
    }

    #[cfg(unix)]
    mod channel {
        use super::*;
        use std::os::unix::net::UnixStream;

        const READY: &[u8] =
            b"{\"type\":\"ready\",\"protocol\":1,\"runtimeKey\":\"key\",\"instanceId\":\"inst\"}\n";

        pub(super) fn admitted(
            grace_ms: u64,
        ) -> (WindowsChannel, ChannelReader, ChannelWriter, UnixStream) {
            admitted_with(grace_ms, || {})
        }

        fn admitted_with(
            grace_ms: u64,
            release: impl FnOnce() + Send + 'static,
        ) -> (WindowsChannel, ChannelReader, ChannelWriter, UnixStream) {
            let (agent, mut helper) = UnixStream::pair().unwrap();
            let closing = agent.try_clone().unwrap();
            let server = std::thread::spawn(move || {
                let (hello, _) = read_first_frame(&mut helper).unwrap();
                assert_eq!(hello["type"], "hello");
                helper.write_all(READY).unwrap();
                helper
            });
            let config = WindowsCuaConfig {
                grace_ms,
                ..WindowsCuaConfig::default()
            };
            let (reader, writer, transport) = pipe_transport_releasing(
                agent.try_clone().unwrap(),
                agent,
                move || {
                    let _ = closing.shutdown(std::net::Shutdown::Both);
                },
                release,
            );
            let (channel, reader, writer) = WindowsChannel::open(
                reader,
                writer,
                transport,
                &started(),
                &config,
                Instant::now() + Duration::from_secs(5),
            )
            .unwrap();
            (channel, reader, writer, server.join().unwrap())
        }

        /// Run a test body with a 20 s budget so a lifecycle regression fails instead of hanging the run.
        fn within(body: impl FnOnce() + Send + 'static) {
            let (done, finished) = mpsc::channel();
            let worker = std::thread::spawn(move || {
                body();
                let _ = done.send(());
            });
            match finished.recv_timeout(Duration::from_secs(20)) {
                Ok(()) => worker.join().unwrap(),
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    std::panic::resume_unwind(worker.join().unwrap_err())
                }
                Err(mpsc::RecvTimeoutError::Timeout) => panic!("channel test exceeded 20 s"),
            }
        }

        fn read_line(stream: &mut UnixStream) -> Vec<u8> {
            let mut line = Vec::new();
            let mut byte = [0u8; 1];
            while stream.read(&mut byte).unwrap() == 1 {
                line.push(byte[0]);
                if byte[0] == b'\n' {
                    break;
                }
            }
            line
        }

        // native-runtime.spec.ts 'bounds a silent Agent handshake without sending desktop input'
        #[test]
        fn bounds_a_silent_handshake() {
            within(|| {
                let (agent, mut helper) = UnixStream::pair().unwrap();
                let closing = agent.try_clone().unwrap();
                let started_at = Instant::now();
                let (reader, writer, transport) =
                    pipe_transport(agent.try_clone().unwrap(), agent, move || {
                        let _ = closing.shutdown(std::net::Shutdown::Both);
                    });
                let error = WindowsChannel::open(
                    reader,
                    writer,
                    transport,
                    &started(),
                    &WindowsCuaConfig::default(),
                    Instant::now() + Duration::from_millis(100),
                )
                .err()
                .unwrap();
                assert_eq!(error.code, "NATIVE_CONNECT_TIMEOUT");
                assert!(started_at.elapsed() < Duration::from_secs(5));
                let hello: Value = serde_json::from_slice(&read_line(&mut helper)).unwrap();
                assert_eq!(hello["type"], "hello");
                assert!(read_line(&mut helper).is_empty(), "nothing after hello");
            });
        }

        // 'refuses EOF as evidence that native connection cleanup completed'
        #[test]
        fn refuses_eof_as_cleanup_acknowledgement() {
            within(|| {
                let (channel, _reader, mut writer, mut helper) = admitted(5000);
                channel.close();
                assert_eq!(read_line(&mut helper), CLOSE_FRAME);
                assert!(
                    writer.write_all(b"{}\n").is_err(),
                    "writes stop when closing"
                );
                helper.shutdown(std::net::Shutdown::Both).unwrap();
                let error = channel.wait_for_close().unwrap_err();
                assert!(error.message.contains("cleanup acknowledgement"));
            });
        }

        // 'recognizes fragmented cleanup controls without buffering operation payloads'
        #[test]
        fn forwards_fragments_and_accepts_a_fragmented_acknowledgement() {
            within(|| {
                let (channel, mut reader, _writer, mut helper) = admitted(5000);
                let mut buffer = [0u8; 64];
                for part in [
                    b"{\"id\":".as_slice(),
                    b"\"two\",\"result\":\"a long ",
                    b"fragmented operation payload",
                    b"\"}\n",
                ] {
                    helper.write_all(part).unwrap();
                    let count = reader.read(&mut buffer).unwrap();
                    assert_eq!(&buffer[..count], part);
                }
                channel.close();
                assert_eq!(read_line(&mut helper), CLOSE_FRAME);
                helper.write_all(b"{\"type\":").unwrap();
                helper.write_all(b"\"closed\"}\n").unwrap();
                helper.shutdown(std::net::Shutdown::Write).unwrap();
                channel.wait_for_close().unwrap();
            });
        }

        // Codex b3: a consumer that stops draining must not keep the reader blocked on the
        // chunk queue, or close could never observe the acknowledgement.
        #[test]
        fn close_completes_while_the_consumer_stops_draining() {
            within(|| {
                let (channel, _reader, _writer, mut helper) = admitted(5000);
                for index in 0..40 {
                    helper
                        .write_all(format!("{{\"id\":\"{index}\",\"result\":1}}\n").as_bytes())
                        .unwrap();
                    std::thread::sleep(Duration::from_millis(2));
                }
                let started_at = Instant::now();
                channel.close();
                assert_eq!(read_line(&mut helper), CLOSE_FRAME);
                helper.write_all(CLOSED_FRAME).unwrap();
                helper.shutdown(std::net::Shutdown::Write).unwrap();
                channel.wait_for_close().unwrap();
                assert!(started_at.elapsed() < Duration::from_secs(3));
            });
        }

        // 'rejects an unsolicited cleanup frame while an Agent is still active'
        #[test]
        fn rejects_an_unsolicited_cleanup_frame() {
            within(|| {
                let (channel, mut reader, _writer, mut helper) = admitted(5000);
                helper.write_all(CLOSED_FRAME).unwrap();
                let mut buffer = [0u8; 64];
                assert!(reader.read(&mut buffer).is_err());
                assert_eq!(channel.error().unwrap().code, "NATIVE_PROTOCOL");
                assert!(channel
                    .wait_for_close()
                    .unwrap_err()
                    .message
                    .contains("cleanup acknowledgement"));
            });
        }

        // Codex b4: a forced shutdown (protocol failure, grace expiry) closes the handle once,
        // while the channel and its halves are still referenced.
        #[test]
        fn forced_shutdown_releases_the_handle() {
            within(|| {
                for grace_expiry in [false, true] {
                    let released = Arc::new(AtomicUsize::new(0));
                    let counting = Arc::clone(&released);
                    let (channel, _reader, _writer, mut helper) =
                        admitted_with(if grace_expiry { 30 } else { 5000 }, move || {
                            counting.fetch_add(1, Ordering::SeqCst);
                        });
                    if grace_expiry {
                        channel.close();
                    } else {
                        helper.write_all(CLOSED_FRAME).unwrap();
                    }
                    assert!(channel.wait_for_close().is_err());
                    let until = Instant::now() + Duration::from_secs(5);
                    while released.load(Ordering::SeqCst) == 0 && Instant::now() < until {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    assert_eq!(released.load(Ordering::SeqCst), 1, "grace={grace_expiry}");
                    channel.close();
                    std::thread::sleep(Duration::from_millis(20));
                    assert_eq!(released.load(Ordering::SeqCst), 1);
                }
            });
        }

        #[test]
        fn destroys_a_pipe_that_never_acknowledges_within_grace() {
            within(|| {
                let (channel, _reader, _writer, _helper) = admitted(30);
                channel.close();
                assert!(channel.wait_for_close().is_err());
                assert_eq!(channel.error().unwrap().code, "NATIVE_CLEANUP");
            });
        }
    }

    /// A reader that blocks until interrupted; the interrupt only releases I/O
    /// already blocked (like `CancelIoEx`), not later reads.
    struct Blocking(Arc<(Mutex<u32>, Condvar)>);
    impl Read for Blocking {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            let (count, changed) = &*self.0;
            let seen = *count.lock().unwrap();
            let mut current = count.lock().unwrap();
            while *current == seen {
                current = changed.wait(current).unwrap();
            }
            Err(std::io::Error::from(std::io::ErrorKind::Interrupted))
        }
    }

    // Codex review: a shutdown racing between two operations must still fail the next
    // one, and I/O that starts blocking just after the first interrupt is released.
    #[test]
    fn pipe_transport_shutdown_is_lasting() {
        let signal = Arc::new((Mutex::new(0u32), Condvar::new()));
        let interrupting = Arc::clone(&signal);
        let (mut reader, mut writer, shutdown) =
            pipe_transport(Blocking(Arc::clone(&signal)), Vec::new(), move || {
                *interrupting.0.lock().unwrap() += 1;
                interrupting.1.notify_all();
            });
        let (done, finished) = mpsc::channel();
        std::thread::spawn(move || {
            let mut buffer = [0u8; 4];
            let _ = done.send(reader.read(&mut buffer).map_err(|e| e.kind()));
        });
        std::thread::sleep(Duration::from_millis(20));
        shutdown.shutdown();
        assert_eq!(
            finished.recv_timeout(Duration::from_secs(5)).unwrap(),
            Err(std::io::ErrorKind::BrokenPipe)
        );
        assert_eq!(
            writer.write(b"x").unwrap_err().kind(),
            std::io::ErrorKind::BrokenPipe
        );
        assert!(shutdown.is_shut());
    }

    // Codex b5: I/O that ignores the interrupt keeps the handle open only until it
    // returns; the last operation to leave completes the pending release, once.
    #[test]
    fn the_last_in_flight_operation_completes_the_release() {
        let (unblock, blocked) = mpsc::channel::<()>();
        struct Stuck(mpsc::Receiver<()>);
        impl Read for Stuck {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                let _ = self.0.recv();
                Ok(1)
            }
        }
        let released = Arc::new(AtomicUsize::new(0));
        let counting = Arc::clone(&released);
        let (mut reader, _writer, shutdown) = pipe_transport_releasing(
            Stuck(blocked),
            Vec::new(),
            || {},
            move || {
                counting.fetch_add(1, Ordering::SeqCst);
            },
        );
        let (done, finished) = mpsc::channel();
        std::thread::spawn(move || {
            let mut buffer = [0u8; 4];
            let _ = done.send(reader.read(&mut buffer).map_err(|e| e.kind()));
        });
        std::thread::sleep(Duration::from_millis(20));
        shutdown.shutdown();
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(
            released.load(Ordering::SeqCst),
            0,
            "never under in-flight I/O"
        );
        unblock.send(()).unwrap();
        assert_eq!(
            finished.recv_timeout(Duration::from_secs(5)).unwrap(),
            Err(std::io::ErrorKind::BrokenPipe)
        );
        assert_eq!(released.load(Ordering::SeqCst), 1);
        shutdown.shutdown();
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(released.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn runtime_key_uses_a_fixed_sha256_vector_and_rejects_relative_helpers() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("helper");
        std::fs::write(&path, b"abc").unwrap();
        assert_eq!(
            stream_runtime_key(
                &path,
                Instant::now() + Duration::from_secs(5),
                &StartupSignal::default()
            )
            .unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            stream_runtime_key(&path, Instant::now(), &StartupSignal::default())
                .unwrap_err()
                .code,
            "NATIVE_CONNECT_TIMEOUT"
        );
        let aborted = StartupSignal::default();
        aborted.abort();
        assert_eq!(
            stream_runtime_key(&path, Instant::now() + Duration::from_secs(5), &aborted)
                .unwrap_err()
                .code,
            "NATIVE_CLOSED"
        );
        let error = WindowsHelper::start(
            Path::new("relative/helper.exe"),
            dir.path(),
            &WindowsCuaConfig::default(),
            &StartupSignal::default(),
        )
        .err()
        .unwrap();
        assert_eq!(
            error.message,
            "NATIVE_CONFIG: Windows CUA helperPath must be absolute"
        );
        assert!(is_local_pipe_name(r"\\.\pipe\dsh-cua-1"));
        for bad in [
            r"C:\file",
            r"\\.\pipe\",
            r"\\.\pipe\a\b",
            r"\\server\pipe\x",
            "/tmp/x",
        ] {
            assert!(!is_local_pipe_name(bad), "{bad}");
        }
    }

    #[cfg(unix)]
    mod process {
        use super::*;
        use std::os::unix::fs::PermissionsExt;

        fn script(dir: &Path, body: &str) -> std::path::PathBuf {
            let path = dir.join("helper.sh");
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            path
        }

        fn config(connect_timeout_ms: u64) -> WindowsCuaConfig {
            WindowsCuaConfig {
                connect_timeout_ms,
                ..WindowsCuaConfig::default()
            }
        }

        const READY: &str = r#"printf '{"type":"ready","protocol":1,"endpoint":"pipe-x","runtimeKey":"%s","instanceId":"i","launcherId":"%s"}\n' "$5" "$3""#;

        // Codex b4: a clean stop destroys every tracked Agent channel (native-runtime.ts:176).
        #[test]
        fn stop_destroys_tracked_channels() {
            let dir = tempfile::tempdir().unwrap();
            let helper = script(dir.path(), &format!("{READY}\nexec cat >/dev/null"));
            let running = WindowsHelper::start(
                &helper,
                dir.path(),
                &config(5000),
                &StartupSignal::default(),
            )
            .unwrap();
            let (channel, _reader, _writer, _peer) = super::channel::admitted(5000);
            running.track(&channel);
            assert!(channel.error().is_none());
            running.stop(Duration::from_secs(5)).unwrap();
            let error = channel.error().unwrap();
            assert_eq!(
                (error.code.as_str(), error.message.as_str()),
                (
                    "NATIVE_CLOSED",
                    "NATIVE_CLOSED: Windows helper closed; select applications again"
                )
            );
        }

        #[test]
        fn bounds_a_silent_startup_that_keeps_stdout_open() {
            let dir = tempfile::tempdir().unwrap();
            let helper = script(dir.path(), "exec sleep 30");
            let started_at = Instant::now();
            let error =
                WindowsHelper::start(&helper, dir.path(), &config(150), &StartupSignal::default())
                    .err()
                    .unwrap();
            assert_eq!(error.code, "NATIVE_CONNECT_TIMEOUT");
            assert!(started_at.elapsed() < Duration::from_secs(10));
        }

        // Codex b3: the startup signal is observed after spawn, so disposal does not wait for
        // the connect deadline and no ready helper is published afterwards.
        #[test]
        fn startup_abort_stops_waiting_for_a_spawned_helper() {
            let dir = tempfile::tempdir().unwrap();
            let helper = script(dir.path(), "exec sleep 30");
            let signal = StartupSignal::default();
            let aborting = signal.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(100));
                aborting.abort();
            });
            let started_at = Instant::now();
            let error = WindowsHelper::start(&helper, dir.path(), &config(10_000), &signal)
                .err()
                .unwrap();
            assert_eq!(error.code, "NATIVE_CLOSED");
            assert!(started_at.elapsed() < Duration::from_secs(5));

            let ready = script(dir.path(), &format!("{READY}\nexec sleep 30"));
            let aborted = StartupSignal::default();
            let racing = aborted.clone();
            // Abort between spawn and readiness: the ready line must not publish a helper.
            let outcome = std::thread::spawn(move || {
                WindowsHelper::start(&ready, std::path::Path::new("/"), &config(10_000), &racing)
            });
            aborted.abort();
            assert!(outcome.join().unwrap().is_err());
        }

        #[test]
        fn reports_the_stderr_tail_of_an_early_exit() {
            let dir = tempfile::tempdir().unwrap();
            let helper = script(dir.path(), "echo 'blocked by policy' >&2; exit 3");
            let error = WindowsHelper::start(
                &helper,
                dir.path(),
                &config(5000),
                &StartupSignal::default(),
            )
            .err()
            .unwrap();
            assert_eq!(
                error.message,
                "NATIVE_EXITED: Windows helper exited before readiness (3): blocked by policy. Check Windows application-control policy and helper signing."
            );
        }

        // Codex b5: an inherited stderr writer that outlives the helper holds the tail wait
        // only until the startup deadline, which then reports the connect timeout
        // (native-runtime.ts:129).
        #[test]
        fn an_inherited_stderr_writer_ends_at_the_startup_deadline() {
            let dir = tempfile::tempdir().unwrap();
            let helper = script(dir.path(), "sleep 5 >/dev/null </dev/null &\nexit 3");
            let started_at = Instant::now();
            let error =
                WindowsHelper::start(&helper, dir.path(), &config(300), &StartupSignal::default())
                    .err()
                    .unwrap();
            assert_eq!(error.code, "NATIVE_CONNECT_TIMEOUT");
            assert!(started_at.elapsed() < Duration::from_secs(4));
        }

        #[test]
        fn admits_readiness_and_rejects_later_unsolicited_output() {
            let dir = tempfile::tempdir().unwrap();
            let helper = script(
                dir.path(),
                &format!("{READY}\nsleep 0.2\necho unexpected\nexec sleep 30"),
            );
            let started = WindowsHelper::start(
                &helper,
                dir.path(),
                &config(5000),
                &StartupSignal::default(),
            )
            .unwrap();
            assert_eq!(started.started.instance_id, "i");
            let deadline = Instant::now() + Duration::from_secs(5);
            while started.error().is_none() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(10));
            }
            assert_eq!(
                started.error().unwrap().message,
                "NATIVE_PROTOCOL: Windows helper wrote unsolicited readiness data"
            );
            started.stop(Duration::from_millis(100)).unwrap();
        }
    }

    // 'recognizes fragmented cleanup controls without buffering operation payloads'
    #[test]
    fn recognizes_fragmented_cleanup_acknowledgements() {
        let mut scanner = ClosedScanner::default();
        assert_eq!(
            scanner.receive(b"{\"id\":\"a\",\"result\":1}\n", false),
            ChunkVerdict::Forward
        );
        assert_eq!(scanner.receive(b"{\"type\":", true), ChunkVerdict::Forward);
        assert_eq!(
            scanner.receive(b"\"closed\"}\n", true),
            ChunkVerdict::Acknowledged
        );
        let mut scanner = ClosedScanner::default();
        assert_eq!(
            scanner.receive(CLOSED_FRAME, false),
            ChunkVerdict::Unexpected
        );
        let mut scanner = ClosedScanner::default();
        assert_eq!(
            scanner.receive(&[b"x".repeat(40), b"\"closed\"}\n".to_vec()].concat(), true),
            ChunkVerdict::Forward
        );
    }
}
