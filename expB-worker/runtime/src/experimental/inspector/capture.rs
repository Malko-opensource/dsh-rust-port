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
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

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
}

static ACTIVE: AtomicBool = AtomicBool::new(false);
static INSTALLED: RwLock<Option<Installed>> = RwLock::new(None);
static NEXT_REQUEST: AtomicU64 = AtomicU64::new(0);

/// Install the running inspector's Host source; `capture` is `None` when `captureFetch` is false.
pub(crate) fn install(source: Arc<HostSource>, capture: Option<CaptureLimits>) {
    if let Ok(mut slot) = INSTALLED.write() {
        *slot = Some(Installed { source, capture });
        ACTIVE.store(true, Ordering::Release);
    }
}

/// Remove the hooks only when `source` is still the installed one (the original restored
/// `fetch` only when its wrapper was still in place).
pub(crate) fn uninstall(source: &Arc<HostSource>) {
    if let Ok(mut slot) = INSTALLED.write() {
        let ours = slot.as_ref().is_some_and(|i| Arc::ptr_eq(&i.source, source));
        if ours {
            *slot = None;
            ACTIVE.store(false, Ordering::Release);
        }
    }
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

/// Header entries from a `reqwest` map; duplicate names stay separate entries.
pub fn header_entries(headers: &reqwest::header::HeaderMap) -> Vec<(String, String)> {
    headers
        .iter()
        .map(|(name, value)| (name.as_str().to_string(), String::from_utf8_lossy(value.as_bytes()).into_owned()))
        .collect()
}

/// Start observing one outgoing request; `None` when no inspector captures.
pub fn observe_request(start: RequestStart<'_>) -> Option<ObservedRequest> {
    if !ACTIVE.load(Ordering::Acquire) {
        return None;
    }
    let (source, limits) = {
        let slot = INSTALLED.read().ok()?;
        let installed = slot.as_ref()?;
        (installed.source.clone(), installed.capture?)
    };
    Some(observe_request_on(source, limits, start))
}

/// [`observe_request`] against an explicit source (tests and non-global hubs).
pub fn observe_request_on(source: Arc<HostSource>, limits: CaptureLimits, start: RequestStart<'_>) -> ObservedRequest {
    let request_id = format!("fetch-{}", NEXT_REQUEST.fetch_add(1, Ordering::Relaxed) + 1);
    let headers: Vec<Value> = start.headers.iter().map(|(k, v)| json!([k, v])).collect();
    let emitter = Arc::new(Emitter { source, limits, request_id });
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
    /// Report request-body bytes in send order; bytes past `maxRequestBodyBytes` are not kept.
    pub fn chunk(&mut self, bytes: &[u8]) {
        if self.ended {
            return;
        }
        let limit = self.emitter.limits.max_request_body_bytes;
        let (sent, truncated) = self.emitter.chunks("fetch/request-body-chunk", bytes, self.bytes, limit);
        self.bytes += sent;
        self.truncated |= truncated;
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
        let headers: Vec<Value> = headers.iter().map(|(k, v)| json!([k, v])).collect();
        self.emitter.emit("fetch/response", json!({
            "requestId": self.emitter.request_id, "url": url, "status": status, "statusText": status_text,
            "headers": headers, "mimeType": mime_type,
        }));
    }

    pub fn response_body(&mut self, bytes: &[u8]) {
        if !self.response_seen || self.done {
            return;
        }
        let limit = self.emitter.limits.max_response_body_bytes;
        let (sent, truncated) = self.emitter.chunks("fetch/response-body-chunk", bytes, self.response_bytes, limit);
        self.response_bytes += sent;
        self.response_truncated |= truncated;
    }

    /// The response body ended (or the caller stopped reading it with `capture_error`). An
    /// upload side that was not taken and is still open has no other owner: it reports the
    /// abort; a taken one completes independently.
    pub fn finish(mut self, capture_error: Option<&str>) {
        self.finish_inner(capture_error, capture_error.is_some());
    }

    /// The request failed before or after the response head (`fetch/error`).
    pub fn fail(mut self, message: &str, canceled: bool) {
        self.upload = None;
        self.done = true;
        self.emitter.emit("fetch/error", json!({ "requestId": self.emitter.request_id, "message": message, "canceled": canceled }));
    }

    fn finish_inner(&mut self, capture_error: Option<&str>, truncated: bool) {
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
