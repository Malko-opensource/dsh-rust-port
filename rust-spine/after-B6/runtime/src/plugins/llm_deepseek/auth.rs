//! `@deepseek-ai/dsh-deepseek-auth` (packages/account/deepseek-auth/src/index.ts): the
//! `deepseekAuth` service. DeepSeek APIs accept two credential kinds, the API key and the
//! account sign-in. A consumer names the kinds its API accepts and the billing its settings
//! choose; the service orders the kinds, binds each to the deployment its credential belongs
//! to, and releases the request headers of the first kind that has a credential.
//!
//! The account sign-in comes from the optional `deepseekAccount` service
//! ([`DeepSeekAccountService`], packages/account/deepseek-account, not ported here); without
//! it the account kind has no credential, as in the original.
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::Signal;
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use crate::plugins::credentials::{self, ApiKeyCheck};
use reqwest::Url;
use serde_json::Value;
use std::sync::{Arc, Mutex};

/// Base URL of the official DeepSeek API (`OFFICIAL_BASE_URL`).
pub const OFFICIAL_BASE_URL: &str = "https://api.deepseek.com";
/// Credential reference of the official DeepSeek API key.
const DEEPSEEK_API_KEY: &str = "DEEPSEEK_API_KEY";
/// Launch-environment variable naming the default DeepSeek deployment.
const DEEPSEEK_BASE_URL_ENV: &str = "DEEPSEEK_BASE_URL";

/// `DeepSeekAuthKind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AuthKind {
    ApiKey,
    Account,
}

impl AuthKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ApiKey => "api-key",
            Self::Account => "account",
        }
    }
}

/// `DeepSeekAuthBilling`: `auto` or one kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Billing {
    Auto,
    Only(AuthKind),
}

/// `DeepSeekAuthConnection`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthConnection {
    pub base_url: String,
    pub reference: Option<String>,
    pub owner: Option<String>,
}

impl AuthConnection {
    pub fn at(base_url: impl Into<String>) -> Self {
        Self { base_url: base_url.into(), reference: None, owner: None }
    }
}

/// `DeepSeekAuthDestination`.
#[derive(Clone, Debug)]
pub enum Destination {
    /// A path under the origin of the kind's deployment.
    Path(String),
    /// An absolute URL, which must share the deployment's origin.
    Url(String),
}

/// `DeepSeekAuthRequest`.
#[derive(Clone, Debug)]
pub struct AuthRequest {
    pub consumer: String,
    pub accepts: Vec<AuthKind>,
    pub billing: Option<Billing>,
    pub route: Option<String>,
    pub destination: Destination,
    /// Connections the request carries, preferred over the connected ones.
    pub connections: Vec<(AuthKind, AuthConnection)>,
    /// `apiKeyHeaders`; `None` sends `authorization`.
    pub api_key_headers: Option<Vec<String>>,
}

impl AuthRequest {
    pub fn new(consumer: &str, accepts: &[AuthKind], destination: Destination) -> Self {
        Self {
            consumer: consumer.to_owned(),
            accepts: accepts.to_vec(),
            billing: None,
            route: None,
            destination,
            connections: Vec::new(),
            api_key_headers: None,
        }
    }
}

/// `reject()` of a released account credential.
pub type Reject = Arc<dyn Fn() -> BoxFuture<'static, ()> + Send + Sync>;

/// `DeepSeekAuthorization`.
#[derive(Clone)]
pub struct Authorization {
    pub kind: AuthKind,
    pub endpoint: String,
    /// Request headers, in insertion order.
    pub headers: Vec<(String, String)>,
    pub reference: Option<String>,
    pub reject: Option<Reject>,
    /// Fires when the owner withdraws the credential (an account sign-out).
    pub revoked: Option<Signal>,
}

/// `DeepSeekAuthCandidate` / `DeepSeekAuthUnresolved`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Candidate {
    Ready { kind: AuthKind, endpoint: String, reference: Option<String>, owner: String },
    Unresolved { kind: AuthKind, unresolved: &'static str, error: String },
}

impl Candidate {
    pub fn kind(&self) -> AuthKind {
        match self {
            Self::Ready { kind, .. } | Self::Unresolved { kind, .. } => *kind,
        }
    }
}

