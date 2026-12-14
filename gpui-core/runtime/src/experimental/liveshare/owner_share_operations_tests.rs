//! Ports `tests/owner-share-operations.spec.ts`: the operations against their dependency seams,
//! each case with the spec's doubles and assertions. The tunnel double's `shareSpec` returns the
//! registration source it was given, as the spec's `vi.fn((share) => share)` does.

use std::cell::Cell;
use std::collections::VecDeque;

use serde_json::json;

use super::*;
use crate::experimental::liveshare::relay_fetch::{FetchError, RelayResponse};

const RELAY: &str = "https://relay.example.test/liveshare";
/// 2026-06-01T00:00:00Z.
const NOW: f64 = 1_780_272_000_000.0;

type Log = Rc<RefCell<Vec<Value>>>;

fn push(log: &Log, entry: Value) {
    log.borrow_mut().push(entry);
}

fn calls(log: &Log, name: &str) -> Vec<Value> {
    log.borrow()
        .iter()
        .filter(|e| e[0] == name)
        .map(|e| e[1].clone())
        .collect()
}

fn source_json(s: &ShareRegistrationSource) -> Value {
    let mut v = json!({"shareId": s.share_id, "sessionIds": s.session_ids, "sessionTitle": s.session_title,
        "accessMode": s.access_mode.name(), "relay": s.relay, "gatewayToken": s.gateway_token,
        "allowedSubjectIds": s.allowed_subject_ids, "allowsFork": s.allows_fork, "sessionMode": s.session_mode.name()});
    if let Some(at) = &s.expires_at {
        v["expiresAt"] = json!(at);
    }
    v
}

fn credential_json(c: Option<&StoredOwnerCredential>) -> Value {
    c.map_or(Value::Null, StoredOwnerCredential::to_value)
}

type SpecFn = Box<dyn Fn(&ShareRegistrationSource) -> Value>;

struct FakeTunnel {
    log: Log,
    credential: RefCell<Option<String>>,
    identity: RefCell<Option<Value>>,
    waits: RefCell<VecDeque<HostFuture<Settlement>>>,
    spec: RefCell<Option<SpecFn>>,
    delete_ok: Cell<bool>,
    supports: Cell<Option<bool>>,
}

impl OwnerTunnel for FakeTunnel {
    fn credential_for_relay(&self, relay: &str, c: Option<&StoredOwnerCredential>) -> Result<Option<String>, String> {
        push(&self.log, json!(["credentialForRelay", [relay, credential_json(c)]]));
        Ok(self.credential.borrow().clone())
    }
    fn owner_identity_status(&self, relay: &str, c: Option<&StoredOwnerCredential>) -> Result<JsJson, String> {
        push(&self.log, json!(["ownerIdentityStatus", [relay, credential_json(c)]]));
        let status = self.identity.borrow().clone().unwrap_or_else(|| json!({"state": "missing", "relay": relay}));
        Ok(JsJson::from_plain(status))
    }
    fn wait_for_share(&self, share_id: &str, timeout_ms: f64) -> HostFuture<Settlement> {
        push(&self.log, json!(["waitForShare", [share_id, js_json::number_value(timeout_ms)]]));
        self.waits
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| Box::pin(async { Settlement { ok: true, error: None } }))
    }
    fn send(&self, command: JsJson) {
        push(&self.log, json!(["send", command.into_plain()]));
    }
    fn share_spec(&self, s: &ShareRegistrationSource, c: Option<&StoredOwnerCredential>) -> Result<JsJson, String> {
        push(&self.log, json!(["shareSpec", [source_json(s), credential_json(c)]]));
        let spec = match &*self.spec.borrow() {
            Some(f) => f(s),
            None => source_json(s),
        };
        Ok(JsJson::from_plain(spec))
    }
    fn clear_share_expiry(&self, share_id: &str) {
        push(&self.log, json!(["clearShareExpiry", share_id]));
    }
    fn schedule_share_expiry(&self, share: &OwnerShare) {
        push(&self.log, json!(["scheduleShareExpiry", share.share_id]));
    }
    fn reconcile_share_titles(&self) -> HostFuture<Result<(), String>> {
        push(&self.log, json!(["reconcileShareTitles", null]));
        Box::pin(async { Ok(()) })
    }
    fn flush_pending_removals(&self) -> HostFuture<()> {
        push(&self.log, json!(["flushPendingRemovals", null]));
        Box::pin(async {})
    }
    fn delete_relay_row(&self, relay: &str, share_id: &str, token: &str) -> HostFuture<bool> {
        push(&self.log, json!(["deleteRelayRow", [relay, share_id, token]]));
        let ok = self.delete_ok.get();
        Box::pin(async move { ok })
    }
    fn arm_pending_removal_retry(&self) {
        push(&self.log, json!(["armPendingRemovalRetry", null]));
    }
    fn supports_credentials(&self, relay: &str) -> Result<Option<bool>, String> {
        push(&self.log, json!(["factsFor", relay]));
        Ok(self.supports.get())
    }
    fn probe_relay_credential_support(&self, relay: &str) -> HostFuture<Result<(), String>> {
        push(&self.log, json!(["probeRelayCredentialSupport", relay]));
        Box::pin(async { Ok(()) })
    }
    fn probe_relay_connectivity(&self, relay: &str) -> HostFuture<JsJson> {
        push(&self.log, json!(["probeRelayConnectivity", relay]));
        Box::pin(async { JsJson::from_plain(json!({"ok": true, "httpReachable": true, "blocking": false})) })
    }
    fn probe_relay_publish(&self, relay: &str, share: &JsJson) -> HostFuture<JsJson> {
        push(&self.log, json!(["probeRelayPublish", [relay, share.as_held()]]));
        Box::pin(async { JsJson::from_plain(json!({"ok": true, "blocking": false})) })
    }
}

type ReadFn = Box<dyn Fn(&OwnerShare) -> HostFuture<RelayAuthorityRead>>;

struct FakeRelay {
    log: Log,
    read: RefCell<Option<ReadFn>>,
    modes: RefCell<VecDeque<Option<ViewerSessionMode>>>,
}

fn authority_read() -> RelayAuthorityRead {
    RelayAuthorityRead::Ok(JsJson::from_plain(json!({"type": "share-access-state", "version": 1,
        "accessMode": "open", "allowedSubjectIds": [], "sessionMode": "view"})))
}

impl OwnerRelayAuthority for FakeRelay {
    fn read_relay_authority(&self, share: &OwnerShare) -> HostFuture<RelayAuthorityRead> {
        push(&self.log, json!(["readRelayAuthority", share.share_id]));
        match &*self.read.borrow() {
            Some(read) => read(share),
            None => Box::pin(async { authority_read() }),
        }
    }
    fn drivable_mode_of(&self, _share_id: &str) -> Option<ViewerSessionMode> {
        self.modes.borrow_mut().pop_front().unwrap_or(Some(ViewerSessionMode::View))
    }
}

struct FakeViewer(Log);

impl ShareViewerRead for FakeViewer {
    fn close_share(&self, share_id: &str) {
        push(&self.0, json!(["closeShare", share_id]));
    }
    fn cancel_pending_calls(&self, share_id: &str) {
        push(&self.0, json!(["cancelPendingCalls", share_id]));
    }
}

struct FakeHost {
    log: Log,
    held: Cell<bool>,
    offers: RefCell<Value>,
    workspaces: RefCell<Option<Vec<WorkspaceSessions>>>,
    effective: RefCell<Option<String>>,
    credential: RefCell<Option<StoredOwnerCredential>>,
    persist: RefCell<VecDeque<Result<(), String>>>,
    persist_default: RefCell<Result<(), String>>,
    confined: Cell<bool>,
    revoke: RefCell<Option<HostFuture<Result<(), String>>>>,
}

