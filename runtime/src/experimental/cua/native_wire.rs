//! The JSONL wire of `NativeClient` (`src/native-client.ts`): one Agent's
//! ordered connection to the native helper.
//!
//! [`NativeWire`] is the sans-IO core (request framing and limits, reply and
//! diagnostic parsing, the single active request, failure latching and the
//! bounded screenshot diagnostic buffer). [`NativeConnection`] drives it over
//! any byte stream pair with the original's deadlines: the operation timeout
//! sends `{"type":"cancel","id"}` and waits `graceMs` for the helper to
//! acknowledge before the connection is declared failed.

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

use super::coordinates::js_number;
use super::native_error::NativeError;

const SCREENSHOT_PREFIX: &str = "[cua-screenshot] ";
const DIAGNOSTIC_BUFFER_BYTES: usize = 8192;

/// Request or Host-only cleanup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestKind {
    Request,
    Cleanup,
}

/// Outcome of the active request, produced by [`NativeWire::receive`] or [`NativeWire::fail`].
#[derive(Clone, Debug, PartialEq)]
pub enum WireOutcome {
    Resolved { id: String, result: Value },
    Rejected { id: String, error: NativeError },
}

#[derive(Debug)]
struct Active {
    kind: RequestKind,
    id: String,
}

/// Sans-IO state of one native connection.
#[derive(Debug)]
pub struct NativeWire {
    max_request_bytes: usize,
    max_response_bytes: usize,
    buffered: Vec<u8>,
    failure: Option<NativeError>,
    active: Option<Active>,
    diagnostics: VecDeque<String>,
    diagnostic_bytes: usize,
    discarded_diagnostics: bool,
}

impl NativeWire {
    pub fn new(max_request_bytes: usize, max_response_bytes: usize) -> Self {
        Self {
            max_request_bytes,
            max_response_bytes,
            buffered: Vec::new(),
            failure: None,
            active: None,
            diagnostics: VecDeque::new(),
            diagnostic_bytes: 0,
            discarded_diagnostics: false,
        }
    }

    pub fn failure(&self) -> Option<&NativeError> {
        self.failure.as_ref()
    }

    pub fn active_id(&self) -> Option<&str> {
        self.active.as_ref().map(|a| a.id.as_str())
    }

    /// Start one operation and return its frame (`send` up to the write).
    ///
    /// # Errors
    /// The latched failure, `NATIVE_BUSY`, or `NATIVE_REQUEST_LIMIT` (which
    /// fails the connection for a cleanup).
    pub fn begin(
        &mut self,
        kind: RequestKind,
        id: &str,
        method: &str,
        params: &Map<String, Value>,
    ) -> Result<Vec<u8>, NativeError> {
        if let Some(failure) = &self.failure {
            return Err(failure.clone());
        }
        if self.active.is_some() {
            return Err(NativeError::new(
                "NATIVE_BUSY",
                "Await native operations sequentially",
            ));
        }
        self.diagnostics.clear();
        self.diagnostic_bytes = 0;
        self.discarded_diagnostics = false;
        let mut frame = serde_json::to_vec(&json!({"id": id, "method": method, "params": params}))
            .expect("JSON values serialize");
        frame.push(b'\n');
        if frame.len() > self.max_request_bytes {
            let error = NativeError::new(
                "NATIVE_REQUEST_LIMIT",
                "Request exceeded the configured byte limit before dispatch",
            );
            if kind == RequestKind::Cleanup {
                self.fail(error.clone());
            }
            return Err(error);
        }
        self.active = Some(Active {
            kind,
            id: id.to_owned(),
        });
        Ok(frame)
    }

    /// The cancellation frame for the active request.
    pub fn cancel_frame(id: &str) -> Vec<u8> {
        let mut frame = serde_json::to_vec(&json!({"type": "cancel", "id": id})).expect("JSON");
        frame.push(b'\n');
        frame
    }

    /// Latch a failure; rejects the active operation with it.
    pub fn fail(&mut self, error: NativeError) -> Option<WireOutcome> {
        if self.failure.is_some() {
            return None;
        }
        self.failure = Some(error.clone());
        self.buffered.clear();
        self.active.take().map(|active| WireOutcome::Rejected {
            id: active.id,
            error,
        })
    }

