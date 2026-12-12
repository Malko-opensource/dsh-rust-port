//! Port of `@deepseek-ai/dsh-webhook` (`packages/experimental/webhook`): delivery validation,
//! the rule runtime ([`WebhookRuntime`]: registration, kind routing, invocation of the rule
//! callbacks, Session creation from their results through an injected [`SessionStarter`],
//! abort-and-drain on disposal, and the invocation log lines), and Session request resolution
//! with the default model taken from the starter. The Session creation steps themselves
//! (agent presets, workspace attach, permission preset, title, first user message, rollback)
//! belong to the host's [`SessionStarter`]; [`session_steps`] names that sequence.

use serde_json::{Map, Value};

/// A verified delivery (`VerifiedWebhookDelivery`).
#[derive(Clone, Debug, PartialEq)]
pub struct VerifiedWebhookDelivery {
    pub kind: String,
    pub source: String,
    pub delivery_id: String,
    pub event: Value,
    pub received_at: f64,
}

/// `text.trim() === ''` with ECMAScript's whitespace and line terminators.
fn blank(text: &str) -> bool {
    text.chars().all(|c| {
        matches!(
            c,
            '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                ..='\u{200a}'
                    | '\u{2028}'
                    | '\u{2029}'
                    | '\u{202f}'
                    | '\u{205f}'
                    | '\u{3000}'
                    | '\u{feff}'
        )
    })
}

fn lossless(value: &Value) -> bool {
    match value {
        Value::Number(n) => n
            .as_f64()
            .is_some_and(|f| f.is_finite() && !(f == 0.0 && f.is_sign_negative())),
        Value::Array(items) => items.iter().all(lossless),
        Value::Object(map) => map.values().all(lossless),
        _ => true,
    }
}

/// `snapshotDelivery`: the checks and their `TypeError` messages.
pub fn check_delivery(delivery: &VerifiedWebhookDelivery) -> Result<(), String> {
    if blank(&delivery.kind) {
        return Err("webhook delivery kind must be a non-empty string".into());
    }
    if blank(&delivery.source) {
        return Err("webhook delivery source must be a non-empty string".into());
    }
    if blank(&delivery.delivery_id) {
        return Err("webhook delivery id must be a non-empty string".into());
    }
    let at = delivery.received_at;
    if !(at.is_finite() && at.trunc() == at && at.abs() <= 9_007_199_254_740_991.0) || at < 0.0 {
        return Err("webhook delivery receivedAt must be a non-negative safe integer".into());
    }
    if !lossless(&delivery.event) {
        return Err("webhook delivery must be lossless JSON".into());
    }
    Ok(())
}

/// The rule registry of `WebhookRuntime`. Rule callbacks stay with the host; the registry
/// keeps ids and kinds in registration order.
#[derive(Debug, Default)]
pub struct WebhookRules {
    rules: Vec<(String, String, u64)>,
    next: u64,
    closing: bool,
}

/// Names one registration of [`WebhookRules`]; disposing it never removes a later rule that reuses the id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuleToken(u64);

impl WebhookRules {
    /// `register(rule)`.
    pub fn register(&mut self, id: &str, kind: &str) -> Result<RuleToken, String> {
        if self.closing {
            return Err("webhook runtime is closing".into());
        }
        if blank(id) {
            return Err("webhook rule id must be a non-empty string".into());
        }
        if blank(kind) {
            return Err(format!(
                "webhook rule \"{id}\" kind must be a non-empty string"
            ));
        }
        if self.rules.iter().any(|(r, _, _)| r == id) {
            return Err(format!("webhook rule \"{id}\" is already registered"));
        }
        self.next += 1;
        self.rules
            .push((id.to_string(), kind.to_string(), self.next));
        Ok(RuleToken(self.next))
    }

    /// The disposer of one registration.
    pub fn unregister(&mut self, token: RuleToken) {
        self.rules.retain(|(_, _, t)| *t != token.0);
    }

    /// Service disposal.
    pub fn close(&mut self) {
        self.closing = true;
        self.rules.clear();
    }

    /// `dispatch(delivery)`: the ids of the rules to invoke, in registration order.
    pub fn dispatch(&self, delivery: &VerifiedWebhookDelivery) -> Result<Vec<String>, String> {
        if self.closing {
            return Err("webhook runtime is closing".into());
        }
        check_delivery(delivery)?;
        Ok(self
            .rules
            .iter()
            .filter(|(_, kind, _)| *kind == delivery.kind)
            .map(|(id, _, _)| id.clone())
            .collect())
    }
}

