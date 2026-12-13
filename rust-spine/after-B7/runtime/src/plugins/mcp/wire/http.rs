//! `StreamableHTTPClientTransport` of @modelcontextprotocol/client 2.2.0,
//! without OAuth (the port refuses OAuth configurations): POST each message
//! with `Accept: application/json, text/event-stream`, read a JSON or SSE
//! answer, keep the `mcp-session-id` the handshake returns, open the
//! server's GET event stream after `notifications/initialized`, and abort
//! everything on `close()` (which, as in the SDK, does not DELETE the
//! session).
use super::error::{sdk_code, ErrorValue};
use super::js_json::stringify;
use super::signal::AbortSignal;
use super::transport::{classify, invalid_message_error, report_and_flush, Events, MessageClass, SendOptions, Transport, TransportEvent, TransportKind};
use super::BoxFuture;
use base64::Engine;
use serde_json::Value;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// `DEFAULT_STREAMABLE_HTTP_RECONNECTION_OPTIONS`.
const INITIAL_RECONNECTION_DELAY_MS: f64 = 1000.0;
const RECONNECTION_GROW_FACTOR: f64 = 1.5;
const MAX_RECONNECTION_DELAY_MS: f64 = 30_000.0;
const MAX_RETRIES: u32 = 2;

const RESERVED_REQUEST_HEADER_NAMES: &[&str] = &[
    "authorization",
    "dpop",
    "content-type",
    "mcp-protocol-version",
    "mcp-method",
    "mcp-name",
    "mcp-session-id",
];

#[derive(Default)]
struct State {
    abort: Option<AbortSignal>,
    events: Option<Events>,
    session_id: Option<String>,
    protocol_version: Option<String>,
    server_retry_ms: Option<u64>,
}

pub struct HttpTransport {
    url: String,
    headers: Vec<(String, String)>,
    client: reqwest::Client,
    state: Mutex<State>,
    close_requested: AbortSignal,
    /// `send` takes `&self`; its task needs an owned handle.
    me: std::sync::Weak<HttpTransport>,
}

/// Whether a header value needs the `=?base64?…?=` form (`needsBase64`).
fn needs_base64(value: &str) -> bool {
    if value.is_empty() {
        return true;
    }
    if value.starts_with("=?base64?") && value.ends_with("?=") {
        return true;
    }
    if value != super::js_trim(value) {
        return true;
    }
    !value.chars().all(|c| c == '\t' || (' '..='~').contains(&c))
}

/// `encodeMcpParamValue`.
pub fn encode_param_value(value: &str) -> String {
    if needs_base64(value) {
        format!(
            "=?base64?{}?=",
            base64::engine::general_purpose::STANDARD.encode(value.as_bytes())
        )
    } else {
        value.to_owned()
    }
}

/// `mediaTypeEssence` (lenient form).
fn media_type(header: Option<&str>) -> Option<String> {
    let header = header?;
    let essence = header.split(';').next().unwrap_or_default().trim().to_lowercase();
    (!essence.is_empty()).then_some(essence)
}

fn status_text(status: reqwest::StatusCode) -> String {
    status.canonical_reason().unwrap_or_default().to_owned()
}

/// A `fetch` failure as undici reports it (`TypeError: fetch failed`, with the cause).
fn fetch_error(error: &reqwest::Error) -> ErrorValue {
    let mut source: Option<&dyn std::error::Error> = std::error::Error::source(error);
    let mut detail = None;
    while let Some(inner) = source {
        detail = Some(inner.to_string());
        source = inner.source();
    }
    let cause = ErrorValue::plain(detail.unwrap_or_else(|| error.to_string()));
    ErrorValue::named("TypeError", "fetch failed", super::error::ErrorKind::Plain).with_cause(cause)
}

/// The SSE event parser (`EventSourceParserStream`).
#[derive(Default)]
pub struct SseParser {
    buffer: String,
    data: Vec<String>,
    event: Option<String>,
    id: Option<String>,
    started: bool,
    pending_cr: bool,
}

#[derive(Debug, PartialEq)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
    pub id: Option<String>,
}

