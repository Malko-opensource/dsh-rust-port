//! Port of `src/host/owner-http-routes.ts`: the owner sign-in HTTP surface, the same-origin routes
//! the browser still posts to.
//!
//! The original registers four `POST` routes (buffered bodies) on the host Connection's fetch
//! registry. The Rust runtime has no such registry yet, so [`OwnerHttpRoutes::handle`] is the
//! dispatcher a host server calls with the route path, the request's `Origin` header and its body;
//! it answers `None` for any other path. Host state the routes read (the tunnel supervisor's passes,
//! the stored credential, the Relay transport) comes through [`OwnerRouteHost`].
//!
//! Collections of an issued code run as local tasks (`tokio::task::spawn_local`, on the runtime
//! thread, per the thread policy; callers run inside a `LocalSet`), so a collection finishes (and
//! records what it learned) even when the ask that started it goes away, as the original's
//! promise does. Every Relay request is abandoned after [`RELAY_FETCH_TIMEOUT_MS`]
//! (`AbortSignal.timeout(10_000)`), whatever the host transport does.

use std::collections::HashMap;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use serde_json::{Map, Value};
use tokio::sync::watch;

use super::owner_authorization::{
    owner_authorize_url, CompletedOwnerAuthorization, OwnerAuthorizationRefusal,
    OwnerAuthorizationTransaction, OwnerAuthorizations, OwnerLoginSettlement, OwnerLoginView,
};
use super::owner_credential_file::{
    decode_owner_credential, save_owner_credential, StoredOwnerCredential,
};
use super::wire_json::{is_record, json, read_json_body, JsonResponse};
use crate::experimental::liveshare_protocol::js_json::{js_str, JsJson};
use crate::experimental::liveshare_protocol::js_string::units;
use crate::experimental::timeline::checkpoint::iso_string;

/// A boxed future, as the host's asynchronous passes return them.
pub type HostFuture<T> = Pin<Box<dyn Future<Output = T>>>;

/// A rejection the original does not catch (the route's promise rejects): `String(error)`.
pub type Uncaught = String;

/// The four routes, all `POST` with a buffered body.
pub const OWNER_ROUTES: [&str; 4] = [
    "/api/liveshare.ownerCredential",
    "/api/liveshare.ownerLoginStart",
    "/api/liveshare.ownerLoginStatus",
    "/api/liveshare.ownerLoginCancel",
];

/// Origin recorded for a page whose shell forwards none.
pub const SHELL_PAGE_ORIGIN: &str = "dsh-app://app";

/// Abort a Relay request after this long (`AbortSignal.timeout(10_000)`).
pub const RELAY_FETCH_TIMEOUT_MS: u64 = 10_000;

/// One owner operation's captured Relay, revision, and host instance (`OwnerOperation`).
#[derive(Clone, Debug, PartialEq)]
pub struct OwnerOperation {
    /// Address in force when the operation was captured; `None` while the owner has saved none.
    pub relay: Option<String>,
    pub relay_revision: f64,
    pub instance_key: String,
}

/// One `POST` to the Relay with a JSON body and `content-type: application/json`, aborted after
/// [`RELAY_FETCH_TIMEOUT_MS`].
#[derive(Clone, Debug, PartialEq)]
pub struct RelayPost {
    /// `new URL(...).href`.
    pub url: String,
    /// Always `application/json`.
    pub content_type: &'static str,
    /// `JSON.stringify(...)` of the request.
    pub body: String,
    /// The abort deadline in ms; the routes also stop waiting for the answer then.
    pub timeout_ms: u64,
}

