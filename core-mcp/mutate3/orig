//! `mcp-account` (packages/mcp/mcp-account): what a connector's account
//! section shows for one managed server (`present`), the section's fixed
//! text (`sectionCopy`), the shared copy in every shipped language (`text`),
//! the account source the page drives (`ServerAccount`: snapshot, observe,
//! start, cancel) and the registration `mcpAccounts.register` hands the
//! connector account registry (`registration`).
//!
//! Known difference: the `mcpAccounts` service is not mounted, because the
//! `connectorAccounts` registry it injects is not ported; and the manager
//! has no OAuth, so `connect` and `sign-out` fail as the original does for a
//! server without OAuth (`mcp-manager: OAuth is not configured for this
//! server`) and only `retry` succeeds.
use super::client::status::Status;
use super::manager::{ManagedStatus, ServerView};
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

/// Every shipped language of every shared key (recorded from locales.ts).
const LOCALES: &str = include_str!("account_locales.json");

/// `text(key)`: the shared copy of one key in every shipped language.
pub fn text(key: &str) -> Value {
    static TABLE: OnceLock<Map<String, Value>> = OnceLock::new();
    TABLE
        .get_or_init(|| serde_json::from_str(LOCALES).expect("account locales"))
        .get(key)
        .cloned()
        .unwrap_or_else(|| panic!("unknown mcp-account key {key}"))
}

/// The phases of an authorization attempt (`McpOAuthAttemptView.phase`).
#[derive(Clone, Debug, PartialEq)]
pub struct AttemptView {
    pub id: String,
    pub phase: String,
    /// `authorizationUrl` while the attempt waits for the browser.
    pub authorization_url: Option<String>,
}

/// `McpAccountCopy` as JSON: the connector's own `LocalizedText`s.
pub type AccountCopy = Value;

fn connect() -> Value {
    json!({"kind": "start", "operation": "connect"})
}

fn cancel() -> Value {
    json!({"label": text("action.cancel"), "command": {"kind": "cancel"}, "variant": "ghost"})
}

fn connecting(status: &str, detail: &Value, buttons: Vec<Value>) -> Value {
    json!({"phase": "connecting", "status": text(status), "badge": text("badge.connecting"), "detail": detail, "buttons": buttons, "notes": []})
}

fn with_failure(mut display: Value, failure: &Option<Value>) -> Value {
    if let Some(failure) = failure {
        display["failure"] = failure.clone();
    }
    display
}

fn unavailable(retryable: bool, failure: &Option<Value>) -> Value {
    let buttons: Vec<Value> = if retryable {
        vec![json!({"label": text("action.retry"), "command": {"kind": "start", "operation": "retry"}})]
    } else {
        Vec::new()
    };
    with_failure(
        json!({
            "phase": "unavailable", "status": text("status.unavailable"), "badge": text("badge.unavailable"),
            "detail": text("detail.unavailable"), "buttons": buttons, "notes": [],
        }),
        failure,
    )
}

fn reconnect_detail(reason: &str, copy: &AccountCopy) -> Value {
    match reason {
        "rejected" => copy["detail"]["rejected"].clone(),
        "scope" => copy["detail"]["scope"].clone(),
        "expired" => text("detail.reconnect.expired"),
        _ => text("detail.reconnect.binding"),
    }
}