/// The log prefix of one invocation: `webhook: provider=".." source=".." delivery=".." rule=".."`.
pub fn invocation_label(delivery: &VerifiedWebhookDelivery, rule_id: &str) -> String {
    let q = |s: &str| serde_json::to_string(s).expect("string");
    format!(
        "webhook: provider={} source={} delivery={} rule={}",
        q(&delivery.kind),
        q(&delivery.source),
        q(&delivery.delivery_id),
        q(rule_id)
    )
}

/// `ResolvedWebhookSessionRequest`.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSessionRequest {
    pub workspace_path: String,
    pub title: String,
    pub prompt: String,
    pub agent_preset: String,
    pub permission_preset: String,
    /// The initial Agent options: the request's `model` (`provider`, `model`, optional `maxTokens`), or a copy of
    /// the default model selection when the request names none.
    pub agent_options: Value,
}

fn required(record: &Map<String, Value>, field: &str, prefix: &str) -> Result<String, String> {
    match record.get(field) {
        Some(Value::String(s)) if !blank(s) => Ok(s.clone()),
        _ => Err(format!(
            "webhook Session request {prefix}{field} must be a non-empty string"
        )),
    }
}

/// `resolveRequest`: validate a rule's result. `is_absolute` is `path.isAbsolute` of the host;
/// `default_model` is `ctx.agentDefaultModel.currentSelection()`, read only when the request
/// names no model.
pub fn resolve_request(
    input: &Value,
    is_absolute: impl Fn(&str) -> bool,
    default_model: &dyn Fn() -> Value,
) -> Result<ResolvedSessionRequest, String> {
    let Value::Object(record) = input else {
        return Err("webhook rule result must be null or a Session request object".into());
    };
    let workspace_path = required(record, "workspacePath", "")?;
    if !is_absolute(&workspace_path) {
        return Err(format!(
            "webhook Session request workspacePath must be absolute, got {}",
            serde_json::to_string(&workspace_path).expect("string")
        ));
    }
    let title = required(record, "title", "")?;
    let prompt = required(record, "prompt", "")?;
    let agent_preset = required(record, "agentPreset", "")?;
    let permission_preset = required(record, "permissionPreset", "")?;
    let agent_options =
        match record.get("model") {
            None => match default_model() {
                Value::Object(selection) => Value::Object(selection),
                _ => Value::Object(Map::new()),
            },
            Some(Value::Object(model)) => {
                // `requiredString(modelRecord, 'provider')` names the field without the `model.` prefix.
                let provider = required(model, "provider", "")?;
                let model_id = required(model, "model", "")?;
                let mut options = Map::new();
                options.insert("provider".into(), Value::String(provider));
                options.insert("model".into(), Value::String(model_id));
                match model.get("maxTokens") {
                    None => {}
                    Some(Value::Number(n))
                        if n.as_f64().is_some_and(|f| {
                            f.trunc() == f && f > 0.0 && f <= 9_007_199_254_740_991.0
                        }) =>
                    {
                        options.insert("maxTokens".into(), Value::Number(n.clone()));
                    }
                    Some(_) => return Err(
                        "webhook Session request model.maxTokens must be a positive safe integer"
                            .into(),
                    ),
                }
                Value::Object(options)
            }
            Some(_) => return Err("webhook Session request model must be an object".into()),
        };
    Ok(ResolvedSessionRequest {
        workspace_path,
        title,
        prompt,
        agent_preset,
        permission_preset,
        agent_options,
    })
}

/// The host steps of `createWebhookSession`, in order, with the abort checks between them.
pub fn session_steps() -> &'static [&'static str] {
    &[
        "permissionPresets.resolve(permissionPreset)",
        "agentPresets.resolve(agentPreset) and acquireScope(preset.id)",
        "workspaceRegistry.create(workspacePath)",
        "agents.create({ sessionId: 'webhook-' + randomUUID(), meta: { cwd, agentPreset }, agentOptions, setup: agentPresets.mount })",
        "workspace.attachSession(sessionId)",
        "permissionPresets.set(session, permissionPreset)",
        "sessionTitle.rename(session, title)",
        "agent.followup(user message: prompt, source { kind: 'webhook', provider, source, deliveryId, ruleId, form: 'notice', summary: '<kind> webhook handled by <ruleId>' })",
        "on failure: detachSession if attached, then handle.dispose(), logging 'webhook: <subject> rollback failed: <chain>'",
    ]
}

mod runtime;
pub use runtime::{AbortSignal, LogLevel, RuleDisposer, RuleRun, SessionStarter, WebhookRuntime};

#[cfg(test)]
mod tests;