/// The Relay's answer: status and body bytes. `Err` stands for a rejected fetch (unreachable,
/// timed out, aborted).
#[derive(Clone, Debug, PartialEq)]
pub struct RelayAnswer {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Host state the owner sign-in routes read (`OwnerHttpRouteDeps`, with the tunnel supervisor's
/// passes flattened in).
pub trait OwnerRouteHost {
    /// Capture the Relay, revision, and instance an operation began under.
    fn capture_owner_operation(&self) -> OwnerOperation;
    /// Whether one captured operation still describes this host's Relay and instance.
    fn owner_operation_current(&self, operation: &OwnerOperation) -> bool;
    /// Owner credential file, written when the Relay issues a credential.
    fn owner_credential_file(&self) -> PathBuf;
    /// Credential this host holds now.
    fn stored_credential(&self) -> Option<StoredOwnerCredential>;
    /// Replace the credential this host holds.
    fn set_stored_credential(&self, credential: StoredOwnerCredential);
    /// Whether another running host owns the owner state directory.
    fn owner_state_held(&self) -> bool;
    /// Whether this host has been disposed.
    fn disposed(&self) -> bool;
    /// `fetchRelay(url, init)`: the host's Relay transport.
    fn relay_fetch(&self, request: RelayPost) -> HostFuture<Result<RelayAnswer, String>>;
    /// `delete tunnel.factsFor(relay).claim`.
    fn clear_claim(&self, relay: &str);
    /// `tunnel.factsFor(relay).claim = claim`.
    fn set_claim(&self, relay: &str, claim: JsJson);
    /// `tunnel.probeRelayCredentialSupport(relay)`.
    fn probe_relay_credential_support(&self, relay: &str) -> HostFuture<Result<(), Uncaught>>;
    /// `tunnel.claimOwnedShares(relay, credential)`: the claim summary.
    fn claim_owned_shares(
        &self,
        relay: &str,
        credential: Option<String>,
    ) -> HostFuture<Result<JsJson, Uncaught>>;
    /// `tunnel.credentialForRelay(relay, stored)`.
    fn credential_for_relay(&self, relay: &str, stored: &StoredOwnerCredential) -> Option<String>;
    /// `tunnel.reregisterOfflineShares(relay, stored)`.
    fn reregister_offline_shares(&self, relay: &str, stored: &StoredOwnerCredential);
    /// `tunnel.ownerIdentityStatus(relay, { renewed, claim? }, stored)`.
    fn owner_identity_status(
        &self,
        relay: &str,
        renewed: bool,
        claim: Option<&JsJson>,
        stored: &StoredOwnerCredential,
    ) -> JsJson;
}

type Collection = watch::Receiver<Option<Result<(), Uncaught>>>;

struct Inner {
    host: Arc<dyn OwnerRouteHost>,
    authorizations: Mutex<OwnerAuthorizations>,
    /// Collections from the Relay in flight, one per transaction.
    collections: Mutex<HashMap<String, Collection>>,
    relay_timeout_ms: u64,
}

/// The owner sign-in routes of one host (`registerOwnerHttpRoutes`).
#[derive(Clone)]
pub struct OwnerHttpRoutes {
    inner: Arc<Inner>,
}

fn object(pairs: Vec<(&str, Value)>) -> JsJson {
    let mut map = Map::new();
    for (key, value) in pairs {
        map.insert(key.into(), value);
    }
    JsJson::from_held(Value::Object(map))
}

fn answer(pairs: Vec<(&str, Value)>, status: u16) -> Result<JsonResponse, Uncaught> {
    json(&object(pairs), status)
}

/// The origin a page's request is bound to: the one it stated, or the shell's own.
fn shell_page_origin(origin: Option<&str>) -> String {
    match origin {
        Some(origin) if !origin.is_empty() => origin.to_owned(),
        _ => SHELL_PAGE_ORIGIN.to_owned(),
    }
}

/// The status-route answer for one transaction.
fn login_status_answer(view: Option<OwnerLoginView>) -> Result<JsonResponse, Uncaught> {
    match view {
        None => answer(
            vec![
                ("status", "failed".into()),
                ("error", "owner-login-expired".into()),
            ],
            200,
        ),
        Some(OwnerLoginView::Settled(OwnerLoginSettlement::Ok { identity })) => answer(
            vec![
                ("status", "verified".into()),
                ("identity", identity.into_held()),
            ],
            200,
        ),
        Some(OwnerLoginView::Settled(OwnerLoginSettlement::Err { error })) => answer(
            vec![("status", "failed".into()), ("error", error.into())],
            200,
        ),
        Some(_) => answer(vec![("status", "pending".into())], 200),
    }
}

/// The owner-facing code for one refused completion.
fn owner_login_failure_code(refusal: OwnerAuthorizationRefusal) -> &'static str {
    match refusal {
        OwnerAuthorizationRefusal::RelayChanged | OwnerAuthorizationRefusal::InstanceChanged => {
            "owner-login-mismatch"
        }
        _ => "owner-login-expired",
    }
}

fn failed(error: &str) -> OwnerLoginSettlement {
    OwnerLoginSettlement::Err {
        error: error.into(),
    }
}

/// `typeof input[key] === 'string' ? input[key] : ''`.
fn string_field(input: &JsJson, key: &str) -> String {
    input
        .get(key)
        .and_then(js_str)
        .unwrap_or_default()
        .to_owned()
}

impl OwnerHttpRoutes {
    pub fn new(host: Arc<dyn OwnerRouteHost>, authorizations: OwnerAuthorizations) -> Self {
        Self {
            inner: Arc::new(Inner {
                host,
                authorizations: Mutex::new(authorizations),
                collections: Mutex::new(HashMap::new()),
                relay_timeout_ms: RELAY_FETCH_TIMEOUT_MS,
            }),
        }
    }