/// `present(view, copy)`: what the section shows for one server, absent
/// until the manager lists it.
pub fn present(server: Option<&ServerView>, attempt: Option<&AttemptView>, copy: &AccountCopy) -> Value {
    let Some(server) = server else {
        return json!({"phase": "checking", "status": text("status.checking"), "buttons": [], "notes": []});
    };
    match attempt.map(|attempt| attempt.phase.as_str()) {
        Some("waiting-browser") => {
            return connecting(
                "status.waiting-browser",
                &copy["detail"]["waitingBrowser"],
                vec![json!({"label": text("action.open"), "command": {"kind": "open"}, "variant": "primary"}), cancel()],
            )
        }
        Some("starting" | "exchanging" | "committing") => {
            return connecting("status.authorizing", &copy["detail"]["authorizing"], vec![cancel()])
        }
        _ => {}
    }
    let failure = (attempt.map(|attempt| attempt.phase.as_str()) == Some("failed")).then(|| json!({"text": text("failed")}));
    match &server.status {
        ManagedStatus::Client(Status::Connected { .. }) => {
            let sign_out = text("action.signOut");
            json!({
                "phase": "connected", "status": text("status.connected"), "badge": text("badge.connected"),
                "detail": copy["detail"]["connected"], "notes": [],
                "buttons": [
                    {"label": text("action.reauthorize"), "command": connect()},
                    {
                        "label": sign_out, "command": {"kind": "start", "operation": "sign-out"},
                        "confirm": {"title": copy["signOut"]["title"], "body": copy["signOut"]["body"], "label": sign_out},
                    },
                ],
            })
        }
        ManagedStatus::Client(Status::Connecting { .. } | Status::Reconnecting { .. }) => {
            connecting("status.connecting", &copy["detail"]["connecting"], Vec::new())
        }
        ManagedStatus::Client(Status::WaitingAuthorization { reason, .. }) if reason == "missing" => with_failure(
            json!({
                "phase": "disconnected", "status": text("status.disconnected"), "badge": text("badge.disconnected"),
                "detail": copy["detail"]["disconnected"],
                "buttons": [{"label": copy["connect"], "command": connect(), "variant": "primary"}],
                "connect": connect(), "notes": [],
            }),
            &failure,
        ),
        ManagedStatus::Client(Status::WaitingAuthorization { reason, .. }) => with_failure(
            json!({
                "phase": "disconnected", "status": text("status.reconnect"), "badge": text("badge.reconnect"),
                "detail": reconnect_detail(reason, copy),
                "buttons": [{"label": text("action.reconnect"), "command": connect(), "variant": "primary"}],
                "connect": connect(), "notes": [],
            }),
            &failure,
        ),
        ManagedStatus::Client(Status::Closed { .. }) => unavailable(true, &failure),
        ManagedStatus::Client(Status::WaitingCredentials { .. }) | ManagedStatus::Disabled => unavailable(false, &failure),
        ManagedStatus::Cleanup { .. } => unavailable(false, &failure),
        ManagedStatus::Client(Status::Failed { reason, .. }) => unavailable(*reason != "unclosed-generation", &failure),
        ManagedStatus::Load { .. } => unavailable(true, &failure),
    }
}

/// `sectionCopy(copy)`: the connector's title and activation prompt under
/// the shared line on where authorization completes.
pub fn section_copy(copy: &AccountCopy) -> Value {
    json!({
        "title": copy["title"],
        "hint": text("hostBrowser"),
        "activation": {"title": copy["activation"]["title"], "body": copy["activation"]["body"], "connect": copy["connect"]},
    })
}

/// The manager operations the account page drives (`ctx.mcpManager`).
pub trait AccountManager: Send + Sync {
    /// The listed server and its authorization attempt, if any.
    fn view(&self, server: &str) -> (Option<ServerView>, Option<AttemptView>);
    /// `startAuthorization(name)`: the attempt's id.
    fn start_authorization(&self, server: &str) -> crate::plugin_host::BoxFuture<'static, Result<String, String>>;
    fn cancel_authorization(&self, server: &str, id: &str) -> crate::plugin_host::BoxFuture<'static, Result<(), String>>;
    fn sign_out(&self, server: &str) -> crate::plugin_host::BoxFuture<'static, Result<(), String>>;
    fn restart(&self, server: &str) -> crate::plugin_host::BoxFuture<'static, Result<(), String>>;
}

const OAUTH_NOT_CONFIGURED: &str = "mcp-manager: OAuth is not configured for this server";

impl AccountManager for std::sync::Arc<super::manager::McpServerManager> {
    fn view(&self, server: &str) -> (Option<ServerView>, Option<AttemptView>) {
        // The port has no OAuth, so no server carries an attempt.
        (self.list().into_iter().find(|view| view.name == server), None)
    }
    fn start_authorization(&self, _server: &str) -> crate::plugin_host::BoxFuture<'static, Result<String, String>> {
        Box::pin(async { Err(OAUTH_NOT_CONFIGURED.to_owned()) })
    }
    fn cancel_authorization(&self, _server: &str, _id: &str) -> crate::plugin_host::BoxFuture<'static, Result<(), String>> {
        // `this.instances.get(name)?.oauth?.cancel(id)`: nothing to cancel.
        Box::pin(async { Ok(()) })
    }
    fn sign_out(&self, _server: &str) -> crate::plugin_host::BoxFuture<'static, Result<(), String>> {
        Box::pin(async { Err(OAUTH_NOT_CONFIGURED.to_owned()) })
    }
    fn restart(&self, server: &str) -> crate::plugin_host::BoxFuture<'static, Result<(), String>> {
        let manager = self.clone();
        let server = server.to_owned();
        // The manager's own `restart` (this trait's method would recurse).
        Box::pin(async move { super::manager::McpServerManager::restart(&manager, &server).await })
    }
}

