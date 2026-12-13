//! `deepseekAccount` for the desktop's plugin root (desktop-on-plugin_host,
//! stage 2, prerequisite 2).
//!
//! Design note (original 841f76d → Rust):
//! - The original's `@deepseek-ai/dsh-deepseek-account` (packages/account/
//!   deepseek-account/src/index.ts, 876 lines) is the browser sign-in
//!   service: `startSignIn`/`cancelSignIn` over `authorization`, the
//!   loopback callback, profile/balance reads, background logout
//!   revocation, and the request-credential seam the account model route
//!   reads. The desktop port has no sign-in flow (its welcome flow reads only
//!   whether a grant is stored, `desktop_welcome::account`), so this file
//!   adapts exactly the part the `deepseek-account` route consumes
//!   ([`DeepSeekAccount`]): `resolveRequestCredential(url)` over the stored
//!   grant (`credentials.readRecord('deepseek-account-platform/default')`,
//!   the record the desktop welcome Store reads), the sign-out signal, the
//!   rejection that expires a refused grant, and `registerRunningTaskReport`.
//!   Porting the whole package is larger (authorization flows, HTTP callback,
//!   Platform protocol) and has no desktop caller yet.
//! - Not served here (the shell or no caller): `startSignIn`, `cancelSignIn`,
//!   `signOut`, `getState`, `details`, `hasRunningAccountTasks` (Remote
//!   methods), `deepseek-account/session-expired` listeners other than the
//!   event itself.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use crate::plugins::credentials::{CredentialRecord, Credentials};
use crate::plugins::llm_deepseek::auth::{AccountCredential, DeepSeekAccount, DeepSeekAccountService};
use crate::plugins::llm_deepseek::AccountSignedOut;
use crate::plugin_host::events::Event;
use reqwest::Url;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

/// `credentialKey('deepseek-account-platform', 'default')`.
pub const ACCOUNT_KEY: &str = "deepseek-account-platform/default";
/// `ACCOUNT_TOKEN_HEADER` (deepseek-account/src/protocol.ts:6).
pub const ACCOUNT_TOKEN_HEADER: &str = "x-dsh-auth-token";
/// The package this file serves in the desktop root.
pub const PACKAGE: &str = "@deepseek-ai/dsh-deepseek-account";

/// `deepseek-account/session-expired` (emit): a refused grant was removed.
pub struct SessionExpired;
impl Event for SessionExpired {
    const NAME: &'static str = "deepseek-account/session-expired";
    type Listener = dyn Fn() + Send + Sync;
}

/// `PlatformAuthError(code)`: `account: <code>`.
fn auth_error(code: &str) -> String {
    format!("account: {code}")
}

const LOOPBACK: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

/// `platformOrigin(value, allowLoopbackHttp, field)`.
fn platform_origin(value: &str, allow_loopback_http: bool, field: &str) -> Result<String, String> {
    let refused = || format!("account: {field} must be an HTTPS origin or explicitly enabled loopback HTTP origin");
    let url = Url::parse(value).map_err(|_| refused())?;
    let loopback = url.host_str().is_some_and(|host| LOOPBACK.contains(&host));
    if !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
        || !(url.scheme() == "https" || (allow_loopback_http && loopback && url.scheme() == "http"))
    {
        return Err(refused());
    }
    Ok(url.origin().ascii_serialization())
}

/// The fields of `DeepSeekAccount.Config` this adapter reads (defaults as
/// the original's schema).
#[derive(Clone, Debug, PartialEq)]
pub struct AccountConfig {
    pub origin: String,
    pub inference_origin: String,
}

