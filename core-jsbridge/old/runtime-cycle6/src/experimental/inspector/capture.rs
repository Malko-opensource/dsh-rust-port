//! Outgoing-HTTP capture chokepoint, replacing `host/inspection/network.ts` (the
//! `globalThis.fetch` wrapper). A call site reports one request through [`observe_request`]; the
//! observation applies the original per-body prefix limits and chunking and publishes the same
//! `fetch/*` records. Nothing is redacted, exactly like the original full capture.
//!
//! ```ignore
//! let mut seen = inspector::capture::observe_request(RequestStart { url, method, headers, has_body });
//! if let Some(o) = seen.as_mut() { o.request_body(&json_bytes); o.request_body_end(None); }
//! // ... send; on error: if let Some(o) = seen.take() { o.fail(&message, is_abort) }
//! if let Some(o) = seen.as_mut() { o.response(final_url, status, reason, headers) }
//! // per body chunk: if let Some(o) = seen.as_mut() { o.response_body(&chunk) }
//! if let Some(o) = seen.take() { o.finish(None) }
//! ```

use super::json::{monotonic_ms, wall_time_ms};
use super::source::HostSource;
use base64::Engine;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::time::Instant;

/// Per-body capture limits (`FetchCaptureOptions`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptureLimits {
    pub max_request_body_bytes: u64,
    pub max_response_body_bytes: u64,
    pub max_chunk_bytes: u64,
}

struct Installed {
    source: Arc<HostSource>,
    capture: Option<CaptureLimits>,
    lifetime: Arc<Lifetime>,
}

/// `captureBody`'s message when the inspector stops while a body is being read.
pub const CAPTURE_STOPPED: &str = "inspector stopped during body capture";

type StopCallback = Box<dyn FnOnce() + Send>;

#[derive(Default)]
struct LifeState {
    stopped: bool,
    next: u64,
    /// Registered background readers; the callback is taken when the stop signal fires.
    drains: HashMap<u64, Option<StopCallback>>,
}

/// One installation's capture lifetime, the original observer's `AbortController` plus its
/// `pending` set: [`Lifetime::stop`] ends every body capture still reading and waits for the
/// background readers registered through [`ObservedRequest::drain_guard`].
#[derive(Default)]
pub(crate) struct Lifetime {
    state: Mutex<LifeState>,
    settled: Condvar,
}

impl Lifetime {
    fn stopped(&self) -> bool {
        self.state.lock().map_or(true, |state| state.stopped)
    }

    /// `stop()`: signal every registered reader, then wait until `deadline` (the caller's
    /// shutdown clock, already running) for them to settle. `Err` when a reader is still
    /// registered at the deadline.
    pub(crate) fn stop(&self, deadline: Instant) -> Result<(), String> {
        const EXPIRED: &str = "inspector: shutdown exceeded stopTimeoutMs";
        let callbacks: Vec<StopCallback> = {
            let mut state = self.state.lock().map_err(|_| "inspector: capture lifetime poisoned".to_string())?;
            state.stopped = true;
            state.drains.values_mut().filter_map(Option::take).collect()
        };
        for callback in callbacks {
            callback();
        }
        let mut state = self.state.lock().map_err(|_| "inspector: capture lifetime poisoned".to_string())?;
        while !state.drains.is_empty() {
            let Some(left) = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) else {
                return Err(EXPIRED.into());
            };
            state = self.settled.wait_timeout(state, left).map_err(|_| "inspector: capture lifetime poisoned".to_string())?.0;
        }
        Ok(())
    }
}

/// A registered background body reader; dropping it tells [`Lifetime::stop`] it settled.
pub struct DrainGuard {
    lifetime: Arc<Lifetime>,
    id: u64,
}

impl Drop for DrainGuard {
    fn drop(&mut self) {
        if let Ok(mut state) = self.lifetime.state.lock() {
            state.drains.remove(&self.id);
        }
        self.lifetime.settled.notify_all();
    }
}