fn running(phase: &str) -> bool {
    !matches!(phase, "authorized" | "cancelled" | "failed")
}

/// `ServerAccount`: one server's account as a connector account source.
pub struct ServerAccount {
    ctx: crate::plugin_host::Context,
    manager: std::sync::Arc<dyn AccountManager>,
    server: String,
    finished: std::sync::Mutex<Option<Value>>,
    listeners: std::sync::Mutex<Vec<(u64, std::sync::Arc<dyn Fn() + Send + Sync>)>>,
    next: std::sync::atomic::AtomicU64,
}

impl ServerAccount {
    pub fn new(ctx: &crate::plugin_host::Context, manager: std::sync::Arc<dyn AccountManager>, server: &str) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            ctx: ctx.clone(),
            manager,
            server: server.to_owned(),
            finished: std::sync::Mutex::default(),
            listeners: std::sync::Mutex::default(),
            next: std::sync::atomic::AtomicU64::new(0),
        })
    }

    /// `snapshot()`: the listed server, a running authorization as the
    /// operation, a finished one (or this page's own sign-out or restart)
    /// as the result.
    pub fn snapshot(&self) -> Value {
        let (account, attempt) = self.manager.view(&self.server);
        let mut view = Map::new();
        if let Some(account) = &account {
            view.insert("account".into(), account.to_json());
        }
        let finished = self.finished.lock().unwrap().clone();
        match attempt {
            None => {
                if let Some(result) = finished {
                    view.insert("result".into(), result);
                }
            }
            Some(attempt) if running(&attempt.phase) => {
                let mut operation = json!({"id": attempt.id, "kind": "connect", "phase": attempt.phase, "cancellable": true});
                if let Some(link) = attempt.authorization_url {
                    operation["authorizationUrl"] = json!(link);
                }
                view.insert("operation".into(), operation);
            }
            Some(attempt) => {
                let outcome = if attempt.phase == "authorized" { "succeeded".to_owned() } else { attempt.phase.clone() };
                view.insert("result".into(), finished.unwrap_or_else(|| json!({"id": attempt.id, "kind": "connect", "outcome": outcome})));
            }
        }
        Value::Object(view)
    }

    /// `observe(listener)`: called on this page's own finished operations
    /// and on `mcp-manager/status` for this server; returns the disposer.
    pub fn observe(self: &std::sync::Arc<Self>, listener: std::sync::Arc<dyn Fn() + Send + Sync>) -> Result<Box<dyn FnOnce() + Send>, String> {
        let id = self.next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.listeners.lock().unwrap().push((id, listener.clone()));
        let server = self.server.clone();
        let effect = self.ctx.on::<super::manager::StatusChanged>(std::sync::Arc::new(move |name: &str, _status: &Value| {
            if name == server {
                listener();
            }
        }))?;
        let me = std::sync::Arc::downgrade(self);
        Ok(Box::new(move || {
            if let Some(me) = me.upgrade() {
                me.listeners.lock().unwrap().retain(|(existing, _)| *existing != id);
            }
            effect.dispose();
        }))
    }

    /// `refresh()`: the view is always current.
    pub fn refresh(&self) {}

    /// `start(kind)`: the operation's id.
    pub async fn start(&self, kind: &str) -> Result<String, String> {
        match kind {
            "connect" => {
                *self.finished.lock().unwrap() = None;
                self.manager.start_authorization(&self.server).await
            }
            "sign-out" => {
                self.manager.sign_out(&self.server).await?;
                Ok(self.finish(kind))
            }
            "retry" => {
                self.manager.restart(&self.server).await?;
                Ok(self.finish(kind))
            }
            other => Err(format!("unknown account operation \"{other}\"")),
        }
    }

    /// `cancel(id)`.
    pub async fn cancel(&self, id: &str) -> Result<(), String> {
        self.manager.cancel_authorization(&self.server, id).await
    }

    fn finish(&self, kind: &str) -> String {
        let id = uuid::Uuid::new_v4().to_string();
        *self.finished.lock().unwrap() = Some(json!({"id": id, "kind": kind, "outcome": "succeeded"}));
        let listeners: Vec<_> = self.listeners.lock().unwrap().iter().map(|(_, listener)| listener.clone()).collect();
        for listener in listeners {
            listener();
        }
        id
    }
}

