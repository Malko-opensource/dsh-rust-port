//! `tests/owner-http-routes-unit.spec.ts`, every case, over a stub host (the spec's stub tunnel and
//! harness options).

use super::*;
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::oneshot;

const RELAY: &str = "https://relay.example.test/liveshare";
const CREDENTIAL: &str = "payload.signature";
const PAGE: &str = "https://dsh.example.test";

type Answerer = Box<dyn FnMut(&RelayPost) -> HostFuture<Result<RelayAnswer, String>> + Send>;

struct Stub {
    _dir: tempfile::TempDir,
    file: PathBuf,
    owner_state_held: bool,
    relay: Mutex<Option<String>>,
    instance: Mutex<String>,
    calls: Mutex<Vec<String>>,
    fetches: Mutex<Vec<RelayPost>>,
    answer: Mutex<Option<Answerer>>,
}

impl OwnerRouteHost for Stub {
    fn capture_owner_operation(&self) -> OwnerOperation {
        OwnerOperation {
            relay: self.relay.lock().unwrap().clone(),
            relay_revision: 0.0,
            instance_key: self.instance.lock().unwrap().clone(),
        }
    }
    fn owner_operation_current(&self, _: &OwnerOperation) -> bool {
        true
    }
    fn owner_credential_file(&self) -> PathBuf {
        self.file.clone()
    }
    fn stored_credential(&self) -> Option<StoredOwnerCredential> {
        None
    }
    fn set_stored_credential(&self, _: StoredOwnerCredential) {}
    fn owner_state_held(&self) -> bool {
        self.owner_state_held
    }
    fn disposed(&self) -> bool {
        false
    }
    fn relay_fetch(&self, request: RelayPost) -> HostFuture<Result<RelayAnswer, String>> {
        self.fetches.lock().unwrap().push(request.clone());
        let mut answer = self.answer.lock().unwrap();
        match answer.as_mut() {
            Some(answer) => answer(&request),
            None => Box::pin(async { Err("TypeError: fetch failed".to_owned()) }),
        }
    }
    fn clear_claim(&self, _: &str) {}
    fn set_claim(&self, _: &str, _: JsJson) {}
    fn probe_relay_credential_support(&self, relay: &str) -> HostFuture<Result<(), Uncaught>> {
        self.calls.lock().unwrap().push(format!("probe {relay}"));
        Box::pin(async { Ok(()) })
    }
    fn claim_owned_shares(
        &self,
        relay: &str,
        credential: Option<String>,
    ) -> HostFuture<Result<JsJson, Uncaught>> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("claim {relay} {}", credential.unwrap_or_default()));
        Box::pin(async { Ok(JsJson::from_plain(json!({"claimed": 1, "skipped": 0}))) })
    }
    fn credential_for_relay(&self, _: &str, _: &StoredOwnerCredential) -> Option<String> {
        Some(CREDENTIAL.into())
    }
    fn reregister_offline_shares(&self, relay: &str, stored: &StoredOwnerCredential) {
        self.calls
            .lock()
            .unwrap()
            .push(format!("reregister {relay} {}", stored.credential));
    }
    fn owner_identity_status(
        &self,
        relay: &str,
        _: bool,
        _: Option<&JsJson>,
        _: &StoredOwnerCredential,
    ) -> JsJson {
        JsJson::from_plain(json!({"state": "verified", "relay": relay}))
    }
}

fn harness(owner_state_held: bool, answer: Option<Answerer>) -> (OwnerHttpRoutes, Arc<Stub>) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("owner-credential.json");
    let stub = Arc::new(Stub {
        _dir: dir,
        file,
        owner_state_held,
        relay: Mutex::new(Some(RELAY.into())),
        instance: Mutex::new("instance".into()),
        calls: Mutex::new(Vec::new()),
        fetches: Mutex::new(Vec::new()),
        answer: Mutex::new(answer),
    });
    let routes = OwnerHttpRoutes::new(stub.clone(), OwnerAuthorizations::default());
    (routes, stub)
}

/// `Response.json(value, { status })`.
fn respond(value: Value, status: u16) -> HostFuture<Result<RelayAnswer, String>> {
    Box::pin(async move {
        Ok(RelayAnswer {
            status,
            body: value.to_string().into_bytes(),
        })
    })
}

/// Answer each fetch with the next of `answers`.
fn sequence(answers: Vec<Result<RelayAnswer, String>>) -> Answerer {
    let mut answers = answers.into_iter();
    Box::new(move |_| {
        let next = answers.next().expect("an answer for every fetch");
        Box::pin(async move { next })
    })
}

fn ok(value: Value) -> Result<RelayAnswer, String> {
    Ok(RelayAnswer {
        status: 200,
        body: value.to_string().into_bytes(),
    })
}

