//! Replays `tests/rust-port/record-tunnel-supervision.spec.ts` (the real supervision with the
//! unit spec's fake worker, a logging fetch stub, fake timers at 2026-01-01T00:00:00Z): every
//! scenario's call log (host callbacks, Relay authority calls, viewer reads and aborts, Relay
//! requests with their time), console lines, results, and worker starts/stops. Time is tokio's
//! paused clock; "advance" is a sleep in the test task, so due timers fire in order on the way.

use std::cell::Cell;
use std::collections::VecDeque;

use serde_json::json;

use super::*;
use crate::experimental::liveshare::fork_policy::ViewerSessionMode;

const RECORDED: &str = include_str!("test_frames/tunnel_supervision.json");
const RELAY: &str = "https://relay.example.test/liveshare";
const OTHER: &str = "https://other.example.test/liveshare";
/// 2026-01-01T00:00:00Z.
const NOW: u64 = 1_767_225_600_000;

fn recorded(name: &str) -> Value {
    let all: Value = serde_json::from_str(RECORDED).unwrap();
    all[name].clone()
}

type Log = Rc<RefCell<Vec<Value>>>;

fn push(log: &Log, entry: Value) {
    log.borrow_mut().push(entry);
}

// ---- fakes -------------------------------------------------------------------------------

struct FakeWorker {
    sent: RefCell<Vec<Value>>,
    stopped: Cell<bool>,
    listener: Rc<dyn Fn(JsJson)>,
}

impl FakeWorker {
    fn emit(&self, event: Value) {
        (self.listener)(JsJson::from_plain(event));
    }
}

impl TunnelWorkerHandle for FakeWorker {
    fn send(&self, command: &JsJson) {
        self.sent.borrow_mut().push(command.as_held().clone());
    }
    fn stop(&self) -> HostFuture<()> {
        self.stopped.set(true);
        Box::pin(async {})
    }
}

#[derive(Default)]
struct FakeWorkers {
    instances: RefCell<Vec<Rc<FakeWorker>>>,
}

impl TunnelWorkerLauncher for FakeWorkers {
    fn launch(&self, listener: Rc<dyn Fn(JsJson)>) -> Rc<dyn TunnelWorkerHandle> {
        let worker = Rc::new(FakeWorker {
            sent: RefCell::new(Vec::new()),
            stopped: Cell::new(false),
            listener,
        });
        self.instances.borrow_mut().push(worker.clone());
        worker
    }
}

struct FakeRelay(Log);

impl RelayAuthority for FakeRelay {
    fn apply_relay_access(&self, share_id: &str, state: &JsJson) {
        push(&self.0, json!(["applyRelayAccess", share_id, state.as_held()]));
    }
    fn forget_relay_access(&self, share_id: &str) {
        push(&self.0, json!(["forgetRelayAccess", share_id]));
    }
    fn invalidate_relay_access(&self, share_id: &str) {
        push(&self.0, json!(["invalidateRelayAccess", share_id]));
    }
}

type Answer = Box<dyn FnOnce() -> HostFuture<Result<ViewerAnswer, String>>>;

struct FakeViewerRead {
    log: Log,
    answers: RefCell<VecDeque<Answer>>,
}

impl ViewerReadService for FakeViewerRead {
    fn answer(
        &self,
        share_id: &str,
        request: ViewerRequest,
        actor: &JsJson,
        signal: AbortSignal,
    ) -> HostFuture<Result<ViewerAnswer, String>> {
        push(
            &self.log,
            json!(["answer", share_id, request.to_json().as_held(), actor.as_held()]),
        );
        let log = self.log.clone();
        let id = share_id.to_owned();
        signal.on_abort(move |reason| push(&log, json!(["aborted", id, reason])));
        match self.answers.borrow_mut().pop_front() {
            Some(answer) => answer(),
            None => Box::pin(async { Ok(ok_answer(200.0, json!({"ok": true}))) }),
        }
    }
    fn close_share(&self, share_id: &str) {
        push(&self.log, json!(["closeShare", share_id]));
    }
}

fn ok_answer(status: f64, body: Value) -> ViewerAnswer {
    ViewerAnswer {
        status,
        body: JsJson::from_plain(body),
    }
}

/// An answer the test settles later.
fn deferred() -> (oneshot::Sender<Result<ViewerAnswer, String>>, Answer) {
    let (sender, receiver) = oneshot::channel();
    let answer: Answer = Box::new(move || {
        Box::pin(async move { receiver.await.unwrap_or_else(|_| Err("dropped".into())) })
    });
    (sender, answer)
}

struct FakeTitles(HashMap<String, Option<Value>>);

impl SessionTitles for FakeTitles {
    fn title(&self, session_id: &str) -> Option<Option<JsJson>> {
        let snapshot = self.0.get(session_id)?;
        Some(snapshot.as_ref().and_then(|s| s.get("title")).cloned().map(JsJson::from_plain))
    }
}

struct FakeHost {
    log: Log,
    console: Log,
    viewer: Rc<FakeViewerRead>,
    disposed: Cell<bool>,
    credential: RefCell<Option<StoredOwnerCredential>>,
    persist_fails: Cell<bool>,
    file: PathBuf,
    sessions: Cell<bool>,
    titles: RefCell<Option<Rc<FakeTitles>>>,
}

