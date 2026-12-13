//! `@deepseek-ai/dsh-tool-agent-team` (packages/team/tool-agent-team/src/
//! index.ts): task-board tools and guidance for Agents whose subagent tree
//! runs in Team mode.
//!
//! The original keeps one `AgentToolRegistry` and shows its four tools to
//! the Agents its sync adds. Here the same set is registered into each such
//! Agent's own scope (`AgentHandle::context`, spine ask 54), so only that
//! Agent sees and resolves them; the sync withdraws them again.
use super::error::TeamFailure;
use super::service::TeamService;
use super::types::{CreateTaskRequest, TaskAction, UpdateTaskRequest};
use crate::plugin_host::context::Effect;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentCreated, AgentDisposed, SessionEvent};
use crate::plugin_host::registries::system_prompt::{AssembleContext, PromptSection, SectionLifecycle, SystemPrompt, Text};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolErrorInfo, ToolHandler, ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::agent_loop::Agents;
use crate::plugins::agentflow::validate_args;
use crate::plugins::subagent::error::{Failure, SubagentErrorCode};
use crate::plugins::subagent::lifecycle::SubagentStart;
use crate::plugins::subagent::tool_control::tool_failure;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, Weak};

pub const PACKAGE: &str = "@deepseek-ai/dsh-tool-agent-team";

/// Configuration keys removed when Team reused subagent creation and messaging.
const REMOVED_CONFIG_KEYS: [&str; 3] = ["interrupt", "freshProvider", "forkProvider"];

/// Model-facing collaboration guidance shared by Lead and teammates.
pub const TEAM_POLICY: &str = "Agent Teams is available in this session.

The Team Lead and all teammates share the same working directory and filesystem. Edits are immediately visible to every member. Split write work into disjoint scopes, record expected write scopes on shared tasks, and use task dependencies when work must be ordered. Write-scope overlap is advisory, not a lock.

Use the names returned by subagent, subagent_fork, or list_agents as owner when assigning or filtering shared tasks. The root can reassign tasks to itself or any continuable descendant; other agents claim ready tasks themselves. Shared-task workflow is list, get, claim with the current revision, perform the work, then complete. Task readiness never starts an owner. The root agent must wait for required teammates before giving the final answer.

Task changes do not end wait_agent calls, add inbox messages, or start idle agents. Use send_message when another agent needs to act on a task.";

/// The section's `retirement` text.
pub const TEAM_POLICY_RETIREMENT: &str = "The shared task board is no longer available. Its instructions no longer apply.";

/// Names of the Team tools added for Agents in Team mode.
pub const TEAM_TOOL_NAMES: [&str; 4] = ["team_task_create", "team_task_list", "team_task_get", "team_task_update"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Create,
    List,
    Get,
    Update,
}

const KINDS: [Kind; 4] = [Kind::Create, Kind::List, Kind::Get, Kind::Update];

/// `TASK_VIEW_SCHEMA` as compiled (the declared output of every task tool).
static TASK_VIEW_SCHEMA: LazyLock<Value> = LazyLock::new(|| {
    json!({"type": "object", "additionalProperties": false, "properties": {
        "id": {"type": "string"},
        "revision": {"type": "integer"},
        "subject": {"type": "string"},
        "description": {"type": "string"},
        "status": {"type": "string", "enum": ["pending", "in_progress", "completed", "deleted"]},
        "owner": {"type": "string"},
        "blockedBy": {"type": "array", "items": {"type": "string"}},
        "writeScopes": {"type": "array", "items": {"type": "string"}},
        "ready": {"type": "boolean"},
        "writeScopeWarnings": {"type": "array", "items": {"type": "string"}}
    }, "required": ["id", "revision", "subject", "description", "status", "blockedBy", "writeScopes", "ready", "writeScopeWarnings"]})
});

/// The compiled output schema of one tool.
pub fn output_schema(name: &str) -> Value {
    if name == "team_task_list" {
        json!({"type": "object", "additionalProperties": false, "properties": {
            "tasks": {"type": "array", "items": TASK_VIEW_SCHEMA.clone()},
            "nextCursor": {"type": "integer"}
        }, "required": ["tasks"]})
    } else {
        TASK_VIEW_SCHEMA.clone()
    }
}

