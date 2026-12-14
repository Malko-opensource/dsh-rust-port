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
//!   selector parse or upgrade, in the WebServer's denial format (`no-store`, status body);
//!   unrouted upgrades under the prefix are closed before admission. `/devtools/page/<id>`
//!   keeps the Worker's rule (loopback only). WebSocket parity with `ws`: first offered
//!   subprotocol selected, peer close code and reason echoed.
//!   Bodies never exceed the configured prefixes; capture redacts nothing, exactly like the
//!   original ("does not redact credentials, cookies, query values, or payloads"), so the
//!   endpoint must be treated as holding secrets. New bounds the original lacked: queued
//!   outbound bytes per connection plus 64 bytes per queued entry (`maxSessionOutboundBytes`,
//!   at least one escaped `getRequestPostData` reply and one source frame, each plus the
//!   entry charge; over-budget readers are disconnected),
//!   a 10 s absolute handshake deadline and 64 concurrent connections.
//! - Product entry: [`host::start_inspector`] takes an [`host::InspectorHost`] (config, asset
//!   directory, admission, bridge, plugin fibers) and returns the handle the host keeps until
//!   shutdown; admission and bridge are in place before the listener accepts.
//!
//! # Replaced
//! - Node Worker + `node:inspector` -> an in-process hub on std threads ([`server`]); readiness
//!   within `startupTimeoutMs`, quiescent stop within `stopTimeoutMs`.
//! - `globalThis.fetch` wrapping in the Host process -> one capture chokepoint
//!   ([`capture::observe_built`] at the actual send, then head, body chunks, end/error). Host
//!   call sites only: desktop-shell traffic (file actions, policy, updates) ran in Electron main
//!   and stays out. Today the only Host HTTP client is the DeepSeek Messages provider; the
//!   other pinned Host fetches (listing, files, account, MCP HTTP, forge, market, web, speech)
//!   have no Rust port yet. A successful stream reads on to HTTP EOF like the response clone,
//!   in a drain registered with [`capture::ObservedRequest::drain_guard`]: capture ends at the
//!   byte limit, inspector stop ends it (`inspector stopped during body capture`) and awaits
//!   the drains up to `stopTimeoutMs`. A body read failure keeps `TypeError: terminated`;
//!   redirects (`redirect: 'error'`) are `fetch/error` without a head; dropping an unfinished
//!   observation records the abort. Header lists follow Fetch `Headers.entries()`.
//!   Costs one atomic load when the inspector is stopped or `captureFetch` is false.
//! - Cordis collector -> [`cordis::CordisTreeProducer`] over the inspected root, a
//!   [`FiberSource`] from `InspectorHost::fiber_source`, with the collector's node and byte
//!   truncation; [`fibers_changed`] from that root only marks the tree dirty and one counted
//!   hub thread re-collects and re-publishes, coalescing a burst.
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
//!   Sources, Cordis tree).
//! - Client ingest (`endpoint.ts` `acceptIngest`, `hub.ts` registry) -> [`server`] +
//!   [`source::SourceRegistry`]: the same frames ([`frames`], [`client_codec`]: `source/*`,
//!   `query/*`, `client-runtime/*`, `client-console/*`, `client-sources/*`, original messages),
//!   generations, gaps -> `source/resnapshot`, `source/rejected` + close 1008, frames bounded
//!   by `maxSourceFrameBytes`. The Host source goes through the same registry in process. Client
//!   records feed network and Cordis; Client Console arrives only as `client-console/event`.
//!   A Client opens `endpoint.client.endpoint` with the token as its only subprotocol (echoed in
//!   the 101), sends `source/open`, waits for `source/accepted`, then `source/replace` / `append`.
//! - Worker-to-Client RPC (`query-router.ts`, `runtime-rpc.ts`, `source-rpc.ts`) -> [`query`] and
//!   [`rpc`]: request ids, `clientRuntimeTimeoutMs` deadlines on one timer thread, cancel,
//!   session-closed, response acknowledgement, generation and capability checks, exposed as
//!   [`rpc::ClientRealms`] (`InspectorHandle::client_realms`).
//! - Host page target realm routing (`realm-sessions.ts`, `domains/{runtime,debugger,dom}`) ->
//!   [`realm_sessions`], [`cdp_runtime`], [`cdp_debugger`], [`cdp_dom`]: every visible Client
//!   (`?clientSourceId=` or all) gets its own execution context, console subscription, Runtime
//!   and Sources sessions, connection-scoped object and script ids; read-only Sources; the
//!   Cordis Elements projection with live mutations and Runtime<->DOM object binding. Realm
//!   admission/removal runs inside the hub's delivery (ordered, no subscription listener);
//!   each connection owns its DOM backend ids and script ids (the original shared them).
//!
//! # Dropped (and why)
//! - Host `Runtime.evaluate`/`callFunctionOn`, `Debugger`, `Profiler`, `HeapProfiler`, `Schema`,
//!   host Sources, Memory and Performance panels: the host is native Rust; there is no JS heap,
//!   script or V8 CPU profile to attach to. These methods answer a CDP error naming the reason.
//! - Regular expressions (`searchInContent` `isRegex`, `urlRegex`) use the shared V8-compatible
//!   flagless matcher (`hook_protocol::js_regexp`), `i` as a scoped modifier after the raw
//!   pattern validates. The original compiles with `u`/`iu`: its stricter grammar, `\u{...}`,
//!   code-point matching (`^.$` on an astral character) and Unicode folding are not reproduced.
//! - Host Cordis publication can show an intermediate tree within one synchronous refresh.
//! - `ERR_FEATURE_UNAVAILABLE_ON_PLATFORM` fallback (no Worker host exists); bind failures fail.
//! - `--inspect` opening an external Chrome window: the shell owns window launching.
//! - Direct Undici bypass caveat: in Rust every call site is explicit, so coverage is a wiring
//!   checklist instead of a monkeypatch.
//!
//! # Not yet in this slice
//! - The Client-side transport and query peer (page JavaScript) and the bottom panel (28
//!   client files), the WebView2 bridge implementation in `desktop/`, a desktop owner
//!   credential for `/inspector/devtools*` (503 until one exists), and applying the call-site
//!   patches (provider capture, plugin-host fibers and console, plugin and desktop lifecycle).