impl SupervisionHost for FakeHost {
    fn viewer_read(&self) -> Rc<dyn ViewerReadService> {
        self.viewer.clone()
    }
    fn access_changed(&self) {
        push(&self.log, json!(["accessChanged"]));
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
    fn disposed(&self) -> bool {
        self.disposed.get()
    }
    fn owner_credential_file(&self) -> PathBuf {
        self.file.clone()
    }
    fn stored_credential(&self) -> Option<StoredOwnerCredential> {
        self.credential.borrow().clone()
    }
    fn set_stored_credential(&self, credential: StoredOwnerCredential) {
        push(&self.log, json!(["setStoredCredential", credential.to_value()]));
        *self.credential.borrow_mut() = Some(credential);
    }
    fn persist_owner_state(&self) -> HostFuture<Result<(), String>> {
        push(&self.log, json!(["persist"]));
        let fails = self.persist_fails.get();
        Box::pin(async move {
            if fails {
                Err("Error: disk full".into())
            } else {
                Ok(())
            }
        })
    }
    fn session_titles(&self) -> Option<Rc<dyn SessionTitles>> {
        if !self.sessions.get() {
            return None;
        }
        let titles = self.titles.borrow().clone()?;
        Some(titles)
    }
    fn warn(&self, line: String) {
        push(&self.console, json!(["warn", line]));
    }
    fn error(&self, line: String) {
        push(&self.console, json!(["error", line]));
    }
}

enum Reply {
    Status(u16, &'static str),
    Json(Value),
    Fail(FetchError),
    Hang,
}

type Replier = Box<dyn Fn(&str) -> Reply>;

struct FakeFetch {
    log: Log,
    clock: Clock,
    reply: RefCell<Replier>,
}

impl RelayFetch for FakeFetch {
    fn fetch(&self, request: RelayRequest) -> HostFuture<Result<RelayResponse, FetchError>> {
        let headers = if request.headers.is_empty() {
            Value::Null
        } else {
            Value::Object(
                request
                    .headers
                    .iter()
                    .map(|(k, v)| ((*k).to_owned(), Value::String(v.clone())))
                    .collect(),
            )
        };
        push(
            &self.log,
            json!(["fetch", self.clock.now() - NOW, {
                "url": request.url, "method": request.method, "headers": headers,
                "body": request.body, "redirect": if request.redirect_manual { json!("manual") } else { Value::Null },
                "signal": request.deadline_ms.is_some(),
            }]),
        );
        let reply = (self.reply.borrow())(&request.url);
        Box::pin(async move {
            match reply {
                Reply::Status(status, body) => Ok(RelayResponse {
                    status,
                    content_type: None,
                    body: body.as_bytes().to_vec(),
                }),
                Reply::Json(value) => Ok(RelayResponse {
                    status: 200,
                    content_type: Some("application/json".into()),
                    body: serde_json::to_vec(&value).unwrap(),
                }),
                Reply::Fail(error) => Err(error),
                Reply::Hang => std::future::pending().await,
            }
        })
    }
}

// ---- harness ------------------------------------------------------------------------------

struct Harness {
    sup: TunnelSupervision,
    host: Rc<FakeHost>,
    workers: Rc<FakeWorkers>,
    fetch: Rc<FakeFetch>,
    shares: Rc<RefCell<IndexMap<String, OwnerShare>>>,
    pending: Rc<RefCell<IndexMap<String, PendingRelayRemoval>>>,
    _root: tempfile::TempDir,
}

#[derive(Default)]
struct Options {
    shares: Vec<OwnerShare>,
    pending: Vec<(&'static str, &'static str, &'static str)>,
    credential: Option<StoredOwnerCredential>,
}

fn harness(log: &Log, console: &Log, clock: Clock, options: Options) -> Harness {
    let root = tempfile::Builder::new()
        .prefix("liveshare-supervision-")
        .tempdir()
        .unwrap();
    let shares = Rc::new(RefCell::new(
        options
            .shares
            .into_iter()
            .map(|s| (s.share_id.clone(), s))
            .collect::<IndexMap<_, _>>(),
    ));
    let pending = Rc::new(RefCell::new(
        options
            .pending
            .into_iter()
            .map(|(key, share_id, token)| {
                (
                    key.to_owned(),
                    PendingRelayRemoval {
                        relay: RELAY.into(),
                        share_id: share_id.into(),
                        gateway_token: token.into(),
                    },
                )
            })
            .collect::<IndexMap<_, _>>(),
    ));
    let host = Rc::new(FakeHost {
        log: log.clone(),
        console: console.clone(),
        viewer: Rc::new(FakeViewerRead {
            log: log.clone(),
            answers: RefCell::new(VecDeque::new()),
        }),
        disposed: Cell::new(false),
        credential: RefCell::new(options.credential),
        persist_fails: Cell::new(false),
        file: root.path().join("owner-credential.json"),
        sessions: Cell::new(false),
        titles: RefCell::new(None),
    });
    let workers = Rc::new(FakeWorkers::default());
    let fetch = Rc::new(FakeFetch {
        log: log.clone(),
        clock,
        reply: RefCell::new(Box::new(|_| Reply::Status(200, ""))),
    });
    let sup = TunnelSupervision::new(TunnelSupervisionDeps {
        owner_shares: shares.clone(),
        pending_removals: pending.clone(),
        instance_id: "instance-1".into(),
        allowed_subject_ids: vec!["deployment".into()],
        owner_context: OwnerContext {
            owner_provider_id: Some("owner-p".into()),
            owner_tenant_id: Some("owner-t".into()),
        },
        relay: Rc::new(FakeRelay(log.clone())),
        host: host.clone(),
        relay_fetch: fetch.clone(),
        workers: workers.clone(),
        clock,
        platform: "darwin",
    });
    Harness {
        sup,
        host,
        workers,
        fetch,
        shares,
        pending,
        _root: root,
    }
}

impl Harness {
    fn worker(&self) -> Rc<FakeWorker> {
        self.workers.instances.borrow().last().cloned().expect("a started worker")
    }
    fn sent(&self) -> Value {
        let mut all = Vec::new();
        for (i, worker) in self.workers.instances.borrow().iter().enumerate() {
            for command in worker.sent.borrow().iter() {
                all.push(json!([i, command]));
            }
        }
        Value::Array(all)
    }
    fn share_rows(&self) -> Value {
        Value::Array(
            self.shares
                .borrow()
                .values()
                .map(|s| {
                    json!({"shareId": s.share_id, "online": s.online,
                        "reconnectStopped": s.reconnect_stopped, "sessionTitle": s.session_title,
                        "revision": js_json::number_value(s.revision)})
                })
                .collect(),
        )
    }
    fn reply(&self, reply: impl Fn(&str) -> Reply + 'static) {
        *self.fetch.reply.borrow_mut() = Box::new(reply);
    }
    fn workers_json(&self) -> Value {
        Value::Array(
            self.workers
                .instances
                .borrow()
                .iter()
                .map(|w| json!({"started": true, "stopped": w.stopped.get()}))
                .collect(),
        )
    }
}

fn share(id: &str) -> OwnerShare {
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
        created_at: "2026-01-01T00:00:00Z".into(),
        expires_at: None,
        allows_fork: false,
        session_mode: ViewerSessionMode::View,
        viewer_plugins: None,
        viewer_plugin_access: None,
        reconnect_stopped: None,
        online: false,
    }
}

fn spec() -> Value {
    json!({"shareId": "share-1", "sessionId": "session-1", "sessionIds": ["session-1"],
        "sessionTitle": "Session", "accessMode": "open", "relay": RELAY,
        "gatewayToken": "gateway-token", "ownerDisplayName": "Owner", "allowedSubjectIds": []})
}

fn add_spec(sup: &TunnelSupervision) {
    sup.send(JsJson::from_plain(json!({"type": "add-share", "share": spec()})));
}

async fn settle_tasks() {
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
}

/// `vi.advanceTimersByTimeAsync(ms)`.
async fn advance(ms: u64) {
    settle_tasks().await;
    tokio::time::sleep(Duration::from_millis(ms)).await;
    settle_tasks().await;
}

fn credential(relay: &str, token: &str) -> StoredOwnerCredential {
    StoredOwnerCredential {
        relay: relay.into(),
        credential: token.into(),
        ..StoredOwnerCredential::default()
    }
}

/// Run one scenario inside a `LocalSet` on a paused clock pinned at [`NOW`].
async fn scenario<F, Fut>(name: &str, run: F)
where
    F: FnOnce(Log, Log, Clock) -> Fut,
    Fut: Future<Output = (Value, Value)>,
{
    let expected = recorded(name);
    let log: Log = Rc::default();
    let console: Log = Rc::default();
    let clock = Clock::at(NOW);
    let (result, workers) = tokio::task::LocalSet::new()
        .run_until(run(log.clone(), console.clone(), clock))
        .await;
    assert_eq!(result, expected["result"], "{name}: result");
    assert_eq!(Value::Array(log.borrow().clone()), expected["log"], "{name}: log");
    assert_eq!(Value::Array(console.borrow().clone()), expected["console"], "{name}: console");
    assert_eq!(workers, expected["workers"], "{name}: workers");
}

// ---- scenarios ----------------------------------------------------------------------------

#[tokio::test(start_paused = true)]
async fn settles_registrations_refusals_closes_and_timeouts() {
    scenario("settlements", |log, console, clock| async move {
        let mut online = share("share-1");
        online.online = true;
        let h = harness(&log, &console, clock, Options { shares: vec![online], ..Options::default() });
        let mut results = Vec::new();
        let first = h.sup.wait_for_share("share-1", 1_000.0);
        add_spec(&h.sup);
        h.worker().emit(json!({"type": "share-connected", "registrationToken": "r", "shareId": "share-1"}));
        results.push(first.await.to_json());
        let refused = h.sup.wait_for_share("share-1", 1_000.0);
        h.worker().emit(json!({"type": "share-error", "registrationToken": "r", "shareId": "share-1",
            "message": "relay refused registration status=401"}));
        results.push(refused.await.to_json());
        let unexplained = h.sup.wait_for_share("share-1", 1_000.0);
        h.worker().emit(json!({"type": "share-error", "registrationToken": "r", "shareId": "share-1",
            "message": "", "reconnectStopped": true}));
        results.push(unexplained.await.to_json());
        results.push(h.share_rows());
        let closed = tokio::task::spawn_local(h.sup.wait_for_share("share-1", 1_000.0));
        h.worker().emit(json!({"type": "share-closed", "registrationToken": "r", "shareId": "share-1"}));
        results.push(h.share_rows());
        advance(999).await;
        assert!(!closed.is_finished(), "a wait runs until its deadline");
        results.push(json!("999"));
        advance(1).await;
        results.push(closed.await.unwrap().to_json());
        // A second wait for the same share replaces the first; the first one's timer removes it.
        let a = tokio::task::spawn_local(h.sup.wait_for_share("share-1", 1_000.0));
        advance(500).await;
        let b_result: Rc<RefCell<Vec<Value>>> = Rc::default();
        let b = h.sup.wait_for_share("share-1", 1_000.0);
        let (b_out, b_clock) = (b_result.clone(), clock);
        tokio::task::spawn_local(async move {
            let value = b.await;
            b_out.borrow_mut().push(json!(["b", b_clock.now() - NOW, value.to_json()]));
        });
        advance(500).await;
        let a_value = a.await.unwrap();
        results.push(json!(["a", clock.now() - NOW, a_value.to_json()]));
        h.worker().emit(json!({"type": "share-connected", "registrationToken": "r", "shareId": "share-1"}));
        settle_tasks().await;
        advance(500).await;
        results.extend(b_result.borrow().iter().cloned());
        h.sup.send(JsJson::from_plain(json!({"type": "remove-share", "shareId": "share-1"})));
        h.worker().emit(json!({"type": "share-error", "registrationToken": "r", "shareId": "absent", "message": "boom"}));
        results.push(h.sent());
        results.push(h.share_rows());
        (Value::Array(results), h.workers_json())
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn clears_the_terminal_reconnect_marker() {
    scenario("reconnect marker", |log, console, clock| async move {
        let h = harness(&log, &console, clock, Options { shares: vec![share("share-1")], ..Options::default() });
        let stopped = json!({"type": "share-error", "registrationToken": "r", "shareId": "share-1",
            "reconnectStopped": true, "message": "deadline reached"});
        let mut results = Vec::new();
        add_spec(&h.sup);
        h.worker().emit(stopped.clone());
        results.push(h.share_rows());
        add_spec(&h.sup);
        results.push(h.share_rows());
        h.worker().emit(stopped.clone());
        h.worker().emit(json!({"type": "share-error", "registrationToken": "r", "shareId": "share-1",
            "reconnectStopped": false, "message": "x"}));
        results.push(h.share_rows());
        h.worker().emit(stopped);
        h.worker().emit(json!({"type": "share-connected", "registrationToken": "r", "shareId": "share-1"}));
        results.push(h.share_rows());
        (Value::Array(results), h.workers_json())
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn forwards_viewer_requests_refuses_bad_ones_and_drops_cancelled_answers() {
    scenario("viewer requests", |log, console, clock| async move {
        let h = harness(&log, &console, clock, Options { shares: vec![share("share-1")], ..Options::default() });
        let actor = json!({"providerId": "p", "tenantId": "t", "subjectId": "alice"});
        let request = |token: &str, id: u64, body: Value| {
            json!({"type": "share-rpc-request", "registrationToken": "r", "token": token, "id": id,
                "shareId": "share-1", "body": body, "actor": actor})
        };
        let list = json!({"op": "call", "path": "/api/session/list", "body": {}});
        let cancel = |token: &str, id: u64| {
            json!({"type": "share-rpc-cancel", "registrationToken": "r", "token": token, "id": id, "shareId": "share-1"})
        };
        add_spec(&h.sup);
        h.worker().emit(json!({"type": "share-access-state", "registrationToken": "r", "shareId": "share-1",
            "version": 1, "accessMode": "open", "allowedSubjectIds": [], "sessionMode": "view"}));
        for body in [
            json!({"op": "nope"}), Value::Null, json!("text"), json!({"op": "call", "path": "relative", "body": {}}),
            json!({"op": "call", "path": "/x"}), json!({"op": "stream-open", "id": 1, "endpoint": "e"}),
            json!({"op": "stream-open", "id": 0, "endpoint": "e", "payload": {}}),
            json!({"op": "stream-open", "id": 1.5, "endpoint": "e", "payload": {}}),
            json!({"op": "stream-open", "id": 1, "endpoint": "", "payload": {}}),
            json!({"op": "stream-next", "id": -1}), json!({"op": "stream-cancel", "id": "1"}),
            json!({"op": "asset", "path": 3}),
        ] {
            h.worker().emit(request("bad", 2, body));
        }
        for (i, body) in [
            json!({"op": "call", "path": "/api/session/list", "body": null}),
            json!({"op": "stream-open", "id": 9007199254740991u64, "endpoint": "events", "payload": {"a": 1}, "extra": true}),
            json!({"op": "stream-next", "id": 3}), json!({"op": "stream-cancel", "id": 4}),
            json!({"op": "asset", "path": ""}),
        ]
        .into_iter()
        .enumerate()
        {
            h.worker().emit(request(&format!("ok-{i}"), 10 + i as u64, body));
        }
        settle_tasks().await;
        let answers = &h.host.viewer.answers;
        answers.borrow_mut().push_back(Box::new(|| Box::pin(async { Err("boom".into()) })));
        answers.borrow_mut().push_back(Box::new(|| Box::pin(async { Err("plain failure".into()) })));
        h.worker().emit(request("e1", 20, list.clone()));
        h.worker().emit(request("e2", 21, list.clone()));
        settle_tasks().await;
        let (resolve_late, late) = deferred();
        let (reject_late, late_fail) = deferred();
        answers.borrow_mut().extend([late, late_fail]);
        h.worker().emit(request("late", 30, list.clone()));
        h.worker().emit(request("late-fail", 31, list.clone()));
        h.worker().emit(cancel("late", 30));
        h.worker().emit(cancel("late-fail", 31));
        h.worker().emit(cancel("unknown", 1));
        resolve_late.send(Ok(ok_answer(200.0, json!({"late": true})))).unwrap();
        reject_late.send(Err("late failure".into())).unwrap();
        settle_tasks().await;
        let (resolve_old, old) = deferred();
        let (resolve_new, new) = deferred();
        answers.borrow_mut().extend([old, new]);
        h.worker().emit(request("same", 40, list.clone()));
        h.worker().emit(request("same", 41, list.clone()));
        resolve_old.send(Ok(ok_answer(201.0, json!({"id": 40})))).unwrap();
        settle_tasks().await;
        h.worker().emit(cancel("same", 41));
        resolve_new.send(Ok(ok_answer(200.0, json!({"id": 41})))).unwrap();
        settle_tasks().await;
        (json!([h.sent()]), h.workers_json())
    })
    .await;
}

/// The recorder passed spec-shaped objects without `allowsFork`/`sessionMode` to `shareSpec`;
/// a [`ShareRegistrationSource`] always carries both, so they are compared only where recorded.
fn without_unrecorded(actual: JsJson, expected: &Value) -> Value {
    let mut actual = actual.into_plain();
    for key in ["allowsFork", "sessionMode"] {
        if expected.get(key).is_none() {
            actual.as_object_mut().unwrap().shift_remove(key);
        }
    }
    actual
}

fn source(relay: &str) -> ShareRegistrationSource {
    let mut s: ShareRegistrationSource = (&share("share-1")).into();
    s.relay = relay.into();
    s
}

#[tokio::test(start_paused = true)]
async fn builds_registration_payloads() {
    let expected = recorded("registration payloads");
    let results = expected["result"].as_array().unwrap().clone();
    tokio::task::LocalSet::new()
        .run_until(async {
            let (log, console): (Log, Log) = (Rc::default(), Rc::default());
            let clock = Clock::at(NOW);
            let named = harness(&log, &console, clock, Options::default());
            let c = StoredOwnerCredential {
                display_name: Some("Credential Owner".into()),
                subject_id: Some("ou_1".into()),
                ..credential(RELAY, "relay-token")
            };
            let mut first = source(RELAY);
            first.allowed_subject_ids = vec!["alice".into(), "deployment".into(), "alice".into()];
            first.expires_at = Some("2030-01-01T00:00:00Z".into());
            first.allows_fork = true;
            first.session_mode = ViewerSessionMode::Write;
            first.session_ids = vec!["session-1".into(), "session-2".into()];
            let mut actual = vec![named.sup.share_spec(&first, Some(&c)).unwrap().into_plain()];
            actual.push(named.sup.share_spec(&source(&format!("{RELAY}/")), Some(&c)).unwrap().into_plain());
            actual.push(named.sup.share_spec(&source(OTHER), Some(&c)).unwrap().into_plain());
            let subject = StoredOwnerCredential {
                subject_id: Some(" p:t:ou_123 ".into()),
                display_name: Some(String::new()),
                ..credential(RELAY, "token")
            };
            actual.push(named.sup.share_spec(&source(RELAY), Some(&subject)).unwrap().into_plain());
            for relay in ["https://relay.example.test:8443/liveshare", "https://relay.example.test:443/liveshare"] {
                actual.push(named.sup.share_spec(&source(relay), None).unwrap().into_plain());
            }
            let old = StoredOwnerCredential {
                expires_at: Some("2000-01-01T00:00:00Z".into()),
                ..credential(RELAY, "old")
            };
            actual.push(named.sup.share_spec(&source(RELAY), Some(&old)).unwrap().into_plain());
            let mut empty = source(RELAY);
            empty.session_ids.clear();
            actual.push(json!(["throws", named.sup.share_spec(&empty, None).unwrap_err()]));
            actual.push(json!(["throws", named.sup.share_spec(&source("not a url"), None).unwrap_err()]));
            let freebsd = TunnelSupervision::new(TunnelSupervisionDeps {
                platform: "freebsd",
                ..clone_deps(&named)
            });
            actual.push(freebsd.share_spec(&source(RELAY), None).unwrap().into_plain());
            assert_eq!(actual.len(), results.len());
            for (i, (a, e)) in actual.into_iter().zip(&results).enumerate() {
                let a = if a.is_object() { without_unrecorded(JsJson::from_plain(a), e) } else { a };
                assert_eq!(&a, e, "payload {i}");
            }
            assert!(log.borrow().is_empty());
        })
        .await;
}

fn clone_deps(h: &Harness) -> TunnelSupervisionDeps {
    let d = h.sup.deps();
    TunnelSupervisionDeps {
        owner_shares: d.owner_shares.clone(),
        pending_removals: d.pending_removals.clone(),
        instance_id: d.instance_id.clone(),
        allowed_subject_ids: d.allowed_subject_ids.clone(),
        owner_context: d.owner_context.clone(),
        relay: d.relay.clone(),
        host: d.host.clone(),
        relay_fetch: d.relay_fetch.clone(),
        workers: d.workers.clone(),
        clock: d.clock,
        platform: d.platform,
    }
}

#[tokio::test(start_paused = true)]
async fn reregisters_only_offline_shares_of_the_relay() {
    scenario("reregister offline shares", |log, console, clock| async move {
        let mut offline = share("offline");
        offline.reconnect_stopped = Some(true);
        let mut online = share("online");
        online.online = true;
        let mut other = share("other");
        other.relay = OTHER.into();
        let mut second = share("second");
        second.expires_at = Some("2030-01-01T00:00:00Z".into());
        let h = harness(&log, &console, clock, Options {
            shares: vec![offline, online, other, second],
            ..Options::default()
        });
        let c = StoredOwnerCredential { display_name: Some("Owner".into()), ..credential(RELAY, "token") };
        h.sup.reregister_offline_shares(RELAY, &c).unwrap();
        let mut results = vec![h.sent(), h.share_rows()];
        h.host.disposed.set(true);
        h.sup.reregister_offline_shares(RELAY, &credential(RELAY, "token")).unwrap();
        results.push(json!(h.sent().as_array().unwrap().len()));
        (Value::Array(results), h.workers_json())
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn answers_credentials_and_identity_per_normalized_relay() {
    scenario("credentials and identity", |log, console, clock| async move {
        let held = StoredOwnerCredential {
            expires_at: Some("2000-01-01T00:00:00Z".into()),
            ..credential(RELAY, "token")
        };
        let h = harness(&log, &console, clock, Options { credential: Some(held.clone()), ..Options::default() });
        let s = &h.sup;
        let fresh = StoredOwnerCredential { expires_at: Some("2030-01-01T00:00:00Z".into()), ..credential(RELAY, "fresh") };
        let opt = |v: Option<String>| v.map_or(Value::Null, Value::String);
        let mut results = vec![
            opt(s.credential_for_relay(RELAY, Some(&held)).unwrap()),
            opt(s.credential_for_relay(&format!("{RELAY}/?x=1"), Some(&fresh)).unwrap()),
            opt(s.credential_for_relay(RELAY, Some(&credential(RELAY, "forever"))).unwrap()),
            opt(s.credential_for_relay(OTHER, Some(&credential(RELAY, "fresh"))).unwrap()),
            opt(s.claimable_credential_for_relay(&format!("{RELAY}/")).unwrap()),
            opt(s.claimable_credential_for_relay(OTHER).unwrap()),
            json!(["throws", s.credential_for_relay("ftp://x", None).unwrap_err()]),
        ];
        let c = StoredOwnerCredential {
            display_name: Some("Owner".into()),
            subject_id: Some("s".into()),
            avatar_url: Some("https://a/x.png".into()),
            expires_at: Some("2030-01-01T00:00:00Z".into()),
            ..credential(RELAY, "token")
        };
        let status = |relay: &str, renewed, claim: Option<Value>, c: Option<&StoredOwnerCredential>| {
            s.owner_identity_status(relay, renewed, claim.map(JsJson::from_plain).as_ref(), c)
                .unwrap()
                .into_plain()
        };
        results.push(status(RELAY, None, None, Some(&c)));
        s.update_facts(&format!("{RELAY}/"), |f| f.supports_credentials = Some(false)).unwrap();
        results.push(status(RELAY, None, None, Some(&c)));
        s.update_facts(RELAY, |f| {
            f.supports_credentials = Some(true);
            f.claim = Some(JsJson::from_plain(json!({"claimed": 2, "skipped": 1})));
        })
        .unwrap();
        results.push(status(RELAY, Some(false), None, Some(&c)));
        results.push(status(RELAY, Some(true), Some(json!({"claimed": 1, "skipped": 0})), Some(&c)));
        results.push(status(OTHER, None, None, Some(&c)));
        let expired = StoredOwnerCredential { expires_at: Some("2000-01-01T00:00:00Z".into()), ..c.clone() };
        results.push(status(RELAY, None, None, Some(&expired)));
        results.push(status(RELAY, None, None, None));
        (Value::Array(results), h.workers_json())
    })
    .await;
}

fn with_deadline(mut s: OwnerShare, at: &str) -> OwnerShare {
    s.expires_at = Some(at.into());
    s
}

#[tokio::test(start_paused = true)]
async fn cancels_work_when_a_deadline_passes_and_rearms_far_ones() {
    scenario("expiry", |log, console, clock| async move {
        let mut first = with_deadline(share("share-1"), "2026-01-01T00:01:00Z");
        first.session_ids = vec!["session-1".into(), "session-2".into()];
        let h = harness(&log, &console, clock, Options { shares: vec![first], ..Options::default() });
        let snapshot = |log: &Log| Value::Array(log.borrow().clone());
        let mut results = Vec::new();
        let armed = h.shares.borrow()["share-1"].clone();
        h.sup.schedule_share_expiry(&armed);
        advance(59_999).await;
        results.push(json!(["at 59999", log.borrow().len()]));
        advance(1).await;
        results.push(json!(["at 60000", snapshot(&log)]));
        log.borrow_mut().clear();
        let extended = with_deadline(share("share-2"), "2026-01-01T00:02:00Z");
        h.shares.borrow_mut().insert("share-2".into(), extended.clone());
        h.sup.schedule_share_expiry(&extended);
        let mut later = with_deadline(share("share-2"), "2026-01-01T00:03:00Z");
        later.session_ids = vec!["session-9".into()];
        h.shares.borrow_mut().insert("share-2".into(), later);
        advance(60_000).await;
        results.push(json!(["extended at 120000", log.borrow().len()]));
        advance(60_000).await;
        results.push(json!(["extended at 180000", snapshot(&log)]));
        log.borrow_mut().clear();
        let mut gone = with_deadline(share("gone"), "2026-01-01T00:04:00Z");
        gone.session_ids = vec!["session-g".into()];
        h.shares.borrow_mut().insert("gone".into(), gone.clone());
        h.sup.schedule_share_expiry(&gone);
        h.shares.borrow_mut().shift_remove("gone");
        advance(60_000).await;
        results.push(json!(["removed", snapshot(&log)]));
        log.borrow_mut().clear();
        let past = with_deadline(share("past"), "2025-01-01T00:00:00Z");
        h.shares.borrow_mut().insert("past".into(), past.clone());
        h.sup.schedule_share_expiry(&past);
        for (id, at) in [("none", None), ("bad", Some("not a date")), ("cleared", Some("2026-01-01T00:05:00Z"))] {
            let mut entry = share(id);
            entry.session_ids = vec![id.into()];
            entry.expires_at = at.map(Into::into);
            h.shares.borrow_mut().insert(id.into(), entry.clone());
            h.sup.schedule_share_expiry(&entry);
        }
        h.sup.clear_share_expiry("cleared");
        h.sup.clear_share_expiry("absent");
        // Known difference from the recording: vitest's fake timers run a 0 ms timeout at +0;
        // Node (and the port) wait the 1 ms minimum.
        advance(0).await;
        assert!(log.borrow().is_empty(), "a past deadline waits Node's 1 ms minimum");
        results.push(json!(["past at +0", recorded("expiry")["result"][5][1].clone()]));
        advance(1).await;
        results.push(json!(["past at +1", snapshot(&log)]));
        advance(3_600_000).await;
        results.push(json!(["others", snapshot(&log)]));
        log.borrow_mut().clear();
        let far = with_deadline(share("far"), "2030-01-01T00:00:00Z");
        h.shares.borrow_mut().insert("far".into(), far.clone());
        h.sup.schedule_share_expiry(&far);
        let far_at = crate::experimental::liveshare_protocol::js_date::date_parse("2030-01-01T00:00:00Z").unwrap() as u64;
        advance(far_at - clock.now() - 1).await;
        let timers = h.sup.inner.state.borrow().expiry.len();
        results.push(json!(["far -1", log.borrow().len(), timers]));
        advance(1).await;
        results.push(json!(["far", snapshot(&log)]));
        (Value::Array(results), h.workers_json())
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn deletes_relay_rows_and_backs_the_retry_off() {
    scenario("relay rows", |log, console, clock| async move {
        let h = harness(&log, &console, clock, Options {
            pending: vec![("old", "old", "t1"), ("odd", "a b&c=d", "t2")],
            ..Options::default()
        });
        let mut results = Vec::new();
        let replies: Vec<fn() -> Reply> = vec![
            || Reply::Status(200, ""), || Reply::Status(204, ""), || Reply::Status(404, ""),
            || Reply::Status(500, ""), || Reply::Fail(FetchError::message("offline")), || Reply::Hang,
        ];
        for reply in replies {
            h.reply(move |_| reply());
            let row = tokio::task::spawn_local(h.sup.delete_relay_row(RELAY, "share 1/ü", "token"));
            advance(5_000).await;
            results.push(json!(row.await.unwrap()));
        }
        h.reply(|_| Reply::Status(200, ""));
        results.push(json!(h.sup.delete_relay_row("not a url", "x", "token").await));
        results.push(json!(h.sup.delete_relay_row(&format!("{RELAY}?q=1"), "x", "token").await));
        results.push(json!(["rows", log.borrow().clone()]));
        log.borrow_mut().clear();
        let failures = Rc::new(Cell::new(7));
        let left = failures.clone();
        h.reply(move |url| {
            if url.contains("shareId=odd") {
                return Reply::Status(500, "");
            }
            let n = left.get();
            left.set(n - 1);
            if n > 0 { Reply::Status(500, "") } else { Reply::Status(200, "") }
        });
        h.pending.borrow_mut().shift_remove("odd");
        h.pending.borrow_mut().insert("odd".into(), PendingRelayRemoval {
            relay: RELAY.into(), share_id: "odd".into(), gateway_token: "t2".into(),
        });
        h.sup.flush_pending_removals().await;
        advance(6 * 3_600_000).await;
        let keys = |h: &Harness| json!(h.pending.borrow().keys().cloned().collect::<Vec<_>>());
        results.push(json!(["backoff", log.borrow().clone(), keys(&h)]));
        log.borrow_mut().clear();
        h.host.persist_fails.set(true);
        h.pending.borrow_mut().insert("third".into(), PendingRelayRemoval {
            relay: RELAY.into(), share_id: "third".into(), gateway_token: "t3".into(),
        });
        h.reply(|url| if url.contains("shareId=odd") { Reply::Status(500, "") } else { Reply::Status(200, "") });
        h.sup.flush_pending_removals().await;
        advance(30_000).await;
        results.push(json!(["reset", log.borrow().clone(), keys(&h)]));
        log.borrow_mut().clear();
        let armed = |h: &Harness| u32::from(h.sup.inner.state.borrow().removal_timer.is_some());
        h.sup.arm_pending_removal_retry();
        h.sup.arm_pending_removal_retry();
        results.push(json!(["armed twice", armed(&h)]));
        h.host.disposed.set(true);
        h.sup.arm_pending_removal_retry();
        results.push(json!(["disposed", armed(&h)]));
        h.host.disposed.set(false);
        h.pending.borrow_mut().clear();
        h.sup.arm_pending_removal_retry();
        results.push(json!(["empty", armed(&h)]));
        h.sup.flush_pending_removals().await;
        results.push(json!(["flush empty", log.borrow().clone()]));
        (Value::Array(results), h.workers_json())
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn a_connected_share_flushes_the_rows_owed() {
    scenario("connected flushes", |log, console, clock| async move {
        let h = harness(&log, &console, clock, Options {
            shares: vec![share("share-1")],
            pending: vec![("old", "old", "t")],
            ..Options::default()
        });
        add_spec(&h.sup);
        h.worker().emit(json!({"type": "share-connected", "registrationToken": "r", "shareId": "share-1"}));
        settle_tasks().await;
        let keys: Vec<String> = h.pending.borrow().keys().cloned().collect();
        (json!([h.share_rows(), keys]), h.workers_json())
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn reconciles_renamed_sessions_and_keeps_titles_without_the_services() {
    scenario("titles", |log, console, clock| async move {
        let mut results = Vec::new();
        let missing = harness(&log, &console, clock, Options { shares: vec![share("share-1")], ..Options::default() });
        missing.sup.reconcile_share_titles().await.unwrap();
        missing.host.sessions.set(true);
        missing.sup.reconcile_share_titles().await.unwrap();
        results.push(missing.share_rows());
        let mut shares = vec![share("share-1")];
        for (id, session) in [("share-2", "session-2"), ("share-3", "session-3"), ("share-4", "session-4"), ("share-5", "absent")] {
            let mut s = share(id);
            s.session_ids = vec![session.into()];
            shares.push(s);
        }
        let h = harness(&log, &console, clock, Options { shares, ..Options::default() });
        let titles = |two: &str, three: Value| {
            let mut map = HashMap::new();
            map.insert("session-1".to_owned(), Some(json!({"title": "Renamed"})));
            map.insert("session-2".to_owned(), Some(json!({"title": two})));
            map.insert("session-3".to_owned(), Some(json!({"title": three})));
            map.insert("session-4".to_owned(), None);
            Rc::new(FakeTitles(map))
        };
        h.host.sessions.set(true);
        *h.host.titles.borrow_mut() = Some(titles("Session", json!(42)));
        h.sup.reconcile_share_titles().await.unwrap();
        results.push(h.share_rows());
        results.push(h.sent());
        h.host.persist_fails.set(true);
        *h.host.titles.borrow_mut() = Some(titles("Second", json!("Third")));
        results.push(json!(["throws", h.sup.reconcile_share_titles().await.unwrap_err()]));
        results.push(h.share_rows());
        results.push(json!(h.sent().as_array().unwrap().len()));
        (Value::Array(results), h.workers_json())
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn probes_credential_support_and_adopts_a_reported_horizon() {
    scenario("credential probe", |log, console, clock| async move {
        let held = StoredOwnerCredential {
            expires_at: Some("2030-01-01T00:00:00.000Z".into()),
            ..credential(RELAY, "token")
        };
        let h = harness(&log, &console, clock, Options { credential: Some(held), ..Options::default() });
        let mut results = Vec::new();
        let replies: Vec<fn() -> Reply> = vec![
            || Reply::Json(json!({"supported": true, "ownerCredentialExpiresAt": "2030-03-17T17:46:40Z"})),
            || Reply::Json(json!({"supported": true})),
            || Reply::Json(json!({"supported": "yes", "ownerCredentialExpiresAt": "2030-03-17T17:46:40.000Z"})),
            || Reply::Json(json!({"supported": true, "ownerCredentialExpiresAt": "not a date"})),
            || Reply::Json(Value::Null),
            || Reply::Json(json!(7)),
            || Reply::Status(200, "not json"),
            || Reply::Status(503, ""),
            || Reply::Fail(FetchError::message("offline")),
            || Reply::Hang,
        ];
        let facts = |h: &Harness| json!(h.sup.facts_for(RELAY).unwrap().supports_credentials);
        let stored = |h: &Harness| h.host.stored_credential().map_or(Value::Null, |c| c.to_value());
        for reply in replies {
            h.reply(move |_| reply());
            h.sup.update_facts(RELAY, |f| f.supports_credentials = None).unwrap();
            let probe = tokio::task::spawn_local(h.sup.probe_relay_credential_support(&format!("{RELAY}/")));
            advance(5_000).await;
            probe.await.unwrap().unwrap();
            results.push(json!([facts(&h), stored(&h)]));
        }
        let bare = harness(&log, &console, clock, Options {
            credential: Some(credential(OTHER, "other-token")),
            ..Options::default()
        });
        bare.reply(|_| Reply::Json(json!({"supported": true, "ownerCredentialExpiresAt": "2031-01-01T00:00:00Z"})));
        bare.sup.probe_relay_credential_support(RELAY).await.unwrap();
        results.push(json!([facts(&bare), stored(&bare)]));
        let _ = std::fs::remove_file(&h.host.file);
        std::fs::create_dir(&h.host.file).unwrap();
        h.reply(|_| Reply::Json(json!({"supported": true, "ownerCredentialExpiresAt": "2031-01-01T00:00:00Z"})));
        h.sup.probe_relay_credential_support(RELAY).await.unwrap();
        results.push(stored(&h));
        let d = harness(&log, &console, clock, Options::default());
        let host = d.host.clone();
        d.reply(move |_| {
            host.disposed.set(true);
            Reply::Json(json!({"supported": true}))
        });
        d.sup.probe_relay_credential_support(RELAY).await.unwrap();
        results.push(facts(&d));
        results.push(json!(["throws", d.sup.probe_relay_credential_support("ftp://x").await.unwrap_err()]));
        (Value::Array(results), h.workers_json())
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn claims_only_shares_of_the_named_relay() {
    scenario("claims", |log, console, clock| async move {
        let mut shares: Vec<OwnerShare> = ["a", "b&c", "c", "d", "e", "f", "g"].iter().map(|id| share(id)).collect();
        shares[2].relay = OTHER.into();
        shares[3].relay = format!("{RELAY}/");
        let held = StoredOwnerCredential {
            expires_at: Some("2030-01-01T00:00:00.000Z".into()),
            ..credential(RELAY, "token")
        };
        let h = harness(&log, &console, clock, Options { shares, credential: Some(held), ..Options::default() });
        h.reply(|url| {
            if url.contains("shareId=a") {
                Reply::Json(json!({"claimed": true, "ownerCredentialExpiresAt": "2032-01-01T00:00:00Z"}))
            } else if url.contains("shareId=b") {
                Reply::Json(json!({"claimed": false}))
            } else if url.contains("shareId=d") {
                Reply::Json(json!({"claimed": "yes"}))
            } else if url.contains("shareId=e") {
                Reply::Json(Value::Null)
            } else if url.contains("shareId=f") {
                Reply::Status(200, "nope")
            } else {
                Reply::Status(500, "")
            }
        });
        let stored = |h: &Harness| h.host.stored_credential().unwrap().to_value();
        let claim = |c: Option<&str>| h.sup.claim_owned_shares(RELAY, c.map(Into::into));
        let mut results = vec![claim(Some("token")).await.unwrap().to_json().into_plain(), stored(&h)];
        results.push(claim(None).await.unwrap().to_json().into_plain());
        results.push(claim(Some("other-token")).await.unwrap().to_json().into_plain());
        results.push(stored(&h));
        let host = h.host.clone();
        h.reply(move |_| {
            host.disposed.set(true);
            Reply::Json(json!({"claimed": true}))
        });
        results.push(claim(Some("token")).await.unwrap().to_json().into_plain());
        results.push(claim(Some("token")).await.unwrap().to_json().into_plain());
        (Value::Array(results), h.workers_json())
    })
    .await;
}

fn enotfound(message: &str) -> FetchError {
    FetchError::Error {
        message: "fetch failed".into(),
        code: None,
        cause: Some(Box::new(FetchError::Error {
            message: message.into(),
            code: Some("ENOTFOUND".into()),
            cause: None,
        })),
    }
}

#[tokio::test(start_paused = true)]
async fn checks_connectivity_and_describes_transport_failures() {
    scenario("connectivity", |log, console, clock| async move {
        let h = harness(&log, &console, clock, Options::default());
        let replies: Vec<fn() -> Reply> = vec![
            || Reply::Status(401, ""), || Reply::Status(302, ""),
            || Reply::Fail(enotfound("getaddrinfo ENOTFOUND relay.example.test")),
            || Reply::Fail(FetchError::Thrown("plain failure".into())),
            || Reply::Fail(FetchError::message("no cause")), || Reply::Hang,
        ];
        let mut results = Vec::new();
        for reply in replies {
            h.reply(move |_| reply());
            let probe = tokio::task::spawn_local(h.sup.probe_relay_connectivity(RELAY));
            advance(5_000).await;
            results.push(probe.await.unwrap().into_plain());
        }
        (Value::Array(results), h.workers_json())
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn asks_the_registration_check_and_reports_its_verdict() {
    scenario("registration check", |log, console, clock| async move {
        let h = harness(&log, &console, clock, Options::default());
        let replies: Vec<fn() -> Reply> = vec![
            || Reply::Json(json!({"ok": true})), || Reply::Json(json!({"ok": true, "extra": 1})),
            || Reply::Json(json!({"ok": false, "code": "owner credential required", "reason": "signature-invalid"})),
            || Reply::Json(json!({"ok": false, "code": "owner credential invalid"})),
            || Reply::Json(json!({"ok": false, "code": "gateway authentication required"})),
            || Reply::Json(json!({"ok": false, "code": "share withdrawn"})),
            || Reply::Json(json!({"ok": false, "code": ""})),
            || Reply::Status(503, ""), || Reply::Status(500, ""), || Reply::Status(201, "{\"ok\":true}"),
            || Reply::Status(302, ""), || Reply::Fail(enotfound("dns")),
            || Reply::Status(200, "not json"), || Reply::Status(200, ""),
            || Reply::Json(json!({})), || Reply::Json(json!([])), || Reply::Json(json!({"ok": false})),
            || Reply::Json(json!({"ok": false, "code": 7})), || Reply::Json(json!({"verdict": "accepted"})),
            || Reply::Json(Value::Null), || Reply::Json(json!("accepted")), || Reply::Hang,
        ];
        let with = |overrides: Value| {
            let mut s = spec();
            for (k, v) in overrides.as_object().unwrap() {
                s[k] = v.clone();
            }
            JsJson::from_plain(s)
        };
        let mut results = Vec::new();
        for reply in replies {
            h.reply(move |_| reply());
            let probe = tokio::task::spawn_local(
                h.sup.probe_relay_publish(RELAY, &with(json!({"ownerCredential": "owner-token"}))),
            );
            advance(5_000).await;
            results.push(probe.await.unwrap().into_plain());
        }
        h.reply(|_| Reply::Json(json!({"ok": true})));
        for overrides in [json!({}), json!({"ownerCredential": ""}),
            json!({"gatewayToken": "ü-token", "sessionId": "session-x", "accessMode": "selected"})] {
            results.push(h.sup.probe_relay_publish(RELAY, &with(overrides)).await.into_plain());
        }
        results.push(json!(h.workers.instances.borrow().len()));
        (Value::Array(results), h.workers_json())
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn disposes_requests_timers_and_the_worker() {
    scenario("dispose", |log, console, clock| async move {
        let h = harness(&log, &console, clock, Options {
            pending: vec![("old", "old", "t")],
            shares: vec![with_deadline(share("share-1"), "2026-01-01T00:01:00Z")],
            ..Options::default()
        });
        let mut results = Vec::new();
        let (resolve_read, read) = deferred();
        h.host.viewer.answers.borrow_mut().push_back(read);
        add_spec(&h.sup);
        h.worker().emit(json!({"type": "share-rpc-request", "registrationToken": "r", "token": "t", "id": 1,
            "shareId": "share-1", "body": {"op": "asset", "path": "/a"},
            "actor": {"providerId": "p", "tenantId": "t", "subjectId": "alice"}}));
        let waiting = h.sup.wait_for_share("share-1", 10_000.0);
        let armed = h.shares.borrow()["share-1"].clone();
        h.sup.schedule_share_expiry(&armed);
        h.sup.arm_pending_removal_retry();
        let log_close = log.clone();
        let disposal = tokio::task::spawn_local(h.sup.dispose(move || push(&log_close, json!(["closeViewer"]))));
        settle_tasks().await;
        let timers = |h: &Harness| {
            let state = h.sup.inner.state.borrow();
            state.expiry.len() + state.pending.len() + usize::from(state.removal_timer.is_some())
        };
        results.push(json!(["before read settles", disposal.is_finished(), timers(&h)]));
        resolve_read.send(Ok(ok_answer(200.0, json!({})))).unwrap();
        disposal.await.unwrap();
        results.push(waiting.await.to_json());
        results.push(json!(true));
        results.push(json!(timers(&h)));
        results.push(h.sent());
        advance(3_600_000).await;
        let log_close = log.clone();
        h.sup.dispose(move || push(&log_close, json!(["closeViewer again"]))).await;
        h.sup.send(JsJson::from_plain(json!({"type": "remove-share", "shareId": "share-1"})));
        results.push(json!(h.workers.instances.borrow().len()));
        (Value::Array(results), h.workers_json())
    })
    .await;
}

#[test]
fn reads_titles_platforms_and_refusals_as_the_spec_does() {
    // tunnel-supervision-unit.spec.ts: refreshedShareTitle and ownerPlatform cases.
    assert_eq!(refreshed_share_title("Old", Some(&json!("New"))).as_deref(), Some("New"));
    assert_eq!(refreshed_share_title("Same", Some(&json!("Same"))), None);
    assert_eq!(refreshed_share_title("Old", Some(&json!(""))), None);
    assert_eq!(refreshed_share_title("Old", Some(&json!(42))), None);
    assert_eq!(owner_platform("darwin"), Some("macos"));
    assert_eq!(owner_platform("win32"), Some("windows"));
    assert_eq!(owner_platform("linux"), Some("linux"));
    for platform in ["freebsd", "aix", "sunos", "android"] {
        assert_eq!(owner_platform(platform), None, "{platform}");
    }
    #[cfg(target_os = "macos")]
    assert_eq!(node_platform(), "darwin");
    #[cfg(target_os = "windows")]
    assert_eq!(node_platform(), "win32");
}

// ---- live worker --------------------------------------------------------------------------

mod live {
    use super::*;
    use crate::experimental::liveshare::relay_socket::{accept_key, relay_client};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};

    async fn accept(listener: &TcpListener) -> (TcpStream, String) {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut buffer = Vec::new();
        let mut chunk = [0u8; 4096];
        while !buffer.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = stream.read(&mut chunk).await.unwrap();
            assert!(n > 0);
            buffer.extend_from_slice(&chunk[..n]);
        }
        (stream, String::from_utf8_lossy(&buffer).into_owned())
    }

    fn key(head: &str) -> String {
        head.split("\r\n")
            .find_map(|l| {
                let (k, v) = l.split_once(':')?;
                k.eq_ignore_ascii_case("sec-websocket-key").then(|| v.trim().to_owned())
            })
            .unwrap()
    }

    fn live(log: &Log, console: &Log, port: u16) -> Harness {
        let clock = Clock::system();
        let mut h = harness(log, console, clock, Options { shares: vec![share("share-1")], ..Options::default() });
        let warn: Rc<RefCell<dyn FnMut(String)>> = {
            let console = console.clone();
            Rc::new(RefCell::new(move |line: String| push(&console, json!(["worker-warn", line]))))
        };
        let mut deps = clone_deps(&h);
        deps.workers = Rc::new(LiveTunnelWorkers { client: relay_client().unwrap(), clock, warn });
        h.shares.borrow_mut()["share-1"].relay = format!("http://127.0.0.1:{port}");
        h.sup = TunnelSupervision::new(deps);
        h
    }

    fn add(h: &Harness) {
        let share = h.shares.borrow()["share-1"].clone();
        let spec = h.sup.share_spec(&(&share).into(), None).unwrap();
        h.sup.send(JsJson::from_held(json!({"type": "add-share", "share": spec.into_held()})));
    }

    #[tokio::test]
    async fn publishes_through_the_live_worker_and_stops_it_on_dispose() {
        tokio::task::LocalSet::new()
            .run_until(async {
                let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
                let port = listener.local_addr().unwrap().port();
                let (log, console): (Log, Log) = (Rc::default(), Rc::default());
                let h = live(&log, &console, port);
                let settled = h.sup.wait_for_share("share-1", 10_000.0);
                add(&h);
                let (mut stream, head) = accept(&listener).await;
                assert!(head.starts_with("GET /__tunnel_gateway__"), "{head}");
                let answer = format!(
                    "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
                    accept_key(&key(&head))
                );
                stream.write_all(answer.as_bytes()).await.unwrap();
                assert_eq!(settled.await, Settlement { ok: true, error: None });
                assert!(h.shares.borrow()["share-1"].online);
                assert_eq!(Value::Array(log.borrow().clone()), json!([["forgetRelayAccess", "share-1"]]));
                let closed = Rc::new(Cell::new(false));
                let flag = closed.clone();
                tokio::time::timeout(Duration::from_secs(5), h.sup.dispose(move || flag.set(true)))
                    .await
                    .expect("dispose settles once the worker exited");
                assert!(closed.get());
                assert!(h.sup.inner.state.borrow().worker.is_none());
                assert!(console.borrow().is_empty(), "{:?}", console.borrow());
            })
            .await;
    }

    #[tokio::test]
    async fn reports_a_refused_registration_through_the_live_worker() {
        tokio::task::LocalSet::new()
            .run_until(async {
                let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
                let port = listener.local_addr().unwrap().port();
                let (log, console): (Log, Log) = (Rc::default(), Rc::default());
                let h = live(&log, &console, port);
                let settled = h.sup.wait_for_share("share-1", 10_000.0);
                add(&h);
                let (mut stream, _) = accept(&listener).await;
                stream.write_all(b"HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\n\r\n").await.unwrap();
                let refusal = "relay refused registration status=403";
                assert_eq!(settled.await, Settlement { ok: false, error: Some(refusal.into()) });
                for _ in 0..500 {
                    if h.shares.borrow()["share-1"].reconnect_stopped == Some(true) {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                assert_eq!(h.shares.borrow()["share-1"].reconnect_stopped, Some(true));
                let line = format!("[liveshare] share offline share=share-1 reason={refusal}");
                let warns: Vec<Value> = console.borrow().iter().filter(|e| e[0] == "warn").cloned().collect();
                assert_eq!(warns, vec![json!(["warn", line]), json!(["warn", line])]);
                tokio::time::timeout(Duration::from_secs(5), h.sup.dispose(|| {})).await.unwrap();
            })
            .await;
    }
}