impl SseParser {
    /// Feed decoded text; returns complete events and any `retry` value.
    pub fn feed(&mut self, text: &str) -> (Vec<SseEvent>, Option<u64>) {
        let mut text = text.to_owned();
        if !self.started {
            if let Some(stripped) = text.strip_prefix('\u{feff}') {
                text = stripped.to_owned();
            }
            if !text.is_empty() {
                self.started = true;
            }
        }
        if self.pending_cr && text.starts_with('\n') {
            text.remove(0);
        }
        self.pending_cr = false;
        self.buffer.push_str(&text);
        let mut events = Vec::new();
        let mut retry = None;
        loop {
            let Some(index) = self.buffer.find(['\r', '\n']) else { break };
            let line = self.buffer[..index].to_owned();
            let terminator = self.buffer.as_bytes()[index];
            let mut consumed = index + 1;
            if terminator == b'\r' {
                if self.buffer.len() == consumed {
                    self.pending_cr = true;
                } else if self.buffer.as_bytes()[consumed] == b'\n' {
                    consumed += 1;
                }
            }
            self.buffer.drain(..consumed);
            if line.is_empty() {
                // `dispatchEvent`: id and event type reset with every blank line.
                if !self.data.is_empty() {
                    events.push(SseEvent {
                        event: self.event.take(),
                        data: std::mem::take(&mut self.data).join("\n"),
                        id: self.id.take(),
                    });
                }
                self.event = None;
                self.id = None;
                self.data.clear();
                continue;
            }
            if line.starts_with(':') {
                continue;
            }
            let (field, value) = match line.find(':') {
                Some(colon) => {
                    let value = &line[colon + 1..];
                    (&line[..colon], value.strip_prefix(' ').unwrap_or(value))
                }
                None => (line.as_str(), ""),
            };
            match field {
                "data" => self.data.push(value.to_owned()),
                "event" => self.event = (!value.is_empty()).then(|| value.to_owned()),
                "id" => self.id = (!value.contains('\0')).then(|| value.to_owned()),
                "retry" if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) => {
                    retry = value.parse().ok();
                }
                _ => {}
            }
        }
        (events, retry)
    }
}

#[derive(Clone, Default)]
struct StreamOptions {
    resumption_token: Option<String>,
    replay_id: Option<Value>,
    /// The owning request's `requestSignal`.
    request_signal: Option<AbortSignal>,
    /// The owning request's `onRequestStreamEnd`.
    on_end: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl StreamOptions {
    fn request_aborted(&self) -> bool {
        self.request_signal.as_ref().is_some_and(AbortSignal::aborted)
    }

    fn ended(&self) {
        if let Some(on_end) = &self.on_end {
            on_end();
        }
    }
}

impl HttpTransport {
    /// `proxy` is the launch environment's proxy policy (`None`: direct).
    pub fn new(url: &str, headers: Vec<(String, String)>, proxy: Option<super::proxy::Policy>) -> Result<Arc<Self>, ErrorValue> {
        let parsed = url::Url::parse(url).map_err(|_| {
            ErrorValue::named("TypeError", "Invalid URL", super::error::ErrorKind::Plain).with_errno("ERR_INVALID_URL")
        })?;
        let client = super::proxy::http_client(proxy).map_err(|error| ErrorValue::plain(error.to_string()))?;
        Ok(Arc::new_cyclic(|me| Self {
            url: parsed.to_string(),
            headers,
            client,
            state: Mutex::default(),
            close_requested: AbortSignal::new(),
            me: me.clone(),
        }))
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    fn events(&self) -> Option<Events> {
        self.state.lock().unwrap().events.clone()
    }

    fn report(&self, error: ErrorValue) {
        if let Some(events) = self.events() {
            let _ = events.send(TransportEvent::Error(error));
        }
    }

    fn deliver(&self, message: Value) {
        if let Some(events) = self.events() {
            let _ = events.send(TransportEvent::Message(message));
        }
    }

    fn abort_signal(&self) -> AbortSignal {
        self.state.lock().unwrap().abort.clone().unwrap_or_default()
    }

    /// `_commonHeaders`: configured headers, then session and version.
    fn common_headers(&self) -> Vec<(String, String)> {
        let state = self.state.lock().unwrap();
        let mut headers: Vec<(String, String)> = Vec::new();
        let mut set = |name: &str, value: String| {
            headers.retain(|(existing, _)| !existing.eq_ignore_ascii_case(name));
            headers.push((name.to_lowercase(), value));
        };
        for (name, value) in &self.headers {
            set(name, value.clone());
        }
        if let Some(session) = &state.session_id {
            set("mcp-session-id", session.clone());
        }
        if let Some(version) = &state.protocol_version {
            set("mcp-protocol-version", version.clone());
        }
        headers
    }

    fn set_header(headers: &mut Vec<(String, String)>, name: &str, value: String) {
        headers.retain(|(existing, _)| !existing.eq_ignore_ascii_case(name));
        headers.push((name.to_owned(), value));
    }

    fn with_accept(headers: &mut Vec<(String, String)>, extra: &[&str]) {
        let mut types: Vec<String> = headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("accept"))
            .map(|(_, value)| value.split(',').map(|part| part.trim().to_lowercase()).collect())
            .unwrap_or_default();
        types.extend(extra.iter().map(|value| (*value).to_owned()));
        let mut unique: Vec<String> = Vec::new();
        for value in types {
            if !unique.contains(&value) {
                unique.push(value);
            }
        }
        Self::set_header(headers, "accept", unique.join(", "));
    }

