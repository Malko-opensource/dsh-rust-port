//! Port of `src/host/owner-share-operations.ts`: the owner share-management operations behind
//! the `liveshareShares` Remote (`OwnerShareOperations` of `share-operations.ts`). Each method
//! keeps the original's business order; failures are [`RemoteError`]s with a `liveshareShares/`
//! code, or the original's uncaught rejections ([`OperationError::Thrown`]).
//!
//! The pieces it drives are traits: [`OwnerTunnel`] (the tunnel supervision, implemented by
//! [`TunnelSupervision`]), [`OwnerRelayAuthority`] (`relay-authority.ts` reads),
//! [`ShareViewerRead`] (`viewer-read.ts`), and [`OwnerOperationsHost`] for the rest of
//! `OwnerShareOperationDeps` (forks, source access, workspaces, Relay selection, persistence).
//!
//! Known differences:
//! - Operations are Rust futures and start when first polled; the original's async methods run
//!   their synchronous prefix at the call. `reconnect` keeps the original's eager part (the
//!   share check and the shared attempt).
//! - `list` decides "changed" by comparing record values; the original compares object identity,
//!   so a record replaced by an equal one is persisted there and not here.
//! - `applySourceAccess`'s third argument is always `undefined` here and is not modelled.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::rc::Rc;

use indexmap::IndexMap;
use serde_json::{json, Map, Value};
use tokio::sync::watch;

use super::base64_url::base64_url;
use super::fork_policy::{is_expired, ViewerSessionMode};
use super::owner_credential_file::StoredOwnerCredential;
use super::owner_http_routes::HostFuture;
use super::owner_persistence::{encode_uri_component, stored_access_mode, PendingRelayRemoval};
use super::owner_types::{AccessMode, OwnerShare, ViewerPluginAccess};
use super::relay_fetch::{RelayFetch, RelayRequest};
use super::relay_url::normalize_relay_url;
use super::tunnel_supervision::{set_search_param, Settlement, ShareRegistrationSource, TunnelSupervision};
use super::viewer_capability_selection::{read_viewer_plugin_policies, PolicyRefusal};
use super::viewer_principal::primary_session_id_of;
use super::wire_json::is_record;
use crate::experimental::liveshare_protocol::js_json::{self, js_str, JsJson};
use crate::experimental::liveshare_protocol::js_string::well_formed;
use crate::experimental::timeline::checkpoint::iso_string;
use crate::plugin_host::remote_error::RemoteError;

/// Longest share lifetime an owner may set from the dialog.
pub const MAX_SHARE_TTL_MINUTES: f64 = 7.0 * 24.0 * 60.0;
/// Media type an answer carries when the Relay states none.
pub const DEFAULT_CONTENT_TYPE: &str = "application/json; charset=utf-8";
/// How long a registration may take to settle.
pub const REGISTRATION_WAIT_MS: f64 = 15_000.0;

/// One operation's failure.
#[derive(Clone, Debug, PartialEq)]
pub enum OperationError {
    /// A `RemoteError` the Gateway carries to the Client unchanged.
    Remote(RemoteError),
    /// A rejection the original does not catch: `String(error)`.
    Thrown(String),
}

impl From<RemoteError> for OperationError {
    fn from(error: RemoteError) -> Self {
        Self::Remote(error)
    }
}

pub type OpResult<T> = Result<T, OperationError>;

fn remote(code: &str, message: impl Into<String>, details: Value) -> OperationError {
    OperationError::Remote(RemoteError::new(format!("liveshareShares/{code}"), message, details))
}

fn thrown(message: String) -> OperationError {
    OperationError::Thrown(format!("Error: {message}"))
}

/// `ownerStateUnavailable(error)`; `error` is `String(error)` of the failed write.
fn owner_state_unavailable(error: String) -> OperationError {
    remote(
        "owner-state-unavailable",
        format!("the owner state file could not be written: {error}"),
        json!({}),
    )
}

fn not_found(share_id: &str) -> OperationError {
    remote(
        "share-not-found",
        format!("share {share_id} is not published"),
        json!({ "shareId": share_id }),
    )
}

/// `Number.isSafeInteger(t) && t > 0 && t <= MAX_SHARE_TTL_MINUTES`.
fn valid_ttl(minutes: f64) -> bool {
    minutes.fract() == 0.0 && minutes.abs() <= 9_007_199_254_740_991.0 && minutes > 0.0 && minutes <= MAX_SHARE_TTL_MINUTES
}

fn invalid_ttl() -> OperationError {
    remote("invalid-ttl", "ttlMinutes is outside the allowed range", json!({}))
}

fn iso(ms: f64) -> OpResult<String> {
    iso_string(ms).map_err(OperationError::Thrown)
}

fn dedupe(values: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for value in values {
        if !out.contains(&value) {
            out.push(value);
        }
    }
    out
}

/// One workspace this host holds (`Pick<Workspace, 'id' | 'sessionIds'>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceSessions {
    pub id: String,
    pub session_ids: Vec<String>,
}

/// `RelayAuthorityRead`.
#[derive(Clone, Debug, PartialEq)]
pub enum RelayAuthorityRead {
    /// `{ ok: true, accessState }`.
    Ok(JsJson),
    /// `{ ok: false, failure }` (`missing`, `unavailable`, `superseded`, ...).
    Failed(String),
}

/// The `relay-authority.ts` reads the operations make.
pub trait OwnerRelayAuthority {
    /// `readRelayAuthority(share)`; it may replace the stored record with the Relay's state.
    fn read_relay_authority(&self, share: &OwnerShare) -> HostFuture<RelayAuthorityRead>;
    /// `drivableModeOf(shareId)`.
    fn drivable_mode_of(&self, share_id: &str) -> Option<ViewerSessionMode>;
}

/// The `viewer-read.ts` calls the operations make.
pub trait ShareViewerRead {
    /// `closeShare(shareId)`.
    fn close_share(&self, share_id: &str);
    /// `cancelPendingCalls(shareId)`.
    fn cancel_pending_calls(&self, share_id: &str);
}