fn definition(kind: Kind) -> ToolDefinition {
    let (name, description, parameters) = match kind {
        Kind::Create => (
            "team_task_create",
            "Create one unowned pending task on the shared Team task board.",
            json!({"type": "object", "properties": {
                "subject": {"type": "string", "description": "Concise task title."},
                "description": {"type": "string", "description": "Complete task details and acceptance criteria."},
                "blocked_by": {"type": "array", "description": "Task ids that must complete first.", "items": {"type": "string"}},
                "write_scopes": {"type": "array", "description": "Advisory file or directory prefixes relative to the workspace root; no absolute paths or \"..\" segments. Omit or pass [] if no workspace files will be modified.", "items": {"type": "string"}}
            }, "required": ["subject", "description"]}),
        ),
        Kind::List => (
            "team_task_list",
            "List shared tasks, including readiness, owner, revision, blockers, and write-scope warnings.",
            json!({"type": "object", "properties": {
                "status": {"type": "string", "description": "Optional exact status filter.", "enum": ["pending", "in_progress", "completed"]},
                "owner": {"type": "string", "description": "Optional owner agent name filter; cannot be combined with unowned."},
                "unowned": {"type": "boolean", "description": "Filter tasks by whether they have no owner; cannot be combined with owner."},
                "ready": {"type": "boolean", "description": "Optional readiness filter."},
                "cursor": {"type": "integer", "description": "Zero-based result offset. Defaults to 0."},
                "limit": {"type": "integer", "description": "Number of rows, 1 through 100. Defaults to 50."}
            }}),
        ),
        Kind::Get => (
            "team_task_get",
            "Read the complete latest value of one shared task before changing or executing it.",
            json!({"type": "object", "properties": {
                "task_id": {"type": "string", "description": "Shared task id."}
            }, "required": ["task_id"]}),
        ),
        Kind::Update => (
            "team_task_update",
            "Compare-and-set a shared task action using the latest revision from team_task_get or team_task_list.",
            json!({"type": "object", "properties": {
                "task_id": {"type": "string", "description": "Shared task id."},
                "expected_revision": {"type": "integer", "description": "Current task revision used as the CAS precondition."},
                "action": {"type": "string", "description": "Task transition to apply.", "enum": ["claim", "release", "edit", "set_dependencies", "complete", "reopen", "reassign", "delete"]},
                "subject": {"type": "string", "description": "Replacement title for edit."},
                "description": {"type": "string", "description": "Replacement details for edit."},
                "blocked_by": {"type": "array", "description": "Complete blocker list for set_dependencies.", "items": {"type": "string"}},
                "write_scopes": {"type": "array", "description": "Replacement workspace-relative write scopes for edit. Omit to keep current scopes; [] clears them.", "items": {"type": "string"}},
                "owner": {"type": "string", "description": "Agent name of the root or any continuable descendant for root-only reassign; omit to unassign."}
            }, "required": ["task_id", "expected_revision", "action"]}),
        ),
    };
    ToolDefinition { name: name.into(), description: description.into(), parameters, defer_loading: false }
}

/// The four tool declarations, in registration order.
pub fn definitions() -> Vec<ToolDefinition> {
    KINDS.iter().map(|kind| definition(*kind)).collect()
}

/// `isConcurrencySafe` of a tool: board reads project the Lead journal
/// without appending to it. (The host pipeline has no concurrency
/// classification yet; recorded for it.)
pub fn is_concurrency_safe(name: &str) -> Option<bool> {
    matches!(name, "team_task_list" | "team_task_get").then_some(true)
}

/// A failed call: `TeamError` with its identity, a propagated failure as
/// the pipeline renders it, or the aborted result once the signal fired.
fn failure(error: TeamFailure, aborted: bool) -> ToolOutcome {
    match error {
        _ if aborted => tool_failure(&Failure::Aborted, true),
        TeamFailure::Team(error) => ToolOutcome::failure(
            error.message,
            Some(ToolErrorInfo { name: "TeamError".into(), code: error.code.into(), reason: None }),
        ),
        TeamFailure::Other(error) => tool_failure(&error, false),
    }
}

/// `jsonOutput(schema)`: compact JSON text of the canonical value.
fn json_output(value: Value) -> ToolOutcome {
    let text = serde_json::to_string(&value).expect("JSON value serializes");
    ToolOutcome::success(vec![json!({"type": "text", "text": text})], value)
}

fn text_list(value: Option<&Value>) -> Option<Vec<String>> {
    value.and_then(Value::as_array).map(|items| items.iter().filter_map(Value::as_str).map(str::to_owned).collect())
}

fn text(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).map(str::to_owned)
}

fn args_error(message: &str) -> TeamFailure {
    TeamFailure::Other(Failure::ToolArgs(vec![message.to_owned()]))
}

/// `Number.isSafeInteger(value)`.
fn safe_integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0
}