async fn call(
    routes: &OwnerHttpRoutes,
    path: &str,
    body: Value,
    origin: Option<&str>,
) -> (u16, Value) {
    let body = body.to_string();
    let response = routes
        .handle(path, origin, Some(body.as_bytes()))
        .await
        .expect("an owner route")
        .expect("no uncaught error");
    assert_eq!(response.content_type, "application/json; charset=utf-8");
    (
        response.status,
        serde_json::from_str(&response.body).unwrap(),
    )
}

async fn start(routes: &OwnerHttpRoutes) -> (String, String) {
    let (_, started) = call(
        routes,
        "/api/liveshare.ownerLoginStart",
        json!({}),
        Some(PAGE),
    )
    .await;
    (
        started["state"].as_str().unwrap().to_owned(),
        started["authorizeUrl"].as_str().unwrap().to_owned(),
    )
}

async fn status(routes: &OwnerHttpRoutes, state: &str) -> Value {
    call(
        routes,
        "/api/liveshare.ownerLoginStatus",
        json!({"state": state}),
        Some(PAGE),
    )
    .await
    .1
}

fn verified() -> Value {
    json!({"status": "verified", "identity": {"state": "verified", "relay": RELAY}})
}

#[tokio::test]
async fn probes_claims_and_reregisters_when_this_host_owns_the_owner_state() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let (routes, stub) = harness(false, None);
            let (code, _) = call(
                &routes,
                "/api/liveshare.ownerCredential",
                json!({"credential": CREDENTIAL}),
                None,
            )
            .await;
            assert_eq!(code, 200);
            assert_eq!(
                *stub.calls.lock().unwrap(),
                vec![
                    format!("probe {RELAY}"),
                    format!("claim {RELAY} {CREDENTIAL}"),
                    format!("reregister {RELAY} {CREDENTIAL}"),
                ]
            );
            let saved = std::fs::read_to_string(&stub.file).unwrap();
            assert!(saved.contains(CREDENTIAL), "{saved}");
        })
        .await
}

#[tokio::test]
async fn stores_the_credential_without_reaching_the_holders_relay_when_another_host_owns_the_state()
{
    tokio::task::LocalSet::new()
        .run_until(async {
            let (routes, stub) = harness(true, None);
            let (code, body) = call(
                &routes,
                "/api/liveshare.ownerCredential",
                json!({"credential": CREDENTIAL}),
                None,
            )
            .await;
            assert_eq!(code, 200);
            assert_eq!(body["state"], "verified");
            assert!(stub.calls.lock().unwrap().is_empty());
            assert!(stub.file.exists());
        })
        .await
}

#[tokio::test]
async fn refuses_malformed_bodies_and_unknown_paths() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let (routes, _) = harness(false, None);
            for body in [
                json!({}),
                json!({"credential": ""}),
                json!({"credential": 1}),
                json!([CREDENTIAL]),
            ] {
                let answer = call(&routes, "/api/liveshare.ownerCredential", body, None).await;
                assert_eq!(answer, (400, json!({"error": "invalid-credential"})));
            }
            for path in &OWNER_ROUTES[1..] {
                let response = routes
                    .handle(path, None, Some(b"[1]"))
                    .await
                    .unwrap()
                    .unwrap();
                assert_eq!(
                    (response.status, response.body.as_str()),
                    (400, r#"{"error":"invalid-json"}"#)
                );
                let response = routes.handle(path, None, None).await.unwrap().unwrap();
                assert_eq!(response.status, 400);
            }
            let answer = call(
                &routes,
                "/api/liveshare.ownerLoginCancel",
                json!({"state": 1}),
                None,
            )
            .await;
            assert_eq!(answer, (400, json!({"error": "invalid-cancel"})));
            assert!(routes
                .handle("/api/liveshare.other", None, None)
                .await
                .is_none());
        })
        .await
}

#[tokio::test]
async fn refuses_a_sign_in_without_an_address_and_a_credential_without_one() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let (routes, stub) = harness(false, None);
            *stub.relay.lock().unwrap() = None;
            let answer = call(
                &routes,
                "/api/liveshare.ownerLoginStart",
                json!({}),
                Some(PAGE),
            )
            .await;
            assert_eq!(
                answer,
                (
                    409,
                    json!({"error": "owner-login-unavailable", "reason": "relay-required"})
                )
            );
            let answer = call(
                &routes,
                "/api/liveshare.ownerCredential",
                json!({"credential": CREDENTIAL}),
                None,
            )
            .await;
            assert_eq!(answer, (403, json!({"error": "owner-login-mismatch"})));
        })
        .await
}