/// The tunnel supervision calls the operations make (`TunnelSupervision`).
pub trait OwnerTunnel {
    fn credential_for_relay(
        &self,
        relay: &str,
        credential: Option<&StoredOwnerCredential>,
    ) -> Result<Option<String>, String>;
    /// `ownerIdentityStatus(relay, {}, credential)`.
    fn owner_identity_status(
        &self,
        relay: &str,
        credential: Option<&StoredOwnerCredential>,
    ) -> Result<JsJson, String>;
    fn wait_for_share(&self, share_id: &str, timeout_ms: f64) -> HostFuture<Settlement>;
    fn send(&self, command: JsJson);
    fn share_spec(
        &self,
        share: &ShareRegistrationSource,
        credential: Option<&StoredOwnerCredential>,
    ) -> Result<JsJson, String>;
    fn clear_share_expiry(&self, share_id: &str);
    fn schedule_share_expiry(&self, share: &OwnerShare);
    fn reconcile_share_titles(&self) -> HostFuture<Result<(), String>>;
    fn flush_pending_removals(&self) -> HostFuture<()>;
    fn delete_relay_row(&self, relay: &str, share_id: &str, gateway_token: &str) -> HostFuture<bool>;
    fn arm_pending_removal_retry(&self);
    /// `factsFor(relay).supportsCredentials`.
    fn supports_credentials(&self, relay: &str) -> Result<Option<bool>, String>;
    fn probe_relay_credential_support(&self, relay: &str) -> HostFuture<Result<(), String>>;
    fn probe_relay_connectivity(&self, relay: &str) -> HostFuture<JsJson>;
    fn probe_relay_publish(&self, relay: &str, share: &JsJson) -> HostFuture<JsJson>;
}

impl OwnerTunnel for TunnelSupervision {
    fn credential_for_relay(&self, relay: &str, credential: Option<&StoredOwnerCredential>) -> Result<Option<String>, String> {
        TunnelSupervision::credential_for_relay(self, relay, credential)
    }
    fn owner_identity_status(&self, relay: &str, credential: Option<&StoredOwnerCredential>) -> Result<JsJson, String> {
        TunnelSupervision::owner_identity_status(self, relay, None, None, credential)
    }
    fn wait_for_share(&self, share_id: &str, timeout_ms: f64) -> HostFuture<Settlement> {
        Box::pin(TunnelSupervision::wait_for_share(self, share_id, timeout_ms))
    }
    fn send(&self, command: JsJson) {
        TunnelSupervision::send(self, command)
    }
    fn share_spec(&self, share: &ShareRegistrationSource, credential: Option<&StoredOwnerCredential>) -> Result<JsJson, String> {
        TunnelSupervision::share_spec(self, share, credential)
    }
    fn clear_share_expiry(&self, share_id: &str) {
        TunnelSupervision::clear_share_expiry(self, share_id)
    }
    fn schedule_share_expiry(&self, share: &OwnerShare) {
        TunnelSupervision::schedule_share_expiry(self, share)
    }
    fn reconcile_share_titles(&self) -> HostFuture<Result<(), String>> {
        Box::pin(TunnelSupervision::reconcile_share_titles(self))
    }
    fn flush_pending_removals(&self) -> HostFuture<()> {
        Box::pin(TunnelSupervision::flush_pending_removals(self))
    }
    fn delete_relay_row(&self, relay: &str, share_id: &str, gateway_token: &str) -> HostFuture<bool> {
        Box::pin(TunnelSupervision::delete_relay_row(self, relay, share_id, gateway_token))
    }
    fn arm_pending_removal_retry(&self) {
        TunnelSupervision::arm_pending_removal_retry(self)
    }
    fn supports_credentials(&self, relay: &str) -> Result<Option<bool>, String> {
        Ok(self.facts_for(relay)?.supports_credentials)
    }
    fn probe_relay_credential_support(&self, relay: &str) -> HostFuture<Result<(), String>> {
        Box::pin(TunnelSupervision::probe_relay_credential_support(self, relay))
    }
    fn probe_relay_connectivity(&self, relay: &str) -> HostFuture<JsJson> {
        Box::pin(TunnelSupervision::probe_relay_connectivity(self, relay))
    }
    fn probe_relay_publish(&self, relay: &str, share: &JsJson) -> HostFuture<JsJson> {
        Box::pin(TunnelSupervision::probe_relay_publish(self, relay, share))
    }
}

/// The rest of `OwnerShareOperationDeps`.
pub trait OwnerOperationsHost {
    /// `ownerStateHeld()`.
    fn owner_state_held(&self) -> bool;
    /// `offeredCapabilities()`: the `ShareCapabilityGroup[]` catalog as JSON.
    fn offered_capabilities(&self) -> Value;
    /// `workspaces()`; `None` when no Workspace registry is mounted.
    fn workspaces(&self) -> Option<Vec<WorkspaceSessions>>;
    /// `effectiveRelay()`.
    fn effective_relay(&self) -> Option<String>;
    /// `relayState()`: the `OwnerRelayState` object.
    fn relay_state(&self) -> JsJson;
    /// `selectRelayAddress(override)`.
    fn select_relay_address(&self, address: Option<String>);
    /// `bumpRelayRevision()`.
    fn bump_relay_revision(&self);
    /// `storedCredential()`.
    fn stored_credential(&self) -> Option<StoredOwnerCredential>;
    /// `persistOwnerState()`; `Err` is `String(error)`.
    fn persist_owner_state(&self) -> HostFuture<Result<(), String>>;
    /// `applySourceAccess(share, sessionId, undefined, reason)` (`publish` or `mode`); `Err` is
    /// `String(error)` of a rejection.
    fn apply_source_access(
        &self,
        share: &OwnerShare,
        session_id: &str,
        reason: &'static str,
    ) -> HostFuture<Result<(), String>>;
    /// `sourceConfined(shareId, sessionId)`.
    fn source_confined(&self, share_id: &str, session_id: &str) -> bool;
    fn access_changed(&self);
    fn cancel_share_turn(&self, share_id: &str);
    fn reconcile_source_access(&self, session_id: &str);
    fn cancel_child_turns(&self, share_id: &str);
    /// `forks.revokeShare(shareId, at)`; `Err` is `String(error)`.
    fn revoke_share_forks(&self, share_id: &str, at: &str) -> HostFuture<Result<(), String>>;
    /// `Date.now()`.
    fn now(&self) -> f64;
    /// `randomBytes(n)`.
    fn random_bytes(&self, n: usize) -> Vec<u8>;
}