    fn request(&self, method: reqwest::Method, headers: &[(String, String)]) -> reqwest::RequestBuilder {
        let mut builder = self.client.request(method, &self.url);
        for (name, value) in headers {
            builder = builder.header(name.as_str(), value.as_str());
        }
        builder
    }

    async fn post(self: Arc<Self>, message: Value, options: SendOptions) -> Result<(), ErrorValue> {
        let mut headers = self.common_headers();
        let is_request = classify(&message) == Some(MessageClass::Request);
        if is_request {
            let envelope = message["params"]["_meta"][super::client::PROTOCOL_VERSION_META_KEY].as_str();
            if let Some(version) = envelope {
                Self::set_header(&mut headers, "mcp-protocol-version", version.to_owned());
                let method = message["method"].as_str().unwrap_or_default().to_owned();
                Self::set_header(&mut headers, "mcp-method", method.clone());
                let field = match method.as_str() {
                    "tools/call" | "prompts/get" => Some("name"),
                    "resources/read" => Some("uri"),
                    "tasks/get" | "tasks/update" | "tasks/cancel" => Some("taskId"),
                    _ => None,
                };
                if let Some(value) = field.and_then(|field| message["params"][field].as_str()) {
                    Self::set_header(&mut headers, "mcp-name", encode_param_value(value));
                }
            }
        }
        let handshake = message["method"] == "initialize" && is_request;
        if handshake {
            headers.retain(|(name, _)| !name.eq_ignore_ascii_case("mcp-session-id"));
        }
        for (name, value) in options.headers {
            if RESERVED_REQUEST_HEADER_NAMES.contains(&name.to_lowercase().as_str()) {
                continue;
            }
            Self::set_header(&mut headers, &name, value);
        }
        Self::set_header(&mut headers, "content-type", "application/json".into());
        Self::with_accept(&mut headers, &["application/json", "text/event-stream"]);
        let abort = match &options.request_signal {
            Some(request) => AbortSignal::any(&[self.abort_signal(), request.clone()]),
            None => self.abort_signal(),
        };
        let send = self.request(reqwest::Method::POST, &headers).body(stringify(&message)).send();
        let response = tokio::select! {
            response = send => response.map_err(|error| fetch_error(&error))?,
            reason = abort.wait() => return Err(reason),
        };
        let status = response.status();
        if handshake && status.is_success() {
            let session = response
                .headers()
                .get("mcp-session-id")
                .and_then(|value| value.to_str().ok())
                .filter(|value| !value.is_empty())
                .map(str::to_owned);
            self.state.lock().unwrap().session_id = session;
        }
        if !status.is_success() {
            let reason = status_text(status);
            let text = match Self::body_text(response, &abort).await {
                Ok(text) => Some(text),
                Err(error) if abort.aborted() => return Err(error),
                Err(_) => None,
            };
            if status.as_u16() == 400 && message["params"]["_meta"][super::client::PROTOCOL_VERSION_META_KEY].as_str()
                == Some(super::client::MODERN_PROTOCOL_VERSION)
                && is_request
            {
                if let Some(parsed) = text.as_deref().and_then(|text| serde_json::from_str::<Value>(text).ok()) {
                    if classify(&parsed) == Some(MessageClass::Error) && parsed.get("id") == message.get("id") {
                        self.deliver(parsed);
                        return Ok(());
                    }
                }
            }
            return Err(ErrorValue::sdk_http(
                sdk_code::CLIENT_HTTP_NOT_IMPLEMENTED,
                format!("Error POSTing to endpoint: {}", text.clone().unwrap_or_else(|| "null".into())),
                status.as_u16(),
                &reason,
                text,
            ));
        }
        if status.as_u16() == 202 {
            Self::body_text(response, &abort).await.or_else(|error| if abort.aborted() { Err(error) } else { Ok(String::new()) })?;
            if message["method"] == "notifications/initialized" && classify(&message) == Some(MessageClass::Notification) {
                let transport = self.clone();
                super::runtime::spawn(async move {
                    if let Err(error) = transport.clone().open_stream(StreamOptions::default()).await {
                        transport.report(error);
                    }
                });
            }
            return Ok(());
        }
        if !is_request {
            Self::body_text(response, &abort).await.or_else(|error| if abort.aborted() { Err(error) } else { Ok(String::new()) })?;
            return Ok(());
        }
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        match media_type(content_type.as_deref()).as_deref() {
            Some("text/event-stream") => {
                let transport = self.clone();
                let stream = StreamOptions {
                    request_signal: options.request_signal.clone(),
                    on_end: options.on_request_stream_end.clone(),
                    ..StreamOptions::default()
                };
                super::runtime::spawn(transport.read_stream(response, stream, false));
                Ok(())
            }
            Some("application/json") => {
                let body = Self::body_text(response, &abort).await?;
                let data: Value = serde_json::from_str(&body).map_err(|error| {
                    ErrorValue::named("SyntaxError", error.to_string(), super::error::ErrorKind::Plain)
                })?;
                let messages = match data {
                    Value::Array(items) => items,
                    other => vec![other],
                };
                if messages.iter().any(|message| classify(message).is_none()) {
                    return Err(invalid_message_error());
                }
                for message in messages {
                    self.deliver(message);
                }
                Ok(())
            }
            _ => {
                Self::body_text(response, &abort).await.or_else(|error| if abort.aborted() { Err(error) } else { Ok(String::new()) })?;
                Err(ErrorValue::sdk(
                    sdk_code::CLIENT_HTTP_UNEXPECTED_CONTENT,
                    format!(
                        "Unexpected content type: {}",
                        content_type.unwrap_or_else(|| "null".into())
                    ),
                ))
            }
        }
    }