/// One Team tool's handler.
struct TeamTool {
    kind: Kind,
    parameters: Value,
    service: Weak<TeamService>,
}

impl ToolHandler for TeamTool {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let (kind, service) = (self.kind, self.service.upgrade());
        let violations = validate_args(&self.parameters, &call.arguments);
        Box::pin(async move {
            let aborted = || *call.signal.borrow();
            if !violations.is_empty() {
                return failure(TeamFailure::Other(Failure::ToolArgs(violations)), aborted());
            }
            let Some(service) = service else {
                return failure(TeamFailure::Other(Failure::Other("the agentTeams service is unavailable".into())), aborted());
            };
            match run(kind, &service, &call).await {
                Ok(value) if !aborted() => json_output(value),
                Ok(_) => failure(TeamFailure::Other(Failure::Aborted), true),
                Err(error) => failure(error, aborted()),
            }
        })
    }
}

async fn run(kind: Kind, service: &Arc<TeamService>, call: &ToolInvocation) -> Result<Value, TeamFailure> {
    let args = &call.arguments;
    let tree = service.tree().clone();
    let signal = call.signal.clone();
    match kind {
        Kind::Create => {
            let caller = tree.caller(&call.agent);
            let request = CreateTaskRequest {
                subject: text(args.get("subject")).unwrap_or_default(),
                description: text(args.get("description")).unwrap_or_default(),
                blocked_by: text_list(args.get("blocked_by")),
                write_scopes: text_list(args.get("write_scopes")),
            };
            Ok(service.create_task(&caller, request, Some(signal)).await?.to_named_json())
        }
        Kind::List => {
            let cursor = args.get("cursor").and_then(Value::as_f64).unwrap_or(0.0);
            let limit = args.get("limit").and_then(Value::as_f64).unwrap_or(50.0);
            if !safe_integer(cursor) || cursor < 0.0 {
                return Err(args_error("cursor must be a non-negative safe integer"));
            }
            if !safe_integer(limit) || !(1.0..=100.0).contains(&limit) {
                return Err(args_error("limit must be an integer from 1 through 100"));
            }
            let caller = tree.caller(&call.agent);
            let unowned = args.get("unowned").and_then(Value::as_bool);
            if args.get("owner").is_some() && unowned.is_some() {
                return Err(args_error("owner and unowned filters cannot be combined"));
            }
            let owner = match text(args.get("owner")) {
                None => None,
                Some(name) => Some(tree.resolve_name(&caller, &name, signal).await?),
            };
            let status = args.get("status").and_then(Value::as_str);
            let ready = args.get("ready").and_then(Value::as_bool);
            let filtered: Vec<_> = service
                .list_tasks(&caller)?
                .into_iter()
                .filter(|task| {
                    status.is_none_or(|status| task.status.as_str() == status)
                        && owner.as_ref().is_none_or(|owner| task.owner_id.as_ref() == Some(owner))
                        && unowned.is_none_or(|unowned| task.owner_id.is_none() == unowned)
                        && ready.is_none_or(|ready| task.ready == ready)
                })
                .collect();
            let (cursor, limit) = (cursor as usize, limit as usize);
            let page: Vec<Value> = filtered.iter().skip(cursor).take(limit).map(|task| task.to_named_json()).collect();
            let mut value = Map::new();
            value.insert("tasks".into(), Value::Array(page));
            if cursor.saturating_add(limit) < filtered.len() {
                value.insert("nextCursor".into(), (cursor + limit).into());
            }
            Ok(Value::Object(value))
        }
        Kind::Get => {
            let caller = tree.caller(&call.agent);
            let id = text(args.get("task_id")).unwrap_or_default();
            Ok(service.get_task(&caller, &id)?.to_named_json())
        }
        Kind::Update => {
            let caller = tree.caller(&call.agent);
            let action = args.get("action").and_then(Value::as_str).and_then(TaskAction::parse).expect("validated action");
            let owner = match text(args.get("owner")) {
                None => None,
                Some(name) => Some(tree.resolve_name(&caller, &name, signal.clone()).await?),
            };
            let request = UpdateTaskRequest {
                task_id: text(args.get("task_id")).unwrap_or_default(),
                expected_revision: args.get("expected_revision").and_then(Value::as_f64).unwrap_or(f64::NAN),
                action,
                subject: text(args.get("subject")),
                description: text(args.get("description")),
                blocked_by: text_list(args.get("blocked_by")),
                write_scopes: text_list(args.get("write_scopes")),
                owner,
            };
            Ok(service.update_task(&caller, request, Some(signal)).await?.to_named_json())
        }
    }
}