static ACTIVE: AtomicBool = AtomicBool::new(false);
static INSTALLED: RwLock<Option<Installed>> = RwLock::new(None);
static NEXT_REQUEST: AtomicU64 = AtomicU64::new(0);

/// Install the running inspector's Host source; `capture` is `None` when `captureFetch` is false.
/// Returns this installation's lifetime, which its owner keeps: a later installation takes the
/// routing slot, but each owner still stops and awaits the captures it started (the original's
/// per-observer `AbortController` and `pending` set).
pub(crate) fn install(source: Arc<HostSource>, capture: Option<CaptureLimits>) -> Arc<Lifetime> {
    let lifetime: Arc<Lifetime> = Arc::default();
    if let Ok(mut slot) = INSTALLED.write() {
        *slot = Some(Installed { source, capture, lifetime: lifetime.clone() });
        ACTIVE.store(true, Ordering::Release);
    }
    lifetime
}

/// Remove the hooks only when `lifetime`'s installation is still the routed one (the original
/// restored `fetch` only when its wrapper was still in place), then, in every case, stop that
/// installation's body captures and wait until `deadline` for its registered background readers
/// (`controller.abort()`, `allSettled`). `Err` when a reader outlives the deadline.
pub(crate) fn uninstall(lifetime: &Arc<Lifetime>, deadline: Instant) -> Result<(), String> {
    if let Ok(mut slot) = INSTALLED.write() {
        if slot.as_ref().is_some_and(|i| Arc::ptr_eq(&i.lifetime, lifetime)) {
            ACTIVE.store(false, Ordering::Release);
            *slot = None;
        }
    }
    lifetime.stop(deadline)
}

pub(crate) fn installed_source() -> Option<Arc<HostSource>> {
    if !ACTIVE.load(Ordering::Acquire) {
        return None;
    }
    INSTALLED.read().ok()?.as_ref().map(|i| i.source.clone())
}

/// The request as the caller is about to send it.
pub struct RequestStart<'a> {
    pub url: &'a str,
    pub method: &'a str,
    pub headers: Vec<(String, String)>,
    pub has_body: bool,
}

/// Header entries from a `reqwest` map, as Fetch `Headers.entries()` lists them (see
/// [`fetch_header_entries`]).
pub fn header_entries(headers: &reqwest::header::HeaderMap) -> Vec<(String, String)> {
    fetch_header_entries(
        headers
            .iter()
            // A Fetch header value is a byte string: each octet is one character (Latin-1).
            .map(|(name, value)| (name.as_str().to_string(), value.as_bytes().iter().map(|&b| char::from(b)).collect()))
            .collect(),
    )
}

/// Fetch `Headers.entries()`: lower-cased names in sorted order, repeated names combined
/// with `, `, except `set-cookie`, whose values stay separate entries in order.
pub fn fetch_header_entries(headers: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut sorted: Vec<(String, String)> = headers.into_iter().map(|(k, v)| (k.to_ascii_lowercase(), v)).collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out: Vec<(String, String)> = Vec::new();
    for (name, value) in sorted {
        match out.last_mut() {
            Some((last, existing)) if *last == name && name != "set-cookie" => {
                existing.push_str(", ");
                existing.push_str(&value);
            }
            _ => out.push((name, value)),
        }
    }
    out
}

/// Start observing one outgoing request; `None` when no inspector captures.
pub fn observe_request(start: RequestStart<'_>) -> Option<ObservedRequest> {
    if !ACTIVE.load(Ordering::Acquire) {
        return None;
    }
    let (source, limits, lifetime) = {
        let slot = INSTALLED.read().ok()?;
        let installed = slot.as_ref()?;
        (installed.source.clone(), installed.capture?, installed.lifetime.clone())
    };
    Some(observe_with(source, limits, lifetime, start))
}

/// Undici's message for a failed network request, which the original recorded as `fetch/error`.
pub const FETCH_FAILED: &str = "TypeError: fetch failed";

/// Undici's error for a response body whose connection failed mid-read, which the original
/// recorded as the clone reader's `responseCaptureError` (and `request-body-end` `captureError`).
pub const BODY_TERMINATED: &str = "TypeError: terminated";

