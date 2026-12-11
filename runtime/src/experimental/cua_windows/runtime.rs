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
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{json, Map, Value};

use super::config::WindowsCuaConfig;
use super::host::runtime_key;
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

/// Run the Agent handshake over an open pipe; returns bytes already read past `ready`.
///
/// # Errors
/// IO and handshake refusals.
pub fn handshake<S: Read + Write>(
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

/// The shared helper process of one Host.
pub struct WindowsHelper {
    pub child: Child,
    pub started: Started,
    pub log_path: std::path::PathBuf,
}

impl WindowsHelper {
    /// Launch `--serve` and wait for its readiness within `connectTimeoutMs`.
    ///
    /// # Errors
    /// Launch, readiness and identity failures; the child is killed on failure.
    pub fn start(
        helper_path: &Path,
        cwd: &Path,
        config: &WindowsCuaConfig,
    ) -> Result<Self, NativeError> {
        let io = |e: std::io::Error| NativeError::new("NATIVE_IO", &e.to_string());
        let helper_path = dunce::canonicalize(helper_path).map_err(io)?;
        let log_path = helper_path.with_file_name("dsh-cua-windows.log");
        let key = runtime_key(&std::fs::read(&helper_path).map_err(io)?);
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
        let mut stdout = child.stdout.take().expect("piped stdout");
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(read_first_frame(&mut stdout).map(|frame| (frame, stdout)));
        });
        let outcome = match receiver.recv_timeout(Duration::from_millis(config.connect_timeout_ms)) {
            Ok(Ok(((value, rest), _stdout))) => admit_started(&value, &rest, &key, &instance_id),
            Ok(Err(error)) if error.code == "NATIVE_EOF" => {
                let status = child.wait().ok().and_then(|s| s.code());
                let mut diagnostic = String::new();
                if let Some(mut stderr) = child.stderr.take() {
                    let _ = stderr.read_to_string(&mut diagnostic);
                }
                let diagnostic = diagnostic.trim();
                Err(NativeError::new(
                    "NATIVE_EXITED",
                    &format!(
                        "Windows helper exited before readiness ({}): {}. Check Windows application-control policy and helper signing.",
                        status.map_or("null".into(), |c| c.to_string()),
                        if diagnostic.is_empty() { "no diagnostic output" } else { diagnostic },
                    ),
                ))
            }
            Ok(Err(error)) => Err(error),
            Err(_) => Err(NativeError::new(
                "NATIVE_CONNECT_TIMEOUT",
                "Windows helper did not become ready before connectTimeoutMs; check helper diagnostics and Windows application-control policy",
            )),
        };
        match outcome {
            Ok(started) => Ok(Self {
                child,
                started,
                log_path,
            }),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                Err(error)
            }
        }
    }

    /// Close stdin (the helper's parent-closure signal) and wait up to `grace` before killing.
    pub fn stop(mut self, grace: Duration) -> std::io::Result<std::process::ExitStatus> {
        drop(self.child.stdin.take());
        let deadline = std::time::Instant::now() + grace;
        loop {
            if let Some(status) = self.child.try_wait()? {
                return Ok(status);
            }
            if std::time::Instant::now() >= deadline {
                self.child.kill()?;
                return self.child.wait();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// Open the helper's named pipe as a byte stream (Windows only).
///
/// # Errors
/// The pipe cannot be opened.
#[cfg(windows)]
pub fn connect_pipe(endpoint: &str) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(endpoint)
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
