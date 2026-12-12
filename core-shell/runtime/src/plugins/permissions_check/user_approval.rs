// CHECK-CRATE OVERRIDE (core-shell only): shared user_approval.rs with the ToolApproval::request
// signature spine changed (Result<&str, String>); drop once permissions updates the shared file.
//! `@deepseek-ai/dsh-user-approval` (packages/interaction/user-approval): the
//! `approval` service — one-shot permission questions dispatched to composed
//! answerers over the `approval/request` waterfall, the per-session
//! `approval/policy` override applied BEFORE any answerer, the
//! `approval/asked` + `approval/decided` audit pair, and the
//! `approval:policy` runtime context.
use super::session_log::{self, Fold};
use super::JsCall;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::system_prompt::{
    AssembleContext, PromptContext, SystemPrompt, Text,
};
use crate::plugin_host::registries::tools::{ToolApproval, ToolExecution, Tools};
use crate::plugin_host::registries::{aborted, AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, Event, ServiceBridge};
use crate::plugins::core::context_order;
use serde_json::{json, Map, Value};
use std::sync::{Arc, Weak};

pub const PACKAGE: &str = "@deepseek-ai/dsh-user-approval";

/// Closed approval outcomes (`ApprovalOutcome`); `AllowedOnce` is the only grant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalOutcome {
    AllowedOnce,
    Rejected,
    Cancelled,
    Unavailable,
}

impl ApprovalOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AllowedOnce => "allowed-once",
            Self::Rejected => "rejected",
            Self::Cancelled => "cancelled",
            Self::Unavailable => "unavailable",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "allowed-once" => Some(Self::AllowedOnce),
            "rejected" => Some(Self::Rejected),
            "cancelled" => Some(Self::Cancelled),
            "unavailable" => Some(Self::Unavailable),
            _ => None,
        }
    }

    /// The service's normalization of an untrusted answer: a value outside
    /// the vocabulary fails closed to `Unavailable`.
    pub fn normalize(value: &Value) -> Self {
        value.as_str().and_then(Self::parse).unwrap_or(Self::Unavailable)
    }
}

/// A session's approval policy (`ApprovalPolicy`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalPolicy {
    /// Delegate to the composed answerers; none composed fails closed.
    Ask,
    /// Never prompt: every ask resolves `rejected`.
    Never,
}

/// Every policy, for advertisement (`APPROVAL_POLICIES`).
pub const APPROVAL_POLICIES: [ApprovalPolicy; 2] = [ApprovalPolicy::Ask, ApprovalPolicy::Never];

impl ApprovalPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Never => "never",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "ask" => Some(Self::Ask),
            "never" => Some(Self::Never),
            _ => None,
        }
    }

    /// The model-facing name used in switch notices (`POLICY_NOTICE_NAMES`).
    fn notice_name(self) -> &'static str {
        match self {
            Self::Ask => "ask the user for approval",
            Self::Never => "never ask the user for approval",
        }
    }
}

const NEVER_SENTENCE: &str = "Approval prompts are disabled in this session: actions that require approval are rejected automatically \u{2014} do not request sandbox escalation (do not set `sandbox_permissions`).";
const ASK_SENTENCE: &str = "Approval prompts are enabled in this session: operations that require approval may ask through the configured answerers; without an available answerer, the request fails closed.";

const OUTSIDE_TURN: &str = "approval.request() outside an open turn: the approval/asked + approval/decided audit pair must be turn-enclosed (a bare event between turns is crash-tail garbage on reload). Ask from inside the turn that needs the decision.";

/// `setApprovalPolicy(session, policy)`: the sole durable representation of
/// a session override — one `approval/policy` event.
pub fn set_approval_policy(session: &AgentRef, policy: ApprovalPolicy) -> Result<u64, String> {
    session.append("approval/policy", json!({"policy": policy.as_str()}), None, false)
}

/// The `approvalState` unit: the current override and whether a turn is open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ApprovalState {
    pub policy: Option<ApprovalPolicy>,
    pub turn_open: bool,
}

pub(crate) struct ApprovalStateFold;

impl Fold for ApprovalStateFold {
    type State = ApprovalState;
    const KINDS: &'static [&'static str] = &["approval/policy", "turn/start", "turn/end"];
    fn apply(state: &mut ApprovalState, event: &Value) {
        match event["type"].as_str() {
            Some("approval/policy") => {
                if let Some(policy) = event["data"]["policy"].as_str().and_then(ApprovalPolicy::parse)
                {
                    state.policy = Some(policy);
                }
            }
            Some("turn/start") => state.turn_open = true,
            Some("turn/end") => state.turn_open = false,
            _ => {}
        }
    }
}

