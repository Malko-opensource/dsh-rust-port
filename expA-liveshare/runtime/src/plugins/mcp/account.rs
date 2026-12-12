//! `mcp-account` (packages/mcp/mcp-account), view and locale logic only:
//! what a connector's account section shows for one managed server
//! (`present`), the section's fixed text (`sectionCopy`), and the shared copy
//! in every shipped language (`text`). The `mcpAccounts` service itself needs
//! the `connectorAccounts` registry and OAuth, neither of which this runtime
//! has; it is not mounted.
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
        let failed = AttemptView { id: "a".into(), phase: "failed".into() };
        let closed = view(ManagedStatus::Client(Status::Closed { result: CloseResult { close_confirmed: true, cleanup_error: None } }));
        assert_eq!(present(Some(&closed), Some(&failed), &copy()).to_string(), recorded["failedAttempt"].to_string());
        let waiting = AttemptView { id: "a".into(), phase: "waiting-browser".into() };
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
}