/// `DeepSeekAuthError` (codes `DUPLICATE_CONNECTION`, `INVALID_CREDENTIAL`,
/// `UNRESOLVED_CONNECTION`), plus `ABORTED` for a cancelled lookup and `STORE` for a
/// credential-store failure the original propagates unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthError {
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

fn auth_error(code: &'static str, message: impl Into<String>) -> AuthError {
    AuthError { code, message: message.into() }
}

/// The aborted lookup (`signal.throwIfAborted()`).
pub fn aborted() -> AuthError {
    auth_error("ABORTED", "This operation was aborted")
}

/// A request credential the account service releases
/// (`DeepSeekAccount.resolveRequestCredential`).
#[derive(Clone)]
pub struct AccountCredential {
    pub headers: Vec<(String, String)>,
    pub revoked: Option<Signal>,
    pub reject: Reject,
}

/// What this port reads of `ctx.deepseekAccount` (packages/account/deepseek-account).
pub trait DeepSeekAccount: Send + Sync {
    /// `resolveRequestCredential(url)`: the sign-in for one destination, or `None`.
    fn resolve_request_credential(&self, url: &str) -> BoxFuture<'static, Result<Option<AccountCredential>, String>>;
    /// `registerRunningTaskReport(report)`; returns the disposer.
    fn register_running_task_report(&self, report: Arc<dyn Fn() -> bool + Send + Sync>) -> Box<dyn FnOnce() + Send> {
        let _ = report;
        Box::new(|| {})
    }
}

/// The `deepseekAccount` service value.
pub struct DeepSeekAccountService(pub Arc<dyn DeepSeekAccount>);

/// `connection()` of a connected kind; an `Err` marks the kind unresolved for that operation.
pub type ConnectionFn = Arc<dyn Fn() -> Result<AuthConnection, String> + Send + Sync>;

struct Connected {
    id: u64,
    kind: AuthKind,
    route: String,
    connection: ConnectionFn,
}

/// `ctx.deepseekAuth`.
pub struct DeepSeekAuth {
    ctx: Context,
    connections: Mutex<Vec<Connected>>,
    next: Mutex<u64>,
}

struct Opaque;
impl ServiceBridge for Opaque {}

/// `unusableKey(reason, owner, reference)`.
fn unusable_key(reason: &str, owner: &str, reference: &str) -> String {
    let defect = if reason == "empty" {
        format!("is blank; set {reference} to the raw key (the web Models page writes it) or export it in the launching environment")
    } else {
        format!("contains characters no HTTP header can carry; set {reference} to the raw key alone (the web Models page writes it)")
    };
    format!("{owner}: the API key resolved from {reference} {defect}")
}

/// `String(error)` of a URL parse failure (`TypeError: Invalid URL`).
const INVALID_URL: &str = "TypeError: Invalid URL";

fn origin(url: &Url) -> String {
    url.origin().ascii_serialization()
}

fn signalled(signal: Option<&Signal>) -> bool {
    signal.is_some_and(|signal| *signal.borrow())
}

impl DeepSeekAuth {
    pub fn new(ctx: &Context) -> Arc<Self> {
        Arc::new(Self { ctx: ctx.clone(), connections: Mutex::default(), next: Mutex::new(0) })
    }

    /// `connect(kind, route, connection)`: returns the disposer removing the connection.
    pub fn connect(
        self: &Arc<Self>,
        kind: AuthKind,
        route: &str,
        connection: ConnectionFn,
    ) -> Result<Box<dyn FnOnce() + Send>, AuthError> {
        let mut connections = self.connections.lock().unwrap();
        if connections.iter().any(|entry| entry.kind == kind) {
            return Err(auth_error(
                "DUPLICATE_CONNECTION",
                format!("deepseek-auth: the {} deployment is already connected", kind.as_str()),
            ));
        }
        let id = {
            let mut next = self.next.lock().unwrap();
            *next += 1;
            *next
        };
        connections.push(Connected { id, kind, route: route.to_owned(), connection });
        let this = Arc::downgrade(self);
        Ok(Box::new(move || {
            if let Some(this) = this.upgrade() {
                this.connections.lock().unwrap().retain(|entry| entry.id != id);
            }
        }))
    }