impl OwnerOperationsHost for FakeHost {
    fn owner_state_held(&self) -> bool {
        self.held.get()
    }
    fn offered_capabilities(&self) -> Value {
        self.offers.borrow().clone()
    }
    fn workspaces(&self) -> Option<Vec<WorkspaceSessions>> {
        self.workspaces.borrow().clone()
    }
    fn effective_relay(&self) -> Option<String> {
        self.effective.borrow().clone()
    }
    fn relay_state(&self) -> JsJson {
        JsJson::from_plain(match &*self.effective.borrow() {
            None => json!({}),
            Some(e) => json!({"override": e, "effective": e}),
        })
    }
    fn select_relay_address(&self, address: Option<String>) {
        push(&self.log, json!(["selectRelayAddress", address]));
        *self.effective.borrow_mut() = address;
    }
    fn bump_relay_revision(&self) {
        push(&self.log, json!(["bumpRelayRevision", null]));
    }
    fn stored_credential(&self) -> Option<StoredOwnerCredential> {
        self.credential.borrow().clone()
    }
    fn persist_owner_state(&self) -> HostFuture<Result<(), String>> {
        push(&self.log, json!(["persist", null]));
        let result = self.persist.borrow_mut().pop_front().unwrap_or_else(|| self.persist_default.borrow().clone());
        Box::pin(async move { result })
    }
    fn apply_source_access(&self, share: &OwnerShare, session_id: &str, reason: &'static str) -> HostFuture<Result<(), String>> {
        push(&self.log, json!(["applySourceAccess", [share.share_id, share.session_ids, share.session_mode.name(), session_id, reason]]));
        Box::pin(async { Ok(()) })
    }
    fn source_confined(&self, _share_id: &str, _session_id: &str) -> bool {
        self.confined.get()
    }
    fn access_changed(&self) {
        push(&self.log, json!(["accessChanged", null]));
    }
    fn cancel_share_turn(&self, share_id: &str) {
        push(&self.log, json!(["cancelShareTurn", share_id]));
    }
    fn reconcile_source_access(&self, session_id: &str) {
        push(&self.log, json!(["reconcileSourceAccess", session_id]));
    }
    fn cancel_child_turns(&self, share_id: &str) {
        push(&self.log, json!(["cancelChildTurns", share_id]));
    }
    fn revoke_share_forks(&self, share_id: &str, at: &str) -> HostFuture<Result<(), String>> {
        push(&self.log, json!(["revokeShare", [share_id, at]]));
        self.revoke.borrow_mut().take().unwrap_or_else(|| Box::pin(async { Ok(()) }))
    }
    fn now(&self) -> f64 {
        NOW
    }
    fn random_bytes(&self, n: usize) -> Vec<u8> {
        crate::experimental::liveshare::random::random_bytes(n)
    }
}

type FetchFn = Box<dyn Fn(&RelayRequest) -> Result<RelayResponse, FetchError>>;

struct FakeFetch {
    log: Log,
    reply: RefCell<FetchFn>,
}

impl RelayFetch for FakeFetch {
    fn fetch(&self, request: RelayRequest) -> HostFuture<Result<RelayResponse, FetchError>> {
        let headers: Map<String, Value> = request.headers.iter().map(|(k, v)| ((*k).to_owned(), json!(v))).collect();
        push(&self.log, json!(["fetch", [request.url, headers]]));
        let reply = (self.reply.borrow())(&request);
        Box::pin(async move { reply })
    }
}

struct H {
    ops: OwnerShareOperations,
    shares: Rc<RefCell<IndexMap<String, OwnerShare>>>,
    pending: Rc<RefCell<IndexMap<String, PendingRelayRemoval>>>,
    log: Log,
    tunnel: Rc<FakeTunnel>,
    relay: Rc<FakeRelay>,
    host: Rc<FakeHost>,
    fetch: Rc<FakeFetch>,
}

fn harness_with(allowed: &[&str]) -> H {
    let log: Log = Rc::default();
    let shares: Rc<RefCell<IndexMap<String, OwnerShare>>> = Rc::default();
    let pending: Rc<RefCell<IndexMap<String, PendingRelayRemoval>>> = Rc::default();
    let tunnel = Rc::new(FakeTunnel {
        log: log.clone(),
        credential: RefCell::new(Some("relay-credential".into())),
        identity: RefCell::new(None),
        waits: RefCell::new(VecDeque::new()),
        spec: RefCell::new(None),
        delete_ok: Cell::new(true),
        supports: Cell::new(None),
    });
    let relay = Rc::new(FakeRelay { log: log.clone(), read: RefCell::new(None), modes: RefCell::new(VecDeque::new()) });
    let host = Rc::new(FakeHost {
        log: log.clone(),
        held: Cell::new(false),
        offers: RefCell::new(json!([])),
        workspaces: RefCell::new(Some(vec![WorkspaceSessions {
            id: "workspace-1".into(),
            session_ids: vec!["session-1".into(), "session-2".into()],
        }])),
        effective: RefCell::new(Some(RELAY.into())),
        credential: RefCell::new(None),
        persist: RefCell::new(VecDeque::new()),
        persist_default: RefCell::new(Ok(())),
        confined: Cell::new(true),
        revoke: RefCell::new(None),
    });
    let fetch = Rc::new(FakeFetch { log: log.clone(), reply: RefCell::new(Box::new(|_| Err(FetchError::message("no reply")))) });
    let ops = OwnerShareOperations::new(OwnerShareOperationDeps {
        owner_shares: shares.clone(),
        pending_removals: pending.clone(),
        allowed_subject_ids: allowed.iter().map(|s| (*s).to_owned()).collect(),
        relay: relay.clone(),
        tunnel: tunnel.clone(),
        viewer_read: Rc::new(FakeViewer(log.clone())),
        host: host.clone(),
        relay_fetch: fetch.clone(),
    });
    H { ops, shares, pending, log, tunnel, relay, host, fetch }
}

fn harness() -> H {
    harness_with(&[])
}

impl H {
    fn calls(&self, name: &str) -> Vec<Value> {
        calls(&self.log, name)
    }
    fn count(&self, name: &str) -> usize {
        self.calls(name).len()
    }
    fn set(&self, share: OwnerShare) {
        self.shares.borrow_mut().insert(share.share_id.clone(), share);
    }
    fn get(&self, id: &str) -> Option<OwnerShare> {
        self.shares.borrow().get(id).cloned()
    }
    fn fail_persist(&self) {
        *self.host.persist_default.borrow_mut() = Err("Error: disk full".into());
    }
    fn workspaces(&self, list: &[(&str, &[&str])]) {
        *self.host.workspaces.borrow_mut() = Some(
            list.iter()
                .map(|(id, sessions)| WorkspaceSessions {
                    id: (*id).into(),
                    session_ids: sessions.iter().map(|s| (*s).to_owned()).collect(),
                })
                .collect(),
        );
    }
}

fn stored(id: &str) -> OwnerShare {
    OwnerShare {
        share_id: id.into(),
        session_ids: vec!["session-1".into()],
        session_title: "Session".into(),
        access_mode: AccessMode::Open,
        link: format!("{RELAY}/?shareId={id}"),
        relay: RELAY.into(),
        gateway_token: "gateway-token".into(),
        allowed_subject_ids: Vec::new(),
        access: None,
        revision: 1.0,
        created_at: "2026-01-01T00:00:00.000Z".into(),
        expires_at: None,
        allows_fork: false,
        session_mode: ViewerSessionMode::View,
        viewer_plugins: None,
        viewer_plugin_access: None,
        reconnect_stopped: None,
        online: true,
    }
}

fn offline(id: &str) -> OwnerShare {
    OwnerShare { online: false, ..stored(id) }
}

fn code(error: &OperationError) -> &str {
    match error {
        OperationError::Remote(e) => e.code.strip_prefix("liveshareShares/").unwrap_or(&e.code),
        OperationError::Thrown(text) => text,
    }
}

fn remote_error(error: OperationError) -> RemoteError {
    match error {
        OperationError::Remote(e) => e,
        OperationError::Thrown(text) => panic!("thrown: {text}"),
    }
}

async fn local<F: Future>(f: F) -> F::Output {
    tokio::task::LocalSet::new().run_until(f).await
}

fn settled(ok: bool, error: Option<&str>) -> Settlement {
    Settlement { ok, error: error.map(Into::into) }
}

// ---- reconnecting an existing share ------------------------------------------------------

#[tokio::test]
async fn reconnect_keeps_the_original_registration_and_shares_one_attempt() {
    local(async {
        let h = harness();
        let original = OwnerShare { session_mode: ViewerSessionMode::Write, reconnect_stopped: Some(true), ..offline("share-1") };
        h.set(original.clone());
        *h.host.effective.borrow_mut() = Some("https://other.example.test".into());
        let credential = StoredOwnerCredential { relay: RELAY.into(), credential: "current-credential".into(), ..Default::default() };
        *h.host.credential.borrow_mut() = Some(credential.clone());
        let latest = OwnerShare {
            access_mode: AccessMode::Selected,
            allowed_subject_ids: vec!["alice".into()],
            allows_fork: true,
            ..original.clone()
        };
        let shares = h.shares.clone();
        let replacement = latest.clone();
        *h.relay.read.borrow_mut() = Some(Box::new(move |_| {
            shares.borrow_mut().insert("share-1".into(), replacement.clone());
            Box::pin(async { authority_read() })
        }));
        let (settle, wait) = tokio::sync::oneshot::channel::<Settlement>();
        h.tunnel.waits.borrow_mut().push_back(Box::pin(async move { wait.await.unwrap() }));
        let first = tokio::task::spawn_local(h.ops.reconnect("share-1"));
        let second = tokio::task::spawn_local(h.ops.reconnect("share-1"));
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
        assert_eq!(h.count("readRelayAuthority"), 1);
        let mut expected_source: ShareRegistrationSource = (&latest).into();
        expected_source.session_mode = ViewerSessionMode::View;
        assert_eq!(h.calls("shareSpec"), vec![json!([source_json(&expected_source), credential.to_value()])]);
        assert_eq!(h.calls("send"), vec![json!({"type": "add-share", "share": source_json(&expected_source)})]);
        settle.send(settled(true, None)).unwrap();
        assert_eq!(first.await.unwrap(), Ok(()));
        assert_eq!(second.await.unwrap(), Ok(()));
        assert_eq!(h.count("persist"), 0);
    })
    .await;
}