    /// The response body under the request's signal, as `fetch`'s signal also
/// covers body consumption: an abort ends the read (and drops the
/// connection) with the abort reason.
async fn body_text(response: reqwest::Response, abort: &AbortSignal) -> Result<String, ErrorValue> {
    tokio::select! {
        text = response.text() => text.map_err(|error| fetch_error(&error)),
        reason = abort.wait() => Err(reason),
    }
}

/// `_startOrAuthSse`: the GET event stream (405 means none).
    fn open_stream(self: Arc<Self>, options: StreamOptions) -> BoxFuture<'static, Result<(), ErrorValue>> {
        Box::pin(async move {
            let abort = self.abort_signal();
            let outcome: Result<(), ErrorValue> = async {
                let mut headers = self.common_headers();
                Self::with_accept(&mut headers, &["text/event-stream"]);
                if let Some(token) = &options.resumption_token {
                    Self::set_header(&mut headers, "last-event-id", token.clone());
                }
                let send = self.request(reqwest::Method::GET, &headers).send();
                let request_signal = options.request_signal.clone().unwrap_or_default();
                let response = tokio::select! {
                    response = send => response.map_err(|error| fetch_error(&error))?,
                    reason = abort.wait() => return Err(reason),
                    reason = request_signal.wait() => return Err(reason),
                };
                let status = response.status();
                if !status.is_success() {
                    let either = AbortSignal::any(&[abort.clone(), request_signal.clone()]);
                    Self::body_text(response, &either).await.or_else(|error| if either.aborted() { Err(error) } else { Ok(String::new()) })?;
                    if status.as_u16() == 405 {
                        return Ok(());
                    }
                    return Err(ErrorValue::sdk_http(
                        sdk_code::CLIENT_HTTP_FAILED_TO_OPEN_STREAM,
                        format!("Failed to open SSE stream: {}", status_text(status)),
                        status.as_u16(),
                        &status_text(status),
                        None,
                    ));
                }
                super::runtime::spawn(self.clone().read_stream(response, options.clone(), true));
                Ok(())
            }
            .await;
            if let Err(error) = &outcome {
                if !abort.aborted() && !options.request_aborted() {
                    self.report(error.clone());
                }
            }
            outcome
        })
    }