#[tokio::test]
async fn collects_the_code_from_the_relay_once_it_is_issued_and_exchanges_it() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let answers = sequence(vec![
                ok(json!({"status": "pending"})),
                ok(json!({"status": "issued", "code": "one-time-code"})),
                ok(json!({"credential": CREDENTIAL})),
            ]);
            let (routes, stub) = harness(false, Some(answers));
            let (state, authorize_url) = start(&routes).await;
            let authorize = url::Url::parse(&authorize_url).unwrap();
            let mode = authorize
                .query_pairs()
                .find(|(k, _)| k == "mode")
                .map(|(_, v)| v.into_owned());
            assert_eq!(mode.as_deref(), Some("poll"));

            assert_eq!(status(&routes, &state).await, json!({"status": "pending"}));
            assert_eq!(status(&routes, &state).await, verified());
            {
                let fetches = stub.fetches.lock().unwrap();
                for fetch in fetches.iter() {
                    assert_eq!(
                        (fetch.content_type, fetch.timeout_ms),
                        ("application/json", 10_000)
                    );
                }
                assert_eq!(
                    fetches[1].url,
                    format!("{RELAY}/__liveshare/owner-login-poll")
                );
                let poll: Value = serde_json::from_str(&fetches[1].body).unwrap();
                assert_eq!(poll, json!({"state": state, "instanceKey": "instance"}));
                assert_eq!(
                    fetches[2].url,
                    format!("{RELAY}/__liveshare/owner-credential")
                );
                let exchange: Value = serde_json::from_str(&fetches[2].body).unwrap();
                assert_eq!(exchange["code"], "one-time-code");
                assert_eq!(exchange["instanceKey"], "instance");
                assert!(exchange["code_verifier"]
                    .as_str()
                    .is_some_and(|v| !v.is_empty()));
            }
            // A settled transaction is not collected again.
            assert_eq!(status(&routes, &state).await, verified());
            assert_eq!(stub.fetches.lock().unwrap().len(), 3);
        })
        .await
}

#[tokio::test]
async fn shares_one_collection_between_asks_that_overlap_a_slow_exchange() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let (finish_tx, finish_rx) = oneshot::channel::<Result<RelayAnswer, String>>();
            let mut finish_rx = Some(finish_rx);
            let exchanges = Arc::new(AtomicUsize::new(0));
            let seen = exchanges.clone();
            let answer: Answerer = Box::new(move |request| {
                if request.url.ends_with("/owner-login-poll") {
                    return respond(json!({"status": "issued", "code": "one-time-code"}), 200);
                }
                seen.fetch_add(1, Ordering::SeqCst);
                let rx = finish_rx.take().expect("one exchange");
                Box::pin(async move { rx.await.unwrap() })
            });
            let (routes, stub) = harness(false, Some(answer));
            let (state, _) = start(&routes).await;
            let first = tokio::task::spawn_local({
                let (routes, state) = (routes.clone(), state.clone());
                async move { status(&routes, &state).await }
            });
            let second = tokio::task::spawn_local({
                let (routes, state) = (routes.clone(), state.clone());
                async move { status(&routes, &state).await }
            });
            while exchanges.load(Ordering::SeqCst) == 0 {
                tokio::task::yield_now().await;
            }
            finish_tx
                .send(ok(json!({"credential": CREDENTIAL})))
                .unwrap();
            assert_eq!(first.await.unwrap(), verified());
            assert_eq!(second.await.unwrap(), verified());
            let polls = stub
                .fetches
                .lock()
                .unwrap()
                .iter()
                .filter(|f| f.url.ends_with("/owner-login-poll"))
                .count();
            assert_eq!(polls, 1);
        })
        .await
}

#[tokio::test]
async fn keeps_a_transaction_waiting_while_the_relay_cannot_answer_and_settles_a_final_answer() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let answers = sequence(vec![
                Err("Error: offline".into()),
                Ok(RelayAnswer {
                    status: 503,
                    body: b"busy".to_vec(),
                }),
                Ok(RelayAnswer {
                    status: 200,
                    body: b"not json".to_vec(),
                }),
            ]);
            let (routes, _) = harness(false, Some(answers));
            let (state, _) = start(&routes).await;
            for _ in 0..3 {
                assert_eq!(status(&routes, &state).await, json!({"status": "pending"}));
            }
            // Each final Relay answer ends the transaction with the reason the page states.
            for (value, code) in [
                (json!(null), 200),
                (json!({"status": "unrecognised"}), 200),
                (json!({"status": "issued", "code": ""}), 200),
                (json!({"error": "owner-login-denied"}), 403),
            ] {
                let answer: Answerer = Box::new(move |_| respond(value.clone(), code));
                let (routes, _) = harness(false, Some(answer));
                let (state, _) = start(&routes).await;
                assert_eq!(
                    status(&routes, &state).await,
                    json!({"status": "failed", "error": "owner-login-failed"})
                );
            }
        })
        .await
}