/// What `mcpAccounts.register({ server, packageName, copy })` hands the
/// connector account registry, without its source and `present` callback:
/// the key `mcp:<server>`, the package, the section copy and the operations.
pub fn registration(server: &str, package_name: Option<&str>, copy: &AccountCopy) -> Value {
    let mut out = Map::new();
    out.insert("key".into(), json!(format!("mcp:{server}")));
    if let Some(package) = package_name {
        out.insert("packageName".into(), json!(package));
    }
    out.insert("copy".into(), section_copy(copy));
    out.insert(
        "operations".into(),
        json!([
            {"kind": "connect", "notice": copy["notice"]["connected"]},
            {"kind": "sign-out", "notice": copy["notice"]["signedOut"]},
            {"kind": "retry"},
        ]),
    );
    Value::Object(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::mcp::client::generation::CloseResult;

    /// Displays recorded from the original `present` and `sectionCopy` under Node.
    const RECORDED: &str = include_str!("account_present.json");

    fn copy() -> Value {
        let t = |s: &str| json!({"en": s});
        json!({
            "title": t("T"), "connect": t("C"), "activation": {"title": t("AT"), "body": t("AB")},
            "detail": {"disconnected": t("dd"), "waitingBrowser": t("dw"), "authorizing": t("da"), "connecting": t("dc"), "connected": t("dk"), "rejected": t("dr"), "scope": t("ds")},
            "signOut": {"title": t("ST"), "body": t("SB")}, "notice": {"connected": t("NC"), "signedOut": t("NS")},
        })
    }

    fn status(json: &Value) -> ManagedStatus {
        let text = |key: &str| json[key].as_str().unwrap_or_default().to_owned();
        let closed = || CloseResult { close_confirmed: json["result"]["closeConfirmed"] == true, cleanup_error: None };
        match (json["state"].as_str().unwrap(), json["reason"].as_str()) {
            ("connected", _) => ManagedStatus::Client(Status::Connected { tool_count: 1, connected_at: 1.0 }),
            ("connecting", _) => ManagedStatus::Client(Status::Connecting { attempt: 0 }),
            ("reconnecting", _) => ManagedStatus::Client(Status::Reconnecting { attempt: 1, max_attempts: 3.0, next_retry_at_ms: 1.0, last_error: text("lastError") }),
            ("waiting-authorization", Some(reason)) => ManagedStatus::Client(Status::WaitingAuthorization { reason: reason.into(), last_error: text("lastError") }),
            ("closed", _) => ManagedStatus::Client(Status::Closed { result: closed() }),
            ("waiting-credentials", _) => ManagedStatus::Client(Status::WaitingCredentials { last_error: text("lastError") }),
            ("disabled", _) => ManagedStatus::Disabled,
            ("failed", Some("load")) => ManagedStatus::Load { last_error: text("lastError") },
            ("failed", Some("cleanup")) => ManagedStatus::Cleanup { result: closed() },
            ("failed", Some("gave-up")) => ManagedStatus::Client(Status::Failed { reason: "gave-up", last_error: Some(text("lastError")) }),
            other => panic!("{other:?}"),
        }
    }

    fn view(status: ManagedStatus) -> ServerView {
        ServerView { name: "s".into(), configured: true, status }
    }

    #[test]
    fn displays_match_the_recorded_present() {
        let recorded: Value = serde_json::from_str(RECORDED).unwrap();
        let cases = recorded["present"].as_array().unwrap();
        assert_eq!(cases.len(), 12);
        for case in cases {
            let display = present(Some(&view(status(&case["status"]))), None, &copy());
            assert_eq!(display.to_string(), case["display"].to_string(), "{}", case["status"]);
        }
        assert_eq!(present(None, None, &copy()).to_string(), recorded["checking"].to_string());
        let failed = AttemptView { id: "a".into(), phase: "failed".into(), authorization_url: None };
        let closed = view(ManagedStatus::Client(Status::Closed { result: CloseResult { close_confirmed: true, cleanup_error: None } }));
        assert_eq!(present(Some(&closed), Some(&failed), &copy()).to_string(), recorded["failedAttempt"].to_string());
        let waiting = AttemptView { id: "a".into(), phase: "waiting-browser".into(), authorization_url: None };
        let connecting = view(ManagedStatus::Client(Status::Connecting { attempt: 0 }));
        assert_eq!(present(Some(&connecting), Some(&waiting), &copy()).to_string(), recorded["waiting"].to_string());
        assert_eq!(section_copy(&copy()).to_string(), recorded["sectionCopy"].to_string());
    }

    #[test]
    fn every_key_ships_eight_languages() {
        let table: Map<String, Value> = serde_json::from_str(LOCALES).unwrap();
        assert_eq!(table.len(), 24);
        for (key, languages) in &table {
            let names: Vec<&String> = languages.as_object().unwrap().keys().collect();
            assert_eq!(names, ["en", "zh", "ja", "es", "fr", "de", "ru", "pt"], "{key}");
        }
        assert_eq!(text("action.retry")["zh"], "重试");
    }

    // ---- account.spec.ts: the account source over a manager stand-in ----

    #[derive(Default)]
    struct Fake {
        view: std::sync::Mutex<(Option<ServerView>, Option<AttemptView>)>,
        calls: std::sync::Mutex<Vec<String>>,
        start_error: std::sync::Mutex<Option<String>>,
        sign_out_error: std::sync::Mutex<Option<String>>,
    }

    impl AccountManager for Fake {
        fn view(&self, _server: &str) -> (Option<ServerView>, Option<AttemptView>) {
            self.view.lock().unwrap().clone()
        }
        fn start_authorization(&self, server: &str) -> crate::plugin_host::BoxFuture<'static, Result<String, String>> {
            self.calls.lock().unwrap().push(format!("startAuthorization {server}"));
            let error = self.start_error.lock().unwrap().take();
            Box::pin(async move { error.map_or(Ok("attempt-1".to_owned()), Err) })
        }
        fn cancel_authorization(&self, server: &str, id: &str) -> crate::plugin_host::BoxFuture<'static, Result<(), String>> {
            self.calls.lock().unwrap().push(format!("cancelAuthorization {server} {id}"));
            Box::pin(async { Ok(()) })
        }
        fn sign_out(&self, server: &str) -> crate::plugin_host::BoxFuture<'static, Result<(), String>> {
            self.calls.lock().unwrap().push(format!("signOut {server}"));
            let error = self.sign_out_error.lock().unwrap().take();
            Box::pin(async move { error.map_or(Ok(()), Err) })
        }
        fn restart(&self, server: &str) -> crate::plugin_host::BoxFuture<'static, Result<(), String>> {
            self.calls.lock().unwrap().push(format!("restart {server}"));
            Box::pin(async { Ok(()) })
        }
    }

    fn missing() -> ServerView {
        ServerView { name: "acme".into(), configured: true, status: ManagedStatus::Client(Status::Connecting { attempt: 0 }) }
    }

    fn attempt(phase: &str, url: Option<&str>) -> AttemptView {
        AttemptView { id: "attempt-1".into(), phase: phase.into(), authorization_url: url.map(str::to_owned) }
    }

    fn bench() -> (crate::plugin_host::Context, std::sync::Arc<Fake>, std::sync::Arc<ServerAccount>) {
        let ctx = crate::plugin_host::Root::new(crate::plugin_host::RootFacts {
            home: std::env::temp_dir(),
            cwd: String::new(),
            env: std::collections::HashMap::new(),
            platform: "linux",
            resolve_package: Box::new(|_| None),
        });
        let fake = std::sync::Arc::new(Fake::default());
        let account = ServerAccount::new(&ctx, fake.clone(), "acme");
        (ctx, fake, account)
    }

    fn block<T>(future: impl std::future::Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(future)
    }

    #[test]
    fn publishes_a_running_authorization_as_the_operation_and_a_finished_one_as_the_result() {
        let (_ctx, fake, account) = bench();
        assert_eq!(account.snapshot(), json!({}));
        *fake.view.lock().unwrap() = (Some(missing()), Some(attempt("waiting-browser", Some("https://acme.example/authorize"))));
        assert_eq!(
            account.snapshot()["operation"],
            json!({"id": "attempt-1", "kind": "connect", "phase": "waiting-browser", "cancellable": true, "authorizationUrl": "https://acme.example/authorize"})
        );
        *fake.view.lock().unwrap() = (Some(missing()), Some(attempt("exchanging", None)));
        assert_eq!(account.snapshot()["operation"], json!({"id": "attempt-1", "kind": "connect", "phase": "exchanging", "cancellable": true}));
        for (phase, outcome) in [("authorized", "succeeded"), ("cancelled", "cancelled"), ("failed", "failed")] {
            *fake.view.lock().unwrap() = (Some(missing()), Some(attempt(phase, None)));
            assert_eq!(account.snapshot()["result"], json!({"id": "attempt-1", "kind": "connect", "outcome": outcome}));
            assert!(account.snapshot().get("operation").is_none());
        }
    }

    #[test]
    fn starts_an_authorization_through_the_manager_and_answers_with_its_attempt_identity() {
        let (_ctx, fake, account) = bench();
        *fake.view.lock().unwrap() = (Some(missing()), None);
        assert_eq!(block(account.start("connect")).unwrap(), "attempt-1");
        *fake.start_error.lock().unwrap() = Some(OAUTH_NOT_CONFIGURED.into());
        assert!(block(account.start("connect")).unwrap_err().contains("OAuth is not configured"));
        block(account.cancel("attempt-1")).unwrap();
        account.refresh();
        assert_eq!(*fake.calls.lock().unwrap(), ["startAuthorization acme", "startAuthorization acme", "cancelAuthorization acme attempt-1"]);
    }

    #[test]
    fn reports_a_finished_sign_out_or_restart_as_its_own_result_until_the_next_authorization_starts() {
        let (_ctx, fake, account) = bench();
        *fake.view.lock().unwrap() = (Some(missing()), Some(attempt("authorized", None)));
        let changed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counter = changed.clone();
        let stop = account.observe(std::sync::Arc::new(move || { counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst); })).unwrap();
        let signed_out = block(account.start("sign-out")).unwrap();
        assert_eq!(changed.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert_eq!(account.snapshot()["result"], json!({"id": signed_out, "kind": "sign-out", "outcome": "succeeded"}));
        let restarted = block(account.start("retry")).unwrap();
        assert_eq!(account.snapshot()["result"], json!({"id": restarted, "kind": "retry", "outcome": "succeeded"}));
        *fake.view.lock().unwrap() = (Some(missing()), None);
        assert_eq!(account.snapshot()["result"], json!({"id": restarted, "kind": "retry", "outcome": "succeeded"}));
        block(account.start("connect")).unwrap();
        assert!(account.snapshot().get("result").is_none());
        *fake.sign_out_error.lock().unwrap() = Some("mcp-manager: server configuration changed before sign-out".into());
        assert!(block(account.start("sign-out")).unwrap_err().contains("configuration changed"));
        assert!(account.snapshot().get("result").is_none());
        stop();
        block(account.start("retry")).unwrap();
        assert_eq!(changed.load(std::sync::atomic::Ordering::SeqCst), 2);
        assert_eq!(fake.calls.lock().unwrap()[..3], ["signOut acme", "restart acme", "startAuthorization acme"]);
    }

    #[test]
    fn observes_status_changes_of_its_own_server_only_until_the_disposer_runs() {
        let (ctx, _fake, account) = bench();
        let changed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counter = changed.clone();
        let stop = account.observe(std::sync::Arc::new(move || { counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst); })).unwrap();
        let emit = |name: &str| {
            for listener in ctx.listeners::<crate::plugins::mcp::manager::StatusChanged>() {
                listener(name, &json!({"state": "disabled"}));
            }
        };
        emit("other");
        assert_eq!(changed.load(std::sync::atomic::Ordering::SeqCst), 0);
        emit("acme");
        assert_eq!(changed.load(std::sync::atomic::Ordering::SeqCst), 1);
        stop();
        emit("acme");
        assert_eq!(changed.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    /// registry.spec.ts: the registration carries the key, the bundle
    /// package when there is one, the section copy and the operations with
    /// the connector's notices.
    #[test]
    fn registration_carries_key_package_copy_and_operations() {
        let copy = copy();
        let registered = registration("acme", Some("@acme/connector"), &copy);
        assert_eq!(registered["key"], "mcp:acme");
        assert_eq!(registered["packageName"], "@acme/connector");
        assert_eq!(registered["copy"], section_copy(&copy));
        assert_eq!(
            registered["operations"],
            json!([{"kind": "connect", "notice": {"en": "NC"}}, {"kind": "sign-out", "notice": {"en": "NS"}}, {"kind": "retry"}])
        );
        assert!(registration("acme", None, &copy).get("packageName").is_none());
        assert_eq!(registration("acme", None, &copy).as_object().unwrap().keys().collect::<Vec<_>>(), ["key", "copy", "operations"]);
    }
}