    async fn read_stream(self: Arc<Self>, mut response: reqwest::Response, options: StreamOptions, reconnectable: bool) {
        let abort = self.abort_signal();
        let request_signal = options.request_signal.clone().unwrap_or_default();
        let intentional = || abort.aborted() || options.request_aborted();
        let mut parser = SseParser::default();
        let mut decoder = Utf8Stream::default();
        let mut last_event_id: Option<String> = None;
        let mut priming = false;
        let mut received_response = false;
        let failure: Option<String> = loop {
            let chunk = tokio::select! {
                chunk = response.chunk() => chunk,
                _ = abort.wait() => return,
                _ = request_signal.wait() => return,
            };
            match chunk {
                Ok(Some(bytes)) => {
                    let text = decoder.push(&bytes);
                    let (events, retry) = parser.feed(&text);
                    if let Some(retry) = retry {
                        self.state.lock().unwrap().server_retry_ms = Some(retry);
                    }
                    for event in events {
                        // `if (event.id)`: an empty id is no resumption token.
                        if let Some(id) = event.id.as_ref().filter(|id| !id.is_empty()) {
                            last_event_id = Some(id.clone());
                            priming = true;
                        }
                        if event.data.is_empty() {
                            continue;
                        }
                        if event.event.as_deref().is_none_or(|kind| kind == "message") {
                            match serde_json::from_str::<Value>(&event.data) {
                                Ok(mut message) if classify(&message).is_some() => {
                                    if matches!(classify(&message), Some(MessageClass::Result | MessageClass::Error)) {
                                        received_response = true;
                                        if let Some(id) = &options.replay_id {
                                            message["id"] = id.clone();
                                        }
                                    }
                                    self.deliver(message);
                                }
                                Ok(_) => self.report(invalid_message_error()),
                                Err(error) => self.report(ErrorValue::named(
                                    "SyntaxError",
                                    error.to_string(),
                                    super::error::ErrorKind::Plain,
                                )),
                            }
                        }
                    }
                }
                Ok(None) => break None,
                Err(error) => break Some(fetch_error(&error).display()),
            }
        };
        if intentional() {
            return;
        }
        if let Some(text) = failure {
            self.report(ErrorValue::plain(format!("SSE stream disconnected: {text}")));
        }
        if (reconnectable || priming) && !received_response {
            self.schedule_reconnection(
                StreamOptions {
                    resumption_token: last_event_id,
                    ..options
                },
                0,
            );
        } else {
            options.ended();
        }
    }

    fn schedule_reconnection(self: &Arc<Self>, options: StreamOptions, attempt: u32) {
        if attempt >= MAX_RETRIES {
            self.report(ErrorValue::plain(format!(
                "Maximum reconnection attempts ({MAX_RETRIES}) exceeded."
            )));
            options.ended();
            return;
        }
        let delay = match self.state.lock().unwrap().server_retry_ms {
            Some(retry) => retry,
            None => (INITIAL_RECONNECTION_DELAY_MS * RECONNECTION_GROW_FACTOR.powi(attempt as i32))
                .min(MAX_RECONNECTION_DELAY_MS) as u64,
        };
        let transport = self.clone();
        let abort = self.abort_signal();
        super::runtime::spawn(async move {
            let request_signal = options.request_signal.clone().unwrap_or_default();
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_millis(delay)) => {}
                _ = abort.wait() => return,
                _ = request_signal.wait() => return,
            }
            if let Err(error) = transport.clone().open_stream(options.clone()).await {
                if abort.aborted() || options.request_aborted() {
                    return;
                }
                transport.report(ErrorValue::plain(format!("Failed to reconnect SSE stream: {}", error.message)));
                transport.schedule_reconnection(options, attempt + 1);
            }
        });
    }

    /// `terminateSession()`: DELETE the session (405 accepted).
    pub async fn terminate_session(self: Arc<Self>) -> Result<(), ErrorValue> {
        if self.state.lock().unwrap().session_id.is_none() {
            return Ok(());
        }
        let headers = self.common_headers();
        let outcome: Result<(), ErrorValue> = async {
            let response = self
                .request(reqwest::Method::DELETE, &headers)
                .send()
                .await
                .map_err(|error| fetch_error(&error))?;
            let status = response.status();
            let _ = response.text().await;
            if !status.is_success() && status.as_u16() != 405 {
                return Err(ErrorValue::sdk_http(
                    "CLIENT_HTTP_FAILED_TO_TERMINATE_SESSION",
                    format!("Failed to terminate session: {}", status_text(status)),
                    status.as_u16(),
                    &status_text(status),
                    None,
                ));
            }
            self.state.lock().unwrap().session_id = None;
            Ok(())
        }
        .await;
        if let Err(error) = &outcome {
            self.report(error.clone());
        }
        outcome
    }
}