pub mod admission;
pub mod buffer;
pub mod capture;
pub mod cdp;
mod cdp_debugger;
mod cdp_dom;
mod cdp_runtime;
pub mod client_bridge;
pub mod client_codec;
pub mod config;
pub mod console;
pub mod cordis;
pub mod event_source;
mod fiber_hook;
pub mod frames;
pub mod host;
pub mod json;
pub mod network_domain;
pub mod network_store;
pub mod query;
mod realm_sessions;
pub mod rpc;
pub mod server;
pub mod source;
pub mod ws;

#[cfg(test)]
mod ingest_tests;
#[cfg(test)]
mod tests;

use serde_json::Value;
use std::sync::Arc;

pub use config::{InspectorOptions, InspectorSpec};
pub use admission::{Admission, AdmissionRequest, InspectorAdmission, InspectorPeer};
pub use cordis::FiberRecord;
pub use fiber_hook::{fibers_changed, FiberSource};
pub use host::{start_inspector, InspectorHost};
pub use rpc::{ClientRealms, ClientRpcError, ClientRuntimeTarget, ClientRuntimeTargetEvent, RpcReply};
pub use server::{start_inspector_with_options, InspectorEndpoint, InspectorHandle};

/// Cordis plugin name shared with the Client face.
pub const NAME: &str = "experimental-inspector";
/// The package the profile names (`@deepseek-ai/dsh-experimental-inspector`).
pub const PACKAGE: &str = "@deepseek-ai/dsh-experimental-inspector";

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