/// [`observe_request`] for a built `reqwest` request: method, URL and headers as sent, and a
/// buffered body reported and ended at once. A streaming body is reported by the caller
/// through [`ObservedRequest::take_request_body`].
pub fn observe_built(request: &reqwest::Request) -> Option<ObservedRequest> {
    let mut observed = observe_request(RequestStart {
        url: request.url().as_str(),
        method: request.method().as_str(),
        headers: header_entries(request.headers()),
        has_body: request.body().is_some(),
    })?;
    if let Some(bytes) = request.body().and_then(reqwest::Body::as_bytes) {
        observed.request_body(bytes);
        observed.request_body_end(None);
    }
    Some(observed)
}

/// Record the outcome of `client.execute(request)`: a transport error becomes `fetch/error`
/// (`TypeError: fetch failed`) and ends the observation; a response records its head and the
/// observation continues with the body.
pub fn after_send(
    observed: Option<ObservedRequest>,
    sent: &Result<reqwest::Response, reqwest::Error>,
) -> Option<ObservedRequest> {
    let mut observed = observed?;
    match sent {
        Ok(response) => {
            observed.response_head(response);
            Some(observed)
        }
        Err(_) => {
            observed.fail(FETCH_FAILED, false);
            None
        }
    }
}

/// [`observe_request`] against an explicit source (tests and non-global hubs).
pub fn observe_request_on(source: Arc<HostSource>, limits: CaptureLimits, start: RequestStart<'_>) -> ObservedRequest {
    observe_with(source, limits, Arc::default(), start)
}

fn observe_with(source: Arc<HostSource>, limits: CaptureLimits, lifetime: Arc<Lifetime>, start: RequestStart<'_>) -> ObservedRequest {
    let request_id = format!("fetch-{}", NEXT_REQUEST.fetch_add(1, Ordering::Relaxed) + 1);
    let headers: Vec<Value> = fetch_header_entries(start.headers).iter().map(|(k, v)| json!([k, v])).collect();
    let emitter = Arc::new(Emitter { source, limits, request_id, lifetime });
    emitter.emit("fetch/start", json!({
        "requestId": emitter.request_id, "url": start.url, "method": start.method,
        "headers": headers, "hasBody": start.has_body, "wallTimeMs": wall_time_ms(),
    }));
    let mut upload = RequestBodyCapture { emitter: emitter.clone(), bytes: 0, truncated: false, ended: false };
    if !start.has_body {
        upload.end(None);
    }
    ObservedRequest {
        emitter,
        upload: Some(upload),
        response_bytes: 0,
        response_truncated: false,
        response_seen: false,
        done: false,
    }
}

const ABORTED: &str = "AbortError: This operation was aborted";

struct Emitter {
    source: Arc<HostSource>,
    limits: CaptureLimits,
    request_id: String,
    lifetime: Arc<Lifetime>,
}

impl Emitter {
    fn emit(&self, topic: &str, payload: Value) {
        // Publisher failures are contained; the observed operation never sees them.
        let _ = self.source.publish(topic, payload, monotonic_ms());
    }

    /// Publish `bytes` as base64 chunks up to `limit`; returns (bytes kept, truncated).
    fn chunks(&self, topic: &str, bytes: &[u8], already: u64, limit: u64) -> (u64, bool) {
        let mut offset = 0usize;
        let mut sent = 0u64;
        while offset < bytes.len() {
            let remaining = limit.saturating_sub(already + sent);
            if remaining == 0 {
                return (sent, true);
            }
            let size = (self.limits.max_chunk_bytes.min(remaining) as usize).min(bytes.len() - offset);
            let data = base64::engine::general_purpose::STANDARD.encode(&bytes[offset..offset + size]);
            self.emit(topic, json!({ "requestId": self.request_id, "data": data }));
            sent += size as u64;
            offset += size;
        }
        (sent, false)
    }
}