#[tokio::test]
async fn reconnect_registers_the_relays_narrowed_acl() {
    local(async {
        let h = harness_with(&["revoked"]);
        let original = OwnerShare { allowed_subject_ids: vec!["revoked".into(), "remaining".into()], ..offline("share-1") };
        h.set(original.clone());
        *h.tunnel.spec.borrow_mut() = Some(Box::new(|s| {
            let mut v = source_json(s);
            let mut subjects = vec!["revoked".to_owned()];
            subjects.extend(s.allowed_subject_ids.iter().filter(|x| *x != "revoked").cloned());
            v["allowedSubjectIds"] = json!(subjects);
            v
        }));
        let shares = h.shares.clone();
        let narrowed = OwnerShare { allowed_subject_ids: vec!["remaining".into()], ..original };
        *h.relay.read.borrow_mut() = Some(Box::new(move |_| {
            shares.borrow_mut().insert("share-1".into(), narrowed.clone());
            Box::pin(async { authority_read() })
        }));
        assert_eq!(h.ops.reconnect("share-1").await, Ok(()));
        assert_eq!(h.calls("send")[0]["share"]["allowedSubjectIds"], json!(["remaining"]));
    })
    .await;
}

#[tokio::test]
async fn reconnect_reports_missing_rows_online_shares_ownership_and_expiry() {
    local(async {
        let h = harness();
        h.set(offline("share-1"));
        *h.relay.read.borrow_mut() = Some(Box::new(|_| Box::pin(async { RelayAuthorityRead::Failed("missing".into()) })));
        let error = remote_error(h.ops.reconnect("share-1").await.unwrap_err());
        assert_eq!(error.code, "liveshareShares/share-not-found");
        assert_eq!(error.message, format!("share share-1 is no longer published on {RELAY}"));
        assert_eq!(h.count("send"), 0);

        let h = harness();
        h.set(stored("share-1"));
        assert_eq!(h.ops.reconnect("share-1").await, Ok(()));
        h.host.held.set(true);
        assert_eq!(code(&h.ops.reconnect("share-1").await.unwrap_err()), "owner-state-held");
        h.host.held.set(false);
        h.set(OwnerShare { expires_at: Some("2000-01-01T00:00:00Z".into()), ..stored("share-1") });
        assert_eq!(code(&h.ops.reconnect("share-1").await.unwrap_err()), "share-expired");
        h.shares.borrow_mut().clear();
        assert_eq!(code(&h.ops.reconnect("share-1").await.unwrap_err()), "share-not-found");
        assert_eq!(h.count("readRelayAuthority"), 0);
        assert_eq!(h.count("send"), 0);
    })
    .await;
}

#[tokio::test]
async fn reconnect_needs_a_confirmed_row_a_live_grant_and_a_drivable_tier() {
    local(async {
        let h = harness();
        let share = offline("share-1");
        h.set(share.clone());
        *h.relay.read.borrow_mut() = Some(Box::new(|_| Box::pin(async { RelayAuthorityRead::Failed("unavailable".into()) })));
        let error = remote_error(h.ops.reconnect("share-1").await.unwrap_err());
        assert_eq!((error.code.as_str(), error.details.clone()), ("liveshareShares/relay-unavailable", json!({"relay": RELAY})));
        let shares = h.shares.clone();
        let expired = OwnerShare { expires_at: Some("2000-01-01T00:00:00Z".into()), ..share };
        *h.relay.read.borrow_mut() = Some(Box::new(move |_| {
            shares.borrow_mut().insert("share-1".into(), expired.clone());
            Box::pin(async { authority_read() })
        }));
        assert_eq!(code(&h.ops.reconnect("share-1").await.unwrap_err()), "share-expired");
        assert_eq!(h.count("send"), 0);

        // A connection that recovered during the authority read is left alone.
        let h = harness();
        h.set(offline("share-1"));
        let shares = h.shares.clone();
        *h.relay.read.borrow_mut() = Some(Box::new(move |_| {
            shares.borrow_mut().get_mut("share-1").unwrap().online = true;
            Box::pin(async { RelayAuthorityRead::Failed("superseded".into()) })
        }));
        assert_eq!(h.ops.reconnect("share-1").await, Ok(()));
        assert_eq!(h.count("send"), 0);

        // An unavailable tier, then a late success after the share was removed.
        let h = harness();
        h.set(offline("share-1"));
        h.relay.modes.borrow_mut().push_back(None);
        assert_eq!(code(&h.ops.reconnect("share-1").await.unwrap_err()), "relay-unavailable");
        assert_eq!(h.count("send"), 0);
        let shares = h.shares.clone();
        h.tunnel.waits.borrow_mut().push_back(Box::pin(async move {
            shares.borrow_mut().shift_remove("share-1");
            settled(true, None)
        }));
        assert_eq!(code(&h.ops.reconnect("share-1").await.unwrap_err()), "share-not-found");
        assert!(h.get("share-1").is_none());
    })
    .await;
}

#[tokio::test]
async fn reconnect_cannot_start_or_complete_for_a_share_being_stopped() {
    local(async {
        let h = harness();
        h.set(offline("share-1"));
        let (read_done, read) = tokio::sync::oneshot::channel::<()>();
        let read = RefCell::new(Some(read));
        *h.relay.read.borrow_mut() = Some(Box::new(move |_| {
            let wait = read.borrow_mut().take().unwrap();
            Box::pin(async move {
                wait.await.unwrap();
                authority_read()
            })
        }));
        let pending = h.ops.reconnect("share-1");
        let (revoked, revoke) = tokio::sync::oneshot::channel::<()>();
        *h.host.revoke.borrow_mut() = Some(Box::pin(async move {
            revoke.await.unwrap();
            Ok(())
        }));
        let ops = h.ops.clone();
        let stop = tokio::task::spawn_local(async move { ops.stop("share-1").await });
        tokio::task::yield_now().await;
        assert_eq!(code(&h.ops.reconnect("share-1").await.unwrap_err()), "share-not-found");
        read_done.send(()).unwrap();
        assert_eq!(code(&pending.await.unwrap_err()), "share-not-found");
        revoked.send(()).unwrap();
        stop.await.unwrap().unwrap();
        assert_eq!(h.calls("send"), vec![json!({"type": "remove-share", "shareId": "share-1"})]);
    })
    .await;
}

#[tokio::test]
async fn reconnect_reports_a_failed_handshake_and_allows_a_later_attempt() {
    local(async {
        let h = harness();
        let original = OwnerShare { reconnect_stopped: Some(true), ..offline("share-1") };
        h.set(original.clone());
        let listed = h.ops.list().await.unwrap().into_plain();
        assert_eq!(listed["shares"][0]["reconnectStopped"], json!(true));
        h.tunnel.waits.borrow_mut().push_back(Box::pin(async { settled(false, Some("gateway-timeout")) }));
        let error = remote_error(h.ops.reconnect("share-1").await.unwrap_err());
        assert_eq!((error.code.as_str(), error.message.as_str()), ("liveshareShares/relay-unavailable", "gateway-timeout"));
        h.tunnel.waits.borrow_mut().push_back(Box::pin(async { settled(false, None) }));
        assert_eq!(remote_error(h.ops.reconnect("share-1").await.unwrap_err()).message, "relay-unavailable");
        assert_eq!(h.ops.reconnect("share-1").await, Ok(()));
        assert_eq!(h.count("send"), 3);
        assert_eq!(h.get("share-1"), Some(original));
    })
    .await;
}

// ---- creating a share -------------------------------------------------------------------

fn create(session_id: &str) -> CreateShareRequest {
    CreateShareRequest { session_id: session_id.into(), ..Default::default() }
}

