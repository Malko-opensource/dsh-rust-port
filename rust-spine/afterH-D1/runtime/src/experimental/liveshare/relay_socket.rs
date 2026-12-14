//! The Relay socket of the gateway worker: the part of the `ws` 8.21.3 client
//! (`lib/websocket.js`, `lib/receiver.js`) that `src/owner-gateway/worker.ts` relies on, over
//! `reqwest`'s HTTP/1.1 upgrade (no WebSocket crate).
//!
//! Observable behaviour kept from `ws` (recorded by `tests/rust-port/record-relay-socket.mjs`):
//! - events `open`, `message(data, isBinary)`, `pong`, `error(message)`, `unexpected-response`
//!   and `close(code, reason)`, in `ws`'s order; `readyState` moves to CLOSING inside `close()` and
//!   `terminate()`, and to CLOSED just before `close` is emitted;
//! - a non-101 answer is `unexpected-response`; the worker's `terminate()` then gives
//!   `error("WebSocket was closed before the connection was established")` and `close(1006)`, as
//!   `close()`/`terminate()` while connecting do;
//! - `Sec-WebSocket-Accept` and `Upgrade` are checked; a peer `ping` is answered while open; a peer
//!   close frame is echoed and its code/reason reported (1005 for an empty one); data after it is
//!   ignored; a TCP end without one reports 1006; protocol errors report `ws`'s message, send the
//!   close frame with its status, and end with 1006; an unanswered close is destroyed after 30 s.
//!
//! The socket runs as a local task (`spawn_local`) on the runtime thread; events reach the caller
//! through the sink it passed in, never synchronously from a method call.
//!
//! Known differences: `ws` offers `permessage-deflate`, this client offers no extension (the Relay
//! answers none to `ws` either unless it compresses); transport failures report the OS error in
//! `ws`'s wording only for refused, reset and timed-out connections and DNS failures.

use std::cell::Cell;
use std::rc::Rc;

use base64::Engine;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::sync::mpsc;

/// `ws`'s message when a handshake is abandoned by `close()` or `terminate()`.
pub const BEFORE_ESTABLISHED: &str = "WebSocket was closed before the connection was established";
/// `closeTimeout`: an unanswered close handshake is destroyed after this long.
pub const CLOSE_TIMEOUT_MS: u64 = 30_000;
/// `maxPayload` default (100 MiB).
pub const MAX_PAYLOAD: u64 = 100 * 1024 * 1024;
/// `maxFragments` default for a client: data frames per message.
pub const MAX_FRAGMENTS: u32 = 16 * 1024;
/// `ws`'s error for `send`/`ping` before the handshake ends (`String(error)`).
pub const NOT_OPEN: &str = "Error: WebSocket is not open: readyState 0 (CONNECTING)";

const GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

pub const CONNECTING: u16 = 0;
pub const OPEN: u16 = 1;
pub const CLOSING: u16 = 2;
pub const CLOSED: u16 = 3;

/// What the socket reports, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum SocketEvent {
    Open,
    Message { data: Vec<u8>, binary: bool },
    Pong(Vec<u8>),
    Error(String),
    UnexpectedResponse(u16),
    Close(u16, Vec<u8>),
}

enum Command {
    Send(Vec<u8>),
    Ping(Vec<u8>),
    Close(Option<u16>, Vec<u8>),
    Terminate,
}

/// One client socket (`new WebSocket(url, { headers })`).
pub struct RelaySocket {
    state: Rc<Cell<u16>>,
    commands: mpsc::UnboundedSender<Command>,
}

/// `Sec-WebSocket-Accept` for a key.
pub fn accept_key(key: &str) -> String {
    let mut sha = sha1_smol::Sha1::new();
    sha.update(key.as_bytes());
    sha.update(GUID.as_bytes());
    base64::engine::general_purpose::STANDARD.encode(sha.digest().bytes())
}

/// The HTTP client the sockets dial with: HTTP/1.1, no redirects, no proxy (`ws` defaults).
pub fn relay_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .build()
        .map_err(|e| e.to_string())
}