/// The upload side of one observation: the original's separate request-body reader. It
/// completes independently of the response; dropping it open reports the abort.
pub struct RequestBodyCapture {
    emitter: Arc<Emitter>,
    bytes: u64,
    truncated: bool,
    ended: bool,
}

impl RequestBodyCapture {
    /// Report request-body bytes in send order. Like the original reader, capture ends at
    /// once when a byte past `maxRequestBodyBytes` arrives (truncated, no error) or when the
    /// inspector has stopped (`inspector stopped during body capture`).
    pub fn chunk(&mut self, bytes: &[u8]) {
        if self.ended {
            return;
        }
        if self.emitter.lifetime.stopped() {
            self.finish(Some(CAPTURE_STOPPED), false);
            return;
        }
        let limit = self.emitter.limits.max_request_body_bytes;
        let (sent, truncated) = self.emitter.chunks("fetch/request-body-chunk", bytes, self.bytes, limit);
        self.bytes += sent;
        self.truncated |= truncated;
        if truncated {
            self.finish(None, false);
        }
    }

    /// Whether this capture has ended (end, overflow, stop or failure).
    pub fn is_ended(&self) -> bool {
        self.ended
    }

    /// The body was fully read (`None`) or its read failed with `capture_error`, which, as
    /// the original's `captureBody` catch, marks the retained prefix truncated.
    pub fn end(&mut self, capture_error: Option<&str>) {
        let failed = capture_error.is_some();
        self.finish(capture_error, failed);
    }

    fn finish(&mut self, capture_error: Option<&str>, truncated: bool) {
        if self.ended {
            return;
        }
        self.ended = true;
        let mut payload = json!({
            "requestId": self.emitter.request_id, "capturedBytes": self.bytes,
            "truncated": self.truncated || truncated,
        });
        if let Some(error) = capture_error {
            payload["captureError"] = Value::String(error.into());
        }
        self.emitter.emit("fetch/request-body-end", payload);
    }
}

impl Drop for RequestBodyCapture {
    fn drop(&mut self) {
        self.finish(Some(ABORTED), true);
    }
}

/// One in-flight observation. Dropping it unfinished reports a caller-side abort.
pub struct ObservedRequest {
    emitter: Arc<Emitter>,
    upload: Option<RequestBodyCapture>,
    response_bytes: u64,
    response_truncated: bool,
    response_seen: bool,
    done: bool,
}

impl ObservedRequest {
    pub fn request_id(&self) -> &str {
        &self.emitter.request_id
    }

    /// Detach the upload side so it completes on its own schedule (a streaming body still
    /// being sent after the response finished). `None` once taken.
    pub fn take_request_body(&mut self) -> Option<RequestBodyCapture> {
        self.upload.take()
    }

    /// Report request-body bytes in send order (while the upload side is not taken).
    pub fn request_body(&mut self, bytes: &[u8]) {
        if let Some(upload) = self.upload.as_mut() {
            upload.chunk(bytes);
        }
    }

    /// The request body finished, or its read failed with `capture_error` (truncated).
    pub fn request_body_end(&mut self, capture_error: Option<&str>) {
        if let Some(upload) = self.upload.as_mut() {
            upload.end(capture_error);
        }
    }

    /// Response head; `mimeType` is the lower-cased `content-type` essence. The upload side
    /// stays open: the response can arrive while the body is still being sent.
    pub fn response(&mut self, url: &str, status: u16, status_text: &str, headers: Vec<(String, String)>) {
        self.response_seen = true;
        let mime_type = headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
            .map(|(_, v)| v.split(';').next().unwrap_or("").trim().to_lowercase())
            .unwrap_or_default();
        let headers: Vec<Value> = fetch_header_entries(headers).iter().map(|(k, v)| json!([k, v])).collect();
        self.emitter.emit("fetch/response", json!({
            "requestId": self.emitter.request_id, "url": url, "status": status, "statusText": status_text,
            "headers": headers, "mimeType": mime_type,
        }));
    }

