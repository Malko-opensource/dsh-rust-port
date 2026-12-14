//! Port of `src/host/tunnel-supervision.ts`: the owner host's supervision of its gateway worker
//! (commands, settlements, viewer requests forwarded to the reader), the share expiry timers, the
//! Relay rows still owed, title reconciliation, the registration payload, and the Relay probes
//! and claims.
//!
//! The host pieces it reads are traits: [`RelayAuthority`] (the three `relay-authority.ts` calls
//! the supervision makes), [`ViewerReadService`] (`viewer-read.ts`), [`SessionTitles`] (the
//! optional `sessions` + `sessionTitle` services), [`RelayFetch`] (the Relay transport),
//! [`TunnelWorkerLauncher`] (the worker: [`LiveTunnelWorkers`] runs [`run_tunnel_worker`]), and
//! [`SupervisionHost`] for the rest of `TunnelSupervisionDeps`.
//!
//! Thread policy: everything here is host state on the runtime thread. Timers and forwarded
//! requests are `spawn_local` tasks (callers run inside a `LocalSet`); time is tokio's clock read
//! through [`Clock`], so a paused test clock moves `Date.now()` and the timers together, as
//! vitest's fake timers do.
//!
//! Known differences:
//! - `void flushPendingRemovals()` after a connected share runs as a spawned task, so its first
//!   Relay request starts on the next turn of the loop instead of inside the event callback.
//! - A worker command sent from inside an event callback is queued on the live worker's channel
//!   instead of reaching the worker synchronously.
//! - `timer.unref()` has no counterpart: no task here keeps a process alive.
//! - `bundleVersion()` is the liveshare package's version ([`BUNDLE_VERSION`]), not read from a
//!   manifest at run time; `ownerIdentity` (unused by the original's supervision) is not a dep.

use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::time::Duration;

use base64::Engine as _;
use indexmap::IndexMap;
use serde_json::{Map, Value};
use sha2::Digest as _;
use tokio::sync::{mpsc, oneshot, Notify};
use tokio::task::JoinHandle;

use super::gateway_driver::Clock;
use super::owner_credential_file::{
    owner_credential_state, reported_owner_credential_expiry, save_owner_credential,
    StoredOwnerCredential,
};
use super::owner_http_routes::HostFuture;
use super::owner_identity::identity_subject_label;
use super::owner_persistence::{encode_uri_component, PendingRelayRemoval};
use super::owner_types::{AccessMode, OwnerShare};
use super::fork_policy::ViewerSessionMode;
use super::relay_fetch::{describe_transport_failure, FetchError, RelayFetch, RelayRequest, RelayResponse};
use super::relay_url::normalize_relay_url;
use super::tunnel_child::{run_tunnel_worker, TunnelHostInput};
use super::viewer_channel::{parse_viewer_request, ViewerAnswer, ViewerRequest};
use super::viewer_principal::primary_session_id_of;
use super::wire_json::is_record;
use crate::experimental::liveshare_protocol::js_json::{self, js_str, JsJson};
use crate::experimental::liveshare_protocol::js_string::well_formed;

/// Longest wait one timer may take; a deadline beyond it is waited for in steps.
pub const MAX_EXPIRY_TIMER_MS: f64 = 2_147_483_647.0;
/// How long one stopped share's Relay deletion waits before this host tries it again.
pub const PENDING_REMOVAL_RETRY_MS: u64 = 30_000;
/// Longest wait between two attempts.
pub const PENDING_REMOVAL_MAX_WAIT_MS: u64 = 30 * 60_000;
/// Longest wait for the Relay's answer to one registration check.
pub const REGISTRATION_CHECK_TIMEOUT_MS: u64 = 5_000;
/// Deadline of a row deletion, a credential probe, and a connectivity check.
pub const RELAY_PROBE_TIMEOUT_MS: u64 = 5_000;
/// The liveshare bundle's version (`packages/experimental/liveshare/package.json` at the pin).
pub const BUNDLE_VERSION: Option<&str> = Some("0.2.3-alpha.3");

const CREDENTIAL_REFUSAL_CODES: [&str; 2] = ["owner credential required", "owner credential invalid"];
const GATEWAY_REFUSAL_CODE: &str = "gateway authentication required";

/// `refusalText(code)`: what a refused registration check tells the owner.
pub fn refusal_text(code: &str) -> String {
    if CREDENTIAL_REFUSAL_CODES.contains(&code) {
        return format!("this address did not accept this host's owner credential (relay refused registration code={code})");
    }
    if code == GATEWAY_REFUSAL_CODE {
        return format!("this share's registration token does not match the one the Relay holds (relay refused registration code={code})");
    }
    format!("the Relay refused this registration (relay refused registration code={code})")
}

/// `ownerPlatform(platform)` over Node's `process.platform` names.
pub fn owner_platform(node_platform: &str) -> Option<&'static str> {
    match node_platform {
        "darwin" => Some("macos"),
        "win32" => Some("windows"),
        "linux" => Some("linux"),
        _ => None,
    }
}

/// `process.platform` for this build.
pub fn node_platform() -> &'static str {
    match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    }
}

/// `refreshedShareTitle(recorded, current)`.
pub fn refreshed_share_title(recorded: &str, current: Option<&Value>) -> Option<String> {
    let current = js_str(current?)?;
    (!current.is_empty() && current != recorded).then(|| current.to_owned())
}

/// `String(error)` of an `Error` the original throws with this message.
fn thrown(message: String) -> String {
    format!("Error: {message}")
}

fn normalized(relay: &str) -> Result<String, String> {
    normalize_relay_url(relay).map_err(thrown)
}

/// Node's `setTimeout` delay: below 1 ms or past `TIMEOUT_MAX` it waits 1 ms.
fn node_delay(ms: f64) -> Duration {
    let ms = if (1.0..=MAX_EXPIRY_TIMER_MS).contains(&ms) { ms } else { 1.0 };
    Duration::from_secs_f64(ms / 1000.0)
}

/// `URLSearchParams#set(name, value)`, then the whole query re-serialized.
pub(crate) fn set_search_param(url: &mut url::Url, name: &str, value: &str) {
    let mut pairs: Vec<(String, String)> = url.query_pairs().into_owned().collect();
    match pairs.iter().position(|(k, _)| k == name) {
        Some(at) => {
            pairs[at].1 = value.to_owned();
            let mut index = 0;
            pairs.retain(|(k, _)| {
                let keep = index <= at || k != name;
                index += 1;
                keep
            });
        }
        None => pairs.push((name.to_owned(), value.to_owned())),
    }
    url.set_query(None);
    url.query_pairs_mut().extend_pairs(pairs);
}