impl RelaySocket {
    /// Dial `url` (`ws:` or `wss:`) with extra request headers. Must be called inside a
    /// `LocalSet`. Every event goes to `events`.
    pub fn connect(
        client: &reqwest::Client,
        url: &url::Url,
        headers: &[(String, String)],
        events: Box<dyn FnMut(SocketEvent)>,
    ) -> Self {
        let state = Rc::new(Cell::new(CONNECTING));
        let (commands, receiver) = mpsc::unbounded_channel();
        let task = Task {
            state: state.clone(),
            emit: events,
            commands: receiver,
            close_sent: false,
            close_received: false,
            close_code: 1006,
            close_reason: Vec::new(),
            errored: false,
        };
        let request = handshake_request(client, url, headers);
        tokio::task::spawn_local(task.run(request));
        Self { state, commands }
    }

    /// `socket.readyState`.
    pub fn ready_state(&self) -> u16 {
        self.state.get()
    }

    /// `socket.send(text)`: `Err` (the thrown error) while connecting; dropped once closing.
    pub fn send(&self, text: String) -> Result<(), String> {
        match self.state.get() {
            CONNECTING => Err(NOT_OPEN.into()),
            OPEN => {
                let _ = self.commands.send(Command::Send(text.into_bytes()));
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// `socket.ping(data)`, with `send`'s contract.
    pub fn ping(&self, data: Vec<u8>) -> Result<(), String> {
        match self.state.get() {
            CONNECTING => Err(NOT_OPEN.into()),
            OPEN => {
                let _ = self.commands.send(Command::Ping(data));
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// `socket.close(code, reason)`. While open, an invalid code or a reason over 123 bytes is the
    /// thrown error; the socket is then CLOSING without a close frame or timer, as in `ws`.
    pub fn close(&self, code: Option<u16>, reason: &str) -> Result<(), String> {
        match self.state.get() {
            CLOSED | CLOSING => return Ok(()),
            OPEN => {
                self.state.set(CLOSING);
                if let Some(code) = code {
                    if !valid_status_code(code) {
                        return Err(
                            "TypeError: First argument must be a valid error code number".into(),
                        );
                    }
                    if reason.len() > 123 {
                        return Err(
                            "RangeError: The message must not be greater than 123 bytes".into()
                        );
                    }
                }
            }
            _ => self.state.set(CLOSING),
        }
        let _ = self
            .commands
            .send(Command::Close(code, reason.as_bytes().to_vec()));
        Ok(())
    }

    /// `socket.terminate()`.
    pub fn terminate(&self) {
        if self.state.get() == CLOSED {
            return;
        }
        self.state.set(CLOSING);
        let _ = self.commands.send(Command::Terminate);
    }
}

struct Handshake {
    request: Result<reqwest::RequestBuilder, String>,
    key: String,
    target: String,
}

fn handshake_request(
    client: &reqwest::Client,
    url: &url::Url,
    headers: &[(String, String)],
) -> Handshake {
    let key = base64::engine::general_purpose::STANDARD.encode(&super::random::random_bytes(16));
    let mut http = url.clone();
    let scheme = match url.scheme() {
        "wss" | "https" => "https",
        _ => "http",
    };
    let _ = http.set_scheme(scheme);
    let target = format!(
        "{}:{}",
        url.host_str().unwrap_or_default(),
        url.port_or_known_default().unwrap_or(80)
    );
    let mut request = client
        .get(http.as_str())
        .header("Sec-WebSocket-Version", "13")
        .header("Sec-WebSocket-Key", key.clone())
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket");
    for (name, value) in headers {
        request = request.header(name.as_str(), value.as_str());
    }
    Handshake {
        request: Ok(request),
        key,
        target,
    }
}

/// `ws`'s wording for the transport failures Node reports by errno.
fn transport_error(error: &reqwest::Error, target: &str) -> String {
    let mut source: Option<&(dyn std::error::Error + 'static)> = Some(error);
    while let Some(e) = source {
        if let Some(io) = e.downcast_ref::<std::io::Error>() {
            use std::io::ErrorKind::*;
            return match io.kind() {
                ConnectionRefused => format!("connect ECONNREFUSED {target}"),
                ConnectionReset => "read ECONNRESET".into(),
                TimedOut => format!("connect ETIMEDOUT {target}"),
                _ => io.to_string(),
            };
        }
        let text = e.to_string();
        if text.contains("dns error") || text.contains("failed to lookup address") {
            let host = target.rsplit_once(':').map_or(target, |(h, _)| h);
            return format!("getaddrinfo ENOTFOUND {host}");
        }
        source = e.source();
    }
    error.to_string()
}

struct Task {
    state: Rc<Cell<u16>>,
    emit: Box<dyn FnMut(SocketEvent)>,
    commands: mpsc::UnboundedReceiver<Command>,
    close_sent: bool,
    close_received: bool,
    close_code: u16,
    close_reason: Vec<u8>,
    /// The receiver reported an error (`receiver._writableState.errorEmitted`).
    errored: bool,
}

/// One frame or failure from the reader.
enum Read {
    Message(Vec<u8>, bool),
    Ping(Vec<u8>),
    Pong(Vec<u8>),
    Close(u16, Vec<u8>),
    /// `ws`'s message and the close status it sends.
    Protocol(String, u16),
    End,
}

impl Task {
    fn finish(&mut self) {
        self.state.set(CLOSED);
        let reason = std::mem::take(&mut self.close_reason);
        (self.emit)(SocketEvent::Close(self.close_code, reason));
    }

    /// `abortHandshake`: the error, then `close(1006)`.
    fn abort(&mut self, message: &str) {
        self.state.set(CLOSING);
        (self.emit)(SocketEvent::Error(message.to_owned()));
        self.finish();
    }

    async fn run(mut self, handshake: Handshake) {
        let Ok(request) = handshake.request else {
            return self.abort("Invalid URL");
        };
        let sending = request.send();
        tokio::pin!(sending);
        let response = loop {
            tokio::select! {
                response = &mut sending => break response,
                command = self.commands.recv() => match command {
                    Some(Command::Close(..) | Command::Terminate) | None => {
                        return self.abort(BEFORE_ESTABLISHED);
                    }
                    Some(_) => {}
                },
            }
        };
        let response = match response {
            Ok(response) => response,
            Err(error) => {
                let message = transport_error(&error, &handshake.target);
                return self.abort(&message);
            }
        };
        let status = response.status().as_u16();
        if status != 101 {
            (self.emit)(SocketEvent::UnexpectedResponse(status));
            // The listener decides; the gateway always terminates.
            loop {
                match self.commands.recv().await {
                    Some(Command::Close(..) | Command::Terminate) | None => {
                        return self.abort(BEFORE_ESTABLISHED);
                    }
                    Some(_) => {}
                }
            }
        }
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        };
        if !header("upgrade").is_some_and(|u| u.eq_ignore_ascii_case("websocket")) {
            return self.abort("Invalid Upgrade header");
        }
        if header("sec-websocket-accept").as_deref() != Some(accept_key(&handshake.key).as_str()) {
            return self.abort("Invalid Sec-WebSocket-Accept header");
        }
        let stream = match response.upgrade().await {
            Ok(stream) => stream,
            Err(error) => return self.abort(&error.to_string()),
        };
        // A close or terminate that arrived meanwhile still aborts the handshake.
        if self.state.get() == CLOSING {
            return self.abort(BEFORE_ESTABLISHED);
        }
        self.state.set(OPEN);
        (self.emit)(SocketEvent::Open);
        self.serve(stream).await;
    }

    async fn serve(&mut self, stream: reqwest::Upgraded) {
        let (reader, mut writer) = tokio::io::split(stream);
        let (frames_tx, mut frames) = mpsc::unbounded_channel();
        let reading = tokio::task::spawn_local(read_frames(reader, frames_tx));
        let mut deadline: Option<tokio::time::Instant> = None;
        let mut writable = true;
        loop {
            let wake = deadline;
            let timer = async move {
                match wake {
                    Some(at) => tokio::time::sleep_until(at).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                read = frames.recv() => match read.unwrap_or(Read::End) {
                    Read::Message(data, binary) => {
                        (self.emit)(SocketEvent::Message { data, binary });
                    }
                    Read::Ping(data) => {
                        if self.state.get() == OPEN && writable {
                            let _ = writer.write_all(&client_frame(0xA, &data)).await;
                        }
                    }
                    Read::Pong(data) => (self.emit)(SocketEvent::Pong(data)),
                    Read::Close(code, reason) => {
                        // `receiverOnConclude`: echo the close, then end the socket.
                        self.close_received = true;
                        self.close_code = code;
                        self.close_reason = reason.clone();
                        let echo = (code != 1005).then_some(code);
                        self.close(&mut writer, &mut writable, echo, reason, &mut deadline).await;
                    }
                    Read::Protocol(message, status) => {
                        // `receiverOnError`: close with the status (the errored receiver ends
                        // the socket after the frame), then report once.
                        self.errored = true;
                        self.close(&mut writer, &mut writable, Some(status), Vec::new(), &mut deadline).await;
                        (self.emit)(SocketEvent::Error(message));
                    }
                    Read::End => break,
                },
                command = self.commands.recv() => match command {
                    Some(Command::Send(data)) => {
                        if writable && !self.close_sent {
                            let _ = writer.write_all(&client_frame(0x1, &data)).await;
                        }
                    }
                    Some(Command::Ping(data)) => {
                        if writable && !self.close_sent {
                            let _ = writer.write_all(&client_frame(0x9, &data)).await;
                        }
                    }
                    Some(Command::Close(code, reason)) => {
                        self.close(&mut writer, &mut writable, code, reason, &mut deadline).await;
                    }
                    Some(Command::Terminate) | None => break,
                },
                _ = timer => break,
            }
        }
        reading.abort();
        self.finish();
    }

    /// `websocket.close(code, data)` once open.
    async fn close<W: AsyncWrite + Unpin>(
        &mut self,
        writer: &mut W,
        writable: &mut bool,
        code: Option<u16>,
        reason: Vec<u8>,
        deadline: &mut Option<tokio::time::Instant>,
    ) {
        self.state.set(CLOSING);
        if self.close_sent {
            if (self.close_received || self.errored) && *writable {
                let _ = writer.shutdown().await;
                *writable = false;
            }
            return;
        }
        let mut payload = Vec::new();
        if let Some(code) = code {
            payload.extend_from_slice(&code.to_be_bytes());
            payload.extend_from_slice(&reason);
        }
        if *writable {
            let _ = writer.write_all(&client_frame(0x8, &payload)).await;
        }
        self.close_sent = true;
        if (self.close_received || self.errored) && *writable {
            let _ = writer.shutdown().await;
            *writable = false;
        }
        deadline.get_or_insert_with(|| {
            tokio::time::Instant::now() + std::time::Duration::from_millis(CLOSE_TIMEOUT_MS)
        });
    }
}

/// One masked client frame (FIN set).
fn client_frame(opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0x80 | opcode];
    let len = payload.len();
    if len < 126 {
        out.push(0x80 | len as u8);
    } else if len <= 0xFFFF {
        out.push(0x80 | 126);
        out.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        out.push(0x80 | 127);
        out.extend_from_slice(&(len as u64).to_be_bytes());
    }
    let mask = super::random::random_bytes(4);
    out.extend_from_slice(&mask);
    out.extend(payload.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
    out
}

/// `isValidStatusCode`.
fn valid_status_code(code: u16) -> bool {
    (1000..=1014).contains(&code) && !matches!(code, 1004..=1006) || (3000..=4999).contains(&code)
}

fn invalid(message: String, status: u16) -> Read {
    Read::Protocol(format!("Invalid WebSocket frame: {message}"), status)
}

/// The `ws` receiver: parse server frames, reassemble messages, and stop parsing after a close
/// frame or an error (the rest of the stream is drained until it ends).
async fn read_frames<R: AsyncRead + Unpin>(mut reader: R, out: mpsc::UnboundedSender<Read>) {
    let mut fragmented: Option<u8> = None;
    let mut fragments: Vec<u8> = Vec::new();
    let mut count = 0u32;
    let concluded = loop {
        match read_frame(&mut reader, &mut fragmented, &mut fragments, &mut count).await {
            Ok(Some(read)) => {
                let last = matches!(read, Read::Close(..) | Read::Protocol(..));
                let _ = out.send(read);
                if last {
                    break true;
                }
            }
            Ok(None) => {}
            Err(_) => break false,
        }
    };
    if concluded {
        let mut sink = [0u8; 4096];
        while matches!(reader.read(&mut sink).await, Ok(n) if n > 0) {}
    }
    let _ = out.send(Read::End);
}

/// Read one frame; `Ok(None)` for a fragment that completes no message; `Err` for end or a
/// transport failure.
async fn read_frame<R: AsyncRead + Unpin>(
    reader: &mut R,
    fragmented: &mut Option<u8>,
    fragments: &mut Vec<u8>,
    count: &mut u32,
) -> std::io::Result<Option<Read>> {
    let mut head = [0u8; 2];
    reader.read_exact(&mut head).await?;
    if head[0] & 0x30 != 0 {
        return Ok(Some(invalid("RSV2 and RSV3 must be clear".into(), 1002)));
    }
    let compressed = head[0] & 0x40 != 0;
    if compressed {
        return Ok(Some(invalid("RSV1 must be clear".into(), 1002)));
    }
    let fin = head[0] & 0x80 != 0;
    let mut opcode = head[0] & 0x0F;
    let mut length = u64::from(head[1] & 0x7F);
    match opcode {
        0x0 => match fragmented {
            Some(kind) => opcode = *kind,
            None => return Ok(Some(invalid("invalid opcode 0".into(), 1002))),
        },
        0x1 | 0x2 => {
            if fragmented.is_some() {
                return Ok(Some(invalid(format!("invalid opcode {opcode}"), 1002)));
            }
        }
        0x8..=0xA => {
            if !fin {
                return Ok(Some(invalid("FIN must be set".into(), 1002)));
            }
            if length > 0x7D || (opcode == 0x8 && length == 1) {
                return Ok(Some(invalid(
                    format!("invalid payload length {length}"),
                    1002,
                )));
            }
        }
        _ => return Ok(Some(invalid(format!("invalid opcode {opcode}"), 1002))),
    }
    let control = opcode >= 0x8;
    if !fin && fragmented.is_none() {
        *fragmented = Some(opcode);
    }
    if head[1] & 0x80 != 0 {
        return Ok(Some(invalid("MASK must be clear".into(), 1002)));
    }
    if length == 126 {
        let mut b = [0u8; 2];
        reader.read_exact(&mut b).await?;
        length = u64::from(u16::from_be_bytes(b));
    } else if length == 127 {
        let mut b = [0u8; 8];
        reader.read_exact(&mut b).await?;
        length = u64::from_be_bytes(b);
        if length > (1u64 << 53) - 1 {
            return Ok(Some(Read::Protocol(
                "Unsupported WebSocket frame: payload length > 2^53 - 1".into(),
                1009,
            )));
        }
    }
    if !control && fragments.len() as u64 + length > MAX_PAYLOAD {
        return Ok(Some(Read::Protocol(
            "Max payload size exceeded".into(),
            1009,
        )));
    }
    let mut payload = vec![0u8; length as usize];
    reader.read_exact(&mut payload).await?;
    if control {
        return Ok(Some(match opcode {
            0x8 => {
                if payload.is_empty() {
                    Read::Close(1005, Vec::new())
                } else {
                    let code = u16::from_be_bytes([payload[0], payload[1]]);
                    if !valid_status_code(code) {
                        invalid(format!("invalid status code {code}"), 1002)
                    } else if std::str::from_utf8(&payload[2..]).is_err() {
                        invalid("invalid UTF-8 sequence".into(), 1007)
                    } else {
                        Read::Close(code, payload[2..].to_vec())
                    }
                }
            }
            0x9 => Read::Ping(payload),
            _ => Read::Pong(payload),
        }));
    }
    *count += 1;
    if *count > MAX_FRAGMENTS {
        return Ok(Some(Read::Protocol(
            "Too many message fragments".into(),
            1008,
        )));
    }
    fragments.extend_from_slice(&payload);
    if !fin {
        return Ok(None);
    }
    *count = 0;
    *fragmented = None;
    let data = std::mem::take(fragments);
    let binary = opcode == 0x2;
    if !binary && std::str::from_utf8(&data).is_err() {
        return Ok(Some(invalid("invalid UTF-8 sequence".into(), 1007)));
    }
    Ok(Some(Read::Message(data, binary)))
}

#[cfg(test)]
#[path = "relay_socket_tests.rs"]
mod tests;