impl AccountConfig {
    pub fn resolve(config: &Value) -> Result<Self, String> {
        let text = |key: &str, default: &str| -> Result<String, String> {
            match config.get(key) {
                None | Some(Value::Null) => Ok(default.to_owned()),
                Some(Value::String(value)) => Ok(value.clone()),
                Some(_) => Err(format!("account: {key} must be a string")),
            }
        };
        let allow_loopback_http = match config.get("allowLoopbackHttp") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(value)) => *value,
            Some(_) => return Err("account: allowLoopbackHttp must be a boolean".into()),
        };
        let origin = platform_origin(&text("platformOrigin", "https://platform.deepseek.com")?, allow_loopback_http, "platformOrigin")?;
        platform_origin(&text("harnessOrigin", "https://harness.deepseek.com")?, allow_loopback_http, "harnessOrigin")?;
        let inference = text("inferenceOrigin", "https://api.deepseek.com")?;
        let refused = || "account: inferenceOrigin must be an HTTP(S) origin without credentials, path, query or fragment".to_owned();
        let url = Url::parse(&inference).map_err(|_| refused())?;
        if !matches!(url.scheme(), "http" | "https")
            || !url.username().is_empty()
            || url.password().is_some()
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(refused());
        }
        Ok(Self { origin, inference_origin: url.origin().ascii_serialization() })
    }
}

/// The stored grant (`{version: 1, token, issuer}`).
struct Grant {
    token: String,
    issuer: Url,
}

fn grant(record: &CredentialRecord) -> Result<Grant, String> {
    let CredentialRecord::Grant { payload } = record else {
        return Err(auth_error("storage"));
    };
    let token = payload["token"].as_str().filter(|token| !token.is_empty());
    let issuer = payload["issuer"].as_str().and_then(|issuer| Url::parse(issuer).ok());
    match (payload["version"].as_f64(), token, issuer) {
        (Some(version), Some(token), Some(issuer)) if version == 1.0 && payload.as_object().is_some() => {
            Ok(Grant { token: token.to_owned(), issuer })
        }
        _ => Err(auth_error("storage")),
    }
}

/// The adapter: the stored grant through `credentials`.
pub struct DesktopAccount {
    ctx: Context,
    credentials: Arc<Credentials>,
    config: AccountConfig,
    closed: AtomicBool,
    /// Aborted at the next sign-out; request credentials of the current
    /// grant carry its receiver.
    signed_out: Mutex<watch::Sender<bool>>,
    reports: Mutex<Vec<(u64, Arc<dyn Fn() -> bool + Send + Sync>)>>,
    next_report: AtomicU64,
}

impl DesktopAccount {
    pub fn new(ctx: Context, credentials: Arc<Credentials>, config: AccountConfig) -> Arc<Self> {
        Arc::new(Self {
            ctx,
            credentials,
            config,
            closed: AtomicBool::new(false),
            signed_out: Mutex::new(watch::channel(false).0),
            reports: Mutex::default(),
            next_report: AtomicU64::new(0),
        })
    }

    fn signal(&self) -> Signal {
        self.signed_out.lock().unwrap().subscribe()
    }

    /// `resolveToken(url)`.
    async fn resolve_token(&self, url: &str) -> Result<Option<String>, String> {
        if self.closed.load(Ordering::SeqCst) {
            return Ok(None);
        }
        let destination = Url::parse(url).map_err(|error| format!("Invalid URL: {error}"))?;
        if destination.origin().ascii_serialization() != self.config.inference_origin
            || !destination.username().is_empty()
            || destination.password().is_some()
        {
            return Ok(None);
        }
        let Some(record) = self.credentials.read_record(ACCOUNT_KEY).await? else {
            return Ok(None);
        };
        let grant = grant(&record)?;
        // Development grants cannot authenticate production model or file requests.
        if grant.token.starts_with("dsh_mock_") {
            return Ok(None);
        }
        if self.config.inference_origin == "https://api.deepseek.com" {
            if grant.issuer.host_str().is_some_and(|host| LOOPBACK.contains(&host)) {
                return Ok(None);
            }
        } else if grant.issuer.origin().ascii_serialization() != self.config.origin {
            return Ok(None);
        }
        Ok(Some(grant.token))
    }