/// Incremental UTF-8 decoding (`TextDecoderStream`): a split sequence waits
/// for its next chunk; invalid bytes become U+FFFD.
#[derive(Default)]
struct Utf8Stream {
    pending: Vec<u8>,
}

impl Utf8Stream {
    fn push(&mut self, bytes: &[u8]) -> String {
        self.pending.extend_from_slice(bytes);
        let valid = match std::str::from_utf8(&self.pending) {
            Ok(_) => self.pending.len(),
            Err(error) => match error.error_len() {
                None => error.valid_up_to(),
                Some(_) => self.pending.len(),
            },
        };
        let head: Vec<u8> = self.pending.drain(..valid).collect();
        String::from_utf8_lossy(&head).into_owned()
    }
}

/// Whether one transport is the HTTP kind (for the session-id dependent
/// supervisor checks).
pub fn as_http(transport: &Arc<dyn Transport>) -> bool {
    transport.kind() == TransportKind::Http
}

impl Transport for HttpTransport {
    fn kind(&self) -> TransportKind {
        TransportKind::Http
    }

    fn start(&self, events: Events) -> BoxFuture<'static, Result<(), ErrorValue>> {
        let mut state = self.state.lock().unwrap();
        let result = if state.abort.is_some() {
            Err(ErrorValue::plain(
                "StreamableHTTPClientTransport already started! If using Client class, note that connect() calls start() automatically.",
            ))
        } else {
            state.abort = Some(AbortSignal::new());
            state.events = Some(events);
            Ok(())
        };
        Box::pin(async move { result })
    }

    fn send(&self, message: Value, options: SendOptions) -> BoxFuture<'static, Result<(), ErrorValue>> {
        let this = self.me.upgrade();
        Box::pin(async move {
            let Some(this) = this else {
                return Err(ErrorValue::sdk(sdk_code::NOT_CONNECTED, "Not connected"));
            };
            let aborted = options.request_signal.clone();
            let outcome = this.clone().post(message, options).await;
            if let Err(error) = &outcome {
                // `onerror` runs before the send rejects (the supervisor marks
                // an expired session before the caller sees the refusal).
                if !aborted.as_ref().is_some_and(AbortSignal::aborted) {
                    match this.events() {
                        Some(events) => report_and_flush(&events, error.clone()).await,
                        None => {}
                    }
                }
            }
            outcome
        })
    }

    fn close(&self) -> BoxFuture<'static, Result<(), ErrorValue>> {
        self.close_requested.abort(ErrorValue::plain("closed"));
        let (abort, events) = {
            let state = self.state.lock().unwrap();
            (state.abort.clone(), state.events.clone())
        };
        if let Some(abort) = abort {
            abort.abort(ErrorValue::named(
                "AbortError",
                "This operation was aborted",
                super::error::ErrorKind::Plain,
            ));
        }
        if let Some(events) = events {
            let _ = events.send(TransportEvent::Close);
        }
        Box::pin(async { Ok(()) })
    }

    fn session_id(&self) -> Option<String> {
        self.state.lock().unwrap().session_id.clone()
    }

    fn set_protocol_version(&self, version: &str) {
        self.state.lock().unwrap().protocol_version = Some(version.to_owned());
    }

    fn close_requested(&self) -> AbortSignal {
        self.close_requested.clone()
    }

    fn per_request_stream(&self) -> bool {
        true
    }
}

