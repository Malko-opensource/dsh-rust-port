//! `@deepseek-ai/dsh-action-cards` (packages/interaction/action-cards,
//! pinned 841f76d): optional action cards below an answer — the skill switch
//! (`config.enabled`), card state (a Session projection), registered kinds,
//! user actions (`act` Remote) and the status notice before each step.
//!
//! Known differences: `enabled` is read when the plugin applies (no
//! `loader/volatile-update` in the port); without a `remoteAccess` service
//! a `global` verb is allowed (the local owner's connection).
pub mod fence;
pub mod projection;

use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepDecision, PreStepNext};
use crate::plugin_host::registries::projections::{ProjectionHandle, SessionProjections};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context, Effect, ServiceBridge};
use projection::{ActionCardProjection, ActionCardState};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

pub const PACKAGE: &str = "@deepseek-ai/dsh-action-cards";
const DISMISS: &str = "dismiss";
const STATUS_PREAMBLE: &str = "Latest status of action cards from user actions and background work. These are status facts, not a request to start or retry work. Use these receipts instead of the earlier proposal when describing progress.";
const STATUS_CLOSING: &str = "Continue with the user’s current request.";

/// Shared checks one user action requires (`ActionCardVerb`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Verb {
    pub global: bool,
    pub writes: bool,
}

/// The host half of one action kind (`ActionCardKind`), with its details
/// validation built in: `validate` returns the parsed details or `None`.
pub trait ActionCardKind: Send + Sync {
    fn action(&self) -> &str;
    fn validate(&self, details: &Value) -> Option<Value>;
    fn verbs(&self) -> Vec<(String, Verb)>;
    fn open_phases(&self) -> Vec<String> {
        Vec::new()
    }
    fn status_guidance(&self) -> Option<String> {
        None
    }
    fn status_fields(&self) -> Option<Vec<String>> {
        None
    }
    fn dismissal(&self, _proposal: &Value, _payload: Option<&Value>) -> Option<Value> {
        None
    }
    /// `reconcile`, when the kind keeps state outside the Session.
    fn reconcile(&self, _agent: AgentRef, _proposal: Value) -> Option<BoxFuture<'static, Result<(), String>>> {
        None
    }
    /// `act`: the result, or the rejection the original's promise rejects with.
    fn act(&self, agent: AgentRef, proposal: Value, verb: String, payload: Option<Value>) -> BoxFuture<'static, Result<Value, String>>;
}

fn refused(reason: &str) -> Value {
    json!({"status": "refused", "reason": reason})
}

/// The proposal with its details replaced by the validated ones (`typed`).
fn typed(kind: &dyn ActionCardKind, proposal: &Value) -> Option<Value> {
    let details = kind.validate(&proposal["details"])?;
    let mut card = proposal.clone();
    card["details"] = details;
    Some(card)
}

/// The `actionCards` service.
pub struct ActionCards {
    ctx: Context,
    enabled: bool,
    projection: ProjectionHandle<ActionCardProjection>,
    kinds: Mutex<HashMap<String, Arc<dyn ActionCardKind>>>,
    retired: Mutex<HashSet<String>>,
    actions: Mutex<HashMap<String, watch::Receiver<Option<Result<Value, String>>>>>,
    closing: Mutex<bool>,
}

impl ActionCards {
    /// Whether the skills that offer cards are listed (`config.enabled`).
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    fn is_live_root(&self, agent: &AgentRef) -> bool {
        let live = self
            .ctx
            .get::<crate::plugins::agent_loop::Agents>("agents")
            .and_then(|agents| agents.get(&agent.id()))
            .is_some_and(|live| std::ptr::addr_eq(Arc::as_ptr(&live), Arc::as_ptr(agent)));
        live && agent.header()["origin"] != "subagent"
    }

    /// `isPluginStopping(owner, draining)`: the fiber or an ancestor is
    /// disposed or unloading (a parent's disposal begins before this
    /// plugin's own effects run), else whether the drain has begun.
    fn is_stopping(&self) -> bool {
        use crate::plugin_host::FiberState;
        let mut fiber = Some(self.ctx.fiber().clone());
        while let Some(current) = fiber {
            if matches!(current.state(), FiberState::Disposed | FiberState::Unloading) {
                return true;
            }
            fiber = current.parent();
        }
        *self.closing.lock().unwrap()
    }