    /// `routeKind(route)`: the kind connected under `route`.
    pub fn route_kind(&self, route: Option<&str>) -> Option<AuthKind> {
        let route = route?;
        self.connections.lock().unwrap().iter().find(|entry| entry.route == route).map(|entry| entry.kind)
    }

    /// `candidates(request)`: the kinds in billing order, filtered by the accepted kinds,
    /// each bound to its destination; nothing is read from a credential store.
    pub fn candidates(&self, request: &AuthRequest) -> Vec<Candidate> {
        self.order(request)
            .into_iter()
            .filter(|kind| request.accepts.contains(kind))
            .flat_map(|kind| self.candidate(kind, request))
            .collect()
    }

    fn order(&self, request: &AuthRequest) -> Vec<AuthKind> {
        match request.billing.unwrap_or(Billing::Auto) {
            Billing::Only(kind) => vec![kind],
            Billing::Auto => match self.route_kind(request.route.as_deref()) {
                Some(AuthKind::Account) => vec![AuthKind::Account, AuthKind::ApiKey],
                Some(AuthKind::ApiKey) => vec![AuthKind::ApiKey],
                None => vec![AuthKind::ApiKey, AuthKind::Account],
            },
        }
    }

    fn candidate(&self, kind: AuthKind, request: &AuthRequest) -> Option<Candidate> {
        let carried = request.connections.iter().find(|(own, _)| *own == kind).map(|(_, connection)| connection.clone());
        let connection = match carried {
            Some(connection) => Ok(connection),
            None => {
                let connected = self
                    .connections
                    .lock()
                    .unwrap()
                    .iter()
                    .find(|entry| entry.kind == kind)
                    .map(|entry| entry.connection.clone());
                match connected {
                    Some(connection) => connection().map_err(|error| ("connection", format!("Error: {error}"))),
                    None => self.unconnected(kind).map_err(|error| ("deployment", error)),
                }
            }
        };
        let connection = match connection {
            Ok(connection) => connection,
            Err((unresolved, error)) => return Some(Candidate::Unresolved { kind, unresolved, error }),
        };
        let unresolved = || Candidate::Unresolved { kind, unresolved: "connection", error: INVALID_URL.into() };
        let Ok(deployment) = Url::parse(&connection.base_url) else {
            return Some(unresolved());
        };
        let endpoint = match &request.destination {
            Destination::Path(path) => format!("{}{path}", origin(&deployment)),
            Destination::Url(url) => {
                let Ok(destination) = Url::parse(url) else {
                    return Some(unresolved());
                };
                if origin(&destination) != origin(&deployment)
                    || !destination.username().is_empty()
                    || destination.password().is_some()
                {
                    return None;
                }
                url.clone()
            }
        };
        Some(match kind {
            AuthKind::ApiKey => Candidate::Ready {
                kind,
                endpoint,
                reference: Some(connection.reference.unwrap_or_else(|| DEEPSEEK_API_KEY.into())),
                owner: connection.owner.unwrap_or_else(|| request.consumer.clone()),
            },
            AuthKind::Account => Candidate::Ready { kind, endpoint, reference: None, owner: request.consumer.clone() },
        })
    }

    /// The connection of a kind no model route plugin connected; `Err` is the deployment's
    /// failure text.
    fn unconnected(&self, kind: AuthKind) -> Result<AuthConnection, String> {
        if kind == AuthKind::ApiKey {
            return Ok(AuthConnection::at(OFFICIAL_BASE_URL));
        }
        let snapshot = credentials::launch_environment_of(&self.ctx);
        let Some(configured) = snapshot.get(DEEPSEEK_BASE_URL_ENV).map(|entry| entry.value.to_owned()) else {
            return Ok(AuthConnection::at(OFFICIAL_BASE_URL));
        };
        if configured.is_empty() {
            return Ok(AuthConnection::at(OFFICIAL_BASE_URL));
        }
        let url = Url::parse(&configured).map_err(|_| INVALID_URL.to_owned())?;
        if !matches!(url.scheme(), "http" | "https") || !url.username().is_empty() || url.password().is_some() {
            return Err(format!("Error: {DEEPSEEK_BASE_URL_ENV} must be an HTTP(S) URL without credentials"));
        }
        Ok(AuthConnection::at(configured))
    }