    /// Use another Relay request deadline (tests).
    pub fn with_relay_timeout_ms(self, timeout_ms: u64) -> Self {
        let inner = Arc::try_unwrap(self.inner)
            .ok()
            .expect("set before the routes are shared");
        Self {
            inner: Arc::new(Inner {
                relay_timeout_ms: timeout_ms,
                ..inner
            }),
        }
    }

    /// Answer one `POST` to `path`, or `None` when `path` is not an owner route. `origin` is the
    /// request's `Origin` header; `body` its buffered body.
    pub async fn handle(
        &self,
        path: &str,
        origin: Option<&str>,
        body: Option<&[u8]>,
    ) -> Option<Result<JsonResponse, Uncaught>> {
        let inner = &self.inner;
        Some(match path {
            "/api/liveshare.ownerCredential" => {
                let operation = inner.host.capture_owner_operation();
                let input = read_json_body(body);
                let credential = input
                    .as_ref()
                    .filter(|i| is_record(i))
                    .and_then(|i| i.get("credential"))
                    .and_then(js_str)
                    .filter(|c| !c.is_empty())
                    .map(str::to_owned);
                match credential {
                    None => answer(vec![("error", "invalid-credential".into())], 400),
                    Some(credential) => {
                        match store_owner_credential(inner, &operation, &credential).await {
                            Err(e) => Err(e),
                            Ok(Ok(status)) => json(&status, 200),
                            Ok(Err(code)) => {
                                let status = if code == "owner-login-mismatch" {
                                    403
                                } else {
                                    500
                                };
                                answer(vec![("error", code.into())], status)
                            }
                        }
                    }
                }
            }
            "/api/liveshare.ownerLoginStart"
            | "/api/liveshare.ownerLoginStatus"
            | "/api/liveshare.ownerLoginCancel" => {
                let Some(input) = read_json_body(body).filter(|i| is_record(i)) else {
                    return Some(answer(vec![("error", "invalid-json".into())], 400));
                };
                match path {
                    "/api/liveshare.ownerLoginStart" => self.login_start(origin),
                    "/api/liveshare.ownerLoginStatus" => self.login_status(&input, origin).await,
                    _ => {
                        let state = string_field(&input, "state");
                        if state.is_empty() {
                            answer(vec![("error", "invalid-cancel".into())], 400)
                        } else {
                            // Best effort: an attempt this host no longer holds is unredeemable.
                            let cancelled = inner.authorizations.lock().unwrap().cancel(&state);
                            answer(vec![("cancelled", cancelled.into())], 200)
                        }
                    }
                }
            }
            _ => return None,
        })
    }

    fn login_start(&self, origin: Option<&str>) -> Result<JsonResponse, Uncaught> {
        let operation = self.inner.host.capture_owner_operation();
        let Some(relay) = operation.relay else {
            return answer(
                vec![
                    ("error", "owner-login-unavailable".into()),
                    ("reason", "relay-required".into()),
                ],
                409,
            );
        };
        let transaction = self.inner.authorizations.lock().unwrap().begin(
            &relay,
            &operation.instance_key,
            &shell_page_origin(origin),
        );
        let expires_at = iso_string(transaction.expires_at)?;
        let authorize_url = owner_authorize_url(
            &transaction.relay,
            &transaction.state,
            &transaction.challenge,
            &transaction.instance_key,
            &transaction.origin,
        )
        .map_err(|e| format!("TypeError: {e}"))?;
        answer(
            vec![
                ("state", transaction.state.into()),
                ("expiresAt", expires_at.into()),
                ("authorizeUrl", authorize_url.into()),
            ],
            200,
        )
    }

    async fn login_status(
        &self,
        input: &JsJson,
        origin: Option<&str>,
    ) -> Result<JsonResponse, Uncaught> {
        let state = string_field(input, "state");
        if state.is_empty() {
            return answer(vec![("error", "invalid-status".into())], 400);
        }
        let origin = shell_page_origin(origin);
        let view = self
            .inner
            .authorizations
            .lock()
            .unwrap()
            .read(&state, &origin);
        if let Some(OwnerLoginView::AwaitingCode(transaction)) = view {
            self.collect_code(transaction).await?;
        }
        let view = self
            .inner
            .authorizations
            .lock()
            .unwrap()
            .read(&state, &origin);
        login_status_answer(view)
    }

