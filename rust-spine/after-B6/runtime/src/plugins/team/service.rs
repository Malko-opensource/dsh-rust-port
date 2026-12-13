//! `@deepseek-ai/dsh-agent-team` (packages/team/agent-team/src/index.ts):
//! the `agentTeams` service — shared task boards owned by subagent tree
//! roots, backed by the exact live Lead Session log.
use super::error::{TeamError, TeamFailure};
use super::host::{append, flush, state_of, RuntimeTree, TeamTree};
use super::journal::Journal;
use super::projection::TeamProjectionDefinition;
use super::task_board::TaskBoard;
use super::types::{CreateTaskRequest, TaskAction, TaskView, UpdateTaskRequest};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentCreated, SessionStartSource};
use crate::plugin_host::registries::projections::{ProjectionHandle, SessionProjections, WireView};
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use crate::plugins::subagent::error::Failure;
use crate::plugins::subagent::interim_host::{same_agent, AgentRc};
use crate::plugins::subagent::service::SubagentRuntime;
use serde_json::{json, Value};
use std::sync::{Arc, Weak};

pub const PACKAGE: &str = "@deepseek-ai/dsh-agent-team";

const DEFAULT_MAX_TASKS: u64 = 256;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// Configuration keys removed when Team reused subagent creation and messaging.
const REMOVED_CONFIG_KEYS: [&str; 3] = ["maxMembers", "maxMessageBytes", "disposalTimeoutMs"];

/// `TeamService.Config` after its Schemastery parse and the constructor's
/// checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeamConfig {
    pub max_tasks: u64,
    pub default_enabled: bool,
}

impl TeamConfig {
    /// `z.object({ maxTasks: z.number().step(1).min(1).default(256),
    /// defaultEnabled: z.boolean().default(false) })`, then the
    /// constructor: removed keys, then `positiveLimit('maxTasks', …)`.
    pub fn parse(config: &Value) -> Result<Self, String> {
        let empty = serde_json::Map::new();
        let record = match config {
            Value::Null => &empty,
            Value::Object(record) => record,
            other => return Err(format!("expected object but got {other}")),
        };
        let max_tasks = match record.get("maxTasks") {
            None | Some(Value::Null) => DEFAULT_MAX_TASKS as f64,
            Some(value) => {
                let Some(number) = value.as_f64() else {
                    return Err(format!("expected number but got {value}"));
                };
                if number.fract() != 0.0 {
                    return Err(format!("expected number to be a multiple of 1 but got {number}"));
                }
                if number < 1.0 {
                    return Err(format!("expected number >= 1 but got {number}"));
                }
                number
            }
        };
        let default_enabled = match record.get("defaultEnabled") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(flag)) => *flag,
            Some(other) => return Err(format!("expected boolean but got {other}")),
        };
        for key in REMOVED_CONFIG_KEYS {
            if record.contains_key(key) {
                return Err(format!(
                    "agent-team: {key} is no longer supported; teammates are subagents, so subagent limits and inbox delivery apply"
                ));
            }
        }
        if max_tasks > MAX_SAFE_INTEGER {
            return Err("maxTasks must be a positive safe integer".into());
        }
        Ok(Self { max_tasks: max_tasks as u64, default_enabled })
    }
}

/// The `agentTeams` service.
pub struct TeamService {
    tree: Arc<dyn TeamTree>,
    board: Arc<TaskBoard>,
}

impl TeamService {
    /// A service over `tree`; `projection` is the registered `agentTeam`
    /// unit (without one, reads fold the agent's log directly).
    pub fn new(
        tree: Arc<dyn TeamTree>,
        max_tasks: u64,
        projection: Option<ProjectionHandle<TeamProjectionDefinition>>,
    ) -> Arc<Self> {
        let board = Arc::new(TaskBoard { tree: tree.clone(), journal: Journal::default(), max_tasks, projection });
        Arc::new(Self { tree, board })
    }

    pub fn tree(&self) -> &Arc<dyn TeamTree> {
        &self.tree
    }

    /// Leads with a queued or running task operation (tests).
    pub fn pending_leads(&self) -> usize {
        self.board.journal.pending_leads()
    }

    /// The `agentTeam` state of `agent`'s own Session (unchecked).
    pub fn projected(&self, agent: &AgentRc) -> super::projection::TeamProjectionState {
        state_of(self.board.projection.as_ref(), agent)
    }

