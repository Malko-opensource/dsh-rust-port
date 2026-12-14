//! `@deepseek-ai/dsh-tool-subagent-control`
//! (packages/subagent/tool-subagent-control/src): `send_message`,
//! `interrupt_agent`, `list_agents` and the `subagent:identity` context.
//!
//! The tool declarations stay the captured ones (captured.rs); this module
//! supplies their handlers and the identity text for the integrator to bind.
//! `wait_agent` reads the caller's next-step inbox ids through
//! `HostAgent::next_step_ids` and keys its report on the root call id, which
//! only the pipeline's `ToolExecution` carries: its body runs at
//! `tools/execute`, and the plain handler refuses.
use super::error::{Failure, SubagentErrorCode};
use super::interim_host::{AgentRc, SubagentHost};
use super::manager::Authority;
use super::names::{json_string, ROOT_AGENT_NAME};
use super::service::SubagentRuntime;
use crate::plugin_host::registries::system_prompt::AssembleContext;
use crate::plugin_host::registries::tools::{ToolErrorInfo, ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::BoxFuture;
use serde_json::{json, Value};
use std::sync::Arc;

/// `toolErrorResult(error)`: content `Error: <message>` and the failure
/// with its `{ name, code }` identity when it is a harness error; the
/// aborted result (`toolAbortedResult`) once the call's signal fired.
pub fn tool_failure(error: &Failure, call_aborted: bool) -> ToolOutcome {
    if call_aborted {
        return ToolOutcome::failure(
            "tool call aborted",
            Some(ToolErrorInfo { name: "AbortError".into(), code: "ABORTED".into(), reason: None }),
        );
    }
    ToolOutcome::failure(error.message(), error_info(error))
}

/// `errorInfo(error)`: the identity of a `HarnessError`, else none.
pub fn error_info(error: &Failure) -> Option<ToolErrorInfo> {
    let (name, code): (&str, String) = match error {
        Failure::Subagent(subagent) => (subagent.name(), subagent.code.as_str().to_owned()),
        Failure::Llm { code, .. } => ("LlmError", code.clone()),
        Failure::Attachment { code, .. } => ("AttachmentError", code.clone()),
        Failure::ToolArgs(_) => ("ToolArgsError", "INVALID_ARGS".into()),
        Failure::ToolContextUnavailable(_) => ("ToolContextUnavailableError", "TOOL_CONTEXT_UNAVAILABLE".into()),
        Failure::Wait { code, .. } => ("AgentWaitError", (*code).to_owned()),
        Failure::Aborted | Failure::Other(_) | Failure::Type(_) => return None,
    };
    Some(ToolErrorInfo { name: name.into(), code, reason: None })
}

fn text(text: String) -> Vec<Value> {
    vec![json!({ "type": "text", "text": text })]
}

/// A successful call: the rendered content, its presentation meta and
/// the canonical value (the output schema's object).
pub fn success(content: Vec<Value>, meta: Option<Value>, value: Value) -> ToolOutcome {
    ToolOutcome { meta, ..ToolOutcome::success(content, value) }
}

/// The invocation's own calling agent (`exec.agent`): never re-resolved by
/// id, so a replaced agent cannot act as the live one.
fn caller(host: &dyn SubagentHost, call: &ToolInvocation) -> AgentRc {
    host.caller(&call.agent)
}

/// A required string argument; anything else is a `ToolArgsError`.
fn string_arg(call: &ToolInvocation, name: &str) -> Result<String, Failure> {
    match call.arguments.get(name) {
        Some(Value::String(text)) => Ok(text.clone()),
        Some(_) => Err(Failure::ToolArgs(vec![format!("{name} must be a string")])),
        None => Err(Failure::ToolArgs(vec![format!("{name} is required")])),
    }
}

/// `send_message`.
pub struct SendMessage {
    pub runtime: Arc<SubagentRuntime>,
    pub host: Arc<dyn SubagentHost>,
}

/// `send_message`'s `execute`: `{ messageId }`.
pub async fn send_message_value(
    runtime: &SubagentRuntime,
    host: &dyn SubagentHost,
    call: &ToolInvocation,
) -> Result<Value, Failure> {
    let agent = string_arg(call, "agent")?;
    let message = vec![json!({ "type": "text", "text": string_arg(call, "message")? })];
    let sender = caller(host, call);
    let target = runtime.resolve_name(&sender, &agent, call.signal.clone()).await?;
    let message_id = runtime.send_message(&sender, &target, message, call.signal.clone()).await?;
    Ok(json!({ "messageId": message_id }))
}

impl ToolHandler for SendMessage {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("send_message")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let (runtime, host) = (self.runtime.clone(), self.host.clone());
        Box::pin(async move {
            let result = send_message_value(&runtime, host.as_ref(), &call).await;
            match result {
                Ok(value) if !*call.signal.borrow() => {
                    let agent = call.arguments["agent"].as_str().unwrap_or_default();
                    success(text(format!("message delivered to agent {agent}")), None, value)
                }
                Ok(_) => tool_failure(&Failure::Aborted, true),
                Err(error) => tool_failure(&error, *call.signal.borrow()),
            }
        })
    }
}