    /// Collect one transaction's code from the Relay and redeem it, at most once at a time; asks
    /// that overlap share the collection in flight.
    async fn collect_code(
        &self,
        transaction: OwnerAuthorizationTransaction,
    ) -> Result<(), Uncaught> {
        let mut done = {
            let mut collections = self.inner.collections.lock().unwrap();
            match collections.get(&transaction.state) {
                Some(running) => running.clone(),
                None => {
                    let (sender, receiver) = watch::channel(None);
                    collections.insert(transaction.state.clone(), receiver.clone());
                    let inner = Arc::clone(&self.inner);
                    tokio::task::spawn_local(async move {
                        let state = transaction.state.clone();
                        let outcome = collect(&inner, transaction).await;
                        inner.collections.lock().unwrap().remove(&state);
                        let _ = sender.send(Some(outcome));
                    });
                    receiver
                }
            }
        };
        let outcome = match done.wait_for(Option::is_some).await {
            Ok(outcome) => outcome.clone().expect("checked by wait_for"),
            // The task ended without an outcome (its runtime shut down).
            Err(_) => Ok(()),
        };
        outcome
    }
}

/// `fetchRelay(url, { method: 'POST', headers: { 'content-type': 'application/json' }, body,
/// signal: AbortSignal.timeout(10_000) })`: a host transport that never answers is abandoned at
/// the deadline, as the aborted fetch rejects.
async fn relay_post(inner: &Inner, url: url::Url, body: String) -> Result<RelayAnswer, String> {
    let timeout_ms = inner.relay_timeout_ms;
    let request = RelayPost {
        url: url.into(),
        content_type: "application/json",
        body,
        timeout_ms,
    };
    let fetch = inner.host.relay_fetch(request);
    match tokio::time::timeout(std::time::Duration::from_millis(timeout_ms), fetch).await {
        Ok(answer) => answer,
        Err(_) => Err("TimeoutError: The operation was aborted due to timeout".into()),
    }
}

/// The body of one collection (`collectCode`'s async closure).
async fn collect(
    inner: &Inner,
    transaction: OwnerAuthorizationTransaction,
) -> Result<(), Uncaught> {
    let state = transaction.state.clone();
    let host = &inner.host;
    let settle = |settlement: OwnerLoginSettlement| {
        inner
            .authorizations
            .lock()
            .unwrap()
            .settle(&state, settlement);
    };
    let operation = host.capture_owner_operation();
    let body = crate::experimental::liveshare_protocol::js_json::stringify(&object(vec![
        ("state", state.clone().into()),
        ("instanceKey", transaction.instance_key.clone().into()),
    ]));
    let Ok(url) = url::Url::parse(&format!(
        "{}/__liveshare/owner-login-poll",
        transaction.relay
    )) else {
        // `new URL` throws inside the `try`: the transaction keeps awaiting its code.
        return Ok(());
    };
    let response = match relay_post(inner, url, body).await {
        Ok(response) => response,
        Err(_) => return Ok(()),
    };
    if response.status >= 500 {
        return Ok(());
    }
    if !(200..=299).contains(&response.status) {
        settle(failed("owner-login-failed"));
        return Ok(());
    }
    // An unreadable answer leaves the transaction awaiting its code.
    let Some(polled) = read_json_body(Some(&response.body)) else {
        return Ok(());
    };
    let status = if is_record(&polled) {
        polled.get("status").and_then(js_str)
    } else {
        None
    };
    // The Relay also answers `expired` before the browser first registers the state.
    if matches!(status, Some("pending" | "expired")) {
        return Ok(());
    }
    let code = polled
        .get("code")
        .and_then(js_str)
        .filter(|c| !c.is_empty());
    let (Some("issued"), Some(code)) = (status, code) else {
        settle(failed("owner-login-failed"));
        return Ok(());
    };
    let code = code.to_owned();
    let outcome =
        match &operation.relay {
            None => Err(OwnerAuthorizationRefusal::RelayChanged),
            Some(relay) => inner.authorizations.lock().unwrap().complete(
                &state,
                relay,
                &operation.instance_key,
            ),
        };
    // A refusal here is final: the issued code cannot complete this transaction under any later ask.
    let completed = match outcome {
        Err(refusal) => {
            settle(failed(owner_login_failure_code(refusal)));
            return Ok(());
        }
        Ok(completed) => completed,
    };
    let settlement = exchange_code(inner, &operation, completed, &code).await?;
    settle(settlement);
    Ok(())
}

/// Exchange one collected code for a credential, and store it.
async fn exchange_code(
    inner: &Inner,
    operation: &OwnerOperation,
    completed: CompletedOwnerAuthorization,
    code: &str,
) -> Result<OwnerLoginSettlement, Uncaught> {
    let host = &inner.host;
    let Ok(url) = url::Url::parse(&format!("{}/__liveshare/owner-credential", completed.relay))
    else {
        return Ok(failed("owner-login-failed"));
    };
    let body = crate::experimental::liveshare_protocol::js_json::stringify(&object(vec![
        ("code", code.into()),
        ("code_verifier", completed.verifier.into()),
        ("instanceKey", completed.instance_key.into()),
    ]));
    let answer = match relay_post(inner, url, body).await {
        // `response.json()` whatever the status.
        Ok(response) => read_json_body(Some(&response.body)),
        Err(_) => None,
    };
    // An unreachable Relay leaves the owner unverified; the owner may begin another attempt.
    let Some(answer) = answer else {
        return Ok(failed("owner-login-failed"));
    };
    // The transaction and Relay code are spent; a changed configuration needs a fresh authorization.
    if !host.owner_operation_current(operation) {
        return Ok(failed("owner-login-mismatch"));
    }
    if answer.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'credential')".into());
    }
    let credential = answer
        .get("credential")
        .and_then(js_str)
        .filter(|c| !c.is_empty());
    let Some(credential) = credential else {
        let replayed = answer.get("error").and_then(js_str) == Some("code-replayed");
        return Ok(failed(if replayed {
            "owner-login-replayed"
        } else {
            "owner-login-failed"
        }));
    };
    let credential = credential.to_owned();
    Ok(
        match store_owner_credential(inner, operation, &credential).await? {
            Ok(identity) => OwnerLoginSettlement::Ok { identity },
            Err(code) => failed(code),
        },
    )
}