    /// Feed received bytes; returns settled operations in order.
    pub fn receive(&mut self, chunk: &[u8]) -> Vec<WireOutcome> {
        let mut outcomes = Vec::new();
        let mut offset = 0;
        while offset < chunk.len() && self.failure.is_none() {
            let newline = chunk[offset..]
                .iter()
                .position(|&b| b == b'\n')
                .map(|i| offset + i);
            let end = newline.map_or(chunk.len(), |n| n + 1);
            let piece = &chunk[offset..end];
            if self.buffered.len() + piece.len() > self.max_response_bytes {
                outcomes.extend(self.fail(NativeError::new(
                    "NATIVE_RESPONSE_LIMIT",
                    "Helper response exceeded the configured byte limit",
                )));
                return outcomes;
            }
            self.buffered.extend_from_slice(piece);
            if newline.is_some() {
                outcomes.extend(self.receive_frame());
            }
            offset = end;
        }
        outcomes
    }

    fn receive_frame(&mut self) -> Vec<WireOutcome> {
        let frame = std::mem::take(&mut self.buffered);
        match self.parse_frame(&frame[..frame.len() - 1]) {
            Ok(outcomes) => outcomes,
            Err(()) => self
                .fail(NativeError::new(
                    "NATIVE_PROTOCOL",
                    "Helper returned an invalid response; acquire fresh application handles",
                ))
                .into_iter()
                .collect(),
        }
    }