/// `response.json()`: the body as held JSON, or the `SyntaxError` message.
fn response_json(response: &RelayResponse) -> Result<JsJson, String> {
    let text = String::from_utf8_lossy(&response.body);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    js_json::parse(text).ok_or_else(|| {
        let error = crate::experimental::timeline::json::json_parse_error(text).unwrap_or_default();
        error.strip_prefix("SyntaxError: ").unwrap_or(&error).to_owned()
    })
}

/// An `AbortController`'s signal: aborted once, with a reason; listeners run inside `abort`.
#[derive(Clone, Default)]
pub struct AbortSignal(Rc<AbortState>);

#[derive(Default)]
struct AbortState {
    reason: RefCell<Option<String>>,
    listeners: RefCell<Vec<Box<dyn FnOnce(&str)>>>,
    notify: Notify,
}

impl AbortSignal {
    pub fn new() -> Self {
        Self::default()
    }
    /// `signal.aborted`.
    pub fn aborted(&self) -> bool {
        self.0.reason.borrow().is_some()
    }
    /// `signal.reason.message`.
    pub fn reason(&self) -> Option<String> {
        self.0.reason.borrow().clone()
    }
    /// `signal.addEventListener('abort', ...)`; runs inside a later [`AbortSignal::abort`].
    pub fn on_abort(&self, listener: impl FnOnce(&str) + 'static) {
        if !self.aborted() {
            self.0.listeners.borrow_mut().push(Box::new(listener));
        }
    }
    /// Resolves once the signal is aborted.
    pub async fn wait(&self) {
        loop {
            let notified = self.0.notify.notified();
            if self.aborted() {
                return;
            }
            notified.await;
        }
    }
    /// `controller.abort(new Error(reason))`: a second abort does nothing.
    pub fn abort(&self, reason: &str) {
        if self.aborted() {
            return;
        }
        *self.0.reason.borrow_mut() = Some(reason.to_owned());
        let listeners = std::mem::take(&mut *self.0.listeners.borrow_mut());
        for listener in listeners {
            listener(reason);
        }
        self.0.notify.notify_waiters();
    }
}

/// One registration's settlement (`{ ok, error? }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settlement {
    pub ok: bool,
    pub error: Option<String>,
}

impl Settlement {
    fn failed(error: &str) -> Self {
        Self {
            ok: false,
            error: Some(error.to_owned()),
        }
    }
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("ok".into(), self.ok.into());
        if let Some(error) = &self.error {
            m.insert("error".into(), error.clone().into());
        }
        Value::Object(m)
    }
}

/// `ClaimOutcome`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClaimOutcome {
    pub claimed: u32,
    pub skipped: u32,
}

impl ClaimOutcome {
    pub fn to_json(&self) -> JsJson {
        JsJson::from_plain(serde_json::json!({"claimed": self.claimed, "skipped": self.skipped}))
    }
}

/// Per-Relay facts this host has learned (`{ supportsCredentials?, claim? }`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RelayFacts {
    pub supports_credentials: Option<bool>,
    /// A `ClaimOutcome` object as the owner routes store it.
    pub claim: Option<JsJson>,
}

/// The owner identity fields every registration carries (`ownerContext`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnerContext {
    pub owner_provider_id: Option<String>,
    pub owner_tenant_id: Option<String>,
}

/// The share fields one registration needs (`ShareRegistrationSource`). Strings are held text.
#[derive(Clone, Debug, PartialEq)]
pub struct ShareRegistrationSource {
    pub share_id: String,
    pub session_ids: Vec<String>,
    pub session_title: String,
    pub access_mode: AccessMode,
    pub relay: String,
    pub gateway_token: String,
    pub allowed_subject_ids: Vec<String>,
    pub expires_at: Option<String>,
    pub allows_fork: bool,
    pub session_mode: ViewerSessionMode,
}

impl From<&OwnerShare> for ShareRegistrationSource {
    fn from(share: &OwnerShare) -> Self {
        Self {
            share_id: share.share_id.clone(),
            session_ids: share.session_ids.clone(),
            session_title: share.session_title.clone(),
            access_mode: share.access_mode,
            relay: share.relay.clone(),
            gateway_token: share.gateway_token.clone(),
            allowed_subject_ids: share.allowed_subject_ids.clone(),
            expires_at: share.expires_at.clone(),
            allows_fork: share.allows_fork,
            session_mode: share.session_mode,
        }
    }
}

/// The `relay-authority.ts` calls the supervision makes.
pub trait RelayAuthority {
    /// `applyRelayAccess(shareId, frame)`: one `share-access-state` frame.
    fn apply_relay_access(&self, share_id: &str, state: &JsJson);
    /// `forgetRelayAccess(shareId)`.
    fn forget_relay_access(&self, share_id: &str);
    /// `invalidateRelayAccess(shareId)`.
    fn invalidate_relay_access(&self, share_id: &str);
}

/// The `viewer-read.ts` calls the supervision makes.
pub trait ViewerReadService {
    /// `answer(shareId, request, actor, signal)`. `Err` is the rejection's text
    /// (`error.message` of an `Error`, else `String(error)`).
    fn answer(
        &self,
        share_id: &str,
        request: ViewerRequest,
        actor: &JsJson,
        signal: AbortSignal,
    ) -> HostFuture<Result<ViewerAnswer, String>>;
    /// `closeShare(shareId)`.
    fn close_share(&self, share_id: &str);
}

/// The optional `sessions` + `sessionTitle` services.
pub trait SessionTitles {
    /// `sessions.get(id)`, then `sessionTitle.get(session)?.title`: `None` when no Session is
    /// listed, `Some(None)` when the fold states no title.
    fn title(&self, session_id: &str) -> Option<Option<JsJson>>;
}