/// The Agents that currently see the tools: id → (the exact agent, the
/// registrations in its scope).
#[derive(Default)]
pub struct AgentToolSet {
    installed: Mutex<HashMap<String, (usize, Vec<Effect>)>>,
}

fn agent_key(agent: &AgentRef) -> usize {
    Arc::as_ptr(agent) as *const () as usize
}

/// `ctx.agents.list()` and `ctx.agents.get(id)`.
pub trait LiveAgents: Send + Sync {
    fn list(&self) -> Vec<AgentRef>;
    fn get(&self, id: &str) -> Option<AgentRef>;
}

impl LiveAgents for Agents {
    fn list(&self) -> Vec<AgentRef> {
        Agents::list(self)
    }
    fn get(&self, id: &str) -> Option<AgentRef> {
        Agents::get(self, id).map(|agent| agent as AgentRef)
    }
}

/// The tool plugin's state: what `sync` reads and writes.
pub struct TeamTools {
    service: Arc<TeamService>,
    tools: Arc<Tools>,
    agents: Arc<dyn LiveAgents>,
    set: AgentToolSet,
}

impl TeamTools {
    pub fn new(service: Arc<TeamService>, tools: Arc<Tools>, agents: Arc<dyn LiveAgents>) -> Arc<Self> {
        Arc::new(Self { service, tools, agents, set: AgentToolSet::default() })
    }

    /// `subagent/start`: sync the started child, if it is a live agent here.
    pub fn sync_started(&self, info: &Value) -> Result<(), String> {
        match info["id"].as_str().and_then(|id| self.agents.get(id)) {
            Some(child) => self.sync(&child),
            None => Ok(()),
        }
    }

    /// `enabled(agent)`: the caller tree's mode; a child without a live root
    /// has none. Any other read failure propagates.
    pub fn enabled(&self, agent: &AgentRef) -> Result<bool, Failure> {
        match self.service.is_enabled(&self.service.tree().caller(agent)) {
            Err(error) if error.subagent_code() == Some(SubagentErrorCode::Unauthorized) => Ok(false),
            other => other,
        }
    }

    /// `sync(agent)`: show the tools to `agent` exactly while its tree is
    /// in Team mode.
    pub fn sync(&self, agent: &AgentRef) -> Result<(), String> {
        let enabled = self.enabled(agent).map_err(|error| error.message())?;
        let (id, key) = (agent.id(), agent_key(agent));
        let mut installed = self.set.installed.lock().unwrap();
        let current = installed.get(&id).is_some_and(|(owner, _)| *owner == key);
        if enabled == current {
            return Ok(());
        }
        if let Some((_, effects)) = installed.remove(&id) {
            effects.into_iter().for_each(Effect::dispose);
        }
        if enabled {
            let scope = agent.context();
            let mut effects = Vec::new();
            for kind in KINDS {
                let declared = definition(kind);
                let handler = Arc::new(TeamTool {
                    kind,
                    parameters: declared.parameters.clone(),
                    service: Arc::downgrade(&self.service),
                });
                match self.tools.register(&scope, declared, Some(handler)) {
                    Ok(effect) => effects.push(effect),
                    Err(error) => {
                        effects.into_iter().for_each(Effect::dispose);
                        return Err(error);
                    }
                }
            }
            installed.insert(id, (key, effects));
        }
        Ok(())
    }

    /// `syncAll()` over the live agents; read failures are reported.
    pub fn sync_all(&self, warn: &dyn Fn(String)) {
        let live: Vec<AgentRef> = self.agents.list();
        {
            // Registrations of agents that left the registry went with their scope.
            let keys: Vec<(String, usize)> = live.iter().map(|agent| (agent.id(), agent_key(agent))).collect();
            let gone: Vec<Vec<Effect>> = {
                let mut installed = self.set.installed.lock().unwrap();
                let stale: Vec<String> = installed
                    .iter()
                    .filter(|(id, (key, _))| !keys.iter().any(|(live, k)| live == *id && k == key))
                    .map(|(id, _)| id.clone())
                    .collect();
                stale.iter().filter_map(|id| installed.remove(id)).map(|(_, effects)| effects).collect()
            };
            // Withdrawn even if the agent's scope outlives its registry entry.
            gone.into_iter().flatten().for_each(Effect::dispose);
        }
        for agent in live {
            if let Err(error) = self.sync(&agent) {
                warn(format!("tool-agent-team: {error}"));
            }
        }
    }