/// `OwnerShareOperationDeps`.
pub struct OwnerShareOperationDeps {
    pub owner_shares: Rc<RefCell<IndexMap<String, OwnerShare>>>,
    pub pending_removals: Rc<RefCell<IndexMap<String, PendingRelayRemoval>>>,
    pub allowed_subject_ids: Vec<String>,
    pub relay: Rc<dyn OwnerRelayAuthority>,
    pub tunnel: Rc<dyn OwnerTunnel>,
    pub viewer_read: Rc<dyn ShareViewerRead>,
    pub host: Rc<dyn OwnerOperationsHost>,
    pub relay_fetch: Rc<dyn RelayFetch>,
}

/// `CreateShareRequest`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateShareRequest {
    pub session_id: String,
    pub session_title: Option<String>,
    pub access_mode: Option<AccessMode>,
    pub ttl_minutes: Option<f64>,
    pub allowed_subject_ids: Option<Vec<String>>,
    pub session_mode: Option<ViewerSessionMode>,
    pub allows_fork: Option<bool>,
}

/// `UpdateSharePermissionsRequest`. `ttl_minutes`: `None` absent, `Some(None)` `null`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateSharePermissionsRequest {
    pub share_id: String,
    pub session_mode: Option<ViewerSessionMode>,
    pub allows_fork: Option<bool>,
    pub ttl_minutes: Option<Option<f64>>,
}

/// `SetShareCapabilitiesRequest`: both fields are read at run time, so they stay JSON.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetShareCapabilitiesRequest {
    pub share_id: String,
    pub viewer_plugins: Option<JsJson>,
    pub viewer_plugin_access: Option<JsJson>,
}

type Attempt = watch::Receiver<Option<OpResult<()>>>;

struct Inner {
    deps: OwnerShareOperationDeps,
    reconnecting: RefCell<HashMap<String, Attempt>>,
    stopping: RefCell<HashSet<String>>,
}

/// `createOwnerShareOperations(deps)`.
#[derive(Clone)]
pub struct OwnerShareOperations {
    inner: Rc<Inner>,
}

fn access_view(access: &JsJson) -> Value {
    let mut held = access.as_held().clone();
    if let Some(object) = held.as_object_mut() {
        let mode = object.get("mode").and_then(js_str).unwrap_or_default();
        let mode = stored_access_mode(mode).name();
        object.insert("mode".into(), mode.into());
    }
    held
}

/// `ownerShareView(share)`.
pub fn owner_share_view(share: &OwnerShare) -> OpResult<JsJson> {
    let primary = primary_session_id_of(&share.session_ids).map_err(thrown)?;
    let mut m = Map::new();
    m.insert("shareId".into(), share.share_id.clone().into());
    m.insert("sessionId".into(), primary.into());
    m.insert("sessionIds".into(), share.session_ids.clone().into());
    m.insert("sessionTitle".into(), share.session_title.clone().into());
    m.insert("link".into(), share.link.clone().into());
    m.insert("createdAt".into(), share.created_at.clone().into());
    if let Some(at) = &share.expires_at {
        m.insert("expiresAt".into(), at.clone().into());
    }
    m.insert("allowsFork".into(), share.allows_fork.into());
    m.insert("sessionMode".into(), share.session_mode.name().into());
    m.insert(
        "viewerPlugins".into(),
        Value::Array(
            share
                .viewer_plugins
                .iter()
                .flatten()
                .map(|p| p.as_held().clone())
                .collect(),
        ),
    );
    if let Some(access) = share.viewer_plugin_access {
        m.insert("viewerPluginAccess".into(), access.name().into());
    }
    m.insert("online".into(), share.online.into());
    if share.reconnect_stopped == Some(true) {
        m.insert("reconnectStopped".into(), true.into());
    }
    if let Some(access) = &share.access {
        m.insert("access".into(), access_view(access));
    }
    Ok(JsJson::from_held(Value::Object(m)))
}

/// `isJsonValue(value)` over parsed JSON: no `Infinity` anywhere.
fn is_json_value(value: &Value) -> bool {
    let mut stack = vec![value];
    while let Some(v) = stack.pop() {
        match v {
            Value::String(_) if js_json::infinity(v).is_some() => return false,
            Value::Array(list) => stack.extend(list),
            Value::Object(map) => stack.extend(map.values()),
            _ => {}
        }
    }
    true
}

/// `readShareAudit(body)`.
pub fn read_share_audit(body: &str) -> Option<JsJson> {
    if body.is_empty() {
        return None;
    }
    let parsed = js_json::parse(body)?;
    let parsed = parsed.as_held();
    if !is_record(parsed) {
        return None;
    }
    let entries = parsed.get("events")?.as_array()?;
    let mut events = Vec::new();
    for entry in entries {
        if !is_record(entry) {
            return None;
        }
        let text = |key: &str| entry.get(key).and_then(js_str);
        let (id, action, created_at) = (text("id")?, text("action")?, text("createdAt")?);
        let detail = entry.get("detail");
        if detail.is_some_and(|d| !is_json_value(d)) {
            return None;
        }
        let mut event = Map::new();
        event.insert("id".into(), id.into());
        event.insert("action".into(), action.into());
        event.insert("createdAt".into(), created_at.into());
        if let Some(actor) = text("actor") {
            event.insert("actor".into(), actor.into());
        }
        if let Some(detail) = detail {
            event.insert("detail".into(), detail.clone());
        }
        events.push(Value::Object(event));
    }
    Some(JsJson::from_held(json!({ "events": events })))
}