/// Store one Relay-issued credential and claim this host's existing shares with it. The inner
/// `Err` is the code to report (`owner-login-mismatch`, `owner-credential-unavailable`).
async fn store_owner_credential(
    inner: &Inner,
    operation: &OwnerOperation,
    credential: &str,
) -> Result<Result<JsJson, &'static str>, Uncaught> {
    let host = &inner.host;
    // A credential posted with no address in force is refused as the mismatch it is.
    if !host.owner_operation_current(operation) {
        return Ok(Err("owner-login-mismatch"));
    }
    let Some(relay) = operation.relay.clone() else {
        return Ok(Err("owner-login-mismatch"));
    };
    let held = host.stored_credential();
    let previous = held
        .filter(|held| held.relay == relay)
        .and_then(|held| held.expires_at);
    let decoded = decode_owner_credential(credential)?.unwrap_or_default();
    let committed = StoredOwnerCredential {
        relay: relay.clone(),
        credential: credential.to_owned(),
        expires_at: decoded.expires_at,
        display_name: decoded.display_name,
        subject_id: decoded.subject_id,
        avatar_url: decoded.avatar_url,
    };
    if save_owner_credential(&host.owner_credential_file(), &committed).is_err() {
        return Ok(Err("owner-credential-unavailable"));
    }
    host.set_stored_credential(committed.clone());
    host.clear_claim(&relay);
    let owns_state = !host.owner_state_held();
    // Only the host that owns the owner state reaches the Relay for its shares.
    let claim = if owns_state {
        host.probe_relay_credential_support(&relay).await?;
        let presented = host.credential_for_relay(&relay, &committed);
        Some(host.claim_owned_shares(&relay, presented).await?)
    } else {
        None
    };
    if owns_state {
        host.reregister_offline_shares(&relay, &committed);
    }
    // A claim may have adopted the horizon the Relay reported for this very token.
    let held_after_commit = host.stored_credential();
    let effective = match held_after_commit {
        Some(held) if held.credential == committed.credential => held,
        _ => committed,
    };
    if let Some(claim) = &claim {
        if !host.disposed() && host.stored_credential().as_ref() == Some(&effective) {
            host.set_claim(&relay, claim.clone());
        }
    }
    let renewed = match &previous {
        None => true,
        Some(previous) => effective
            .expires_at
            .as_ref()
            .is_some_and(|e| units(e) > units(previous)),
    };
    Ok(Ok(host.owner_identity_status(
        &relay,
        renewed,
        claim.as_ref(),
        &effective,
    )))
}

#[cfg(test)]
#[path = "owner_http_routes_tests.rs"]
mod tests;