/// `interrupt_agent`.
pub struct InterruptAgent {
    pub runtime: Arc<SubagentRuntime>,
    pub host: Arc<dyn SubagentHost>,
}

/// `interrupt_agent`'s `execute`: `{ accepted: true }`.
pub async fn interrupt_value(
    runtime: &SubagentRuntime,
    host: &dyn SubagentHost,
    call: &ToolInvocation,
) -> Result<Value, Failure> {
    let agent = string_arg(call, "agent")?;
    let caller = caller(host, call);
    let target = runtime.resolve_name(&caller, &agent, call.signal.clone()).await?;
    runtime.interrupt(&target, &Authority::Ancestor(caller))?;
    Ok(json!({ "accepted": true }))
}

impl ToolHandler for InterruptAgent {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let (runtime, host) = (self.runtime.clone(), self.host.clone());
        Box::pin(async move {
            match interrupt_value(&runtime, host.as_ref(), &call).await {
                Ok(value) if !*call.signal.borrow() => {
                    let agent = call.arguments["agent"].as_str().unwrap_or_default();
                    success(text(format!("interrupt requested for agent {agent}")), None, value)
                }
                Ok(_) => tool_failure(&Failure::Aborted, true),
                Err(error) => tool_failure(&error, *call.signal.borrow()),
            }
        })
    }
}

/// `list_agents`: the value, then its rendering.
pub async fn list_agents_value(
    runtime: &SubagentRuntime,
    host: &dyn SubagentHost,
    parent: &AgentRc,
    signal: crate::plugin_host::registries::Signal,
) -> Result<Value, Failure> {
    let status_of = |id: &str| match host.agent(id) {
        Some(agent) if !agent.is_idle() => "running",
        _ => "inactive",
    };
    let root = runtime.root_of(parent)?;
    let entries = runtime.list_descendants(&root.id(), Some(signal)).await?;
    let capacity = runtime.capacity_of(parent)?;
    let mut agents =
        vec![json!({ "name": ROOT_AGENT_NAME, "status": status_of(&root.id()), "description": "root agent" })];
    for entry in entries {
        let name = entry.get("path").cloned().unwrap_or_else(|| entry["id"].clone());
        if entry["kind"] == "diagnostic" {
            agents.push(json!({ "name": name, "status": entry["reason"] }));
        } else if entry["mode"] == "continuable" {
            let mut row = json!({ "name": name, "status": status_of(entry["id"].as_str().unwrap_or_default()) });
            if let Some(label) = entry.get("label") {
                row["description"] = label.clone();
            }
            agents.push(row);
        }
    }
    Ok(json!({ "running": capacity.running, "limit": capacity.limit, "agents": agents }))
}

pub fn render_list_agents(value: &Value) -> String {
    let mut lines = vec![format!("Subagent capacity: running={}, limit={}", value["running"], value["limit"])];
    for entry in value["agents"].as_array().into_iter().flatten() {
        let description = entry["description"].as_str().map(|text| format!(" — {text}")).unwrap_or_default();
        lines.push(format!(
            "{} [{}]{description}",
            entry["name"].as_str().unwrap_or_default(),
            entry["status"].as_str().unwrap_or_default()
        ));
    }
    lines.join("\n")
}