    /// `register(kind)` for the life of `ctx`'s fiber.
    pub fn register(self: &Arc<Self>, ctx: &Context, kind: Arc<dyn ActionCardKind>) -> Result<Effect, String> {
        let action = kind.action().to_owned();
        {
            let mut kinds = self.kinds.lock().unwrap();
            if kinds.contains_key(&action) {
                return Err(format!("action-cards: action \"{action}\" is already registered"));
            }
            kinds.insert(action.clone(), kind);
        }
        let service = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(service) = service.upgrade() {
                service.kinds.lock().unwrap().remove(&action);
                service.retired.lock().unwrap().insert(action);
            }
        })
    }

    /// `record(agent, decision)`.
    pub fn record(&self, agent: &AgentRef, decision: Value) -> Result<(), String> {
        let action = decision["action"].as_str().unwrap_or_default();
        if !self.kinds.lock().unwrap().contains_key(action) && !self.retired.lock().unwrap().contains(action) {
            return Err(format!("action-cards: cannot record a decision for unregistered action \"{action}\""));
        }
        agent.append("action-cards/decision", decision, None, false).map(|_| ())
    }

    /// `view(session)`.
    pub fn view(&self, agent: &AgentRef) -> Value {
        self.projection.state_of(agent.as_ref()).view()
    }

    fn state(&self, agent: &AgentRef) -> ActionCardState {
        self.projection.state_of(agent.as_ref())
    }

    /// `act(agent, cardId, verb, payload)`.
    pub async fn act(self: &Arc<Self>, agent: AgentRef, card_id: &str, verb: &str, payload: Option<Value>) -> Result<Value, String> {
        if self.is_stopping() {
            return Ok(refused("closing"));
        }
        if !self.is_live_root(&agent) {
            return Ok(refused("not-live-root"));
        }
        let Some(proposal) = self.state(&agent).proposals.get(card_id).cloned() else { return Ok(refused("unknown")) };
        let kind = self.kinds.lock().unwrap().get(proposal["action"].as_str().unwrap_or_default()).cloned();
        if verb == DISMISS {
            let service = self.clone();
            let agent2 = agent.clone();
            return self.coalesce(&agent, card_id, Box::pin(async move { service.dismiss(agent2, kind, proposal, payload).await })).await;
        }
        let policy = kind.as_ref().and_then(|kind| kind.verbs().into_iter().find(|(name, _)| name == verb).map(|(_, v)| v));
        let (Some(kind), Some(policy)) = (kind, policy) else { return Ok(refused("unavailable")) };
        if policy.global {
            if let Some(access) = self.ctx.bridge("remoteAccess") {
                let allowed = access.call(self.ctx.clone(), "allows".into(), vec![json!({"kind": "global"})]).await;
                if allowed.ok().and_then(|v| v.as_bool()) != Some(true) {
                    return Ok(refused("access-denied"));
                }
            }
        }
        let service = self.clone();
        let agent2 = agent.clone();
        let verb = verb.to_owned();
        self.coalesce(&agent, card_id, Box::pin(async move { service.perform(agent2, kind, proposal, verb, policy, payload).await })).await
    }

    /// One operation per card until it settles.
    async fn coalesce(&self, agent: &AgentRef, card_id: &str, run: BoxFuture<'static, Result<Value, String>>) -> Result<Value, String> {
        let key = serde_json::to_string(&json!([agent.id(), card_id])).unwrap_or_default();
        let existing = self.actions.lock().unwrap().get(&key).cloned();
        if let Some(mut existing) = existing {
            return existing.wait_for(Option::is_some).await.ok().and_then(|v| v.clone()).unwrap_or_else(|| Ok(refused("closing")));
        }
        let (tx, rx) = watch::channel(None);
        self.actions.lock().unwrap().insert(key.clone(), rx);
        let result = run.await;
        let _ = tx.send(Some(result.clone()));
        self.actions.lock().unwrap().remove(&key);
        result
    }

    async fn reconciled(&self, agent: &AgentRef, kind: &Arc<dyn ActionCardKind>, proposal: &Value, verb: &str) -> Option<Value> {
        let card = typed(kind.as_ref(), proposal)?;
        let reconcile = kind.reconcile(agent.clone(), card)?;
        if let Err(error) = reconcile.await {
            self.ctx.warn(format!("Cannot reconcile action card {} before {verb}: {error}", proposal["cardId"].as_str().unwrap_or_default()));
            return Some(refused("unavailable"));
        }
        (!self.is_live_root(agent)).then(|| refused("not-live-root"))
    }

    async fn dismiss(&self, agent: AgentRef, kind: Option<Arc<dyn ActionCardKind>>, proposal: Value, payload: Option<Value>) -> Result<Value, String> {
        if let Some(kind) = &kind {
            if let Some(refusal) = self.reconciled(&agent, kind, &proposal, DISMISS).await {
                return Ok(refusal);
            }
        }
        let card_id = proposal["cardId"].as_str().unwrap_or_default().to_owned();
        if let Some(decision) = self.state(&agent).decisions.get(&card_id).cloned() {
            let phase = decision["phase"].as_str().unwrap_or_default().to_owned();
            if phase == "dismissed" || !kind.as_ref().is_some_and(|k| k.open_phases().contains(&phase)) {
                return Ok(json!({"status": "settled", "decision": decision}));
            }
        }
        let data = kind.as_ref().and_then(|kind| typed(kind.as_ref(), &proposal).and_then(|card| kind.dismissal(&card, payload.as_ref())));
        let mut dismissed = Map::new();
        dismissed.insert("cardId".into(), json!(card_id));
        dismissed.insert("action".into(), proposal["action"].clone());
        dismissed.insert("phase".into(), json!("dismissed"));
        if let Some(data) = data {
            dismissed.insert("data".into(), data);
        }
        let dismissed = Value::Object(dismissed);
        agent.append("action-cards/decision", dismissed.clone(), None, false)?;
        Ok(json!({"status": "settled", "decision": dismissed}))
    }

    async fn perform(&self, agent: AgentRef, kind: Arc<dyn ActionCardKind>, proposal: Value, verb: String, policy: Verb, payload: Option<Value>) -> Result<Value, String> {
        if let Some(refusal) = self.reconciled(&agent, &kind, &proposal, &verb).await {
            return Ok(refusal);
        }
        let card_id = proposal["cardId"].as_str().unwrap_or_default();
        if let Some(decision) = self.state(&agent).decisions.get(card_id).cloned() {
            if decision["phase"] == "dismissed" {
                return Ok(json!({"status": "settled", "decision": decision}));
            }
        }
        if policy.writes {
            if let Some(sandbox) = self.ctx.get::<crate::plugins::permissions::sandbox_policy::SandboxPolicyService>("sandboxPolicy") {
                // A policy that cannot resolve rejects the action, as `resolve` throws in the original.
                if sandbox.resolve(Some(&agent), None).map_err(|e| e.message.clone())?.mode.as_str() == "read-only" {
                    return Ok(refused("read-only"));
                }
            }
        }
        match typed(kind.as_ref(), &proposal) {
            Some(card) => kind.act(agent, card, verb, payload).await,
            None => Ok(refused("unavailable")),
        }
    }

    /// The status notice of decisions not yet reported, if any.
    fn status_notice(&self, agent: &AgentRef) -> Option<Value> {
        let state = self.state(agent);
        if state.pending_status.is_empty() {
            return None;
        }
        let kinds = self.kinds.lock().unwrap();
        let receipts: Vec<&Value> =
            state.decisions.values().filter(|receipt| state.pending_status.contains_key(receipt["cardId"].as_str().unwrap_or_default())).collect();
        let mut guidance: Vec<String> = Vec::new();
        for receipt in &receipts {
            if let Some(text) = kinds.get(receipt["action"].as_str().unwrap_or_default()).and_then(|k| k.status_guidance()) {
                if !guidance.contains(&text) {
                    guidance.push(text);
                }
            }
        }
        let updates: Vec<Value> = receipts
            .iter()
            .map(|receipt| {
                let fields = kinds.get(receipt["action"].as_str().unwrap_or_default()).and_then(|k| k.status_fields());
                let data = match (receipt.get("data"), fields) {
                    (Some(Value::Object(data)), Some(fields)) => {
                        Some(Value::Object(data.iter().filter(|(k, _)| fields.contains(k)).map(|(k, v)| (k.clone(), v.clone())).collect()))
                    }
                    (data, _) => data.cloned(),
                };
                let mut update = Map::new();
                update.insert("action".into(), receipt["action"].clone());
                if let Some(title) = state.proposals.get(receipt["cardId"].as_str().unwrap_or_default()).and_then(|p| p.get("title")) {
                    update.insert("title".into(), title.clone());
                }
                update.insert("phase".into(), receipt["phase"].clone());
                if let Some(data) = data {
                    update.insert("data".into(), data);
                }
                Value::Object(update)
            })
            .collect();
        let through = state.pending_status.values().filter_map(Value::as_f64).fold(f64::MIN, f64::max);
        let text = std::iter::once(STATUS_PREAMBLE.to_owned()).chain(guidance).chain(std::iter::once(STATUS_CLOSING.to_owned())).collect::<Vec<_>>().join(" ")
            + "\n"
            + &Value::Array(updates).to_string();
        // `createUserMessage({ source, content })`.
        Some(json!({
            "content": [{"type": "text", "text": text}],
            "source": {"kind": "action-cards", "through": through, "form": "notice", "summary": "Action card status updated"},
            "role": "user",
            "id": crate::plugins::new_id(),
        }))
    }
}