/// `assertOneWorkspace(share, additions, workspaces)`.
fn assert_one_workspace(
    share: &OwnerShare,
    additions: &[String],
    workspaces: Option<Vec<WorkspaceSessions>>,
) -> OpResult<()> {
    let Some(workspaces) = workspaces else {
        return Err(remote(
            "workspace-unavailable",
            "this host cannot resolve workspaces, so it cannot add source Sessions",
            json!({}),
        ));
    };
    let workspace_of = |session_id: &str| {
        workspaces
            .iter()
            .find(|w| w.session_ids.iter().any(|id| id == session_id))
            .map(|w| w.id.clone())
    };
    let primary = share.session_ids.first();
    let required = primary.and_then(|p| workspace_of(p));
    let (Some(_), Some(required)) = (primary, required) else {
        return Err(remote(
            "session-workspace-unknown",
            "the share has no workspace to place added Sessions in",
            json!({ "sessionId": primary.cloned().unwrap_or_default() }),
        ));
    };
    for session_id in share.session_ids.iter().chain(additions) {
        match workspace_of(session_id) {
            None => {
                return Err(remote(
                    "session-workspace-unknown",
                    format!("session {session_id} is not in a workspace"),
                    json!({ "sessionId": session_id }),
                ))
            }
            Some(actual) if actual != required => {
                return Err(remote(
                    "session-workspace-mismatch",
                    format!("session {session_id} is not in the share's workspace"),
                    json!({ "sessionId": session_id, "workspaceId": required }),
                ))
            }
            Some(_) => {}
        }
    }
    Ok(())
}

fn add_share(spec: JsJson) -> JsJson {
    let mut m = Map::new();
    m.insert("type".into(), "add-share".into());
    m.insert("share".into(), spec.into_held());
    JsJson::from_held(Value::Object(m))
}

fn remove_share(share_id: &str) -> JsJson {
    JsJson::from_held(json!({ "type": "remove-share", "shareId": share_id }))
}

impl OwnerShareOperations {
    pub fn new(deps: OwnerShareOperationDeps) -> Self {
        Self {
            inner: Rc::new(Inner {
                deps,
                reconnecting: RefCell::new(HashMap::new()),
                stopping: RefCell::new(HashSet::new()),
            }),
        }
    }

    fn deps(&self) -> &OwnerShareOperationDeps {
        &self.inner.deps
    }

    fn get(&self, share_id: &str) -> Option<OwnerShare> {
        self.deps().owner_shares.borrow().get(share_id).cloned()
    }

    fn set(&self, share: OwnerShare) {
        self.deps()
            .owner_shares
            .borrow_mut()
            .insert(share.share_id.clone(), share);
    }

    async fn persist(&self) -> OpResult<()> {
        self.deps()
            .host
            .persist_owner_state()
            .await
            .map_err(owner_state_unavailable)
    }

    /// `assertOwnerStateFree()`.
    fn assert_owner_state_free(&self) -> OpResult<()> {
        if !self.deps().host.owner_state_held() {
            return Ok(());
        }
        Err(remote(
            "owner-state-held",
            "another running dsh instance owns the LiveShare share state; stop it or manage the shares there",
            json!({}),
        ))
    }

    /// `reconnectableShare(shareId)`.
    fn reconnectable_share(&self, share_id: &str) -> OpResult<OwnerShare> {
        self.assert_owner_state_free()?;
        let share = self.get(share_id);
        let Some(share) = share.filter(|_| !self.inner.stopping.borrow().contains(share_id)) else {
            return Err(not_found(share_id));
        };
        if is_expired(share.expires_at.as_deref(), self.deps().host.now()) {
            return Err(remote(
                "share-expired",
                format!("share {share_id} has expired"),
                json!({ "shareId": share_id }),
            ));
        }
        Ok(share)
    }

    /// The reconnect attempt (`reconnect(share)`).
    async fn reconnect_attempt(
        self,
        share_id: String,
        authority: HostFuture<RelayAuthorityRead>,
    ) -> OpResult<()> {
        let deps = self.deps();
        let authority = authority.await;
        let current = self.reconnectable_share(&share_id)?;
        if current.online {
            return Ok(());
        }
        let session_mode = deps.relay.drivable_mode_of(&share_id);
        if let RelayAuthorityRead::Failed(failure) = &authority {
            if failure == "missing" {
                return Err(remote(
                    "share-not-found",
                    format!("share {share_id} is no longer published on {}", current.relay),
                    json!({ "shareId": share_id }),
                ));
            }
            return Err(remote(
                "relay-unavailable",
                "cannot confirm the existing share on the Relay",
                json!({ "relay": current.relay }),
            ));
        }
        let Some(session_mode) = session_mode else {
            return Err(remote(
                "relay-unavailable",
                "cannot confirm the existing share on the Relay",
                json!({ "relay": current.relay }),
            ));
        };
        let mut source: ShareRegistrationSource = (&current).into();
        source.session_mode = session_mode;
        let mut spec = deps
            .tunnel
            .share_spec(&source, deps.host.stored_credential().as_ref())
            .map_err(OperationError::Thrown)?;
        // The Relay's answer narrowed this record to the ACL it still serves.
        if let Some(object) = spec.held_mut().as_object_mut() {
            object.insert("allowedSubjectIds".into(), current.allowed_subject_ids.clone().into());
        }
        deps.tunnel.send(add_share(spec));
        let result = deps.tunnel.wait_for_share(&share_id, REGISTRATION_WAIT_MS).await;
        self.reconnectable_share(&share_id)?;
        if !result.ok {
            return Err(remote(
                "relay-unavailable",
                result.error.unwrap_or_else(|| "relay-unavailable".into()),
                json!({ "relay": current.relay }),
            ));
        }
        Ok(())
    }

