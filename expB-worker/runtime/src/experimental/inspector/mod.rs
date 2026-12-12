//! Redesign of `packages/experimental/inspector` (`@deepseek-ai/dsh-experimental-inspector`) for
//! the Rust host and Tauri shell. The original is a cross-realm CDP hub: a Node Worker serves
//! `/json`, `/json/list`, `/json/version`, one page target at `/devtools/page/<targetId>` and the
//! Client source socket `/ingest`; the Host WebServer serves the mirrored Chrome DevTools frontend
//! at `/inspector/devtools` (redirect to `devtools_app.html`, GET/HEAD, 404/405, `nosniff`), the
//! `/inspector/devtools/cdp` relay and `/api/experimental-inspector/bootstrap`.
//!
//! # Kept (same user-visible product)
//! - Plugin name `experimental-inspector`, every config key with the original defaults and
//!   checks ([`config`]): `host` only `127.0.0.1`, `port` 9230 (library default 0), occupied
//!   ports advance upward, `captureFetch` true, body limits 8 MiB / 32 MiB / 48 KiB chunks,
//!   256 MiB journal, 2000 requests, 128 KiB frames (>= 5121), queue, timeout and Cordis limits.
//! - The hub endpoint ([`server`]): same discovery JSON, target title `DeepSeek Harness Host`,
//!   `devtools://` URL, `clientSourceId` selection (empty or repeated -> 400), `/ingest` admission
//!   (random `dsh-inspector-v<N>-<token>` subprotocol, loopback or listed origins), and the
//!   `/inspector/devtools` asset rules served from the built frontend directory.
//! - The observation path: `publish(topic, json)` validates lossless JSON and enqueues into a
//!   bounded [`buffer::InspectorSourceBuffer`] (drop-oldest, sequence gaps reported as `dropped`);
//!   it never waits for the hub. A pump thread drains batches into the source registry.
//! - Network: the `fetch/*` topics, [`network_store::NetworkStore`] retention and eviction,
//!   Server-Sent Event parsing, and the CDP projection ([`network_domain`]) with
//!   `getResponseBody`, `getRequestPostData`, `streamResourceContent`, the `dshInspector*`
//!   truncation fields and the no-op cache/cookie methods.
//! - The custom `DSHInspector` domain exactly as the original exercised it: `enable` (returns
//!   sources, then `sourcesChanged` events), `disable`, `getSources`, `getCordisTree`. The
//!   original surfaced no session, agent or job state; it surfaced plugin composition only as
//!   the Cordis Context/Fiber tree, which [`cordis`] validates with the original schema rules.
//! - Security: loopback bind only. `/inspector/devtools*` and its `/cdp` relay keep the original
//!   admission ([`admission`]): the host installs an authorizer; without one they answer 503,
//!   unauthenticated 401, a non-owner principal 403 `no-store`, before any redirect, file read,
//!   selector parse or upgrade. `/devtools/page/<id>` keeps the Worker's rule (loopback only).
//!   Bodies never exceed the configured prefixes; capture redacts nothing, exactly like the
//!   original ("does not redact credentials, cookies, query values, or payloads"), so the
//!   endpoint must be treated as holding secrets. New bounds the original lacked: queued
//!   outbound bytes per CDP connection (`maxSessionOutboundBytes`, over-budget readers are
//!   disconnected), a 10 s absolute handshake deadline and 64 concurrent connections.
//!
//! # Replaced
//! - Node Worker + `node:inspector` -> an in-process hub on std threads ([`server`]); readiness
//!   within `startupTimeoutMs`, quiescent stop within `stopTimeoutMs`.
//! - `globalThis.fetch` wrapping -> one capture chokepoint ([`capture::observe_request`]). Every
//!   outgoing HTTP call site (LLM providers, MCP HTTP, forge, webhooks, updates) reports its
//!   request, body chunks, response head, body chunks and end/error; the chokepoint applies the
//!   per-body prefix limits and chunking, publishes the same `fetch/*` records, and costs one
//!   atomic load when the inspector is stopped or `captureFetch` is false. Dropping an unfinished
//!   observation reports the caller-side abort the way an aborted fetch did.
//! - Host Console (V8 `Runtime.consoleAPICalled`) -> [`console::console_api`]: runtime log lines
//!   become `Runtime.consoleAPICalled` with string arguments in one default `Host` execution
//!   context, replayed from a 1000-entry ring on `Runtime.enable` (V8's console storage bound).
//!   `Log.enable`/`Console.enable` stay no-ops so lines are not shown twice.
//! - Client realm. Windows: the shell bridges WebView2's DevTools protocol
//!   (`CallDevToolsProtocolMethod(ForSession)` + per-event `GetDevToolsProtocolEventReceiver`)
//!   through [`client_bridge::ClientCdpBridge`]; each bridged webview is listed in `/json` as its
//!   own page target and proxied verbatim, so Elements, Console, Sources, Network and Debugger
//!   work on the real renderer. A `--remote-debugging-port` was rejected: it opens a second
//!   unauthenticated port for the whole browser process, including guest browser surfaces.
//!   macOS (WKWebView) and Linux (WebKitGTK) expose no CDP: no client target is listed there;
//!   the client realm is reachable only through the cross-platform `/ingest` source (the
//!   original Client bridge running as page JavaScript: Console, Runtime evaluation, read-only
//!   Sources, Cordis tree), which lands with the client step.
//!
//! # Dropped (and why)
//! - Host `Runtime.evaluate`/`callFunctionOn`, `Debugger`, `Profiler`, `HeapProfiler`, `Schema`,
//!   host Sources, Memory and Performance panels: the host is native Rust; there is no JS heap,
//!   script or V8 CPU profile to attach to. These methods answer a CDP error naming the reason.
//! - `ERR_FEATURE_UNAVAILABLE_ON_PLATFORM` fallback (no Worker host exists); bind failures fail.
//! - `--inspect` opening an external Chrome window: the shell owns window launching.
//! - Direct Undici bypass caveat: in Rust every call site is explicit, so coverage is a wiring
//!   checklist instead of a monkeypatch.
//!
//! # Not yet in this slice
//! - Cordis Elements projection (`DOM.*`), Client ingest frames and Client Runtime/Sources RPC,
//!   the bottom panel and bootstrap route (28 client files), the WebView2 bridge implementation in
//!   `desktop/`, and wiring the capture and console hooks into their call sites.