pub struct ListAgents {
    pub runtime: Arc<SubagentRuntime>,
    pub host: Arc<dyn SubagentHost>,
}

impl ToolHandler for ListAgents {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("list_agents")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let (runtime, host) = (self.runtime.clone(), self.host.clone());
        Box::pin(async move {
            let result: Result<Value, Failure> = async {
                let parent = caller(host.as_ref(), &call);
                list_agents_value(&runtime, host.as_ref(), &parent, call.signal.clone()).await
            }
            .await;
            match result {
                Ok(value) if !*call.signal.borrow() => success(text(render_list_agents(&value)), None, value),
                Ok(_) => tool_failure(&Failure::Aborted, true),
                Err(error) => tool_failure(&error, *call.signal.borrow()),
            }
        })
    }
}

/// The `subagent:identity` context text for `agent`. `team_enabled` is
/// `agentTeams.isEnabled(agent)` (`false` without the service).
pub fn identity_text(runtime: &SubagentRuntime, agent: &AgentRc, team_enabled: bool) -> Result<String, Failure> {
    let names = match runtime.names_of(agent) {
        Ok(names) => names,
        Err(error) if error.subagent_code() == Some(SubagentErrorCode::Unauthorized) => {
            return Ok(root_unavailable(&agent.id()));
        }
        Err(error) => return Err(error),
    };
    identity_from(&names, team_enabled)
}

fn root_unavailable(id: &str) -> String {
    format!(
        "Your agent id is {}. Your subagent tree root is unavailable. Continue independent work; subagent discovery and messaging require an active root.",
        json_string(id)
    )
}

fn identity_from(names: &super::manager::MemberNames, team_enabled: bool) -> Result<String, Failure> {
    let mut identity = match &names.parent {
        None => format!("You are the root agent. Your name is {}.", json_string(&names.self_name)),
        Some(parent) => format!(
            "You are a subagent delegated by agent {}.\nYour name is {}.\nThe root agent of your collaboration tree is {}.",
            json_string(parent),
            json_string(&names.self_name),
            json_string(ROOT_AGENT_NAME)
        ),
    };
    let mut guidance =
        vec!["To message other agents, use send_message({ agent: \"<agent-name>\", message: \"...\" }).".to_owned()];
    if names.parent.is_some() && !team_enabled {
        guidance.push("When you finish, use send_message to send a self-contained result to the agent that delegated you. Message any agent as soon as a finding changes what it should do next; sending a message does not end your turn.".into());
    }
    guidance.push("Use list_agents({}) to find your collaborator agents and their names.".into());
    identity.push_str("\n\n");
    identity.push_str(&guidance.join("\n"));
    Ok(identity)
}

/// The fallible provider of `subagent:identity` (`Text::Fallible`).
pub fn identity_provider(
    runtime: Arc<SubagentRuntime>,
    host: Arc<dyn SubagentHost>,
) -> Arc<dyn Fn(&AssembleContext) -> Result<String, String> + Send + Sync> {
    Arc::new(move |context: &AssembleContext| {
        let Some(agent) = &context.agent else { return Ok(String::new()) };
        let agent = host.caller(agent);
        // `ctx.get('agentTeams')?.isEnabled(agent) === true`. A failed read is
        // the root-unavailable case (UNAUTHORIZED, which namesOf reports
        // first) or propagates, as the original's read inside its try does.
        let team_enabled = match crate::plugins::team::service::team_enabled(&runtime.context(), &agent) {
            None => false,
            Some(Ok(enabled)) => enabled,
            Some(Err(error)) if error.subagent_code() == Some(SubagentErrorCode::Unauthorized) => false,
            Some(Err(error)) => return Err(error.message()),
        };
        // A replaced or disposed agent fails rootOf UNAUTHORIZED: the root is unavailable.
        identity_text(&runtime, &agent, team_enabled).map_err(|error| error.message())
    })
}

/// `AgentWaitError` codes.
const WAIT_INVALID_TIMEOUT: &str = "WAIT_INVALID_TIMEOUT";
const WAIT_UNAVAILABLE: &str = "WAIT_UNAVAILABLE";