struct Bridge(std::sync::Weak<ActionCards>);

impl ServiceBridge for Bridge {
    fn call(&self, _caller: Context, method: String, args: Vec<Value>) -> BoxFuture<'static, Result<Value, String>> {
        let service = self.0.upgrade();
        Box::pin(async move {
            let service = service.ok_or("the action cards service is disposed")?;
            match method.as_str() {
                "act" => {
                    let session = args.first().and_then(Value::as_str).ok_or("act: argument 0 must be a session id")?;
                    let agents = service.ctx.get::<crate::plugins::agent_loop::Agents>("agents").ok_or("the agents service is unavailable")?;
                    let Some(agent) = agents.get(session) else { return Ok(refused("not-live-root")) };
                    let agent: AgentRef = agent;
                    let card = args.get(1).and_then(Value::as_str).unwrap_or_default().to_owned();
                    let verb = args.get(2).and_then(Value::as_str).unwrap_or_default().to_owned();
                    service.act(agent, &card, &verb, args.get(3).cloned().filter(|p| !p.is_null())).await
                }
                other => Err(format!("{other}() is not available to JavaScript plugins")),
            }
        })
    }
}

struct ActionCardsPlugin;

impl Plugin for ActionCardsPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents", "sessionProjections"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let projections = ctx.get::<SessionProjections>("sessionProjections").ok_or("the sessionProjections service is unavailable")?;
        let projection = projections.register(ctx, ActionCardProjection)?;
        let enabled = config.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        let service = Arc::new(ActionCards {
            ctx: ctx.clone(),
            enabled,
            projection,
            kinds: Mutex::default(),
            retired: Mutex::default(),
            actions: Mutex::default(),
            closing: Mutex::new(false),
        });
        let listener = Arc::downgrade(&service);
        ctx.on_prepend::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
            let service = listener.upgrade();
            Box::pin(async move {
                let decision = next().await?;
                let PreStepDecision::Enter { mut messages } = decision else { return Ok(decision) };
                let Some(service) = service else { return Ok(PreStepDecision::Enter { messages }) };
                if *input.signal.borrow() || service.is_stopping() {
                    return Ok(PreStepDecision::Enter { messages });
                }
                if let Some(notice) = service.status_notice(&input.agent) {
                    messages.push(notice);
                }
                Ok(PreStepDecision::Enter { messages })
            })
        }))?;
        let draining = Arc::downgrade(&service);
        ctx.effect_async(move || {
            Box::pin(async move {
                let Some(service) = draining.upgrade() else { return };
                *service.closing.lock().unwrap() = true;
                let pending: Vec<_> = service.actions.lock().unwrap().values().cloned().collect();
                for mut action in pending {
                    let _ = action.wait_for(Option::is_some).await;
                }
            })
        })?;
        ctx.provide("actionCards", service.clone(), Some(Arc::new(Bridge(Arc::downgrade(&service)))))?;
        Ok(())
    }
}

pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == PACKAGE).then(|| Arc::new(ActionCardsPlugin) as Arc<dyn Plugin>)
}

#[cfg(test)]
mod tests;