/// The rest of `TunnelSupervisionDeps`.
pub trait SupervisionHost {
    /// `viewerRead()`.
    fn viewer_read(&self) -> Rc<dyn ViewerReadService>;
    /// `accessChanged()`.
    fn access_changed(&self);
    /// `cancelShareTurn(shareId)`.
    fn cancel_share_turn(&self, share_id: &str);
    /// `reconcileSourceAccess(sessionId)`.
    fn reconcile_source_access(&self, session_id: &str);
    /// `cancelChildTurns(shareId)`.
    fn cancel_child_turns(&self, share_id: &str);
    /// `disposed()`.
    fn disposed(&self) -> bool;
    /// `ownerCredentialFile`.
    fn owner_credential_file(&self) -> PathBuf;
    /// `storedCredential()`.
    fn stored_credential(&self) -> Option<StoredOwnerCredential>;
    /// `setStoredCredential(credential)`.
    fn set_stored_credential(&self, credential: StoredOwnerCredential);
    /// `persistOwnerState()`; `Err` is `String(error)` of the rejection.
    fn persist_owner_state(&self) -> HostFuture<Result<(), String>>;
    /// Both title services, when the profile provides both (`ctx.get('sessions')`,
    /// `ctx.get('sessionTitle')`).
    fn session_titles(&self) -> Option<Rc<dyn SessionTitles>>;
    /// `console.warn(line)`.
    fn warn(&self, line: String);
    /// `console.error(line)`.
    fn error(&self, line: String);
}

/// One running worker (`TunnelWorker`).
pub trait TunnelWorkerHandle {
    /// `worker.send(command)`.
    fn send(&self, command: &JsJson);
    /// `worker.stop()`.
    fn stop(&self) -> HostFuture<()>;
}

/// `new TunnelWorker(...)`, `onEvent(listener)`, `start()`.
pub trait TunnelWorkerLauncher {
    fn launch(&self, listener: Rc<dyn Fn(JsJson)>) -> Rc<dyn TunnelWorkerHandle>;
}

/// The live worker: [`run_tunnel_worker`] as a local task.
pub struct LiveTunnelWorkers {
    pub client: reqwest::Client,
    pub clock: Clock,
    /// The worker supervisor's own warnings.
    pub warn: Rc<RefCell<dyn FnMut(String)>>,
}

struct LiveWorkerHandle {
    input: mpsc::UnboundedSender<TunnelHostInput>,
}

impl TunnelWorkerLauncher for LiveTunnelWorkers {
    fn launch(&self, listener: Rc<dyn Fn(JsJson)>) -> Rc<dyn TunnelWorkerHandle> {
        let (input, receiver) = mpsc::unbounded_channel();
        let sink: Rc<RefCell<dyn FnMut(JsJson)>> =
            Rc::new(RefCell::new(move |event: JsJson| listener(event)));
        tokio::task::spawn_local(run_tunnel_worker(
            receiver,
            sink,
            self.warn.clone(),
            self.client.clone(),
            self.clock,
        ));
        let _ = input.send(TunnelHostInput::Start);
        Rc::new(LiveWorkerHandle { input })
    }
}

impl TunnelWorkerHandle for LiveWorkerHandle {
    fn send(&self, command: &JsJson) {
        let _ = self.input.send(TunnelHostInput::Send(command.clone()));
    }
    fn stop(&self) -> HostFuture<()> {
        let (done, stopped) = oneshot::channel();
        let sent = self.input.send(TunnelHostInput::Stop(done)).is_ok();
        Box::pin(async move {
            if sent {
                let _ = stopped.await;
            }
        })
    }
}

/// The supervision's inputs (`TunnelSupervisionDeps`).
pub struct TunnelSupervisionDeps {
    /// Shares this host publishes, in insertion order; shared with the share host.
    pub owner_shares: Rc<RefCell<IndexMap<String, OwnerShare>>>,
    /// Relay rows this host stopped but has not deleted.
    pub pending_removals: Rc<RefCell<IndexMap<String, PendingRelayRemoval>>>,
    pub instance_id: String,
    pub allowed_subject_ids: Vec<String>,
    pub owner_context: OwnerContext,
    pub relay: Rc<dyn RelayAuthority>,
    pub host: Rc<dyn SupervisionHost>,
    pub relay_fetch: Rc<dyn RelayFetch>,
    pub workers: Rc<dyn TunnelWorkerLauncher>,
    pub clock: Clock,
    /// `process.platform` (see [`node_platform`]).
    pub platform: &'static str,
}

struct PendingShare {
    resolve: Rc<RefCell<Option<oneshot::Sender<Settlement>>>>,
    timer: JoinHandle<()>,
}

struct State {
    pending: HashMap<String, PendingShare>,
    forwarded: HashMap<String, AbortSignal>,
    forwarded_tasks: HashMap<u64, JoinHandle<()>>,
    next_task: u64,
    expiry: HashMap<String, JoinHandle<()>>,
    worker: Option<Rc<dyn TunnelWorkerHandle>>,
    removal_timer: Option<JoinHandle<()>>,
    removal_wait: u64,
    facts: HashMap<String, RelayFacts>,
}

struct Inner {
    deps: TunnelSupervisionDeps,
    state: RefCell<State>,
    me: Weak<Inner>,
}

/// `createTunnelSupervision(deps)`.
#[derive(Clone)]
pub struct TunnelSupervision {
    inner: Rc<Inner>,
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(js_str)
}

impl TunnelSupervision {
    pub fn new(deps: TunnelSupervisionDeps) -> Self {
        let inner = Rc::new_cyclic(|me| Inner {
            deps,
            state: RefCell::new(State {
                pending: HashMap::new(),
                forwarded: HashMap::new(),
                forwarded_tasks: HashMap::new(),
                next_task: 0,
                expiry: HashMap::new(),
                worker: None,
                removal_timer: None,
                removal_wait: PENDING_REMOVAL_RETRY_MS,
                facts: HashMap::new(),
            }),
            me: me.clone(),
        });
        Self { inner }
    }

    fn deps(&self) -> &TunnelSupervisionDeps {
        &self.inner.deps
    }

    fn weak(&self) -> Weak<Inner> {
        self.inner.me.clone()
    }

    fn upgrade(weak: &Weak<Inner>) -> Option<Self> {
        weak.upgrade().map(|inner| Self { inner })
    }

    fn now(&self) -> f64 {
        self.deps().clock.now() as f64
    }