fn wait_error(message: &str, code: &'static str) -> Failure {
    Failure::Wait { code, message: message.to_owned() }
}

/// Per exact agent (`WeakMap<Agent, …>`): the root call that last
/// reported, and the ids it reported.
type Reported = std::sync::Mutex<std::collections::HashMap<usize, (Held, String, std::collections::BTreeSet<String>)>>;

/// A weak hold on an agent's identity: its spine handle when it has one
/// (host views are not cached), otherwise the view itself.
enum Held {
    Handle(std::sync::Weak<dyn crate::plugin_host::registries::AgentHandle>),
    View(std::sync::Weak<dyn super::interim_host::HostAgent>),
}

impl Held {
    fn of(agent: &AgentRc) -> Self {
        match agent.handle() {
            Some(handle) => Held::Handle(Arc::downgrade(&handle)),
            None => Held::View(Arc::downgrade(agent)),
        }
    }
    fn alive(&self) -> bool {
        match self {
            Held::Handle(weak) => weak.strong_count() > 0,
            Held::View(weak) => weak.strong_count() > 0,
        }
    }
}

/// `wait_agent`: wait for new next-step input, a timeout, or cancellation.
pub struct WaitAgent {
    pub host: Arc<dyn SubagentHost>,
    /// The plugin's lifetime (`subagent-control.waits()`); true once unloaded.
    pub lifetime: crate::plugin_host::registries::Signal,
    reported: Arc<Reported>,
}

/// Removes a wait's listeners however the wait ends.
struct WaitListeners(Vec<super::interim_host::Subscription>);

impl Drop for WaitListeners {
    fn drop(&mut self) {
        for subscription in self.0.drain(..) {
            subscription.dispose();
        }
    }
}

impl WaitAgent {
    pub fn new(host: Arc<dyn SubagentHost>, lifetime: crate::plugin_host::registries::Signal) -> Self {
        Self { host, lifetime, reported: Arc::default() }
    }

    /// `execute(args, exec)` for `agent` (`exec.agent`) under the top-level
    /// call `root_call_id` (`exec.rootCallId`).
    pub async fn wait(
        &self,
        agent: Option<AgentRc>,
        root_call_id: &str,
        arguments: &Value,
        signal: crate::plugin_host::registries::Signal,
    ) -> Result<Value, Failure> {
        let timeout = wait_timeout(arguments)?;
        let agent = agent.ok_or_else(|| wait_error("wait_agent requires a calling agent", WAIT_UNAVAILABLE))?;
        self.wait_for(agent, root_call_id, timeout, signal).await
    }

    /// `waitForInput(ctx, agent, timeoutMs, signal, lifetime, reported, rootCallId)`.
    pub async fn wait_for(
        &self,
        agent: AgentRc,
        root_call_id: &str,
        timeout: std::time::Duration,
        signal: crate::plugin_host::registries::Signal,
    ) -> Result<Value, Failure> {
        if *self.lifetime.borrow() {
            return Err(wait_error("wait_agent ended because its plugin was unloaded", WAIT_UNAVAILABLE));
        }
        if !self.host.agent(&agent.id()).is_some_and(|live| super::interim_host::same_agent(&live, &agent)) {
            return Err(wait_error("wait_agent requires the exact live calling agent", WAIT_UNAVAILABLE));
        }
        let key = super::interim_host::agent_key(&agent);
        let seen = {
            let mut reported = self.reported.lock().unwrap();
            // An entry outlives its agent only until the next wait; a live
            // entry under this key is this agent (the key is its identity).
            reported.retain(|_, (held, _, _)| held.alive());
            reported.get(&key).filter(|(_, root, _)| *root == root_call_id).map(|(_, _, ids)| ids.clone())
        };
        let (wake, mut woken) = tokio::sync::watch::channel(0u64);
        let (gone, mut disposed) = tokio::sync::watch::channel(false);
        // Subscribe before reading pending input so an arrival cannot fall between them.
        let mut listeners = WaitListeners(Vec::new());
        listeners.0.push(agent.on(
            super::interim_host::AgentEvent::InboxInserted,
            Arc::new(move |_| {
                wake.send_modify(|count| *count += 1);
            }),
        )?);
        listeners.0.push(agent.on(
            super::interim_host::AgentEvent::Disposed,
            Arc::new(move |_| {
                gone.send_replace(true);
            }),
        )?);
        let mut signal = signal;
        let mut lifetime = self.lifetime.clone();
        let deadline = tokio::time::sleep(timeout);
        tokio::pin!(deadline);
        let outcome = loop {
            if *signal.borrow() {
                break Err(Failure::Aborted);
            }
            let pending = match agent.next_step_ids() {
                Ok(pending) => pending,
                Err(error) => break Err(error),
            };
            if pending.iter().any(|id| !seen.as_ref().is_some_and(|seen| seen.contains(id))) {
                self.reported.lock().unwrap().insert(
                    key,
                    (Held::of(&agent), root_call_id.to_owned(), pending.into_iter().collect()),
                );
                break Ok(json!({ "timedOut": false }));
            }
            // A closed channel (its listener or signal source is gone) only
            // disables its branch; it never stands for the event itself.
            tokio::select! {
                Ok(()) = woken.changed() => {}
                Ok(_) = disposed.wait_for(|gone| *gone) => {
                    break Err(wait_error("wait_agent ended because the calling agent was disposed", WAIT_UNAVAILABLE));
                }
                Ok(_) = signal.wait_for(|aborted| *aborted) => break Err(Failure::Aborted),
                Ok(_) = lifetime.wait_for(|unloaded| *unloaded) => {
                    break Err(wait_error("wait_agent ended because its plugin was unloaded", WAIT_UNAVAILABLE));
                }
                () = &mut deadline => break Ok(json!({ "timedOut": true })),
            }
        };
        drop(listeners);
        outcome
    }
}