    /// `rejectToken(token)` → `expireCredential`: the destination refused
    /// the grant; remove it while it is still the stored one.
    async fn reject_token(self: Arc<Self>, token: String) -> Result<(), String> {
        if self.closed.load(Ordering::SeqCst) {
            return Ok(());
        }
        let Some(record) = self.credentials.read_record(ACCOUNT_KEY).await? else {
            return Ok(());
        };
        let stored = grant(&record)?;
        // A private origin override must never forward a grant issued by another environment.
        if stored.issuer.origin().ascii_serialization() != self.config.origin {
            return Err(auth_error("protocol"));
        }
        if stored.token != token || self.closed.load(Ordering::SeqCst) {
            return Ok(());
        }
        self.credentials.delete_record(ACCOUNT_KEY).await?;
        for listener in self.ctx.listeners::<SessionExpired>() {
            listener();
        }
        self.publish_signed_out();
        Ok(())
    }

    /// `publishSignedOut()`: a new generation, then the event, then the
    /// old generation's signal.
    fn publish_signed_out(&self) {
        let previous = std::mem::replace(&mut *self.signed_out.lock().unwrap(), watch::channel(false).0);
        for listener in self.ctx.listeners::<AccountSignedOut>() {
            listener();
        }
        let _ = previous.send(true);
    }

    /// `hasRunningAccountTasks()`.
    pub fn has_running_account_tasks(&self) -> bool {
        let reports: Vec<_> = self.reports.lock().unwrap().iter().map(|(_, report)| report.clone()).collect();
        reports.iter().any(|report| report())
    }

    fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
    }
}

impl DeepSeekAccount for Arc<DesktopAccount> {
    fn resolve_request_credential(&self, url: &str) -> BoxFuture<'static, Result<Option<AccountCredential>, String>> {
        let (me, url) = (self.clone(), url.to_owned());
        Box::pin(async move {
            // Captured before the token is read, so a sign-out during the read aborts it.
            let revoked = me.signal();
            let Some(token) = me.resolve_token(&url).await? else {
                return Ok(None);
            };
            let rejecting = me.clone();
            let header = token.clone();
            Ok(Some(AccountCredential {
                headers: vec![(ACCOUNT_TOKEN_HEADER.to_owned(), header)],
                revoked: Some(revoked),
                reject: Arc::new(move || {
                    // The destination may answer after a reload replaced this
                    // instance: the rejection runs on the account mounted then
                    // (`ctx.get('deepseekAccount')` at call time).
                    // Without one, the grant stays for the next mounted account to reject.
                    let account = rejecting.ctx.root_context().get::<DesktopAccount>("desktopAccount");
                    let token = token.clone();
                    Box::pin(async move {
                        // The destination's rejection is the failure to report; the next rejection retries.
                        if let Some(account) = account {
                            let _ = account.reject_token(token).await;
                        }
                    })
                }),
            }))
        })
    }

    fn register_running_task_report(&self, report: Arc<dyn Fn() -> bool + Send + Sync>) -> Box<dyn FnOnce() + Send> {
        let id = self.next_report.fetch_add(1, Ordering::SeqCst);
        self.reports.lock().unwrap().push((id, report));
        let me = Arc::downgrade(self);
        Box::new(move || {
            if let Some(me) = me.upgrade() {
                me.reports.lock().unwrap().retain(|(entry, _)| *entry != id);
            }
        })
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

/// The desktop's `@deepseek-ai/dsh-deepseek-account` row.
pub struct DesktopAccountPlugin;

impl Plugin for DesktopAccountPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["credentials"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = AccountConfig::resolve(&config)?;
        let credentials = ctx.get::<Credentials>("credentials").ok_or("credentials is unavailable")?;
        let account = DesktopAccount::new(ctx.clone(), credentials, config);
        {
            let account = account.clone();
            ctx.effect(move || account.close())?;
        }
        ctx.provide("deepseekAccount", Arc::new(DeepSeekAccountService(Arc::new(account.clone()))), Some(Arc::new(Opaque)))?;
        ctx.provide("desktopAccount", account, Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "desktop_account_tests.rs"]
mod tests;