    fn parse_frame(&mut self, line: &[u8]) -> Result<Vec<WireOutcome>, ()> {
        let text = std::str::from_utf8(line).map_err(|_| ())?;
        let value: Value = serde_json::from_str(text).map_err(|_| ())?;
        let object = value.as_object().ok_or(())?;
        let keys: Vec<&str> = object.keys().map(String::as_str).collect();
        let id = object.get("id").and_then(Value::as_str);
        let reply = match (id, keys.len()) {
            (Some(id), 2) if object.contains_key("result") => {
                Some((id, Ok(object["result"].clone())))
            }
            (Some(id), 2) if object.contains_key("error") => {
                let error = object["error"].as_object().ok_or(())?;
                let code = error
                    .get("code")
                    .and_then(Value::as_str)
                    .filter(|c| !c.is_empty());
                let message = error.get("message").and_then(Value::as_str);
                match (code, message, error.len()) {
                    (Some(code), Some(message), 2) => {
                        Some((id, Err(NativeError::new(code, message))))
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        let Some((id, reply)) = reply else {
            self.retain_diagnostic(object)?;
            return Ok(Vec::new());
        };
        let active = match self.active.take() {
            Some(active) if active.id == id => active,
            other => {
                self.active = other;
                return Err(());
            }
        };
        Ok(match reply {
            Ok(result) => vec![WireOutcome::Resolved {
                id: active.id,
                result,
            }],
            Err(error) => {
                if active.kind == RequestKind::Cleanup || error.code == "NATIVE_RESPONSE_LIMIT" {
                    self.fail(error.clone());
                }
                vec![WireOutcome::Rejected {
                    id: active.id,
                    error,
                }]
            }
        })
    }

    /// Diagnostic frames: `{type:'diagnostic', requestId, stage, elapsedMs, errorCode?}`.
    fn retain_diagnostic(&mut self, object: &Map<String, Value>) -> Result<(), ()> {
        if object.get("type").and_then(Value::as_str) != Some("diagnostic") {
            return Err(());
        }
        let request_id = object.get("requestId").and_then(Value::as_str).ok_or(())?;
        let stage = object.get("stage").and_then(Value::as_str).ok_or(())?;
        let elapsed = object
            .get("elapsedMs")
            .and_then(Value::as_f64)
            .filter(|e| *e >= 0.0)
            .ok_or(())?;
        let error_code = match object.get("errorCode") {
            None => None,
            Some(Value::String(code)) => Some(code.as_str()),
            Some(_) => return Err(()),
        };
        if Some(request_id) != self.active_id() {
            return Ok(());
        }
        let mut record = Map::new();
        record.insert("requestId".into(), request_id.into());
        record.insert("stage".into(), stage.into());
        record.insert("elapsedMs".into(), js_number(elapsed));
        if let Some(code) = error_code {
            record.insert("errorCode".into(), code.into());
        }
        let line = format!("{SCREENSHOT_PREFIX}{}", Value::Object(record));
        self.diagnostic_bytes += line.len();
        self.diagnostics.push_back(line);
        while self.diagnostic_bytes > DIAGNOSTIC_BUFFER_BYTES {
            let discarded = self
                .diagnostics
                .pop_front()
                .expect("bytes belong to retained records");
            self.diagnostic_bytes -= discarded.len();
            self.discarded_diagnostics = true;
        }
        Ok(())
    }

    /// The retained screenshot diagnostics of the current request.
    pub fn screenshot_diagnostics(&self) -> String {
        let mut records: Vec<&str> = self.diagnostics.iter().map(String::as_str).collect();
        if self.discarded_diagnostics {
            records.insert(0, "[Earlier screenshot diagnostic records were discarded from the bounded diagnostic buffer.]");
        }
        records.join("\n")
    }
}

/// Deadlines of one connection (`NativeClientConfig`).
#[derive(Clone, Copy, Debug)]
pub struct NativeDeadlines {
    pub timeout: Duration,
    pub screenshot_timeout: Duration,
    pub grace: Duration,
}

/// A blocking connection over a reader (moved to a thread) and a writer.
pub struct NativeConnection<W: Write> {
    wire: NativeWire,
    writer: W,
    incoming: mpsc::Receiver<std::io::Result<Vec<u8>>>,
    deadlines: NativeDeadlines,
}

impl<W: Write> NativeConnection<W> {
    pub fn new<R: Read + Send + 'static>(
        mut reader: R,
        writer: W,
        max_request_bytes: usize,
        max_response_bytes: usize,
        deadlines: NativeDeadlines,
    ) -> Self {
        let (sender, incoming) = mpsc::channel();
        std::thread::spawn(move || {
            let mut buffer = vec![0u8; 64 * 1024];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => {
                        if sender.send(Ok(buffer[..count].to_vec())).is_err() {
                            break;
                        }
                    }
                    Err(error) => {
                        let _ = sender.send(Err(error));
                        break;
                    }
                }
            }
        });
        Self {
            wire: NativeWire::new(max_request_bytes, max_response_bytes),
            writer,
            incoming,
            deadlines,
        }
    }

    pub fn wire(&self) -> &NativeWire {
        &self.wire
    }

    fn fail(&mut self, error: NativeError) {
        self.wire.fail(error);
    }

    /// One operation; `kind` selects the cleanup failure rules.
    ///
    /// # Errors
    /// Native refusals keep the connection; transport failures latch it.
    pub fn request(
        &mut self,
        kind: RequestKind,
        method: &str,
        params: &Map<String, Value>,
    ) -> Result<Value, NativeError> {
        let id = uuid::Uuid::new_v4().to_string();
        let frame = self.wire.begin(kind, &id, method, params)?;
        if let Err(error) = self
            .writer
            .write_all(&frame)
            .and_then(|()| self.writer.flush())
        {
            self.fail(NativeError::new(
                "NATIVE_IO",
                &format!("Writing a helper request failed: {error}"),
            ));
        }
        let timeout = if method == "screenshot" {
            self.deadlines
                .timeout
                .min(self.deadlines.screenshot_timeout)
        } else {
            self.deadlines.timeout
        };
        let mut deadline = Instant::now() + timeout;
        let mut interruption: Option<NativeError> = None;
        let outcome = loop {
            if let Some(failure) = self.wire.failure() {
                break Err(failure.clone());
            }
            let wait = deadline.saturating_duration_since(Instant::now());
            match self.incoming.recv_timeout(wait) {
                Ok(Ok(bytes)) => {
                    if let Some(outcome) = self.wire.receive(&bytes).into_iter().find(|o| match o {
                        WireOutcome::Resolved { id: r, .. }
                        | WireOutcome::Rejected { id: r, .. } => *r == id,
                    }) {
                        break match outcome {
                            WireOutcome::Resolved { result, .. } => Ok(result),
                            WireOutcome::Rejected { error, .. } => Err(error),
                        };
                    }
                }
                Ok(Err(error)) => self.fail(NativeError::new(
                    "NATIVE_IO",
                    &format!("Native connection failed: {error}"),
                )),
                Err(mpsc::RecvTimeoutError::Disconnected) => self.fail(NativeError::new(
                    "NATIVE_EOF",
                    "Native connection ended; acquire fresh application handles",
                )),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if interruption.is_some() {
                        self.fail(NativeError::new(
                            "NATIVE_CLEANUP",
                            "Native operation did not acknowledge cancellation; acquire fresh application handles",
                        ));
                        continue;
                    }
                    let error = NativeError::new(
                        "NATIVE_TIMEOUT",
                        &format!("Operation exceeded {}ms", timeout.as_millis()),
                    );
                    if kind == RequestKind::Cleanup {
                        self.fail(error);
                        continue;
                    }
                    interruption = Some(error);
                    deadline = Instant::now() + self.deadlines.grace;
                    if let Err(failure) = self
                        .writer
                        .write_all(&NativeWire::cancel_frame(&id))
                        .and_then(|()| self.writer.flush())
                    {
                        self.fail(NativeError::new(
                            "NATIVE_IO",
                            &format!("Sending native cancellation failed: {failure}"),
                        ));
                    }
                }
            }
        };
        let outcome = match (outcome, interruption) {
            (Ok(_), Some(interruption)) => Err(interruption),
            (Err(error), Some(interruption))
                if self.wire.failure().is_none() || error == interruption =>
            {
                Err(interruption)
            }
            (outcome, _) => outcome,
        };
        let mut outcome = outcome;
        if let (true, Err(error)) = (method == "screenshot", &mut outcome) {
            let diagnostics = self.wire.screenshot_diagnostics();
            if !diagnostics.is_empty() {
                error
                    .message
                    .push_str(&format!("\nScreenshot diagnostics:\n{diagnostics}"));
            }
        }
        if let (RequestKind::Cleanup, Err(error)) = (kind, &outcome) {
            self.fail(NativeError::new(
                "NATIVE_CLEANUP",
                &format!(
                    "Native resource cleanup failed; acquire fresh application handles: {}",
                    error.message
                ),
            ));
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Map<String, Value> {
        Map::new()
    }

    #[test]
    fn frames_requests_and_settles_matching_replies() {
        let mut wire = NativeWire::new(1024, 1024);
        let frame = wire
            .begin(RequestKind::Request, "a", "listApps", &params())
            .unwrap();
        assert_eq!(
            frame,
            b"{\"id\":\"a\",\"method\":\"listApps\",\"params\":{}}\n"
        );
        assert_eq!(
            wire.begin(RequestKind::Request, "b", "listApps", &params())
                .unwrap_err()
                .message,
            "NATIVE_BUSY: Await native operations sequentially"
        );
        assert!(wire.receive(b"{\"id\":\"a\",\"res").is_empty());
        assert_eq!(
            wire.receive(b"ult\":[1]}\n"),
            [WireOutcome::Resolved {
                id: "a".into(),
                result: json!([1])
            }]
        );
        wire.begin(RequestKind::Request, "c", "click", &params())
            .unwrap();
        assert_eq!(
            wire.receive(
                b"{\"id\":\"c\",\"error\":{\"code\":\"STALE_SNAPSHOT\",\"message\":\"m\"}}\n"
            ),
            [WireOutcome::Rejected {
                id: "c".into(),
                error: NativeError::new("STALE_SNAPSHOT", "m")
            }]
        );
        assert!(
            wire.failure().is_none(),
            "native refusals keep the connection"
        );
    }

    #[test]
    fn latches_protocol_and_limit_failures() {
        let mut wire = NativeWire::new(1024, 1024);
        wire.begin(RequestKind::Request, "a", "x", &params())
            .unwrap();
        let outcomes = wire.receive(b"{\"id\":\"zz\",\"result\":1}\n");
        assert_eq!(
            outcomes,
            [WireOutcome::Rejected {
                id: "a".into(),
                error: NativeError::new(
                    "NATIVE_PROTOCOL",
                    "Helper returned an invalid response; acquire fresh application handles"
                )
            }]
        );
        let mut wire = NativeWire::new(16, 8);
        assert_eq!(
            wire.begin(RequestKind::Request, "a", "x", &params())
                .unwrap_err()
                .code,
            "NATIVE_REQUEST_LIMIT"
        );
        assert!(wire.failure().is_none());
        assert_eq!(
            wire.begin(RequestKind::Cleanup, "a", "x", &params())
                .unwrap_err()
                .code,
            "NATIVE_REQUEST_LIMIT"
        );
        assert_eq!(wire.failure().unwrap().code, "NATIVE_REQUEST_LIMIT");
        let mut wire = NativeWire::new(1024, 8);
        wire.begin(RequestKind::Request, "a", "x", &params())
            .unwrap();
        assert!(
            matches!(&wire.receive(b"0123456789")[..], [WireOutcome::Rejected { error, .. }] if error.code == "NATIVE_RESPONSE_LIMIT")
        );
    }

    #[test]
    fn keeps_bounded_diagnostics_of_the_active_request() {
        let mut wire = NativeWire::new(1024, 1 << 20);
        wire.begin(RequestKind::Request, "s", "screenshot", &params())
            .unwrap();
        wire.receive(
            b"{\"type\":\"diagnostic\",\"requestId\":\"other\",\"stage\":\"x\",\"elapsedMs\":1}\n",
        );
        wire.receive(b"{\"type\":\"diagnostic\",\"requestId\":\"s\",\"stage\":\"capture\",\"elapsedMs\":2.5,\"extra\":1}\n");
        assert_eq!(
            wire.screenshot_diagnostics(),
            "[cua-screenshot] {\"requestId\":\"s\",\"stage\":\"capture\",\"elapsedMs\":2.5}"
        );
        for _ in 0..200 {
            wire.receive(b"{\"type\":\"diagnostic\",\"requestId\":\"s\",\"stage\":\"capture\",\"elapsedMs\":2}\n");
        }
        assert!(wire
            .screenshot_diagnostics()
            .starts_with("[Earlier screenshot diagnostic records were discarded"));
    }

    #[cfg(unix)]
    #[test]
    fn connection_cancels_on_timeout_and_reports_the_interruption() {
        use std::io::{BufRead, BufReader};
        let deadlines = NativeDeadlines {
            timeout: Duration::from_millis(20),
            screenshot_timeout: Duration::from_millis(20),
            grace: Duration::from_millis(500),
        };
        // A helper that answers only the cancellation: the caller still sees the timeout,
        // and the connection survives.
        let (agent, helper) = std::os::unix::net::UnixStream::pair().unwrap();
        let server = std::thread::spawn(move || {
            let mut writer = helper.try_clone().unwrap();
            for line in BufReader::new(helper).lines() {
                let frame: Value = serde_json::from_str(&line.unwrap()).unwrap();
                if frame["type"] == "cancel" {
                    let reply = json!({"id": frame["id"], "error": {"code": "NATIVE_CANCELLED", "message": "Cancelled"}});
                    writer.write_all(format!("{reply}\n").as_bytes()).unwrap();
                }
            }
        });
        let mut connection = NativeConnection::new(
            agent.try_clone().unwrap(),
            agent.try_clone().unwrap(),
            1024,
            1024,
            deadlines,
        );
        let error = connection
            .request(RequestKind::Request, "listApps", &params())
            .unwrap_err();
        assert_eq!(error.message, "NATIVE_TIMEOUT: Operation exceeded 20ms");
        assert!(connection.wire().failure().is_none());
        drop(connection);
        agent.shutdown(std::net::Shutdown::Both).unwrap();
        server.join().unwrap();

        // A helper that never acknowledges: the grace period fails the connection.
        let (agent, _helper) = std::os::unix::net::UnixStream::pair().unwrap();
        let mut connection = NativeConnection::new(
            agent.try_clone().unwrap(),
            agent,
            1024,
            1024,
            NativeDeadlines {
                grace: Duration::from_millis(30),
                ..deadlines
            },
        );
        let error = connection
            .request(RequestKind::Request, "listApps", &params())
            .unwrap_err();
        assert_eq!(error.code, "NATIVE_CLEANUP");
        assert_eq!(connection.wire().failure().unwrap().code, "NATIVE_CLEANUP");
    }
}