    /// `candidate.configured()`.
    pub async fn configured(&self, candidate: &Candidate) -> Result<bool, AuthError> {
        match candidate {
            Candidate::Unresolved { .. } => Ok(false),
            Candidate::Ready { kind: AuthKind::ApiKey, reference, .. } => {
                credentials::credential_ref_configured(&self.ctx, reference.as_deref().unwrap_or(DEEPSEEK_API_KEY))
                    .await
                    .map_err(|error| auth_error("STORE", error))
            }
            Candidate::Ready { kind: AuthKind::Account, endpoint, .. } => {
                let Some(account) = self.ctx.get::<DeepSeekAccountService>("deepseekAccount") else {
                    return Ok(false);
                };
                Ok(account.0.resolve_request_credential(endpoint).await.map_err(|error| auth_error("STORE", error))?.is_some())
            }
        }
    }

    /// `candidate.resolve(signal)`.
    pub async fn resolve(
        &self,
        candidate: &Candidate,
        request: &AuthRequest,
        signal: Option<&Signal>,
    ) -> Result<Option<Authorization>, AuthError> {
        if signalled(signal) {
            return Err(aborted());
        }
        match candidate {
            Candidate::Unresolved { .. } => Ok(None),
            Candidate::Ready { kind: AuthKind::ApiKey, endpoint, reference, owner } => {
                let reference = reference.clone().unwrap_or_else(|| DEEPSEEK_API_KEY.into());
                let Some(raw) = credentials::resolve_credential_ref(&self.ctx, &reference)
                    .await
                    .map_err(|error| auth_error("STORE", error))?
                else {
                    return Ok(None);
                };
                let value = match credentials::normalize_api_key(&raw) {
                    ApiKeyCheck::Ok(value) => value,
                    ApiKeyCheck::Rejected(reason) => {
                        return Err(auth_error("INVALID_CREDENTIAL", unusable_key(reason, owner, &reference)))
                    }
                };
                let names = request.api_key_headers.clone().unwrap_or_else(|| vec!["authorization".into()]);
                let headers = names
                    .into_iter()
                    .map(|name| {
                        let text = if name == "authorization" { format!("Bearer {value}") } else { value.clone() };
                        (name, text)
                    })
                    .collect();
                Ok(Some(Authorization {
                    kind: AuthKind::ApiKey,
                    endpoint: endpoint.clone(),
                    headers,
                    reference: Some(reference),
                    reject: None,
                    revoked: None,
                }))
            }
            Candidate::Ready { kind: AuthKind::Account, endpoint, .. } => {
                let Some(account) = self.ctx.get::<DeepSeekAccountService>("deepseekAccount") else {
                    return Ok(None);
                };
                let credential = account.0.resolve_request_credential(endpoint).await.map_err(|error| auth_error("STORE", error))?;
                Ok(credential.map(|credential| Authorization {
                    kind: AuthKind::Account,
                    endpoint: endpoint.clone(),
                    headers: credential.headers,
                    reference: None,
                    reject: Some(credential.reject),
                    revoked: credential.revoked,
                }))
            }
        }
    }

    /// `authorize(request, signal)`: the credential of the first candidate that has one. A
    /// later candidate is not read once an earlier one has a credential, fails to read, or
    /// does not resolve.
    pub async fn authorize(&self, request: &AuthRequest, signal: Option<&Signal>) -> Result<Option<Authorization>, AuthError> {
        for candidate in self.candidates(request) {
            if let Candidate::Unresolved { kind, unresolved, error } = &candidate {
                return Err(auth_error(
                    "UNRESOLVED_CONNECTION",
                    format!("deepseek-auth: the {} {unresolved} does not resolve: {error}", kind.as_str()),
                ));
            }
            if let Some(authorization) = self.resolve(&candidate, request, signal).await? {
                return Ok(Some(authorization));
            }
        }
        Ok(None)
    }
}

/// The `@deepseek-ai/dsh-deepseek-auth` plugin: provides `deepseekAuth`.
pub struct DeepSeekAuthPlugin;

impl Plugin for DeepSeekAuthPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-deepseek-auth"
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        ctx.provide("deepseekAuth", DeepSeekAuth::new(ctx), Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "auth_tests.rs"]
pub(crate) mod tests;