    /// [`ObservedRequest::response`] from a `reqwest` response head (final URL after redirects).
    pub fn response_head(&mut self, response: &reqwest::Response) {
        let status = response.status();
        let reason = status.canonical_reason().unwrap_or("");
        self.response(response.url().as_str(), status.as_u16(), reason, header_entries(response.headers()));
    }

    /// Report response-body bytes in arrival order. As the original reader, capture ends at
    /// once when a byte past `maxResponseBodyBytes` arrives (`fetch/end`, truncated, no error)
    /// or when the inspector has stopped (`inspector stopped during body capture`); later
    /// bytes and the caller's own `finish` are then ignored.
    pub fn response_body(&mut self, bytes: &[u8]) {
        if !self.response_seen || self.done {
            return;
        }
        if self.emitter.lifetime.stopped() {
            self.finish_inner(Some(CAPTURE_STOPPED), false);
            return;
        }
        let limit = self.emitter.limits.max_response_body_bytes;
        let (sent, truncated) = self.emitter.chunks("fetch/response-body-chunk", bytes, self.response_bytes, limit);
        self.response_bytes += sent;
        self.response_truncated |= truncated;
        if truncated {
            self.finish_inner(None, false);
        }
    }

    /// Whether the response capture has ended: a reader that only feeds the capture (a
    /// drain) stops reading here.
    pub fn is_ended(&self) -> bool {
        self.done
    }

    /// Register a background reader that only feeds this capture (`track(captureBody(...))`).
    /// `on_stop` runs once if the inspector stops first; the reader then calls
    /// [`ObservedRequest::stopped`] and drops the guard, which inspector shutdown awaits up
    /// to `stopTimeoutMs`. `None` when the inspector has already stopped: do not read.
    pub fn drain_guard(&self, on_stop: impl FnOnce() + Send + 'static) -> Option<DrainGuard> {
        let lifetime = &self.emitter.lifetime;
        let mut state = lifetime.state.lock().ok()?;
        if state.stopped {
            return None;
        }
        state.next += 1;
        let id = state.next;
        state.drains.insert(id, Some(Box::new(on_stop)));
        Some(DrainGuard { lifetime: lifetime.clone(), id })
    }

    /// The inspector stopped while this body was being read.
    pub fn stopped(mut self) {
        self.finish_inner(Some(CAPTURE_STOPPED), false);
    }

    /// The response body ended (or the caller stopped reading it with `capture_error`). An
    /// upload side that was not taken and is still open has no other owner: it reports the
    /// abort; a taken one completes independently.
    pub fn finish(mut self, capture_error: Option<&str>) {
        if capture_error.is_none() && self.emitter.lifetime.stopped() {
            // The original's clone reader was cancelled at stop, whatever the consumer did.
            self.finish_inner(Some(CAPTURE_STOPPED), false);
            return;
        }
        self.finish_inner(capture_error, capture_error.is_some());
    }

    /// The request failed before the response head (`fetch/error`).
    pub fn fail(mut self, message: &str, canceled: bool) {
        if self.done {
            return;
        }
        self.upload = None;
        self.done = true;
        self.emitter.emit("fetch/error", json!({ "requestId": self.emitter.request_id, "message": message, "canceled": canceled }));
    }

    fn finish_inner(&mut self, capture_error: Option<&str>, truncated: bool) {
        if self.done {
            return;
        }
        self.upload = None;
        self.done = true;
        let mut payload = json!({
            "requestId": self.emitter.request_id, "capturedBytes": self.response_bytes,
            "responseBodyTruncated": self.response_truncated || truncated,
        });
        if let Some(error) = capture_error {
            payload["responseCaptureError"] = Value::String(error.into());
        }
        self.emitter.emit("fetch/end", payload);
    }
}

impl Drop for ObservedRequest {
    fn drop(&mut self) {
        if self.done {
            return;
        }
        if self.response_seen {
            self.finish_inner(Some(ABORTED), true);
        } else {
            self.upload = None;
            self.done = true;
            self.emitter.emit("fetch/error", json!({ "requestId": self.emitter.request_id, "message": ABORTED, "canceled": true }));
        }
    }
}