    /// The worker's event listener (`settle`).
    pub fn settle(&self, event: JsJson) {
        let deps = self.deps();
        let e = event.as_held();
        let kind = text(e, "type").unwrap_or_default().to_owned();
        let share_id = text(e, "shareId").unwrap_or_default().to_owned();
        match kind.as_str() {
            "share-access-state" => {
                deps.relay.apply_relay_access(&share_id, &event);
                return;
            }
            "share-rpc-cancel" => {
                let token = text(e, "token").unwrap_or_default();
                let signal = self.inner.state.borrow().forwarded.get(token).cloned();
                if let Some(signal) = signal {
                    signal.abort("Relay request ended");
                }
                return;
            }
            "share-rpc-request" => {
                self.forward(&event, share_id);
                return;
            }
            "share-connected" => {
                deps.relay.forget_relay_access(&share_id);
                if let Some(share) = deps.owner_shares.borrow_mut().get_mut(&share_id) {
                    share.online = true;
                    share.reconnect_stopped = None;
                }
                // A share the Relay admitted proves this host can reach it.
                tokio::task::spawn_local(self.flush_pending_removals());
            }
            "share-error" | "share-closed" => {
                deps.relay.invalidate_relay_access(&share_id);
                if let Some(share) = deps.owner_shares.borrow_mut().get_mut(&share_id) {
                    share.online = false;
                    share.reconnect_stopped = (kind == "share-error"
                        && e.get("reconnectStopped") == Some(&Value::Bool(true)))
                    .then_some(true);
                }
                if kind == "share-error" {
                    let message = text(e, "message").unwrap_or_default();
                    deps.host
                        .warn(format!("[liveshare] share offline share={share_id} reason={message}"));
                }
            }
            _ => {}
        }
        if kind != "share-connected" && kind != "share-error" {
            return;
        }
        let entry = self.inner.state.borrow_mut().pending.remove(&share_id);
        let Some(entry) = entry else { return };
        entry.timer.abort();
        let settlement = if kind == "share-connected" {
            Settlement { ok: true, error: None }
        } else {
            let message = text(e, "message").unwrap_or_default();
            Settlement {
                ok: false,
                error: (!message.is_empty()).then(|| message.to_owned()),
            }
        };
        let sender = entry.resolve.borrow_mut().take();
        if let Some(sender) = sender {
            let _ = sender.send(settlement);
        }
    }

    fn rpc_response(event: &Value, status: f64, body: Value) -> JsJson {
        let mut m = Map::new();
        m.insert("type".into(), "share-rpc-response".into());
        m.insert("token".into(), event.get("token").cloned().unwrap_or(Value::Null));
        m.insert("id".into(), event.get("id").cloned().unwrap_or(Value::Null));
        m.insert("shareId".into(), event.get("shareId").cloned().unwrap_or(Value::Null));
        m.insert("status".into(), js_json::number_value(status));
        m.insert("body".into(), body);
        JsJson::from_held(Value::Object(m))
    }

    fn forward(&self, event: &JsJson, share_id: String) {
        let e = event.as_held();
        let body = JsJson::from_held(e.get("body").cloned().unwrap_or(Value::Null));
        let Some(request) = parse_viewer_request(&body) else {
            let refusal = serde_json::json!({"error": "invalid viewer request"});
            self.send(Self::rpc_response(e, 400.0, refusal));
            return;
        };
        let token = text(e, "token").unwrap_or_default().to_owned();
        let signal = AbortSignal::new();
        self.inner
            .state
            .borrow_mut()
            .forwarded
            .insert(token.clone(), signal.clone());
        let actor = JsJson::from_held(e.get("actor").cloned().unwrap_or(Value::Null));
        let answer = self
            .deps()
            .host
            .viewer_read()
            .answer(&share_id, request, &actor, signal.clone());
        let id = {
            let mut state = self.inner.state.borrow_mut();
            state.next_task += 1;
            state.next_task
        };
        let weak = self.weak();
        let held = e.clone();
        let task = tokio::task::spawn_local(async move {
            let result = answer.await;
            let Some(this) = Self::upgrade(&weak) else { return };
            if !signal.aborted() {
                match result {
                    Ok(answer) => this.send(Self::rpc_response(
                        &held,
                        answer.status,
                        answer.body.into_held(),
                    )),
                    Err(message) => {
                        this.deps().host.error(format!(
                            "[liveshare] viewer read failed share={share_id}: {message}"
                        ));
                        let failure = serde_json::json!({"error": "viewer-read-failed"});
                        this.send(Self::rpc_response(&held, 500.0, failure));
                    }
                }
            }
            let mut state = this.inner.state.borrow_mut();
            let current = state.forwarded.get(&token).is_some_and(|s| Rc::ptr_eq(&s.0, &signal.0));
            if current {
                state.forwarded.remove(&token);
            }
            state.forwarded_tasks.remove(&id);
        });
        self.inner.state.borrow_mut().forwarded_tasks.insert(id, task);
    }

    fn ensure_worker(&self) -> Rc<dyn TunnelWorkerHandle> {
        if let Some(worker) = self.inner.state.borrow().worker.clone() {
            return worker;
        }
        let weak = self.weak();
        let listener: Rc<dyn Fn(JsJson)> = Rc::new(move |event| {
            if let Some(this) = Self::upgrade(&weak) {
                this.settle(event);
            }
        });
        let worker = self.deps().workers.launch(listener);
        self.inner.state.borrow_mut().worker = Some(worker.clone());
        worker
    }

    /// `send(command)`: one command to the worker, starting it when it is not running.
    pub fn send(&self, command: JsJson) {
        let deps = self.deps();
        let held = command.as_held();
        let kind = text(held, "type");
        if kind == Some("remove-share") {
            deps.relay
                .invalidate_relay_access(text(held, "shareId").unwrap_or_default());
        }
        self.ensure_worker().send(&command);
        if kind == Some("add-share") {
            let id = held.get("share").and_then(|s| text(s, "shareId")).unwrap_or_default();
            if let Some(share) = deps.owner_shares.borrow_mut().get_mut(id) {
                share.reconnect_stopped = None;
            }
        }
    }