/// One readonly same-process permission question (`ApprovalRequest`).
#[derive(Clone)]
pub struct ApprovalRequest {
    /// The agent on whose behalf the question is asked; receives the audit pair.
    pub agent: AgentRef,
    /// The tool the question is about.
    pub tool_name: String,
    /// The exact tool call being decided, when the asker has one.
    pub call_id: Option<String>,
    /// The asker's human-readable explanation.
    pub reason: Option<String>,
    /// Localized presentation (`en` first); never persisted.
    pub display_reason: Option<Vec<(String, String)>>,
    /// Aborting withdraws the question: the request settles `Cancelled`.
    pub signal: Option<Signal>,
}

impl ApprovalRequest {
    /// The client-safe payload of the waterfall (`ApprovalRequestEvent`) as JSON.
    pub fn to_json(&self) -> Value {
        let mut out = Map::new();
        out.insert("sessionId".into(), self.agent.id().into());
        out.insert("toolName".into(), self.tool_name.clone().into());
        if let Some(call_id) = &self.call_id {
            out.insert("callId".into(), call_id.clone().into());
        }
        if let Some(reason) = &self.reason {
            out.insert("reason".into(), reason.clone().into());
        }
        if let Some(display) = &self.display_reason {
            let map: Map<String, Value> = display
                .iter()
                .map(|(locale, text)| (locale.clone(), text.clone().into()))
                .collect();
            out.insert("displayReason".into(), Value::Object(map));
        }
        Value::Object(out)
    }
}

/// The rest of the answerer chain; the innermost link fails closed.
pub type ApprovalNext =
    Box<dyn FnOnce() -> BoxFuture<'static, Result<ApprovalOutcome, String>> + Send>;

/// `approval/request` (waterfall): return an outcome to claim the request or
/// call `next()` to delegate. An `Err` or a panic fails the question closed.
pub struct ApprovalRequestEvent;
impl Event for ApprovalRequestEvent {
    const NAME: &'static str = "approval/request";
    type Listener = dyn Fn(Arc<ApprovalRequest>, ApprovalNext) -> BoxFuture<'static, Result<ApprovalOutcome, String>>
        + Send
        + Sync;
}

/// Compose the waterfall around the fail-closed default: the first listener
/// is outermost.
fn chain(
    listeners: Vec<Arc<<ApprovalRequestEvent as Event>::Listener>>,
    request: Arc<ApprovalRequest>,
) -> BoxFuture<'static, Result<ApprovalOutcome, String>> {
    let mut next: ApprovalNext = Box::new(|| Box::pin(async { Ok(ApprovalOutcome::Unavailable) }));
    for listener in listeners.into_iter().rev() {
        let request = request.clone();
        let rest = next;
        next = Box::new(move || listener(request, rest));
    }
    next()
}

/// The `approval` service.
pub struct ApprovalService {
    ctx: Context,
    /// The configured default policy (`config.policy`).
    pub policy: ApprovalPolicy,
}

impl ApprovalService {
    /// The effective policy: the session override, else the configured default.
    pub fn effective_policy(&self, session: &AgentRef) -> Result<ApprovalPolicy, String> {
        Ok(self.state(session)?.policy.unwrap_or(self.policy))
    }

    /// The session override without the configured default (`overrideOf`):
    /// `Ok(None)` when the log records none, `Err` when it is unreadable.
    pub fn override_of(&self, session: &AgentRef) -> Result<Option<ApprovalPolicy>, String> {
        Ok(self.state(session)?.policy)
    }

    fn state(&self, session: &AgentRef) -> Result<ApprovalState, String> {
        session_log::fold::<ApprovalStateFold>(session.as_ref())
    }

    /// An owned copy for work that outlives the caller's borrow.
    fn detached(&self) -> ApprovalService {
        ApprovalService {
            ctx: self.ctx.clone(),
            policy: self.policy,
        }
    }

    /// Switch one live agent's policy and queue the transition notice for its
    /// next model step (`setPolicy`); selecting the effective policy again
    /// writes nothing.
    pub fn set_policy(&self, agent: &AgentRef, policy: ApprovalPolicy) -> Result<(), String> {
        let previous = self.effective_policy(agent)?;
        if previous == policy {
            return Ok(());
        }
        set_approval_policy(agent, policy)?;
        agent.inject(json!({
            "content": [{"type": "text", "text": format!(
                "The user changed the approval policy from \"{}\" to \"{}\".",
                previous.notice_name(),
                policy.notice_name()
            )}],
            "source": {"kind": "user-approval"},
            "role": "user",
            "id": crate::plugins::new_id(),
        }))
    }