#[tokio::test]
async fn create_registers_stores_persists_and_exposes_one_share() {
    local(async {
        let h = harness();
        h.set(stored("kept"));
        let created = h
            .ops
            .create(CreateShareRequest {
                session_id: "session-1".into(),
                session_title: Some("My Session".into()),
                access_mode: Some(AccessMode::Selected),
                ttl_minutes: Some(10.0),
                allowed_subject_ids: Some(vec!["alice".into()]),
                session_mode: Some(ViewerSessionMode::Write),
                allows_fork: Some(true),
            })
            .await
            .unwrap()
            .into_plain();
        assert_eq!(created["sessionIds"], json!(["session-1"]));
        assert_eq!(created["sessionMode"], "write");
        let share_id = created["shareId"].as_str().unwrap().to_owned();
        assert_eq!(share_id.len(), 12);
        assert_eq!(created["link"], json!(format!("{RELAY}/?shareId={share_id}")));
        let stored = h.get(&share_id).unwrap();
        assert_eq!(
            (stored.session_title.as_str(), stored.access_mode, stored.relay.as_str(), stored.allowed_subject_ids.clone()),
            ("My Session", AccessMode::Selected, RELAY, vec!["alice".to_owned()])
        );
        assert_eq!((stored.session_mode, stored.allows_fork, stored.online, stored.revision), (ViewerSessionMode::Write, true, true, 1.0));
        assert_eq!(stored.gateway_token.len(), 43);
        // `new Date(Date.now() + 10 * 60_000).toISOString()`.
        assert_eq!(stored.expires_at.as_deref(), Some("2026-06-01T00:10:00.000Z"));
        assert_eq!(stored.created_at, "2026-06-01T00:00:00.000Z");
        assert_eq!(created["access"], json!({"mode": "selected", "selected": [], "deploymentAllowedSubjectIds": [],
            "shareAllowedSubjectIds": ["alice"], "broadenedByDeploymentSubjects": false, "identityKeyAcl": true}));
        assert_eq!(stored.access.unwrap().into_plain(), created["access"]);
        assert_eq!(h.calls("send")[0]["share"]["shareId"], json!(share_id));
        assert_eq!(h.calls("waitForShare"), vec![json!([share_id, 15_000])]);
        assert_eq!(h.count("persist"), 1);
        assert_eq!(h.calls("scheduleShareExpiry"), vec![json!(share_id)]);
        assert_eq!(h.calls("applySourceAccess"), vec![json!([share_id, ["session-1"], "write", "session-1", "publish"])]);
        assert!(h.get("kept").is_some());
        // The order the operation documents: wait, register, persist, expiry, layer.
        let order: Vec<Value> = h.log.borrow().iter().map(|e| e[0].clone()).collect();
        assert_eq!(order, json!(["credentialForRelay", "waitForShare", "shareSpec", "send", "persist",
            "scheduleShareExpiry", "applySourceAccess"]).as_array().unwrap().clone());
    })
    .await;
}

#[tokio::test]
async fn create_falls_back_to_defaults_and_refuses_bad_requests() {
    local(async {
        let h = harness();
        let created = h.ops.create(CreateShareRequest { session_title: Some(String::new()), ..create("session-2") }).await.unwrap();
        let stored = h.get(created.as_held()["shareId"].as_str().unwrap()).unwrap();
        assert_eq!((stored.session_title.as_str(), stored.access_mode, stored.session_mode, stored.allows_fork),
            ("session-2", AccessMode::Open, ViewerSessionMode::View, false));
        assert_eq!(stored.expires_at, None);
        assert_eq!(stored.access.unwrap().as_held()["broadenedByDeploymentSubjects"], json!(false));

        let h = harness();
        assert_eq!(code(&h.ops.create(create("")).await.unwrap_err()), "missing-session-id");
        *h.tunnel.credential.borrow_mut() = None;
        *h.tunnel.identity.borrow_mut() = Some(json!({"state": "relay-unsupported", "relay": RELAY}));
        let error = remote_error(h.ops.create(create("session-1")).await.unwrap_err());
        assert_eq!(error.code, "liveshareShares/relay-upgrade-required");
        assert_eq!(error.details, json!({"identity": {"state": "relay-unsupported", "relay": RELAY}}));
        *h.tunnel.identity.borrow_mut() = Some(json!({"state": "missing", "relay": RELAY}));
        let error = remote_error(h.ops.create(create("session-1")).await.unwrap_err());
        assert_eq!((error.code.as_str(), error.message.as_str()),
            ("liveshareShares/owner-login-required", "no verified owner credential is stored for https://relay.example.test/liveshare"));
        *h.tunnel.credential.borrow_mut() = Some("relay-credential".into());
        for ttl in [0.0, -1.0, 1.5, 7.0 * 24.0 * 60.0 + 1.0] {
            let request = CreateShareRequest { ttl_minutes: Some(ttl), ..create("session-1") };
            assert_eq!(code(&h.ops.create(request).await.unwrap_err()), "invalid-ttl", "{ttl}");
        }
        assert_eq!(h.count("send"), 0);
    })
    .await;
}