    /// Withdraw every registration (plugin unload).
    pub fn clear(&self) {
        let installed: Vec<_> = self.set.installed.lock().unwrap().drain().collect();
        for (_, (_, effects)) in installed {
            effects.into_iter().for_each(Effect::dispose);
        }
    }

    /// The agents that currently see the Team tools.
    pub fn installed(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.set.installed.lock().unwrap().keys().cloned().collect();
        ids.sort();
        ids
    }

    /// The `team:policy` text for one assembly.
    pub fn policy(&self, context: &AssembleContext) -> Result<String, String> {
        let Some(agent) = &context.agent else { return Ok(String::new()) };
        Ok(if self.enabled(agent).map_err(|error| error.message())? { TEAM_POLICY.to_owned() } else { String::new() })
    }
}

/// `@deepseek-ai/dsh-tool-agent-team`.
pub struct ToolAgentTeamPlugin;

impl Plugin for ToolAgentTeamPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agentTeams", "subagents", "tools", "systemPrompt", "agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        for key in REMOVED_CONFIG_KEYS {
            if config.get(key).is_some() {
                return Err(format!("tool-agent-team: {key} is no longer supported; create teammates with a subagent tool"));
            }
        }
        let service = ctx.get::<TeamService>("agentTeams").ok_or("the agentTeams service is unavailable")?;
        let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
        let prompt = ctx.get::<SystemPrompt>("systemPrompt").ok_or("the systemPrompt service is unavailable")?;
        // `ctx.tools.include(tools)` fails on a name that already has a
        // definition in the unscoped view.
        let declared = definitions();
        for existing in tools.definitions() {
            if let Some(own) = declared.iter().find(|tool| tool.name == existing.name) {
                return Err(format!(
                    "tool \"{}\" has several definitions in the scope that decides it (described as {}, {}); register or include one definition per name",
                    own.name,
                    summary(&existing.description),
                    summary(&own.description)
                ));
            }
        }
        let agents: Arc<dyn LiveAgents> = ctx.get::<Agents>("agents").ok_or("the agents service is unavailable")?;
        let team = TeamTools::new(service, tools, agents);
        let warner = ctx.clone();
        let warn = move |message: String| warner.warn(message);
        {
            let team = Arc::downgrade(&team);
            ctx.on::<AgentCreated>(Arc::new(move |agent: AgentRef| {
                let synced = team.upgrade().map_or(Ok(()), |team| team.sync(&agent));
                Box::pin(async move { synced })
            }))?;
        }
        {
            let (team, warn) = (Arc::downgrade(&team), warn.clone());
            ctx.on::<SubagentStart>(Arc::new(move |info: &Value| {
                if let Some(Err(error)) = team.upgrade().map(|team| team.sync_started(info)) {
                    warn(format!("tool-agent-team: {error}"));
                }
            }))?;
        }
        {
            // A root mode change reaches every descendant.
            let (team, warn) = (Arc::downgrade(&team), warn.clone());
            ctx.on::<SessionEvent>(Arc::new(move |_agent: &AgentRef, event: &Value| {
                if event["type"] == "team/mode" {
                    if let Some(team) = team.upgrade() {
                        team.sync_all(&warn);
                    }
                }
            }))?;
        }
        {
            // A disposed root leaves its children without Team mode.
            let (team, warn) = (Arc::downgrade(&team), warn.clone());
            ctx.on::<AgentDisposed>(Arc::new(move |_agent: &AgentRef| {
                if let Some(team) = team.upgrade() {
                    team.sync_all(&warn);
                }
            }))?;
        }
        {
            let team = team.clone();
            prompt.section_with(
                ctx,
                PromptSection {
                    name: "team:policy".into(),
                    order: crate::plugins::core::section_order("TEAM_POLICY")?,
                    text: Text::Fallible(Arc::new(move |context: &AssembleContext| team.policy(context))),
                    interpolate: true,
                },
                SectionLifecycle { retirement: Some(TEAM_POLICY_RETIREMENT.into()), ..SectionLifecycle::default() },
            )?;
        }
        {
            let team = team.clone();
            ctx.effect(move || team.clear())?;
        }
        // Agents created before this plugin loaded receive no creation event.
        team.sync_all(&warn);
        Ok(())
    }
}

/// `JSON.stringify(summaryLine(description))`.
fn summary(description: &str) -> String {
    let line = description.split('\n').next().unwrap_or_default();
    let line = if crate::plugins::agentflow::js_len(line) > 80 {
        format!("{}…", crate::plugins::agentflow::js_slice_to(line, 79))
    } else {
        line.to_owned()
    };
    crate::plugins::agentflow::json_string(&line)
}