    /// Ask the composed answerers to decide one request (`request`). Requires
    /// an open turn; logs `approval/asked`, decides, logs `approval/decided`.
    /// An aborted signal yields `Cancelled`, the `never` policy `Rejected`, a
    /// missing, failing or panicking answerer `Unavailable`. `Err` only when
    /// no turn is open or an audit append fails.
    ///
    /// Once `approval/asked` commits, the request owns its settlement: the
    /// decision and its `approval/decided` record run on their own task, so
    /// dropping this future does not orphan the audit pair (the original's
    /// promise keeps running when its caller stops awaiting it).
    pub async fn request(&self, request: ApprovalRequest) -> Result<ApprovalOutcome, String> {
        let session = request.agent.clone();
        if !self.state(&session)?.turn_open {
            return Err(OUTSIDE_TURN.into());
        }
        let id = crate::plugins::new_id();
        let mut asked = Map::new();
        asked.insert("id".into(), id.clone().into());
        asked.insert("toolName".into(), request.tool_name.clone().into());
        if let Some(call_id) = &request.call_id {
            asked.insert("callId".into(), call_id.clone().into());
        }
        if let Some(reason) = &request.reason {
            asked.insert("reason".into(), reason.clone().into());
        }
        session.append("approval/asked", Value::Object(asked), None, false)?;
        let service = self.detached();
        let settlement = tokio::spawn(async move {
            let outcome = service.decide(request).await;
            session.append(
                "approval/decided",
                json!({"id": id, "outcome": outcome.as_str()}),
                None,
                false,
            )?;
            Ok::<_, String>(outcome)
        });
        settlement
            .await
            .map_err(|error| format!("approval settlement failed: {error}"))?
    }

    async fn decide(&self, request: ApprovalRequest) -> ApprovalOutcome {
        let signal = request.signal.clone();
        if signal.as_ref().is_some_and(|signal| *signal.borrow()) {
            return ApprovalOutcome::Cancelled;
        }
        // `never` is decided here, before any dispatch, so no listener
        // registration order can bypass it.
        match self.effective_policy(&request.agent) {
            Ok(ApprovalPolicy::Never) => return ApprovalOutcome::Rejected,
            Ok(ApprovalPolicy::Ask) => {}
            Err(_) => return ApprovalOutcome::Unavailable,
        }
        // Scoped dispatch (`scopeTarget(req.agent, req.agent)`): global
        // listeners and those scoped to this agent.
        let listeners = self.ctx.listeners_for::<ApprovalRequestEvent>(&request.agent.id());
        let request = Arc::new(request);
        // A spawned task contains a panicking answerer, synchronous or not.
        let answer = tokio::spawn(async move { chain(listeners, request).await });
        let settle = |joined: Result<Result<ApprovalOutcome, String>, tokio::task::JoinError>| {
            joined
                .ok()
                .and_then(Result::ok)
                .unwrap_or(ApprovalOutcome::Unavailable)
        };
        match signal {
            None => settle(answer.await),
            Some(mut signal) => {
                let mut answer = answer;
                tokio::select! {
                    biased;
                    _ = aborted(&mut signal) => ApprovalOutcome::Cancelled,
                    joined = &mut answer => settle(joined),
                }
            }
        }
    }
}

/// `ctx.approval` for expressions and JavaScript plugins.
struct Bridge(Weak<ApprovalService>);

impl ServiceBridge for Bridge {
    fn project(&self) -> Option<Value> {
        let service = self.0.upgrade()?;
        Some(json!({"config": {"policy": service.policy.as_str()}}))
    }
    fn call(
        &self,
        caller: Context,
        method: String,
        args: Vec<Value>,
    ) -> BoxFuture<'static, Result<Value, String>> {
        let service = self.0.upgrade();
        Box::pin(async move {
            let service = service.ok_or("the approval service is unavailable")?;
            let call = JsCall::new(&caller, "approval", &method, &args);
            match method.as_str() {
                "request" => {
                    let request = args.first().cloned().unwrap_or(Value::Null);
                    let agent = call.agent(request.get("agent"))?;
                    let text = |key: &str| request.get(key).and_then(Value::as_str).map(str::to_owned);
                    let outcome = service
                        .request(ApprovalRequest {
                            agent,
                            tool_name: text("toolName").unwrap_or_default(),
                            call_id: text("callId"),
                            reason: text("reason"),
                            display_reason: request
                                .get("displayReason")
                                .and_then(Value::as_object)
                                .map(|display| {
                                    display
                                        .iter()
                                        .filter_map(|(locale, text)| {
                                            Some((locale.clone(), text.as_str()?.to_owned()))
                                        })
                                        .collect()
                                }),
                            signal: None,
                        })
                        .await?;
                    Ok(outcome.as_str().into())
                }
                "setPolicy" => {
                    let agent = call.agent(args.first())?;
                    let policy = args
                        .get(1)
                        .and_then(Value::as_str)
                        .and_then(ApprovalPolicy::parse)
                        .ok_or("approval policy must be one of \"ask\" or \"never\"")?;
                    service.set_policy(&agent, policy)?;
                    Ok(Value::Null)
                }
                "overrideOf" => {
                    let agent = call.agent(args.first())?;
                    Ok(service
                        .override_of(&agent)?
                        .map_or(Value::Null, |policy| policy.as_str().into()))
                }
                _ => Err(call.unavailable()),
            }
        })
    }
}