    /// `waitForShare(shareId, timeoutMs)`. The wait is registered at once; a second wait for the
    /// same share replaces the first entry, and either one's timer removes whichever entry is
    /// current when it fires, as the original's map does.
    pub fn wait_for_share(
        &self,
        share_id: &str,
        timeout_ms: f64,
    ) -> impl Future<Output = Settlement> + 'static {
        let (sender, receiver) = oneshot::channel();
        let resolve = Rc::new(RefCell::new(Some(sender)));
        let weak = self.weak();
        let id = share_id.to_owned();
        let own = resolve.clone();
        let timer = tokio::task::spawn_local(async move {
            tokio::time::sleep(node_delay(timeout_ms)).await;
            if let Some(this) = Self::upgrade(&weak) {
                this.inner.state.borrow_mut().pending.remove(&id);
            }
            let sender = own.borrow_mut().take();
            if let Some(sender) = sender {
                let _ = sender.send(Settlement::failed("gateway-timeout"));
            }
        });
        self.inner
            .state
            .borrow_mut()
            .pending
            .insert(share_id.to_owned(), PendingShare { resolve, timer });
        async move {
            receiver
                .await
                .unwrap_or_else(|_| Settlement::failed("host disposed"))
        }
    }

    /// `shareSpec(share, credential)`: the worker's registration for one share. `Err` is
    /// `String(error)` of what the original throws.
    pub fn share_spec(
        &self,
        share: &ShareRegistrationSource,
        credential: Option<&StoredOwnerCredential>,
    ) -> Result<JsJson, String> {
        let deps = self.deps();
        let owner_credential = self.registrable_credential_for_relay(&share.relay, credential)?;
        let session_id = primary_session_id_of(&share.session_ids).map_err(thrown)?.to_owned();
        let mut m = Map::new();
        let s = |v: &str| Value::String(v.to_owned());
        m.insert("shareId".into(), s(&share.share_id));
        m.insert("sessionId".into(), s(&session_id));
        m.insert("sessionTitle".into(), s(&share.session_title));
        m.insert("accessMode".into(), s(share.access_mode.name()));
        m.insert("relay".into(), s(&share.relay));
        m.insert("gatewayToken".into(), s(&share.gateway_token));
        if let Some(c) = owner_credential {
            m.insert("ownerCredential".into(), Value::String(c));
        }
        // ownerIdentityRow
        if let Some(v) = &deps.owner_context.owner_provider_id {
            m.insert("ownerProviderId".into(), s(v));
        }
        if let Some(v) = &deps.owner_context.owner_tenant_id {
            m.insert("ownerTenantId".into(), s(v));
        }
        let name = self.reader_facing_owner_name(&share.relay, credential)?;
        m.insert("ownerDisplayName".into(), Value::String(name));
        if let Some(version) = BUNDLE_VERSION {
            m.insert("dshVersion".into(), s(version));
        }
        if let Some(platform) = owner_platform(deps.platform) {
            m.insert("platform".into(), s(platform));
        }
        m.insert("ownerInstanceId".into(), s(&deps.instance_id));
        let mut subjects: Vec<Value> = Vec::new();
        for id in deps.allowed_subject_ids.iter().chain(&share.allowed_subject_ids) {
            if !subjects.iter().any(|v| v.as_str() == Some(id)) {
                subjects.push(s(id));
            }
        }
        m.insert("allowedSubjectIds".into(), Value::Array(subjects));
        if let Some(at) = &share.expires_at {
            m.insert("expiresAt".into(), s(at));
        }
        m.insert("allowsFork".into(), share.allows_fork.into());
        m.insert("sessionMode".into(), s(share.session_mode.name()));
        Ok(JsJson::from_held(Value::Object(m)))
    }

    /// `readerFacingOwnerName(relay, credential)`.
    fn reader_facing_owner_name(
        &self,
        relay: &str,
        credential: Option<&StoredOwnerCredential>,
    ) -> Result<String, String> {
        let status = self.owner_identity_status(relay, None, None, credential)?;
        let status = status.as_held();
        if let Some(name) = text(status, "displayName").filter(|n| !n.is_empty()) {
            return Ok(name.to_owned());
        }
        if let Some(subject) = text(status, "subjectId").filter(|n| !n.is_empty()) {
            return Ok(identity_subject_label(subject));
        }
        let url = url::Url::parse(relay).map_err(|_| "TypeError: Invalid URL".to_owned())?;
        let host = url.host_str().unwrap_or_default();
        Ok(match url.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.to_owned(),
        })
    }

    /// `scheduleShareExpiry(share)`.
    pub fn schedule_share_expiry(&self, share: &OwnerShare) {
        self.clear_share_expiry(&share.share_id);
        let at = share
            .expires_at
            .as_deref()
            .and_then(crate::experimental::liveshare_protocol::js_date::date_parse);
        let Some(at) = at.filter(|at| at.is_finite()) else { return };
        self.arm_share_expiry(share.share_id.clone(), share.session_ids.clone(), at - self.now());
    }

    fn arm_share_expiry(&self, share_id: String, session_ids: Vec<String>, delay_ms: f64) {
        let delay = delay_ms.min(MAX_EXPIRY_TIMER_MS).max(0.0);
        let weak = self.weak();
        let id = share_id.clone();
        let timer = tokio::task::spawn_local(async move {
            tokio::time::sleep(node_delay(delay)).await;
            if let Some(this) = Self::upgrade(&weak) {
                this.expire(id, session_ids);
            }
        });
        self.inner.state.borrow_mut().expiry.insert(share_id, timer);
    }

    fn expire(&self, share_id: String, session_ids: Vec<String>) {
        let deps = self.deps();
        drop(self.inner.state.borrow_mut().expiry.remove(&share_id));
        let deadline = deps
            .owner_shares
            .borrow()
            .get(&share_id)
            .and_then(|s| s.expires_at.clone())
            .and_then(|at| crate::experimental::liveshare_protocol::js_date::date_parse(&at));
        if let Some(deadline) = deadline.filter(|d| d.is_finite() && *d > self.now()) {
            self.arm_share_expiry(share_id, session_ids, deadline - self.now());
            return;
        }
        deps.host.cancel_share_turn(&share_id);
        deps.host.cancel_child_turns(&share_id);
        deps.host.viewer_read().close_share(&share_id);
        let sessions = deps
            .owner_shares
            .borrow()
            .get(&share_id)
            .map(|s| s.session_ids.clone())
            .unwrap_or(session_ids);
        for session_id in sessions {
            deps.host.reconcile_source_access(&session_id);
        }
        deps.host.access_changed();
    }

    /// `clearShareExpiry(shareId)`.
    pub fn clear_share_expiry(&self, share_id: &str) {
        let armed = self.inner.state.borrow_mut().expiry.remove(share_id);
        if let Some(armed) = armed {
            armed.abort();
        }
    }

    async fn fetch_with_deadline(
        &self,
        request: RelayRequest,
        on_deadline: FetchError,
    ) -> Result<RelayResponse, FetchError> {
        let deadline = request.deadline_ms;
        let fetch = self.deps().relay_fetch.fetch(request);
        match deadline {
            Some(ms) => tokio::time::timeout(Duration::from_millis(ms), fetch)
                .await
                .unwrap_or(Err(on_deadline)),
            None => fetch.await,
        }
    }

    /// `deleteRelayRow(relay, shareId, gatewayToken)`.
    pub fn delete_relay_row(
        &self,
        relay: &str,
        share_id: &str,
        gateway_token: &str,
    ) -> impl Future<Output = bool> + 'static {
        let this = self.clone();
        let url = url::Url::parse(&format!("{relay}/__liveshare/share")).map(|mut url| {
            set_search_param(&mut url, "shareId", &well_formed(share_id));
            url.to_string()
        });
        let token = gateway_token.to_owned();
        async move {
            let Ok(url) = url else { return false };
            let request = RelayRequest {
                url,
                method: "DELETE",
                headers: vec![("authorization", format!("Bearer {token}"))],
                body: None,
                redirect_manual: false,
                deadline_ms: Some(RELAY_PROBE_TIMEOUT_MS),
            };
            match this.fetch_with_deadline(request, FetchError::timeout()).await {
                Ok(response) => response.ok() || response.status == 404,
                Err(_) => false,
            }
        }
    }

    /// `flushPendingRemovals()`.
    pub fn flush_pending_removals(&self) -> impl Future<Output = ()> + 'static {
        let this = self.clone();
        async move {
            let deps = this.deps();
            if deps.pending_removals.borrow().is_empty() {
                return;
            }
            let mut delivered = false;
            let entries: Vec<PendingRelayRemoval> =
                deps.pending_removals.borrow().values().cloned().collect();
            for entry in entries {
                if this
                    .delete_relay_row(&entry.relay, &entry.share_id, &entry.gateway_token)
                    .await
                {
                    deps.pending_removals.borrow_mut().shift_remove(&entry.share_id);
                    delivered = true;
                }
            }
            if delivered {
                this.inner.state.borrow_mut().removal_wait = PENDING_REMOVAL_RETRY_MS;
                // The rows are gone from this host; the file still names them until its next
                // write succeeds.
                let _ = deps.host.persist_owner_state().await;
            }
            this.arm_pending_removal_retry();
        }
    }

    /// `armPendingRemovalRetry()`.
    pub fn arm_pending_removal_retry(&self) {
        let deps = self.deps();
        let armed = self.inner.state.borrow_mut().removal_timer.take();
        if let Some(armed) = armed {
            armed.abort();
        }
        if deps.pending_removals.borrow().is_empty() || deps.host.disposed() {
            return;
        }
        let wait = {
            let mut state = self.inner.state.borrow_mut();
            let wait = state.removal_wait;
            state.removal_wait = (wait * 2).min(PENDING_REMOVAL_MAX_WAIT_MS);
            wait
        };
        let weak = self.weak();
        let timer = tokio::task::spawn_local(async move {
            tokio::time::sleep(Duration::from_millis(wait)).await;
            if let Some(this) = Self::upgrade(&weak) {
                this.inner.state.borrow_mut().removal_timer = None;
                tokio::task::spawn_local(this.flush_pending_removals());
            }
        });
        self.inner.state.borrow_mut().removal_timer = Some(timer);
    }

    /// `reconcileShareTitles()`. `Err` is `String(error)` of a failed persist or a share without
    /// a source Session.
    pub fn reconcile_share_titles(&self) -> impl Future<Output = Result<(), String>> + 'static {
        let this = self.clone();
        async move {
            let deps = this.deps();
            let Some(titles) = deps.host.session_titles() else { return Ok(()) };
            let shares: Vec<OwnerShare> = deps.owner_shares.borrow().values().cloned().collect();
            for share in shares {
                let primary = primary_session_id_of(&share.session_ids).map_err(thrown)?;
                let Some(snapshot) = titles.title(primary) else { continue };
                let current = snapshot.as_ref().map(JsJson::as_held);
                let Some(title) = refreshed_share_title(&share.session_title, current) else {
                    continue;
                };
                let next = OwnerShare {
                    session_title: title,
                    revision: share.revision + 1.0,
                    ..share
                };
                deps.owner_shares
                    .borrow_mut()
                    .insert(next.share_id.clone(), next.clone());
                // The worker ignores an add for a share it already carries.
                this.send(JsJson::from_held(serde_json::json!({
                    "type": "remove-share", "shareId": next.share_id,
                })));
                let spec = this.share_spec(&(&next).into(), deps.host.stored_credential().as_ref())?;
                let mut add = Map::new();
                add.insert("type".into(), "add-share".into());
                add.insert("share".into(), spec.into_held());
                this.send(JsJson::from_held(Value::Object(add)));
                deps.host.persist_owner_state().await?;
            }
            Ok(())
        }
    }

    /// `reregisterOfflineShares(relay, credential)`.
    pub fn reregister_offline_shares(
        &self,
        relay: &str,
        credential: &StoredOwnerCredential,
    ) -> Result<(), String> {
        let deps = self.deps();
        let shares: Vec<OwnerShare> = deps.owner_shares.borrow().values().cloned().collect();
        for share in shares {
            if deps.host.disposed() || share.relay != relay || share.online {
                continue;
            }
            let spec = self.share_spec(&(&share).into(), Some(credential))?;
            let mut add = Map::new();
            add.insert("type".into(), "add-share".into());
            add.insert("share".into(), spec.into_held());
            self.send(JsJson::from_held(Value::Object(add)));
        }
        Ok(())
    }

    /// `factsFor(relay)`: a copy of the facts for that normalized address (created empty).
    pub fn facts_for(&self, relay: &str) -> Result<RelayFacts, String> {
        let key = normalized(relay)?;
        Ok(self
            .inner
            .state
            .borrow_mut()
            .facts
            .entry(key)
            .or_default()
            .clone())
    }

    /// Change the facts for one normalized address (`factsFor(relay).x = ...`).
    pub fn update_facts(&self, relay: &str, change: impl FnOnce(&mut RelayFacts)) -> Result<(), String> {
        let key = normalized(relay)?;
        change(self.inner.state.borrow_mut().facts.entry(key).or_default());
        Ok(())
    }

    /// `credentialForRelay(relay, credential)`.
    pub fn credential_for_relay(
        &self,
        relay: &str,
        credential: Option<&StoredOwnerCredential>,
    ) -> Result<Option<String>, String> {
        let relay = normalized(relay)?;
        let state = owner_credential_state(credential, &relay, self.now());
        Ok((state == super::owner_credential_file::OwnerCredentialState::Verified)
            .then(|| credential.map(|c| c.credential.clone()))
            .flatten())
    }

    /// `claimableCredentialForRelay(relay)`.
    pub fn claimable_credential_for_relay(&self, relay: &str) -> Result<Option<String>, String> {
        let relay = normalized(relay)?;
        Ok(self
            .deps()
            .host
            .stored_credential()
            .filter(|c| c.relay == relay)
            .map(|c| c.credential))
    }

    /// `registrableCredentialForRelay(relay, credential)`.
    fn registrable_credential_for_relay(
        &self,
        relay: &str,
        credential: Option<&StoredOwnerCredential>,
    ) -> Result<Option<String>, String> {
        let relay = normalized(relay)?;
        Ok(credential
            .filter(|c| c.relay == relay)
            .map(|c| c.credential.clone()))
    }

    /// `adoptReportedCredentialHorizon(relay, presented, reported)`.
    fn adopt_reported_credential_horizon(&self, relay: &str, presented: &str, reported: Option<&Value>) {
        let host = &self.deps().host;
        let Some(expires_at) = reported_owner_credential_expiry(reported) else { return };
        let Some(current) = host.stored_credential() else { return };
        if Ok(&current.relay) != normalize_relay_url(relay).as_ref() || current.credential != presented {
            return;
        }
        if current.expires_at.as_deref() == Some(expires_at.as_str()) {
            return;
        }
        let committed = StoredOwnerCredential {
            expires_at: Some(expires_at),
            ..current
        };
        if save_owner_credential(&host.owner_credential_file(), &committed).is_err() {
            return;
        }
        host.set_stored_credential(committed);
    }

    /// `probeRelayCredentialSupport(relay)`. `Err` is the original's rejection (an address that
    /// does not normalize).
    pub fn probe_relay_credential_support(
        &self,
        relay: &str,
    ) -> impl Future<Output = Result<(), String>> + 'static {
        let this = self.clone();
        let relay = relay.to_owned();
        async move {
            let normalized = normalized(&relay)?;
            this.facts_for(&normalized)?;
            let presented = this.claimable_credential_for_relay(&normalized)?;
            let Ok(url) = url::Url::parse(&format!("{normalized}/__liveshare/owner-credential")) else {
                return Ok(());
            };
            let request = RelayRequest {
                url: url.to_string(),
                method: "GET",
                headers: presented
                    .iter()
                    .map(|p| ("x-liveshare-owner-credential", p.clone()))
                    .collect(),
                body: None,
                redirect_manual: false,
                deadline_ms: Some(RELAY_PROBE_TIMEOUT_MS),
            };
            let Ok(response) = this.fetch_with_deadline(request, FetchError::timeout()).await else {
                return Ok(());
            };
            let host = &this.deps().host;
            if host.disposed() {
                return Ok(());
            }
            if !response.ok() {
                this.update_facts(&normalized, |f| f.supports_credentials = Some(false))?;
                return Ok(());
            }
            let Ok(body) = response_json(&response) else { return Ok(()) };
            if host.disposed() {
                return Ok(());
            }
            let body = body.as_held();
            // `body.supported` on `null` throws inside the try: the answer stays unknown.
            if body.is_null() {
                return Ok(());
            }
            let supported = body.get("supported") == Some(&Value::Bool(true));
            this.update_facts(&normalized, |f| f.supports_credentials = Some(supported))?;
            if let Some(presented) = presented {
                this.adopt_reported_credential_horizon(
                    &normalized,
                    &presented,
                    body.get("ownerCredentialExpiresAt"),
                );
            }
            Ok(())
        }
    }

    /// `claimOwnedShares(relay, credential)`. `Err` is the original's rejection (a held share
    /// whose address does not normalize).
    pub fn claim_owned_shares(
        &self,
        relay: &str,
        credential: Option<String>,
    ) -> impl Future<Output = Result<ClaimOutcome, String>> + 'static {
        let this = self.clone();
        let relay = relay.to_owned();
        async move {
            let deps = this.deps();
            let mut outcome = ClaimOutcome::default();
            let Some(credential) = credential else { return Ok(outcome) };
            if deps.host.disposed() {
                return Ok(outcome);
            }
            let shares: Vec<OwnerShare> = deps.owner_shares.borrow().values().cloned().collect();
            for share in shares {
                if deps.host.disposed() {
                    break;
                }
                if normalized(&share.relay)? != relay {
                    continue;
                }
                let url = format!(
                    "{}/__liveshare/share/claim?shareId={}",
                    share.relay,
                    encode_uri_component(&share.share_id)
                );
                let Ok(url) = url::Url::parse(&url) else { continue };
                let request = RelayRequest {
                    url: url.to_string(),
                    method: "POST",
                    headers: vec![
                        ("authorization", format!("Bearer {}", share.gateway_token)),
                        ("x-liveshare-owner-credential", credential.clone()),
                    ],
                    body: None,
                    redirect_manual: false,
                    deadline_ms: None,
                };
                let Ok(response) = this.fetch_with_deadline(request, FetchError::timeout()).await else {
                    continue;
                };
                if !response.ok() {
                    continue;
                }
                let Ok(body) = response_json(&response) else { continue };
                let body = body.as_held();
                if body.is_null() {
                    continue;
                }
                this.adopt_reported_credential_horizon(
                    &relay,
                    &credential,
                    body.get("ownerCredentialExpiresAt"),
                );
                if body.get("claimed") == Some(&Value::Bool(true)) {
                    outcome.claimed += 1;
                } else {
                    outcome.skipped += 1;
                }
            }
            Ok(outcome)
        }
    }

    /// `ownerIdentityStatus(relay, { renewed?, claim? }, credential)` as its JSON object.
    pub fn owner_identity_status(
        &self,
        relay: &str,
        renewed: Option<bool>,
        claim: Option<&JsJson>,
        credential: Option<&StoredOwnerCredential>,
    ) -> Result<JsJson, String> {
        let relay = normalized(relay)?;
        let facts = self.facts_for(&relay)?;
        let state = if facts.supports_credentials == Some(false) {
            "relay-unsupported"
        } else {
            owner_credential_state(credential, &relay, self.now()).name()
        };
        let bound = credential.filter(|c| c.relay == relay);
        let mut m = Map::new();
        m.insert("state".into(), state.into());
        m.insert("relay".into(), Value::String(relay));
        if let Some(bound) = bound {
            for (key, value) in [
                ("displayName", &bound.display_name),
                ("subjectId", &bound.subject_id),
                ("avatarUrl", &bound.avatar_url),
                ("expiresAt", &bound.expires_at),
            ] {
                if let Some(value) = value {
                    m.insert(key.into(), Value::String(value.clone()));
                }
            }
        }
        if let Some(renewed) = renewed {
            m.insert("renewed".into(), renewed.into());
        }
        if let Some(claim) = claim.cloned().or(facts.claim) {
            m.insert("claim".into(), claim.into_held());
        }
        Ok(JsJson::from_held(Value::Object(m)))
    }

    /// `probeRelayConnectivity(relay)`: the `RelayConnectivityView` object.
    pub fn probe_relay_connectivity(&self, relay: &str) -> impl Future<Output = JsJson> + 'static {
        let this = self.clone();
        let relay = relay.to_owned();
        async move {
            let request = RelayRequest {
                url: relay.clone(),
                method: "GET",
                headers: Vec::new(),
                body: None,
                redirect_manual: true,
                deadline_ms: Some(RELAY_PROBE_TIMEOUT_MS),
            };
            let view = match this.fetch_with_deadline(request, FetchError::aborted()).await {
                Ok(_) => serde_json::json!({"ok": true, "httpReachable": true, "blocking": false}),
                Err(error) => serde_json::json!({
                    "ok": false, "httpReachable": false, "blocking": true,
                    "error": format!("{relay}: {}", describe_transport_failure(&error)),
                }),
            };
            JsJson::from_held(view)
        }
    }

    /// `registrationCheck(relay, share)`: `Ok` is the answer, `Err` the rejection.
    async fn registration_check(&self, relay: &str, share: &Value) -> Result<CheckAnswer, FetchError> {
        let token = text(share, "gatewayToken").unwrap_or_default();
        let digest = base64::engine::general_purpose::STANDARD
            .encode(sha2::Sha256::digest(well_formed(token).as_bytes()));
        let url = url::Url::parse(&format!("{relay}/__liveshare/owner-registration-check"))
            .map_err(|_| FetchError::invalid_url())?;
        let mut headers = vec![("content-type", "application/json".to_owned())];
        if let Some(credential) = text(share, "ownerCredential").filter(|c| !c.is_empty()) {
            headers.push(("x-liveshare-owner-credential", credential.to_owned()));
        }
        let mut body = Map::new();
        for key in ["sessionId"] {
            if let Some(v) = share.get(key) {
                body.insert(key.into(), v.clone());
            }
        }
        body.insert("gatewayTokenDigest".into(), Value::String(digest));
        if let Some(v) = share.get("accessMode") {
            body.insert("accessMode".into(), v.clone());
        }
        let request = RelayRequest {
            url: url.to_string(),
            method: "POST",
            headers,
            body: Some(js_json::stringify(&JsJson::from_held(Value::Object(body)))),
            redirect_manual: true,
            deadline_ms: Some(REGISTRATION_CHECK_TIMEOUT_MS),
        };
        let response = self.fetch_with_deadline(request, FetchError::timeout()).await?;
        if response.status != 200 {
            return Ok(CheckAnswer::Failed(format!(
                "relay answered registration-check status={}",
                response.status
            )));
        }
        let body = response_json(&response).map_err(FetchError::message)?;
        let body = body.as_held();
        if !is_record(body) {
            return Ok(CheckAnswer::Failed("unrecognized registration-check response".into()));
        }
        match body.get("ok") {
            Some(Value::Bool(true)) => Ok(CheckAnswer::Accepted),
            Some(Value::Bool(false)) => match text(body, "code") {
                Some(code) => Ok(CheckAnswer::Refused(code.to_owned())),
                None => Ok(CheckAnswer::Failed("unrecognized registration-check response".into())),
            },
            _ => Ok(CheckAnswer::Failed("unrecognized registration-check response".into())),
        }
    }

    /// `probeRelayPublish(relay, share)`: the `RelayPublishView` object. `share` is a
    /// registration (`shareSpec`'s output; `shareId` is not read).
    pub fn probe_relay_publish(&self, relay: &str, share: &JsJson) -> impl Future<Output = JsJson> + 'static {
        let this = self.clone();
        let relay = relay.to_owned();
        let share = share.as_held().clone();
        async move {
            let view = match this.registration_check(&relay, &share).await {
                Err(error) => serde_json::json!({
                    "ok": false, "blocking": false,
                    "error": format!("{relay}: {}", describe_transport_failure(&error)),
                }),
                Ok(CheckAnswer::Accepted) => serde_json::json!({"ok": true, "blocking": false}),
                Ok(CheckAnswer::Refused(code)) => serde_json::json!({
                    "ok": false, "blocking": true, "error": format!("{relay}: {}", refusal_text(&code)),
                }),
                Ok(CheckAnswer::Failed(detail)) => serde_json::json!({
                    "ok": false, "blocking": false, "error": format!("{relay}: {detail}"),
                }),
            };
            JsJson::from_held(view)
        }
    }

    /// `dispose(closeViewer)`: stop the worker and release every timer and pending registration.
    pub fn dispose(&self, close_viewer: impl FnOnce()) -> impl Future<Output = ()> + 'static {
        let signals: Vec<AbortSignal> = self.inner.state.borrow().forwarded.values().cloned().collect();
        for signal in signals {
            signal.abort("Host disposed");
        }
        let armed = self.inner.state.borrow_mut().removal_timer.take();
        if let Some(armed) = armed {
            armed.abort();
        }
        close_viewer();
        let expiry: Vec<JoinHandle<()>> = self.inner.state.borrow_mut().expiry.drain().map(|(_, t)| t).collect();
        for armed in expiry {
            armed.abort();
        }
        let pending: Vec<PendingShare> = self.inner.state.borrow_mut().pending.drain().map(|(_, p)| p).collect();
        for entry in pending {
            entry.timer.abort();
            let sender = entry.resolve.borrow_mut().take();
            if let Some(sender) = sender {
                let _ = sender.send(Settlement::failed("host disposed"));
            }
        }
        let this = self.clone();
        async move {
            let worker = this.inner.state.borrow().worker.clone();
            if let Some(worker) = worker {
                worker.stop().await;
            }
            let tasks: Vec<JoinHandle<()>> =
                this.inner.state.borrow_mut().forwarded_tasks.drain().map(|(_, t)| t).collect();
            for task in tasks {
                let _ = task.await;
            }
            let mut state = this.inner.state.borrow_mut();
            state.forwarded.clear();
            state.worker = None;
        }
    }
}

/// `RegistrationCheckAnswer`.
enum CheckAnswer {
    Accepted,
    Refused(String),
    Failed(String),
}

#[cfg(test)]
#[path = "tunnel_supervision_tests.rs"]
mod tests;