/// `args.timeout_ms ?? 30_000`, validated (`WAIT_INVALID_TIMEOUT`).
fn wait_timeout(arguments: &Value) -> Result<std::time::Duration, Failure> {
    let timeout_ms = match arguments.get("timeout_ms") {
        None | Some(Value::Null) => Some(30_000.0),
        Some(value) => value.as_f64(),
    };
    let valid = timeout_ms
        .filter(|ms| super::depth::is_safe_integer(*ms) && (10_000.0..=3_600_000.0).contains(ms));
    let Some(timeout_ms) = valid else {
        return Err(wait_error("timeout_ms must be an integer from 10000 through 3600000", WAIT_INVALID_TIMEOUT));
    };
    Ok(std::time::Duration::from_millis(timeout_ms as u64))
}

/// The handler's refusal: a `ToolInvocation` carries no `rootCallId`, so the
/// body runs at `tools/execute` ([`WaitAgent::execute_in`]); a dispatch that
/// bypasses that pipeline refuses rather than guess the root call.
pub const WAIT_ROOT_CALL_UNAVAILABLE: &str =
    "wait_agent requires the tool call's root call id, which this host does not provide yet (spine ask 44)";

impl WaitAgent {
    /// The tool body over the pipeline's execution (`exec.agent`,
    /// `exec.rootCallId`, `exec.signal`), rendered as `JSON.stringify(value)`.
    pub async fn execute_in(&self, exec: &crate::plugin_host::registries::tools::ToolExecution) -> ToolOutcome {
        let agent = exec.agent.as_ref().map(|agent| self.host.caller(agent));
        let result = self.wait(agent, &exec.root_call_id, &exec.arguments, exec.signal.clone()).await;
        match result {
            Ok(value) if !*exec.signal.borrow() => success(text(value.to_string()), None, value),
            Ok(_) => tool_failure(&Failure::Aborted, true),
            Err(error) => tool_failure(&error, *exec.signal.borrow()),
        }
    }
}

impl ToolHandler for WaitAgent {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("wait_agent")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        // The timeout is checked first, as the original does; then the call
        // is refused while `exec.rootCallId` is not part of the invocation
        // (spine ask 44). `exec.agent` is always present here.
        let aborted = *call.signal.borrow();
        let refusal = match wait_timeout(&call.arguments) {
            Err(error) => error,
            Ok(_) => wait_error(WAIT_ROOT_CALL_UNAVAILABLE, WAIT_UNAVAILABLE),
        };
        Box::pin(async move { tool_failure(&refusal, aborted) })
    }
}