/// The `approval:policy` context while `systemPrompt` is present.
struct PolicyContext(Weak<ApprovalService>);

impl Plugin for PolicyContext {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-user-approval#systemPrompt"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["systemPrompt"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("the systemPrompt service is unavailable")?;
        let service = self.0.clone();
        prompt.context(
            ctx,
            PromptContext {
                name: "approval:policy".into(),
                order: context_order("APPROVAL_POLICY")?,
                text: Text::Provided(Arc::new(move |context: &AssembleContext| {
                    let (Some(agent), Some(service)) = (&context.agent, service.upgrade()) else {
                        return String::new();
                    };
                    match service.effective_policy(agent) {
                        Ok(ApprovalPolicy::Never) => NEVER_SENTENCE.to_owned(),
                        Ok(ApprovalPolicy::Ask) => ASK_SENTENCE.to_owned(),
                        Err(_) => match service.policy {
                            ApprovalPolicy::Never => NEVER_SENTENCE.to_owned(),
                            ApprovalPolicy::Ask => ASK_SENTENCE.to_owned(),
                        },
                    }
                })),
                interpolate: false,
            },
        )?;
        Ok(())
    }
}

/// `tools/pre-execute` Ask routed through this service (`serviceAsk` of
/// dsh-tools, which reads `ctx.get('approval')`): the host's tools registry
/// holds this adapter while both services are live.
struct ToolApprovalAdapter(Weak<ApprovalService>);

impl ToolApproval for ToolApprovalAdapter {
    fn request(
        &self,
        exec: &ToolExecution,
        reason: Option<String>,
        display_reason: Option<Vec<(String, String)>>,
    ) -> BoxFuture<'static, Result<&'static str, String>> {
        let service = self.0.upgrade();
        let request = exec.agent.clone().map(|agent| ApprovalRequest {
            agent,
            tool_name: exec.name.clone(),
            call_id: Some(exec.call_id.clone()),
            reason,
            display_reason,
            signal: Some(exec.signal.clone()),
        });
        Box::pin(async move {
            // No agent: nothing to audit to or route through (the original
            // denies it before asking). A thrown request (outside a turn)
            // cannot be carried by the host's outcome strings: unavailable.
            let (Some(service), Some(request)) = (service, request) else {
                return Ok(ApprovalOutcome::Unavailable.as_str());
            };
            Ok(service.request(request).await.map_or(ApprovalOutcome::Unavailable.as_str(), ApprovalOutcome::as_str))
        })
    }
}

/// Installs [`ToolApprovalAdapter`] on the `tools` registry while `tools` is
/// present; unloading clears it, so Ask denies as unavailable again.
struct ToolsApproval(Weak<ApprovalService>);

impl Plugin for ToolsApproval {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-user-approval#tools"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
        tools.set_approval(Some(Arc::new(ToolApprovalAdapter(self.0.clone()))));
        let held = Arc::downgrade(&tools);
        ctx.effect(move || {
            if let Some(tools) = held.upgrade() {
                tools.set_approval(None);
            }
        })?;
        Ok(())
    }
}

struct ApprovalPlugin;

impl Plugin for ApprovalPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let policy = match config.get("policy") {
            None | Some(Value::Null) => ApprovalPolicy::Ask,
            Some(value) => value
                .as_str()
                .and_then(ApprovalPolicy::parse)
                .ok_or_else(|| format!("expected \"ask\" or \"never\" at policy but got {value}"))?,
        };
        let service = Arc::new(ApprovalService {
            ctx: ctx.clone(),
            policy,
        });
        ctx.provide(
            "approval",
            service.clone(),
            Some(Arc::new(Bridge(Arc::downgrade(&service)))),
        )?;
        ctx.plugin(
            Arc::new(PolicyContext(Arc::downgrade(&service))),
            Value::Null,
            Default::default(),
        )?;
        ctx.plugin(
            Arc::new(ToolsApproval(Arc::downgrade(&service))),
            Value::Null,
            Default::default(),
        )?;
        Ok(())
    }
}

pub(super) fn plugin() -> Arc<dyn Plugin> {
    Arc::new(ApprovalPlugin)
}