#[tokio::test]
async fn create_removes_a_registration_that_never_settles_or_cannot_be_stored() {
    local(async {
        let h = harness();
        h.tunnel.waits.borrow_mut().push_back(Box::pin(async { settled(false, Some("relay down")) }));
        let error = remote_error(h.ops.create(create("session-1")).await.unwrap_err());
        assert_eq!((error.code.as_str(), error.message.as_str()), ("liveshareShares/relay-unavailable", "relay down"));
        assert_eq!(error.details, json!({"relay": RELAY, "reason": "relay down"}));
        assert_eq!(h.calls("send").last().unwrap()["type"], "remove-share");
        assert!(h.shares.borrow().is_empty());

        h.tunnel.waits.borrow_mut().push_back(Box::pin(async { settled(false, None) }));
        let error = remote_error(h.ops.create(create("session-1")).await.unwrap_err());
        assert_eq!(error.details, json!({"relay": RELAY}));

        let h = harness();
        h.fail_persist();
        let error = remote_error(h.ops.create(create("session-1")).await.unwrap_err());
        assert_eq!((error.code.as_str(), error.message.as_str()),
            ("liveshareShares/owner-state-unavailable", "the owner state file could not be written: Error: disk full"));
        assert!(h.shares.borrow().is_empty());
        assert_eq!(h.count("clearShareExpiry"), 1);
        assert_eq!(h.calls("send").last().unwrap()["type"], "remove-share");
        assert_eq!(h.count("applySourceAccess"), 0);
    })
    .await;
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[tokio::test]
async fn add_sessions_joins_sources_of_one_workspace() {
    local(async {
        let h = harness();
        h.set(stored("share-1"));
        let added = h.ops.add_sessions("share-1", &ids(&["session-2", "session-2"])).await.unwrap();
        assert_eq!(added.into_plain(), json!({"shareId": "share-1", "sessionIds": ["session-1", "session-2"]}));
        let next = h.get("share-1").unwrap();
        assert_eq!((next.session_ids.clone(), next.revision), (ids(&["session-1", "session-2"]), 2.0));
        assert_eq!(h.count("persist"), 1);
        assert_eq!(h.calls("applySourceAccess"), vec![json!(["share-1", ["session-1", "session-2"], "view", "session-2", "publish"])]);
        assert_eq!(h.count("accessChanged"), 1);

        let refusals: Vec<(Vec<String>, Option<Vec<(&str, &[&str])>>, Vec<&str>, &str)> = vec![
            (ids(&["session-1"]), Some(vec![("workspace-1", &["session-1"]), ("workspace-2", &["session-3"])]), vec!["session-3"], "session-workspace-mismatch"),
            (ids(&["session-1"]), Some(vec![("workspace-1", &["session-2"])]), vec!["session-2"], "session-workspace-unknown"),
            (Vec::new(), Some(vec![("workspace-1", &["session-2"])]), vec!["session-2"], "session-workspace-unknown"),
            (ids(&["session-1"]), Some(vec![("workspace-1", &["session-1"])]), vec!["session-9"], "session-workspace-unknown"),
            (ids(&["session-1"]), None, vec!["session-2"], "workspace-unavailable"),
            (ids(&["session-1", "session-2"]), Some(vec![("workspace-1", &["session-1", "session-3"]), ("workspace-2", &["session-2"])]), vec!["session-3"], "session-workspace-mismatch"),
        ];
        for (sources, workspaces, add, expected) in refusals {
            let h = harness();
            h.set(OwnerShare { session_ids: sources.clone(), ..stored("share-1") });
            match workspaces {
                Some(list) => h.workspaces(&list),
                None => *h.host.workspaces.borrow_mut() = None,
            }
            assert_eq!(code(&h.ops.add_sessions("share-1", &ids(&add)).await.unwrap_err()), expected, "{sources:?} {add:?}");
            assert_eq!(h.get("share-1").unwrap().session_ids, sources);
            assert_eq!((h.count("persist"), h.count("applySourceAccess")), (0, 0));
        }
    })
    .await;
}

#[tokio::test]
async fn add_sessions_is_idempotent_refuses_bad_requests_and_restores_on_a_failed_write() {
    local(async {
        let h = harness();
        h.set(stored("share-1"));
        assert_eq!(h.ops.add_sessions("share-1", &ids(&["session-1"])).await.unwrap().into_plain(),
            json!({"shareId": "share-1", "sessionIds": ["session-1"]}));
        assert_eq!(code(&h.ops.add_sessions("missing", &ids(&["session-2"])).await.unwrap_err()), "share-not-found");
        assert_eq!(code(&h.ops.add_sessions("", &ids(&["session-2"])).await.unwrap_err()), "missing-share-id");
        assert_eq!(code(&h.ops.add_sessions("share-1", &[]).await.unwrap_err()), "missing-session-ids");
        assert_eq!(code(&h.ops.add_sessions("share-1", &ids(&[""])).await.unwrap_err()), "missing-session-ids");
        assert_eq!((h.count("persist"), h.count("applySourceAccess")), (0, 0));

        h.fail_persist();
        let error = remote_error(h.ops.add_sessions("share-1", &ids(&["session-2"])).await.unwrap_err());
        assert_eq!((error.code.as_str(), error.message.as_str()),
            ("liveshareShares/owner-state-unavailable", "the owner state file could not be written: Error: disk full"));
        assert_eq!(h.get("share-1"), Some(stored("share-1")));
        assert_eq!(h.count("applySourceAccess"), 0);
    })
    .await;
}

// ---- listing ----------------------------------------------------------------------------

#[tokio::test]
async fn list_reconciles_flushes_reads_each_authority_and_reports_stored_fields() {
    local(async {
        let h = harness();
        let share = OwnerShare {
            access: Some(JsJson::from_plain(json!({"mode": "approval", "selected": [], "deploymentAllowedSubjectIds": ["dep"],
                "shareAllowedSubjectIds": ["dep"], "broadenedByDeploymentSubjects": true, "identityKeyAcl": true}))),
            expires_at: Some("2030-01-01T00:00:00Z".into()),
            viewer_plugin_access: Some(ViewerPluginAccess::None),
            viewer_plugins: Some(vec![JsJson::from_plain(json!({"plugin": "files", "mode": "selected", "endpoints": ["files/read"]}))]),
            ..stored("share-1")
        };
        h.set(share);
        let listed = h.ops.list().await.unwrap().into_plain();
        tokio::task::yield_now().await;
        assert_eq!((h.count("reconcileShareTitles"), h.count("flushPendingRemovals")), (1, 1));
        assert_eq!(h.calls("readRelayAuthority"), vec![json!("share-1")]);
        assert_eq!(listed, json!({"shares": [{
            "shareId": "share-1", "sessionId": "session-1", "sessionIds": ["session-1"], "sessionTitle": "Session",
            "link": format!("{RELAY}/?shareId=share-1"), "createdAt": "2026-01-01T00:00:00.000Z",
            "expiresAt": "2030-01-01T00:00:00Z", "allowsFork": false, "sessionMode": "view",
            "viewerPlugins": [{"plugin": "files", "mode": "selected", "endpoints": ["files/read"]}],
            "viewerPluginAccess": "none", "online": true,
            "access": {"mode": "selected", "selected": [], "deploymentAllowedSubjectIds": ["dep"],
                "shareAllowedSubjectIds": ["dep"], "broadenedByDeploymentSubjects": true, "identityKeyAcl": true},
        }]}));
        assert_eq!(h.count("persist"), 0);

        let h = harness();
        h.set(stored("bare"));
        let listed = h.ops.list().await.unwrap().into_plain();
        let bare = listed["shares"][0].as_object().unwrap();
        assert!(!bare.contains_key("expiresAt") && !bare.contains_key("access") && !bare.contains_key("reconnectStopped"));
        assert_eq!(bare["viewerPlugins"], json!([]));
    })
    .await;
}

#[tokio::test]
async fn list_drops_vanished_records_and_persists_changed_ones() {
    local(async {
        let h = harness();
        h.set(stored("gone"));
        let shares = h.shares.clone();
        *h.relay.read.borrow_mut() = Some(Box::new(move |_| {
            shares.borrow_mut().shift_remove("gone");
            Box::pin(async { authority_read() })
        }));
        assert_eq!(h.ops.list().await.unwrap().into_plain(), json!({"shares": []}));

        let h = harness();
        h.set(stored("share-1"));
        let shares = h.shares.clone();
        *h.relay.read.borrow_mut() = Some(Box::new(move |_| {
            shares.borrow_mut().insert("share-1".into(), OwnerShare { session_title: "Renamed".into(), ..stored("share-1") });
            Box::pin(async { authority_read() })
        }));
        assert_eq!(h.ops.list().await.unwrap().as_held()["shares"][0]["sessionTitle"], "Renamed");
        assert_eq!(h.count("persist"), 1);
        // The read changes the record again; its failed write is reported.
        h.set(stored("share-1"));
        h.fail_persist();
        assert_eq!(code(&h.ops.list().await.unwrap_err()), "owner-state-unavailable");
    })
    .await;
}

// ---- stopping ---------------------------------------------------------------------------

#[tokio::test]
async fn stop_revokes_every_local_owner_before_deleting_the_relay_row() {
    local(async {
        let h = harness();
        h.set(stored("share-1"));
        assert_eq!(h.ops.stop("share-1").await.unwrap().into_plain(), json!({"ok": true}));
        let order: Vec<Value> = h.log.borrow().iter().map(|e| json!([e[0], e[1]])).collect();
        let at = iso_string(NOW).unwrap();
        assert_eq!(Value::Array(order), json!([
            ["send", {"type": "remove-share", "shareId": "share-1"}], ["closeShare", "share-1"],
            ["cancelShareTurn", "share-1"], ["cancelChildTurns", "share-1"], ["revokeShare", ["share-1", at]],
            ["reconcileSourceAccess", "session-1"], ["accessChanged", null], ["clearShareExpiry", "share-1"],
            ["persist", null], ["deleteRelayRow", [RELAY, "share-1", "gateway-token"]],
        ]));
        assert!(h.get("share-1").is_none());
        let error = remote_error(h.ops.stop("absent").await.unwrap_err());
        assert_eq!((error.code.as_str(), error.details), ("liveshareShares/share-not-found", json!({"shareId": "absent"})));
    })
    .await;
}

#[tokio::test]
async fn stop_keeps_a_pending_removal_and_reports_failed_writes() {
    local(async {
        let h = harness();
        h.set(stored("share-1"));
        h.tunnel.delete_ok.set(false);
        assert_eq!(h.ops.stop("share-1").await.unwrap().into_plain(), json!({"ok": true, "relay": "unreachable"}));
        assert_eq!(h.pending.borrow().get("share-1"), Some(&PendingRelayRemoval {
            relay: RELAY.into(), share_id: "share-1".into(), gateway_token: "gateway-token".into(),
        }));
        assert_eq!((h.count("persist"), h.count("armPendingRemovalRetry")), (2, 1));

        let h = harness();
        h.set(stored("share-1"));
        h.fail_persist();
        assert_eq!(code(&h.ops.stop("share-1").await.unwrap_err()), "owner-state-unavailable");
        assert_eq!(h.count("deleteRelayRow"), 0);
        h.set(stored("share-2"));
        h.host.persist.borrow_mut().push_back(Ok(()));
        h.tunnel.delete_ok.set(false);
        assert_eq!(code(&h.ops.stop("share-2").await.unwrap_err()), "owner-state-unavailable");
        assert_eq!(h.count("armPendingRemovalRetry"), 0);
    })
    .await;
}

// ---- permissions ------------------------------------------------------------------------

fn update(share_id: &str) -> UpdateSharePermissionsRequest {
    UpdateSharePermissionsRequest { share_id: share_id.into(), ..Default::default() }
}

#[tokio::test]
async fn update_permissions_reregisters_a_changed_tier_and_reinstalls_the_layer() {
    local(async {
        let h = harness();
        h.set(OwnerShare { session_mode: ViewerSessionMode::Write, ..stored("share-1") });
        let answer = h.ops.update_permissions(UpdateSharePermissionsRequest {
            session_mode: Some(ViewerSessionMode::View), allows_fork: Some(true), ..update("share-1")
        }).await.unwrap();
        assert_eq!(answer.into_plain(), json!({"shareId": "share-1", "sessionMode": "view", "allowsFork": true}));
        let next = h.get("share-1").unwrap();
        assert_eq!((next.session_mode, next.allows_fork, next.revision), (ViewerSessionMode::View, true, 2.0));
        assert_eq!(h.calls("cancelPendingCalls"), vec![json!("share-1")]);
        assert_eq!(h.count("persist"), 1);
        let kinds: Vec<Value> = h.calls("send").iter().map(|c| c["type"].clone()).collect();
        assert_eq!(kinds, vec![json!("remove-share"), json!("add-share")]);
        assert_eq!(h.calls("applySourceAccess"), vec![json!(["share-1", ["session-1"], "view", "session-1", "mode"])]);

        let h = harness();
        h.set(OwnerShare { session_mode: ViewerSessionMode::Write, allows_fork: true, ..stored("share-1") });
        let answer = h.ops.update_permissions(UpdateSharePermissionsRequest { allows_fork: Some(false), ..update("share-1") }).await.unwrap();
        assert_eq!(answer.into_plain(), json!({"shareId": "share-1", "sessionMode": "write", "allowsFork": false}));
        assert_eq!(h.calls("revokeShare"), vec![json!(["share-1", iso_string(NOW).unwrap()])]);
    })
    .await;
}

#[tokio::test]
async fn update_permissions_reinstalls_a_missing_layer_for_repeated_state() {
    local(async {
        let h = harness();
        h.set(stored("share-1"));
        h.host.confined.set(false);
        let view = UpdateSharePermissionsRequest { session_mode: Some(ViewerSessionMode::View), ..update("share-1") };
        assert_eq!(h.ops.update_permissions(view.clone()).await.unwrap().into_plain(),
            json!({"shareId": "share-1", "sessionMode": "view", "allowsFork": false}));
        assert_eq!(h.calls("applySourceAccess"), vec![json!(["share-1", ["session-1"], "view", "session-1", "mode"])]);
        assert_eq!((h.count("persist"), h.count("send")), (0, 0));
        h.host.confined.set(true);
        h.ops.update_permissions(view.clone()).await.unwrap();
        assert_eq!(h.count("applySourceAccess"), 1);

        let h = harness();
        h.set(OwnerShare { expires_at: Some("2026-10-30T00:00:00.000Z".into()), ..stored("share-1") });
        assert_eq!(h.ops.update_permissions(view).await.unwrap().as_held()["expiresAt"], "2026-10-30T00:00:00.000Z");
    })
    .await;
}

#[tokio::test]
async fn update_permissions_sets_clears_and_validates_the_lifetime() {
    local(async {
        let h = harness();
        h.set(stored("share-1"));
        let answer = h.ops.update_permissions(UpdateSharePermissionsRequest { ttl_minutes: Some(Some(10.0)), ..update("share-1") }).await.unwrap();
        assert_eq!(answer.into_plain(), json!({"shareId": "share-1", "sessionMode": "view", "allowsFork": false,
            "expiresAt": "2026-06-01T00:10:00.000Z"}));
        let next = h.get("share-1").unwrap();
        assert_eq!((next.expires_at.as_deref(), next.access_mode), (Some("2026-06-01T00:10:00.000Z"), AccessMode::Open));
        assert_eq!(h.calls("scheduleShareExpiry"), vec![json!("share-1")]);
        let kinds: Vec<Value> = h.calls("send").iter().map(|c| c["type"].clone()).collect();
        assert_eq!(kinds, vec![json!("remove-share"), json!("add-share")]);

        let h = harness();
        h.set(OwnerShare { expires_at: Some("2026-10-30T00:00:00.000Z".into()), ..stored("share-1") });
        h.ops.update_permissions(UpdateSharePermissionsRequest { ttl_minutes: Some(None), ..update("share-1") }).await.unwrap();
        assert_eq!(h.get("share-1").unwrap().expires_at, None);

        for ttl in [0.0, -1.0, 1.5, 7.0 * 24.0 * 60.0 + 1.0] {
            let request = UpdateSharePermissionsRequest { ttl_minutes: Some(Some(ttl)), ..update("share-1") };
            assert_eq!(code(&h.ops.update_permissions(request).await.unwrap_err()), "invalid-ttl");
        }
        assert_eq!(code(&h.ops.update_permissions(update("")).await.unwrap_err()), "missing-share-id");
        assert_eq!(code(&h.ops.update_permissions(update("share-1")).await.unwrap_err()), "missing-permission");
        let absent = UpdateSharePermissionsRequest { session_mode: Some(ViewerSessionMode::View), ..update("absent") };
        assert_eq!(code(&h.ops.update_permissions(absent).await.unwrap_err()), "share-not-found");

        let h = harness();
        h.set(stored("share-1"));
        h.fail_persist();
        let write = UpdateSharePermissionsRequest { session_mode: Some(ViewerSessionMode::Write), ..update("share-1") };
        assert_eq!(code(&h.ops.update_permissions(write).await.unwrap_err()), "owner-state-unavailable");
        assert_eq!(h.get("share-1"), Some(stored("share-1")));
        assert_eq!(h.count("send"), 0);
    })
    .await;
}

// ---- viewer plugin policies -------------------------------------------------------------

fn capabilities(share_id: &str, plugins: Option<Value>, access: Option<Value>) -> SetShareCapabilitiesRequest {
    SetShareCapabilitiesRequest {
        share_id: share_id.into(),
        viewer_plugins: plugins.map(JsJson::from_plain),
        viewer_plugin_access: access.map(JsJson::from_plain),
    }
}

fn offers() -> Value {
    json!([{"plugin": "files", "endpoints": ["files/list", "files/read"]}])
}

fn with_plugins(plugins: Value) -> OwnerShare {
    OwnerShare {
        viewer_plugins: Some(plugins.as_array().unwrap().iter().cloned().map(JsJson::from_plain).collect()),
        ..stored("share-1")
    }
}

#[tokio::test]
async fn set_capabilities_stores_offered_policies_and_derives_the_switch() {
    local(async {
        let h = harness();
        h.set(stored("share-1"));
        *h.host.offers.borrow_mut() = offers();
        let selected = json!([{"plugin": "files", "mode": "selected", "endpoints": ["files/read"]}]);
        let answer = h.ops.set_capabilities(capabilities("share-1", Some(selected.clone()), None)).await.unwrap();
        assert_eq!(answer.into_plain(), json!({"shareId": "share-1", "viewerPluginAccess": "custom", "viewerPlugins": selected}));
        let next = h.get("share-1").unwrap();
        assert_eq!(next.revision, 2.0);
        assert_eq!(next.viewer_plugins.unwrap().into_iter().map(JsJson::into_plain).collect::<Vec<_>>(), selected.as_array().unwrap().clone());
        assert_eq!(h.count("accessChanged"), 1);

        let h = harness();
        h.set(with_plugins(json!([{"plugin": "files", "mode": "all"}])));
        *h.host.offers.borrow_mut() = offers();
        assert_eq!(h.ops.set_capabilities(capabilities("share-1", Some(json!([])), None)).await.unwrap().into_plain(),
            json!({"shareId": "share-1", "viewerPluginAccess": "none", "viewerPlugins": []}));
        assert_eq!(h.get("share-1").unwrap().viewer_plugins, None);

        let h = harness();
        h.set(with_plugins(json!([{"plugin": "files", "mode": "all"}])));
        *h.host.offers.borrow_mut() = offers();
        assert_eq!(h.ops.set_capabilities(capabilities("share-1", None, Some(json!("all")))).await.unwrap().into_plain(),
            json!({"shareId": "share-1", "viewerPluginAccess": "all", "viewerPlugins": []}));
        assert_eq!(h.get("share-1").unwrap().viewer_plugins, None);
        assert_eq!(h.ops.set_capabilities(capabilities("share-1", None, Some(json!("custom")))).await.unwrap().into_plain(),
            json!({"shareId": "share-1", "viewerPluginAccess": "custom", "viewerPlugins": []}));

        let h = harness();
        h.set(with_plugins(json!([{"plugin": "files", "mode": "all"}])));
        assert_eq!(h.ops.set_capabilities(capabilities("share-1", None, None)).await.unwrap().as_held()["viewerPluginAccess"], "custom");
        let h = harness();
        h.set(stored("share-1"));
        assert_eq!(h.ops.set_capabilities(capabilities("share-1", None, None)).await.unwrap().as_held()["viewerPluginAccess"], "none");
    })
    .await;
}

#[tokio::test]
async fn set_capabilities_accepts_three_modes_refuses_bad_entries_and_restores_on_failure() {
    local(async {
        let h = harness();
        h.set(stored("share-1"));
        *h.host.offers.borrow_mut() = offers();
        let answer = h.ops.set_capabilities(capabilities("share-1",
            Some(json!([{"plugin": "files", "mode": "all"}, {"plugin": "files", "mode": "none"}])), None)).await.unwrap();
        assert_eq!(answer.as_held()["viewerPlugins"], json!([{"plugin": "files", "mode": "all"}]));
        let cases: Vec<(SetShareCapabilitiesRequest, &str, Value)> = vec![
            (capabilities("", Some(json!([])), None), "missing-share-id", json!({})),
            (capabilities("absent", Some(json!([])), None), "share-not-found", json!({"shareId": "absent"})),
            (capabilities("share-1", Some(json!("files")), None), "invalid-capabilities", json!({})),
            (capabilities("share-1", None, Some(json!("sometimes"))), "invalid-capabilities", json!({})),
            (capabilities("share-1", Some(json!([{"plugin": "ghost", "mode": "all"}])), None), "unknown-plugin", json!({"plugin": "ghost"})),
            (capabilities("share-1", Some(json!([{"plugin": "files", "mode": "selected", "endpoints": ["files/absent"]}])), None),
                "endpoint-not-offered", json!({"plugin": "files", "endpoint": "files/absent"})),
        ];
        for (request, expected, details) in cases {
            let error = remote_error(h.ops.set_capabilities(request).await.unwrap_err());
            assert_eq!((code(&OperationError::Remote(error.clone())), error.details), (expected, details));
        }

        let h = harness();
        h.set(stored("share-1"));
        *h.host.offers.borrow_mut() = offers();
        h.fail_persist();
        let request = capabilities("share-1", Some(json!([{"plugin": "files", "mode": "all"}])), None);
        assert_eq!(code(&h.ops.set_capabilities(request).await.unwrap_err()), "owner-state-unavailable");
        assert_eq!(h.get("share-1"), Some(stored("share-1")));
        assert_eq!(h.count("accessChanged"), 0);
    })
    .await;
}

// ---- Relay selection and identity -------------------------------------------------------

#[tokio::test]
async fn set_relay_selects_clears_and_refuses() {
    local(async {
        let h = harness();
        h.ops.set_relay(Some("  https://other.example.test/base/  ")).await.unwrap();
        assert_eq!(h.calls("selectRelayAddress"), vec![json!("https://other.example.test/base")]);
        assert_eq!((h.count("bumpRelayRevision"), h.count("persist")), (1, 1));

        let h = harness();
        h.ops.set_relay(None).await.unwrap();
        assert_eq!(h.calls("selectRelayAddress").last(), Some(&Value::Null));
        assert_eq!(h.count("bumpRelayRevision"), 1);
        h.ops.set_relay(Some("   ")).await.unwrap();
        assert_eq!(h.calls("selectRelayAddress").last(), Some(&Value::Null));
        assert_eq!(h.count("bumpRelayRevision"), 1);

        // Nothing is published, identified, or probed before an address is saved.
        assert_eq!(code(&h.ops.create(create("session-1")).await.unwrap_err()), "relay-url-required");
        assert_eq!(code(&h.ops.identity(None).await.unwrap_err()), "relay-url-required");
        assert_eq!(h.ops.test_relay().await.unwrap().into_plain(),
            json!({"ok": false, "httpReachable": false, "blocking": true, "error": "no Liveshare server address is saved"}));
        assert_eq!(h.ops.test_publish("session-1").await.unwrap().into_plain(),
            json!({"ok": false, "blocking": true, "error": "no Liveshare server address is saved"}));
        assert_eq!((h.count("send"), h.count("probeRelayConnectivity"), h.count("probeRelayPublish")), (0, 0, 0));

        let h = harness();
        assert_eq!(code(&h.ops.set_relay(Some("not a url")).await.unwrap_err()), "invalid-relay-url");
        h.fail_persist();
        assert_eq!(code(&h.ops.set_relay(None).await.unwrap_err()), "owner-state-unavailable");
    })
    .await;
}

#[tokio::test]
async fn identity_probes_unprobed_or_stale_addresses_only_when_this_host_owns_the_state() {
    local(async {
        let h = harness();
        *h.tunnel.identity.borrow_mut() = Some(json!({"state": "verified", "relay": RELAY, "subjectId": "owner"}));
        assert_eq!(h.ops.identity(None).await.unwrap().into_plain(), json!({"state": "verified", "relay": RELAY, "subjectId": "owner"}));
        assert_eq!(h.calls("probeRelayCredentialSupport"), vec![json!(RELAY)]);
        h.tunnel.supports.set(Some(true));
        h.ops.identity(Some(RELAY)).await.unwrap();
        assert_eq!(h.count("probeRelayCredentialSupport"), 1);

        let h = harness();
        h.tunnel.supports.set(Some(true));
        *h.host.credential.borrow_mut() = Some(StoredOwnerCredential {
            relay: RELAY.into(), credential: "stale-credential".into(), expires_at: Some("2020-01-01T00:00:00.000Z".into()), ..Default::default()
        });
        *h.tunnel.identity.borrow_mut() = Some(json!({"state": "expired", "relay": RELAY}));
        h.ops.identity(Some(RELAY)).await.unwrap();
        assert_eq!(h.calls("probeRelayCredentialSupport"), vec![json!(RELAY)]);

        let h = harness();
        let error = remote_error(h.ops.identity(Some("not a url")).await.unwrap_err());
        assert_eq!((error.code.as_str(), error.details), ("liveshareShares/invalid-relay", json!({"relay": "not a url"})));

        let h = harness();
        h.host.held.set(true);
        assert_eq!(h.ops.identity(None).await.unwrap().as_held()["relay"], RELAY);
        assert_eq!(h.calls("ownerIdentityStatus")[0], json!([RELAY, null]));
        assert_eq!((h.count("probeRelayCredentialSupport"), h.count("persist")), (0, 0));
    })
    .await;
}

#[test]
fn reports_the_live_offer_list_and_relay_state() {
    let h = harness();
    *h.host.offers.borrow_mut() = json!([{"plugin": "files", "readable": ["files/read"], "writable": []}]);
    assert_eq!(h.ops.capabilities().into_plain(), json!({"capabilities": [{"plugin": "files", "readable": ["files/read"], "writable": []}]}));
    assert_eq!(h.ops.relay().into_plain(), json!({"override": RELAY, "effective": RELAY}));
}

// ---- audit ------------------------------------------------------------------------------

fn respond(h: &H, status: u16, content_type: Option<&'static str>, body: &'static str) {
    *h.fetch.reply.borrow_mut() = Box::new(move |_| {
        Ok(RelayResponse { status, content_type: content_type.map(Into::into), body: body.as_bytes().to_vec() })
    });
}

#[tokio::test]
async fn audit_forwards_the_relay_answer_and_reports_unavailable_audits() {
    local(async {
        let h = harness();
        h.set(stored("share-1"));
        respond(&h, 200, Some("application/json"), r#"{"events":[{"id":"e1","action":"open","createdAt":"2026-01-01T00:00:00Z","actor":"alice","detail":{"n":1}},{"id":"e2","action":"close","createdAt":"2026-01-01T00:01:00Z"}]}"#);
        assert_eq!(h.ops.audit("share-1").await.unwrap().into_plain(), json!({"events": [
            {"id": "e1", "action": "open", "createdAt": "2026-01-01T00:00:00Z", "actor": "alice", "detail": {"n": 1}},
            {"id": "e2", "action": "close", "createdAt": "2026-01-01T00:01:00Z"},
        ]}));
        assert_eq!(h.calls("fetch"), vec![json!([format!("{RELAY}/__liveshare/audit?shareId=share-1"), {"authorization": "Bearer gateway-token"}])]);

        let h2 = harness();
        assert_eq!(code(&h2.ops.audit("absent").await.unwrap_err()), "share-not-found");
        assert_eq!(h2.count("fetch"), 0);

        respond(&h, 403, Some("text/plain"), r#"{"error":"forbidden"}"#);
        let error = remote_error(h.ops.audit("share-1").await.unwrap_err());
        assert_eq!((error.code.as_str(), error.details), ("liveshareShares/audit-unavailable",
            json!({"relay": RELAY, "status": 403, "contentType": "text/plain", "body": "{\"error\":\"forbidden\"}"})));
        for body in ["", "not json", "{}", r#"{"events":[{"id":"e1"}]}"#,
            r#"{"events":[{"id":"e1","action":"a","createdAt":"t","detail":{"n":1e999}}]}"#] {
            respond(&h, 200, None, body);
            let error = remote_error(h.ops.audit("share-1").await.unwrap_err());
            assert_eq!((error.code.as_str(), &error.details["status"]), ("liveshareShares/audit-unavailable", &json!(200)), "{body}");
            assert_eq!(error.details["contentType"], DEFAULT_CONTENT_TYPE);
            assert_eq!(error.details.get("body").is_some(), !body.is_empty());
        }
        respond(&h, 200, None, r#"{"events":[{"id":"e1","action":"a","createdAt":"t","detail":{"ok":true}}]}"#);
        assert_eq!(h.ops.audit("share-1").await.unwrap().into_plain(),
            json!({"events": [{"id": "e1", "action": "a", "createdAt": "t", "detail": {"ok": true}}]}));
        *h.fetch.reply.borrow_mut() = Box::new(|_| Err(FetchError::message("offline")));
        let error = remote_error(h.ops.audit("share-1").await.unwrap_err());
        assert_eq!(error.details, json!({"relay": RELAY, "status": 502, "contentType": DEFAULT_CONTENT_TYPE,
            "body": "{\"error\":\"relay-unavailable\"}"}));
    })
    .await;
}

// ---- Relay checks -----------------------------------------------------------------------

#[tokio::test]
async fn relay_checks_flush_probe_and_build_the_publish_probe() {
    local(async {
        let h = harness();
        h.ops.test_relay().await.unwrap();
        tokio::task::yield_now().await;
        assert_eq!((h.count("flushPendingRemovals"), h.calls("probeRelayConnectivity")), (1, vec![json!(RELAY)]));

        let h = harness();
        *h.tunnel.credential.borrow_mut() = None;
        let answer = h.ops.test_publish("session-1").await.unwrap().into_plain();
        assert_eq!(answer, json!({"ok": false, "blocking": true,
            "error": format!("{RELAY}: no verified owner credential is stored for this address")}));
        assert_eq!(h.count("probeRelayPublish"), 0);
        assert_eq!(code(&h.ops.test_publish("").await.unwrap_err()), "missing-session-id");

        let h = harness();
        let credential = StoredOwnerCredential { relay: RELAY.into(), credential: "owner-credential".into(), ..Default::default() };
        *h.host.credential.borrow_mut() = Some(credential.clone());
        assert_eq!(h.ops.test_publish("session-1").await.unwrap().into_plain(), json!({"ok": true, "blocking": false}));
        let spec = &h.calls("shareSpec")[0];
        let mut expected = json!({"shareId": "", "sessionIds": ["session-1"], "sessionTitle": "session-1", "accessMode": "open",
            "relay": RELAY, "allowedSubjectIds": [], "allowsFork": false, "sessionMode": "view"});
        expected["gatewayToken"] = spec[0]["gatewayToken"].clone();
        assert_eq!(spec, &json!([expected, credential.to_value()]));
        assert_eq!(h.calls("probeRelayPublish")[0][1]["shareId"], "");

        let h = harness();
        h.set(OwnerShare { gateway_token: "published-token".into(), ..stored("share-1") });
        h.ops.test_publish("session-1").await.unwrap();
        assert_eq!(h.calls("shareSpec")[0], json!([source_json(&ShareRegistrationSource {
            share_id: String::new(), session_ids: ids(&["session-1"]), session_title: "session-1".into(),
            access_mode: AccessMode::Open, relay: RELAY.into(), gateway_token: "published-token".into(),
            allowed_subject_ids: Vec::new(), expires_at: None, allows_fork: false, session_mode: ViewerSessionMode::View,
        }), null]));

        for share in [
            OwnerShare { gateway_token: "other-relay-token".into(), relay: "https://other.example.test/liveshare".into(), ..stored("share-1") },
            OwnerShare { session_ids: ids(&["session-2", "session-1"]), gateway_token: "relay-token-share-1".into(), ..stored("share-1") },
        ] {
            let h = harness();
            let old = share.gateway_token.clone();
            h.set(share);
            h.ops.test_publish("session-1").await.unwrap();
            let spec = &h.calls("shareSpec")[0][0];
            assert_eq!(spec["relay"], RELAY);
            let token = spec["gatewayToken"].as_str().unwrap();
            assert_ne!(token, old);
            assert!(token.len() == 43 && token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'), "{token}");
        }
    })
    .await;
}

#[tokio::test]
async fn a_state_another_live_host_owns_refuses_every_write_and_still_lists() {
    local(async {
        let h = harness();
        h.set(stored("share-1"));
        h.host.held.set(true);
        let ops = &h.ops;
        let results = vec![
            ops.create(create("session-1")).await.map(|_| ()),
            ops.add_sessions("share-1", &ids(&["session-2"])).await.map(|_| ()),
            ops.stop("share-1").await.map(|_| ()),
            ops.update_permissions(UpdateSharePermissionsRequest { session_mode: Some(ViewerSessionMode::Write), ..update("share-1") }).await.map(|_| ()),
            ops.update_permissions(update("share-1")).await.map(|_| ()),
            ops.set_capabilities(capabilities("share-1", Some(json!([])), Some(json!("none")))).await.map(|_| ()),
            ops.set_relay(None).await.map(|_| ()),
            ops.test_relay().await.map(|_| ()),
            ops.test_publish("session-1").await.map(|_| ()),
            ops.audit("share-1").await.map(|_| ()),
        ];
        for (i, result) in results.into_iter().enumerate() {
            assert_eq!(code(&result.unwrap_err()), "owner-state-held", "write {i}");
        }
        assert_eq!((h.count("send"), h.count("persist"), h.count("applySourceAccess"), h.count("probeRelayPublish")), (0, 0, 0, 0));
        assert!(h.get("share-1").is_some());
        let listed = ops.list().await.unwrap().into_plain();
        assert_eq!(listed["shares"].as_array().unwrap().iter().map(|s| s["shareId"].clone()).collect::<Vec<_>>(), vec![json!("share-1")]);
        assert_eq!((h.count("readRelayAuthority"), h.count("reconcileShareTitles"), h.count("flushPendingRemovals")), (0, 0, 0));
    })
    .await;
}

// ---- the liveshareShares Remote ----------------------------------------------------------

#[tokio::test]
async fn the_remote_dispatches_each_method_to_its_operation() {
    use crate::experimental::liveshare::share_remote::{call, METHODS};
    local(async {
        let h = harness();
        h.set(stored("share-1"));
        let arg = |v: Value| vec![JsJson::from_plain(v)];
        assert_eq!(call(&h.ops, "relay", &[]).await.unwrap().into_plain(), json!({"override": RELAY, "effective": RELAY}));
        assert_eq!(call(&h.ops, "capabilities", &[]).await.unwrap().into_plain(), json!({"capabilities": []}));
        assert_eq!(call(&h.ops, "reconnect", &arg(json!({"shareId": "share-1"}))).await.unwrap().into_plain(), Value::Null);
        let listed = call(&h.ops, "list", &[]).await.unwrap().into_plain();
        assert_eq!(listed["shares"][0]["shareId"], "share-1");
        assert_eq!(code(&call(&h.ops, "create", &[]).await.unwrap_err()), "missing-session-id");
        assert_eq!(code(&call(&h.ops, "addSessions", &arg(json!({"shareId": "share-1"}))).await.unwrap_err()), "missing-session-ids");
        assert_eq!(code(&call(&h.ops, "updatePermissions", &arg(json!({"shareId": "share-1", "ttlMinutes": "5"}))).await.unwrap_err()), "invalid-ttl");
        assert_eq!(code(&call(&h.ops, "setCapabilities", &arg(json!({"shareId": "share-1", "viewerPluginAccess": null}))).await.unwrap_err()), "invalid-capabilities");
        assert_eq!(code(&call(&h.ops, "audit", &arg(json!({}))).await.unwrap_err()), "share-not-found");
        assert_eq!(code(&call(&h.ops, "testPublish", &arg(json!({"sessionId": ""}))).await.unwrap_err()), "missing-session-id");
        assert_eq!(code(&call(&h.ops, "identity", &arg(json!({"relay": "not a url"}))).await.unwrap_err()), "invalid-relay");
        assert_eq!(call(&h.ops, "setRelay", &arg(json!({}))).await.unwrap_err(),
            OperationError::Thrown("TypeError: Cannot read properties of undefined (reading 'trim')".into()));
        assert_eq!(call(&h.ops, "setRelay", &arg(json!({"relayUrl": null}))).await.unwrap().into_plain(), json!({}));
        assert_eq!(call(&h.ops, "testRelay", &[]).await.unwrap().into_plain()["error"], "no Liveshare server address is saved");
        assert_eq!(call(&h.ops, "stop", &arg(json!({"shareId": "share-1"}))).await.unwrap().into_plain(), json!({"ok": true}));
        assert_eq!(call(&h.ops, "nope", &[]).await.unwrap_err(),
            OperationError::Thrown("nope() is not a liveshareShares method".into()));
        assert_eq!(METHODS[0], "create");
    })
    .await;
}