    /// `reconnect({ shareId })`. The share check and the shared attempt happen at the call; every
    /// caller while one attempt runs gets that attempt's outcome.
    pub fn reconnect(&self, share_id: &str) -> impl Future<Output = OpResult<()>> + 'static {
        let early: Result<Option<Attempt>, OperationError> = (|| {
            let share = self.reconnectable_share(share_id)?;
            if share.online {
                return Ok(None);
            }
            if let Some(pending) = self.inner.reconnecting.borrow().get(share_id) {
                return Ok(Some(pending.clone()));
            }
            let (publish, attempt) = watch::channel(None);
            let authority = self.deps().relay.read_relay_authority(&share);
            let this = self.clone();
            let id = share_id.to_owned();
            tokio::task::spawn_local(async move {
                let outcome = this.clone().reconnect_attempt(id.clone(), authority).await;
                this.inner.reconnecting.borrow_mut().remove(&id);
                let _ = publish.send(Some(outcome));
            });
            self.inner
                .reconnecting
                .borrow_mut()
                .insert(share_id.to_owned(), attempt.clone());
            Ok(Some(attempt))
        })();
        async move {
            let Some(mut attempt) = early? else { return Ok(()) };
            loop {
                if let Some(outcome) = attempt.borrow().clone() {
                    return outcome;
                }
                if attempt.changed().await.is_err() {
                    return Err(OperationError::Thrown("Error: the reconnect attempt was dropped".into()));
                }
            }
        }
    }

    /// `create(request)`.
    pub async fn create(&self, request: CreateShareRequest) -> OpResult<JsJson> {
        let deps = self.deps();
        let host = &deps.host;
        self.assert_owner_state_free()?;
        if request.session_id.is_empty() {
            return Err(remote("missing-session-id", "create requires a sessionId", json!({})));
        }
        let session_title = request
            .session_title
            .clone()
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| request.session_id.clone());
        let access_mode = request.access_mode.unwrap_or(AccessMode::Open);
        let Some(relay_address) = host.effective_relay() else {
            return Err(remote(
                "relay-url-required",
                "no Liveshare server address is saved; save one in the Share dialog first",
                json!({}),
            ));
        };
        let relay = normalize_relay_url(&relay_address).map_err(thrown)?;
        let credential = host.stored_credential();
        if deps
            .tunnel
            .credential_for_relay(&relay, credential.as_ref())
            .map_err(OperationError::Thrown)?
            .is_none()
        {
            let identity = deps
                .tunnel
                .owner_identity_status(&relay, credential.as_ref())
                .map_err(OperationError::Thrown)?;
            let unsupported = identity.as_held().get("state").and_then(js_str) == Some("relay-unsupported");
            let details = json!({ "identity": identity.into_plain() });
            if unsupported {
                return Err(remote("relay-upgrade-required", format!("{relay} does not bind owner identity"), details));
            }
            return Err(remote(
                "owner-login-required",
                format!("no verified owner credential is stored for {relay}"),
                details,
            ));
        }
        if request.ttl_minutes.is_some_and(|t| !valid_ttl(t)) {
            return Err(invalid_ttl());
        }
        let expires_at = match request.ttl_minutes {
            None => None,
            Some(t) => Some(iso(host.now() + t * 60_000.0)?),
        };
        let session_mode = request.session_mode.unwrap_or(ViewerSessionMode::View);
        let allows_fork = request.allows_fork == Some(true);
        let share_allowed = dedupe(
            deps.allowed_subject_ids
                .iter()
                .cloned()
                .chain(request.allowed_subject_ids.clone().unwrap_or_default()),
        );
        let share_id = base64_url(&host.random_bytes(9));
        let gateway_token = base64_url(&host.random_bytes(32));
        let source = ShareRegistrationSource {
            share_id: share_id.clone(),
            session_ids: vec![request.session_id.clone()],
            session_title: session_title.clone(),
            access_mode,
            relay: relay.clone(),
            gateway_token: gateway_token.clone(),
            allowed_subject_ids: share_allowed.clone(),
            expires_at: expires_at.clone(),
            allows_fork,
            session_mode,
        };
        let access = JsJson::from_held(json!({
            "mode": access_mode.name(),
            "selected": [],
            "deploymentAllowedSubjectIds": deps.allowed_subject_ids,
            "shareAllowedSubjectIds": share_allowed,
            "broadenedByDeploymentSubjects": !deps.allowed_subject_ids.is_empty(),
            "identityKeyAcl": true,
        }));
        let connected = deps.tunnel.wait_for_share(&share_id, REGISTRATION_WAIT_MS);
        let spec = deps
            .tunnel
            .share_spec(&source, credential.as_ref())
            .map_err(OperationError::Thrown)?;
        deps.tunnel.send(add_share(spec));
        let result = connected.await;
        if !result.ok {
            deps.tunnel.send(remove_share(&share_id));
            let mut details = Map::new();
            details.insert("relay".into(), relay.clone().into());
            if let Some(reason) = &result.error {
                details.insert("reason".into(), reason.clone().into());
            }
            return Err(remote(
                "relay-unavailable",
                result.error.unwrap_or_else(|| "relay-unavailable".into()),
                Value::Object(details),
            ));
        }
        let created_at = iso(host.now())?;
        let link = format!("{relay}/?shareId={}", encode_uri_component(&share_id));
        self.set(OwnerShare {
            share_id: share_id.clone(),
            session_ids: vec![request.session_id.clone()],
            session_title,
            access_mode,
            link: link.clone(),
            relay,
            gateway_token,
            allowed_subject_ids: share_allowed,
            access: Some(access.clone()),
            revision: 1.0,
            created_at,
            expires_at,
            allows_fork,
            session_mode,
            viewer_plugins: None,
            viewer_plugin_access: None,
            reconnect_stopped: None,
            online: true,
        });
        if let Err(error) = host.persist_owner_state().await {
            deps.owner_shares.borrow_mut().shift_remove(&share_id);
            deps.tunnel.clear_share_expiry(&share_id);
            deps.tunnel.send(remove_share(&share_id));
            return Err(owner_state_unavailable(error));
        }
        if let Some(stored) = self.get(&share_id) {
            deps.tunnel.schedule_share_expiry(&stored);
            host.apply_source_access(&stored, &request.session_id, "publish")
                .await
                .map_err(OperationError::Thrown)?;
        }
        let mut created = Map::new();
        created.insert("link".into(), link.into());
        created.insert("shareId".into(), share_id.into());
        created.insert("sessionId".into(), request.session_id.clone().into());
        created.insert("sessionIds".into(), json!([request.session_id]));
        created.insert("sessionMode".into(), session_mode.name().into());
        created.insert("access".into(), access.into_held());
        Ok(JsJson::from_held(Value::Object(created)))
    }

    /// `addSessions(request)`.
    pub async fn add_sessions(&self, share_id: &str, session_ids: &[String]) -> OpResult<JsJson> {
        let deps = self.deps();
        self.assert_owner_state_free()?;
        if share_id.is_empty() {
            return Err(remote("missing-share-id", "addSessions requires a shareId", json!({})));
        }
        let requested = dedupe(session_ids.iter().cloned());
        if requested.is_empty() || requested.iter().any(String::is_empty) {
            return Err(remote(
                "missing-session-ids",
                "addSessions requires at least one non-empty sessionId",
                json!({}),
            ));
        }
        let Some(current) = self.get(share_id) else {
            return Err(not_found(share_id));
        };
        let additions: Vec<String> = requested
            .into_iter()
            .filter(|s| !current.session_ids.contains(s))
            .collect();
        if additions.is_empty() {
            return Ok(JsJson::from_held(json!({
                "shareId": current.share_id, "sessionIds": current.session_ids,
            })));
        }
        assert_one_workspace(&current, &additions, deps.host.workspaces())?;
        let mut next = current.clone();
        next.session_ids.extend(additions.iter().cloned());
        next.revision += 1.0;
        self.set(next.clone());
        if let Err(error) = deps.host.persist_owner_state().await {
            self.set(current);
            return Err(owner_state_unavailable(error));
        }
        for session_id in &additions {
            deps.host
                .apply_source_access(&next, session_id, "publish")
                .await
                .map_err(OperationError::Thrown)?;
        }
        deps.host.access_changed();
        Ok(JsJson::from_held(json!({ "shareId": next.share_id, "sessionIds": next.session_ids })))
    }

    /// `list()`.
    pub async fn list(&self) -> OpResult<JsJson> {
        let deps = self.deps();
        let owns_state = !deps.host.owner_state_held();
        if owns_state {
            deps.tunnel
                .reconcile_share_titles()
                .await
                .map_err(OperationError::Thrown)?;
            tokio::task::spawn_local(deps.tunnel.flush_pending_removals());
        }
        let shares: Vec<OwnerShare> = deps.owner_shares.borrow().values().cloned().collect();
        // Every read starts before any is awaited, as `Promise.all` over the map does.
        let reads: Vec<(OwnerShare, Option<HostFuture<RelayAuthorityRead>>)> = shares
            .into_iter()
            .map(|share| {
                let read = owns_state.then(|| deps.relay.read_relay_authority(&share));
                (share, read)
            })
            .collect();
        let mut views = Vec::new();
        let mut changed = false;
        for (share, read) in reads {
            if let Some(read) = read {
                read.await;
            }
            let Some(next) = self.get(&share.share_id) else { continue };
            changed |= next != share;
            views.push(owner_share_view(&next)?.into_held());
        }
        if owns_state && changed {
            self.persist().await?;
        }
        Ok(JsJson::from_held(json!({ "shares": views })))
    }

    /// `stop(request)`.
    pub async fn stop(&self, share_id: &str) -> OpResult<JsJson> {
        let deps = self.deps();
        let host = &deps.host;
        self.assert_owner_state_free()?;
        let share = self.get(share_id);
        let Some(share) = share.filter(|_| !self.inner.stopping.borrow().contains(share_id)) else {
            return Err(not_found(share_id));
        };
        let id = share.share_id.clone();
        deps.tunnel.send(remove_share(&id));
        deps.viewer_read.close_share(&id);
        host.cancel_share_turn(&id);
        host.cancel_child_turns(&id);
        self.inner.stopping.borrow_mut().insert(id.clone());
        let at = iso(host.now());
        let revoked = match &at {
            Ok(at) => host.revoke_share_forks(&id, at).await.map_err(OperationError::Thrown),
            Err(error) => Err(error.clone()),
        };
        self.inner.stopping.borrow_mut().remove(&id);
        revoked?;
        deps.owner_shares.borrow_mut().shift_remove(&id);
        for session_id in &share.session_ids {
            host.reconcile_source_access(session_id);
        }
        host.access_changed();
        deps.tunnel.clear_share_expiry(&id);
        self.persist().await?;
        let removed = deps
            .tunnel
            .delete_relay_row(&share.relay, &id, &share.gateway_token)
            .await;
        if !removed {
            deps.pending_removals.borrow_mut().insert(
                id.clone(),
                PendingRelayRemoval {
                    relay: share.relay.clone(),
                    share_id: id.clone(),
                    gateway_token: share.gateway_token.clone(),
                },
            );
            self.persist().await?;
            deps.tunnel.arm_pending_removal_retry();
        }
        Ok(JsJson::from_held(if removed {
            json!({ "ok": true })
        } else {
            json!({ "ok": true, "relay": "unreachable" })
        }))
    }

    fn permissions_view(share_id: &str, share: &OwnerShare) -> JsJson {
        let mut m = Map::new();
        m.insert("shareId".into(), share_id.into());
        m.insert("sessionMode".into(), share.session_mode.name().into());
        m.insert("allowsFork".into(), share.allows_fork.into());
        if let Some(at) = &share.expires_at {
            m.insert("expiresAt".into(), at.clone().into());
        }
        JsJson::from_held(Value::Object(m))
    }

    /// `updatePermissions(request)`.
    pub async fn update_permissions(&self, request: UpdateSharePermissionsRequest) -> OpResult<JsJson> {
        let deps = self.deps();
        let host = &deps.host;
        self.assert_owner_state_free()?;
        if request.share_id.is_empty() {
            return Err(remote("missing-share-id", "updatePermissions requires a shareId", json!({})));
        }
        let has_ttl = request.ttl_minutes.is_some();
        if request.session_mode.is_none() && request.allows_fork.is_none() && !has_ttl {
            return Err(remote(
                "missing-permission",
                "updatePermissions requires a permission or lifetime change",
                json!({}),
            ));
        }
        if let Some(Some(t)) = request.ttl_minutes {
            if !valid_ttl(t) {
                return Err(invalid_ttl());
            }
        }
        let share_id = request.share_id.as_str();
        let Some(current) = self.get(share_id) else {
            return Err(not_found(share_id));
        };
        let next_mode = request.session_mode.unwrap_or(current.session_mode);
        let next_allows_fork = request.allows_fork.unwrap_or(current.allows_fork);
        let next_expires_at = match request.ttl_minutes {
            Some(None) => None,
            Some(Some(t)) => Some(iso(host.now() + t * 60_000.0)?),
            None => current.expires_at.clone(),
        };
        let changed = next_mode != current.session_mode
            || next_allows_fork != current.allows_fork
            || next_expires_at != current.expires_at;
        if !changed {
            for session_id in &current.session_ids {
                if !host.source_confined(share_id, session_id) {
                    host.apply_source_access(&current, session_id, "mode")
                        .await
                        .map_err(OperationError::Thrown)?;
                }
            }
            return Ok(Self::permissions_view(share_id, &current));
        }
        let next = OwnerShare {
            session_mode: next_mode,
            allows_fork: next_allows_fork,
            expires_at: next_expires_at,
            revision: current.revision + 1.0,
            ..current.clone()
        };
        self.set(next.clone());
        host.access_changed();
        if current.session_mode == ViewerSessionMode::Write && next_mode != ViewerSessionMode::Write {
            deps.viewer_read.cancel_pending_calls(share_id);
        }
        if let Err(error) = host.persist_owner_state().await {
            self.set(current);
            return Err(owner_state_unavailable(error));
        }
        deps.tunnel.send(remove_share(share_id));
        let spec = deps
            .tunnel
            .share_spec(&(&next).into(), host.stored_credential().as_ref())
            .map_err(OperationError::Thrown)?;
        deps.tunnel.send(add_share(spec));
        deps.tunnel.schedule_share_expiry(&next);
        if !next_allows_fork {
            host.revoke_share_forks(share_id, &iso(host.now())?)
                .await
                .map_err(OperationError::Thrown)?;
            host.access_changed();
        }
        for session_id in &next.session_ids {
            host.apply_source_access(&next, session_id, "mode")
                .await
                .map_err(OperationError::Thrown)?;
        }
        Ok(Self::permissions_view(share_id, &next))
    }

    /// `setCapabilities(request)`.
    pub async fn set_capabilities(&self, request: SetShareCapabilitiesRequest) -> OpResult<JsJson> {
        let deps = self.deps();
        self.assert_owner_state_free()?;
        if request.share_id.is_empty() {
            return Err(remote("missing-share-id", "setCapabilities requires a shareId", json!({})));
        }
        let share_id = request.share_id.as_str();
        let Some(current) = self.get(share_id) else {
            return Err(not_found(share_id));
        };
        let mut selection = current.viewer_plugins.clone();
        if let Some(input) = &request.viewer_plugins {
            match read_viewer_plugin_policies(&deps.host.offered_capabilities(), input) {
                Ok(accepted) => selection = accepted,
                Err(PolicyRefusal::InvalidCapabilities) => {
                    return Err(remote(
                        "invalid-capabilities",
                        "viewerPlugins is not a plugin policy list",
                        json!({}),
                    ))
                }
                Err(PolicyRefusal::UnknownPlugin(plugin)) => {
                    return Err(remote(
                        "unknown-plugin",
                        format!("no installed plugin offers viewer methods under {plugin}"),
                        json!({ "plugin": plugin }),
                    ))
                }
                Err(PolicyRefusal::EndpointNotOffered { plugin, endpoint }) => {
                    return Err(remote(
                        "endpoint-not-offered",
                        format!("{plugin} does not offer {endpoint}"),
                        json!({ "plugin": plugin, "endpoint": endpoint }),
                    ))
                }
            }
        }
        let requested = match &request.viewer_plugin_access {
            None => None,
            Some(value) => match value.as_held().as_str() {
                Some("all") => Some(ViewerPluginAccess::All),
                Some("none") => Some(ViewerPluginAccess::None),
                Some("custom") => Some(ViewerPluginAccess::Custom),
                _ => {
                    return Err(remote(
                        "invalid-capabilities",
                        "viewerPluginAccess must be all, none, or custom",
                        json!({}),
                    ))
                }
            },
        };
        let nonempty = |list: &Option<Vec<JsJson>>| list.as_ref().is_some_and(|l| !l.is_empty());
        let derived = |list: &Option<Vec<JsJson>>| {
            if nonempty(list) {
                ViewerPluginAccess::Custom
            } else {
                ViewerPluginAccess::None
            }
        };
        let access = match requested {
            Some(access) => access,
            None if request.viewer_plugins.is_some() => derived(&selection),
            None => current
                .viewer_plugin_access
                .unwrap_or_else(|| derived(&current.viewer_plugins)),
        };
        let effective = if access == ViewerPluginAccess::Custom {
            selection.unwrap_or_default()
        } else {
            Vec::new()
        };
        let next = OwnerShare {
            viewer_plugins: (!effective.is_empty()).then_some(effective),
            viewer_plugin_access: Some(access),
            revision: current.revision + 1.0,
            ..current.clone()
        };
        self.set(next.clone());
        if let Err(error) = deps.host.persist_owner_state().await {
            self.set(current);
            return Err(owner_state_unavailable(error));
        }
        deps.host.access_changed();
        let plugins: Vec<Value> = next
            .viewer_plugins
            .iter()
            .flatten()
            .map(|p| p.as_held().clone())
            .collect();
        Ok(JsJson::from_held(json!({
            "shareId": share_id, "viewerPluginAccess": access.name(), "viewerPlugins": plugins,
        })))
    }

    /// `capabilities()`.
    pub fn capabilities(&self) -> JsJson {
        JsJson::from_held(json!({ "capabilities": self.deps().host.offered_capabilities() }))
    }

    /// `relay()`.
    pub fn relay(&self) -> JsJson {
        self.deps().host.relay_state()
    }

    /// `setRelay({ relayUrl })`: `None` is `null`.
    pub async fn set_relay(&self, relay_url: Option<&str>) -> OpResult<JsJson> {
        let host = &self.deps().host;
        self.assert_owner_state_free()?;
        let previous = host.effective_relay();
        match relay_url.map(|u| u.trim_matches(crate::js_text::space_char)) {
            None | Some("") => host.select_relay_address(None),
            Some(trimmed) => {
                let normalized = normalize_relay_url(trimmed).map_err(|_| {
                    remote("invalid-relay-url", "relayUrl is not a usable base URL", json!({}))
                })?;
                host.select_relay_address(Some(normalized));
            }
        }
        if host.effective_relay() != previous {
            host.bump_relay_revision();
        }
        self.persist().await?;
        Ok(host.relay_state())
    }

    /// `identity({ relay? })`.
    pub async fn identity(&self, relay: Option<&str>) -> OpResult<JsJson> {
        let deps = self.deps();
        let relay = match relay.filter(|r| !r.is_empty()) {
            Some(relay) => relay.to_owned(),
            None => deps.host.effective_relay().ok_or_else(|| {
                remote(
                    "relay-url-required",
                    "no Liveshare server address is saved; save one in the Share dialog first",
                    json!({}),
                )
            })?,
        };
        if normalize_relay_url(&relay).is_err() {
            return Err(remote(
                "invalid-relay",
                format!("{relay} is not a usable Relay address"),
                json!({ "relay": relay }),
            ));
        }
        let credential = deps.host.stored_credential();
        let status = deps
            .tunnel
            .owner_identity_status(&relay, credential.as_ref())
            .map_err(OperationError::Thrown)?;
        if !deps.host.owner_state_held() {
            let unprobed = deps
                .tunnel
                .supports_credentials(&relay)
                .map_err(OperationError::Thrown)?
                .is_none();
            let verified = status.as_held().get("state").and_then(js_str) == Some("verified");
            if unprobed || !verified {
                deps.tunnel
                    .probe_relay_credential_support(&relay)
                    .await
                    .map_err(OperationError::Thrown)?;
            }
        }
        deps.tunnel
            .owner_identity_status(&relay, credential.as_ref())
            .map_err(OperationError::Thrown)
    }

    /// `audit({ shareId })`.
    pub async fn audit(&self, share_id: &str) -> OpResult<JsJson> {
        let deps = self.deps();
        self.assert_owner_state_free()?;
        let Some(share) = self.get(share_id) else {
            return Err(not_found(share_id));
        };
        // relayReadThroughShare(share, '__liveshare/audit')
        let mut url = url::Url::parse(&format!("{}/__liveshare/audit", share.relay))
            .map_err(|_| OperationError::Thrown("TypeError: Invalid URL".into()))?;
        set_search_param(&mut url, "shareId", &well_formed(&share.share_id));
        let request = RelayRequest {
            url: url.to_string(),
            method: "GET",
            headers: vec![("authorization", format!("Bearer {}", share.gateway_token))],
            body: None,
            redirect_manual: false,
            deadline_ms: None,
        };
        let (ok, status, content_type, text) = match deps.relay_fetch.fetch(request).await {
            Ok(response) => {
                let text = String::from_utf8_lossy(&response.body);
                let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned();
                (
                    response.ok(),
                    response.status,
                    response.content_type.unwrap_or_else(|| DEFAULT_CONTENT_TYPE.into()),
                    text,
                )
            }
            Err(_) => (
                false,
                502,
                DEFAULT_CONTENT_TYPE.into(),
                "{\"error\":\"relay-unavailable\"}".into(),
            ),
        };
        if ok {
            if let Some(audit) = read_share_audit(&text) {
                return Ok(audit);
            }
        }
        let mut details = Map::new();
        details.insert("relay".into(), share.relay.clone().into());
        details.insert("status".into(), status.into());
        details.insert("contentType".into(), content_type.into());
        if !text.is_empty() {
            details.insert("body".into(), text.into());
        }
        Err(remote(
            "audit-unavailable",
            format!("audit is unavailable for {}", share.relay),
            Value::Object(details),
        ))
    }

    /// `testRelay()`.
    pub async fn test_relay(&self) -> OpResult<JsJson> {
        let deps = self.deps();
        self.assert_owner_state_free()?;
        tokio::task::spawn_local(deps.tunnel.flush_pending_removals());
        let Some(relay) = deps.host.effective_relay() else {
            return Ok(JsJson::from_held(json!({
                "ok": false, "httpReachable": false, "blocking": true,
                "error": "no Liveshare server address is saved",
            })));
        };
        let relay = normalize_relay_url(&relay).map_err(thrown)?;
        Ok(deps.tunnel.probe_relay_connectivity(&relay).await)
    }

    /// `testPublish({ sessionId })`.
    pub async fn test_publish(&self, session_id: &str) -> OpResult<JsJson> {
        let deps = self.deps();
        self.assert_owner_state_free()?;
        if session_id.is_empty() {
            return Err(remote("missing-session-id", "testPublish requires a sessionId", json!({})));
        }
        let Some(relay_address) = deps.host.effective_relay() else {
            return Ok(JsJson::from_held(json!({
                "ok": false, "blocking": true, "error": "no Liveshare server address is saved",
            })));
        };
        let relay = normalize_relay_url(&relay_address).map_err(thrown)?;
        let credential = deps.host.stored_credential();
        let owner_credential = deps
            .tunnel
            .credential_for_relay(&relay, credential.as_ref())
            .map_err(OperationError::Thrown)?;
        if owner_credential.is_none() {
            return Ok(JsJson::from_held(json!({
                "ok": false, "blocking": true,
                "error": format!("{relay}: no verified owner credential is stored for this address"),
            })));
        }
        let mut published = None;
        for candidate in deps.owner_shares.borrow().values() {
            if candidate.relay == relay
                && primary_session_id_of(&candidate.session_ids).map_err(thrown)? == session_id
            {
                published = Some(candidate.gateway_token.clone());
                break;
            }
        }
        let gateway_token = match published {
            Some(token) => token,
            None => base64_url(&deps.host.random_bytes(32)),
        };
        let share = deps
            .tunnel
            .share_spec(
                &ShareRegistrationSource {
                    share_id: String::new(),
                    session_ids: vec![session_id.to_owned()],
                    session_title: session_id.to_owned(),
                    access_mode: AccessMode::Open,
                    relay: relay.clone(),
                    gateway_token,
                    allowed_subject_ids: Vec::new(),
                    expires_at: None,
                    allows_fork: false,
                    session_mode: ViewerSessionMode::View,
                },
                credential.as_ref(),
            )
            .map_err(OperationError::Thrown)?;
        Ok(deps.tunnel.probe_relay_publish(&relay, &share).await)
    }
}

#[cfg(test)]
#[path = "owner_share_operations_tests.rs"]
mod tests;