#[tokio::test]
async fn keeps_a_copied_link_usable_when_the_first_poll_precedes_browser_registration() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let answers = sequence(vec![
                ok(json!({"status": "expired"})),
                ok(json!({"status": "issued", "code": "c"})),
                ok(json!({"credential": CREDENTIAL})),
            ]);
            let (routes, _) = harness(false, Some(answers));
            let (state, _) = start(&routes).await;
            assert_eq!(status(&routes, &state).await, json!({"status": "pending"}));
            assert_eq!(status(&routes, &state).await, verified());
        })
        .await
}

#[tokio::test]
async fn settles_an_issued_code_this_host_can_no_longer_redeem_as_final() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let answer: Answerer =
                Box::new(|_| respond(json!({"status": "issued", "code": "one-time-code"}), 200));
            let (routes, stub) = harness(false, Some(answer));
            let (state, _) = start(&routes).await;
            *stub.instance.lock().unwrap() = "replaced".into();
            let mismatch = json!({"status": "failed", "error": "owner-login-mismatch"});
            assert_eq!(status(&routes, &state).await, mismatch);
            assert_eq!(status(&routes, &state).await, mismatch);
            assert_eq!(stub.fetches.lock().unwrap().len(), 1);
        })
        .await
}

#[tokio::test]
async fn settles_an_issued_code_as_a_mismatch_once_the_owner_cleared_the_address() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let answer: Answerer =
                Box::new(|_| respond(json!({"status": "issued", "code": "c"}), 200));
            let (routes, stub) = harness(false, Some(answer));
            let (state, _) = start(&routes).await;
            *stub.relay.lock().unwrap() = None;
            assert_eq!(
                status(&routes, &state).await,
                json!({"status": "failed", "error": "owner-login-mismatch"})
            );
        })
        .await
}

#[tokio::test]
async fn reads_a_transaction_cancelled_while_its_code_was_being_collected_as_expired() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let (poll_tx, poll_rx) = oneshot::channel::<Result<RelayAnswer, String>>();
            let mut poll_rx = Some(poll_rx);
            let asked_poll = Arc::new(AtomicUsize::new(0));
            let seen = asked_poll.clone();
            let answer: Answerer = Box::new(move |_| {
                seen.fetch_add(1, Ordering::SeqCst);
                let rx = poll_rx.take().expect("one poll");
                Box::pin(async move { rx.await.unwrap() })
            });
            let (routes, _) = harness(false, Some(answer));
            let (state, _) = start(&routes).await;
            let asked = tokio::task::spawn_local({
                let (routes, state) = (routes.clone(), state.clone());
                async move { status(&routes, &state).await }
            });
            while asked_poll.load(Ordering::SeqCst) == 0 {
                tokio::task::yield_now().await;
            }
            let cancelled = call(
                &routes,
                "/api/liveshare.ownerLoginCancel",
                json!({"state": state}),
                Some(PAGE),
            )
            .await;
            assert_eq!(cancelled, (200, json!({"cancelled": true})));
            poll_tx
                .send(ok(json!({"status": "issued", "code": "c"})))
                .unwrap();
            assert_eq!(
                asked.await.unwrap(),
                json!({"status": "failed", "error": "owner-login-expired"})
            );
        })
        .await
}

#[tokio::test]
async fn refuses_a_status_ask_that_names_no_transaction() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let (routes, _) = harness(false, None);
            let missing = call(
                &routes,
                "/api/liveshare.ownerLoginStatus",
                json!({}),
                Some(PAGE),
            )
            .await;
            assert_eq!(missing, (400, json!({"error": "invalid-status"})));
            // An unknown state, or one asked from another origin, reads as expired.
            let (state, _) = start(&routes).await;
            let expired = json!({"status": "failed", "error": "owner-login-expired"});
            assert_eq!(status(&routes, "unknown").await, expired);
            let other = call(
                &routes,
                "/api/liveshare.ownerLoginStatus",
                json!({"state": state}),
                None,
            )
            .await;
            assert_eq!(other, (200, expired));
        })
        .await
}

#[tokio::test]
async fn abandons_a_relay_that_never_answers_at_the_deadline_and_keeps_the_transaction_waiting() {
    tokio::task::LocalSet::new()
        .run_until(async {
            // `AbortSignal.timeout(10_000)`: the aborted poll rejects, the `catch` leaves the
            // transaction awaiting its code, and the next ask collects again.
            let never: Answerer = Box::new(|_| Box::pin(std::future::pending()));
            let (routes, stub) = harness(false, Some(never));
            let routes = routes.with_relay_timeout_ms(50);
            let (state, _) = start(&routes).await;
            assert_eq!(status(&routes, &state).await, json!({"status": "pending"}));
            assert_eq!(status(&routes, &state).await, json!({"status": "pending"}));
            assert_eq!(stub.fetches.lock().unwrap().len(), 2);
            assert_eq!(stub.fetches.lock().unwrap()[0].timeout_ms, 50);
        })
        .await
}