    /// `isEnabled(caller)`: the Team selection of the caller's tree.
    pub fn is_enabled(&self, caller: &AgentRc) -> Result<bool, Failure> {
        let root = self.tree.root_of(caller)?;
        Ok(self.projected(&root).enabled == Some(true))
    }

    /// `setEnabled(agent, enabled, signal)`: the selection is appended when
    /// called (before the returned future runs) and the future settles after
    /// the Lead Session flushes. A descendant caller is `TEAM_LEAD_REQUIRED`;
    /// a flush failure propagates and the appended selection stays active.
    pub fn set_enabled(
        &self,
        agent: &AgentRc,
        enabled: bool,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<(), TeamFailure>> {
        let flushing = (|| -> Result<_, TeamFailure> {
            let root = self.tree.root_of(agent)?;
            if !same_agent(&root, agent) {
                return Err(TeamError::new("change Team mode from the root Session", "TEAM_LEAD_REQUIRED").into());
            }
            if signal.as_ref().is_some_and(|signal| *signal.borrow()) {
                return Err(Failure::Aborted.into());
            }
            if self.is_enabled(&root)? != enabled {
                append(&root, "team/mode", json!({ "enabled": enabled }))?;
            }
            Ok(flush(&root))
        })();
        Box::pin(async move {
            flushing?.await?;
            Ok(())
        })
    }

    /// `createTask(caller, request, signal)`.
    pub fn create_task(
        &self,
        caller: &AgentRc,
        request: CreateTaskRequest,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<TaskView, TeamFailure>> {
        match self.tree.root_of(caller) {
            Ok(root) => self.board.create(caller.clone(), root, request, signal),
            Err(error) => Box::pin(async move { Err(error.into()) }),
        }
    }

    /// `getTask(caller, id)`: the latest value, including a deleted tombstone.
    pub fn get_task(&self, caller: &AgentRc, id: &str) -> Result<TaskView, TeamFailure> {
        self.board.get(&self.tree.root_of(caller)?, id)
    }

    /// `listTasks(caller)`: current non-deleted tasks in creation order.
    pub fn list_tasks(&self, caller: &AgentRc) -> Result<Vec<TaskView>, TeamFailure> {
        self.board.list(&self.tree.root_of(caller)?)
    }

    /// `updateTask(caller, request, signal)`.
    pub fn update_task(
        &self,
        caller: &AgentRc,
        request: UpdateTaskRequest,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<TaskView, TeamFailure>> {
        match self.tree.root_of(caller) {
            Ok(root) => self.board.update(caller.clone(), root, request, signal),
            Err(error) => Box::pin(async move { Err(error.into()) }),
        }
    }

    /// The `defaultEnabled` initialization of one announced agent: a new
    /// root (not a resume, not a subagent child) without a saved selection
    /// is enabled before its first step.
    pub fn initialize_default(self: &Arc<Self>, agent: &AgentRef) -> BoxFuture<'static, Result<(), TeamFailure>> {
        // Child activation ownership is registered after agent/created settles.
        if agent.start_source() != SessionStartSource::Startup || agent.header()["origin"] == "subagent" {
            return Box::pin(async { Ok(()) });
        }
        let agent = self.tree.caller(agent);
        if self.projected(&agent).enabled.is_some() {
            return Box::pin(async { Ok(()) });
        }
        self.set_enabled(&agent, true, None)
    }
}

/// `Team mode` as other packages read it (`ctx.get('agentTeams')?.
/// isEnabled(agent)`): `None` without the service.
pub fn team_enabled(ctx: &Context, agent: &AgentRc) -> Option<Result<bool, Failure>> {
    ctx.get::<TeamService>("agentTeams").map(|service| service.is_enabled(agent))
}

/// The service's Remote and JavaScript face. `setEnabled` is the original's
/// one `@Remote` method (`agentTeams/setEnabled`, wire `agentId`); the other
/// methods are what a JavaScript plugin reaches through `ctx.agentTeams`.
struct TeamBridge(Weak<TeamService>);

fn text_list(value: &Value) -> Option<Vec<String>> {
    value.as_array()?.iter().map(|item| item.as_str().map(str::to_owned)).collect()
}

fn optional_text(request: &Value, key: &str) -> Option<String> {
    request.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn create_request(request: &Value) -> CreateTaskRequest {
    CreateTaskRequest {
        subject: optional_text(request, "subject").unwrap_or_default(),
        description: optional_text(request, "description").unwrap_or_default(),
        blocked_by: request.get("blockedBy").and_then(text_list),
        write_scopes: request.get("writeScopes").and_then(text_list),
    }
}

fn update_request(request: &Value) -> Result<UpdateTaskRequest, String> {
    let action = request["action"].as_str().and_then(TaskAction::parse).ok_or_else(|| {
        format!("unsupported task action {}", request["action"].as_str().unwrap_or("undefined"))
    })?;
    Ok(UpdateTaskRequest {
        task_id: optional_text(request, "taskId").unwrap_or_default(),
        expected_revision: request["expectedRevision"].as_f64().unwrap_or(f64::NAN),
        action,
        subject: optional_text(request, "subject"),
        description: optional_text(request, "description"),
        blocked_by: request.get("blockedBy").and_then(text_list),
        write_scopes: request.get("writeScopes").and_then(text_list),
        owner: optional_text(request, "owner"),
    })
}

impl ServiceBridge for TeamBridge {
    fn call(&self, caller: Context, method: String, args: Vec<Value>) -> BoxFuture<'static, Result<Value, String>> {
        let service = self.0.upgrade();
        Box::pin(async move {
            let service = service.ok_or("the agentTeams service is unavailable")?;
            let agent = || -> Result<AgentRc, String> {
                let handle = crate::plugins::agent_loop::agent_arg(&caller, args.first())?;
                Ok(service.tree.caller(&handle))
            };
            let message = |error: TeamFailure| error.message();
            let request = args.get(1).cloned().unwrap_or(Value::Null);
            match method.as_str() {
                "setEnabled" => {
                    let enabled = args.get(1).and_then(Value::as_bool).ok_or("setEnabled: argument 1 must be a boolean")?;
                    service.set_enabled(&agent()?, enabled, None).await.map_err(message)?;
                    Ok(Value::Null)
                }
                "isEnabled" => Ok(service.is_enabled(&agent()?).map_err(|error| error.message())?.into()),
                "listTasks" => Ok(Value::Array(
                    service.list_tasks(&agent()?).map_err(message)?.iter().map(TaskView::to_json).collect(),
                )),
                "getTask" => {
                    let id = request.as_str().unwrap_or_default().to_owned();
                    Ok(service.get_task(&agent()?, &id).map_err(message)?.to_json())
                }
                "createTask" => {
                    let task = service.create_task(&agent()?, create_request(&request), None).await.map_err(message)?;
                    Ok(task.to_json())
                }
                "updateTask" => {
                    let request = update_request(&request)?;
                    let task = service.update_task(&agent()?, request, None).await.map_err(message)?;
                    Ok(task.to_json())
                }
                _ => Err(format!("agentTeams.{method}() is not available to JavaScript plugins")),
            }
        })
    }
}

/// `@deepseek-ai/dsh-agent-team`: provides `agentTeams`. Without
/// `sessionPersistence` the service stays unavailable, as in the original.
pub struct AgentTeamPlugin;

impl Plugin for AgentTeamPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        // The original also injects `sessions`; the Rust host flushes
        // through each agent and composes no `sessions` service.
        Inject::required(&["agents", "sessionPersistence", "sessionProjections", "subagents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = TeamConfig::parse(&config)?;
        let runtime = ctx.get::<SubagentRuntime>("subagents").ok_or("the subagents service is unavailable")?;
        let projections = ctx
            .get::<SessionProjections>("sessionProjections")
            .ok_or("the sessionProjections service is unavailable")?;
        // `wire: { viewSchema: teamProjectionSchema, view: teamProjectionView }`.
        let projection = projections.register_wire(
            ctx,
            TeamProjectionDefinition,
            WireView::new(super::projection::team_projection_view),
        )?;
        let service = TeamService::new(Arc::new(RuntimeTree(runtime)), config.max_tasks, Some(projection));
        if config.default_enabled {
            let initializer = Arc::downgrade(&service);
            ctx.on::<AgentCreated>(Arc::new(move |agent: AgentRef| {
                let Some(service) = initializer.upgrade() else { return Box::pin(async { Ok(()) }) };
                let initializing = service.initialize_default(&agent);
                Box::pin(async move { initializing.await.map_err(|error| error.message()) })
            }))?;
        }
        ctx.provide("agentTeams", service.clone(), Some(Arc::new(TeamBridge(Arc::downgrade(&service)))))?;
        Ok(())
    }
}