pub mod admission;
pub mod buffer;
pub mod capture;
pub mod cdp;
pub mod client_bridge;
pub mod config;
pub mod console;
pub mod cordis;
pub mod event_source;
pub mod host;
pub mod json;
pub mod network_domain;
pub mod network_store;
pub mod server;
pub mod source;
pub mod ws;

#[cfg(test)]
mod tests;

use serde_json::Value;
use std::sync::Arc;

pub use config::{InspectorOptions, InspectorSpec};
pub use admission::{Admission, AdmissionRequest, InspectorAdmission, InspectorPeer};
pub use cordis::FiberRecord;
pub use host::{start_inspector, InspectorHost};
pub use server::{start_inspector_with_options, InspectorEndpoint, InspectorHandle};

/// Cordis plugin name shared with the Client face.
pub const NAME: &str = "experimental-inspector";

/// The `inspector` service: publish observations and read the shared composition tree.
#[derive(Clone)]
pub struct InspectorService {
    hub: Arc<server::Hub>,
}

impl InspectorService {
    /// Validate one observation and enqueue it without waiting for the hub.
    pub fn publish(&self, topic: &str, payload: Value, monotonic_ms: Option<f64>) -> Result<(), String> {
        let at = monotonic_ms.unwrap_or_else(json::monotonic_ms);
        self.hub.host_source().publish(topic, payload, at)
    }

    /// `cordis.getTree()`: the latest detached composition tree, without any CDP session.
    pub fn cordis_tree(&self) -> Value {
        self.hub.cordis_tree()
    }
}
