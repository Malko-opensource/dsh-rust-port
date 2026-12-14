//! `@deepseek-ai/dsh-tool-goal` (packages/goal/tool-goal): the model-facing
//! `get_goal`, `create_goal` and `update_goal` tools over `ctx.goals`, their
//! execution-time authority (`authority.ts`) and the terminal wrap-up
//! context (`wrapup.ts`).
use super::goal::{CreateGoalRequest, EditGoalRequest, GoalRef, GoalService, GoalView};
use super::interim_host::{
    is_live, session_of, AgentStatusTracker, Initiator, ToolRunContextExt, TurnBoundary,
};
use super::{
    bound_context_summary, js_trim, json_string, safe_integer, text_block, user_message,
    validate_args, HarnessError, OutputFnTool,
};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::system_prompt::{PromptSection, SectionLifecycle, SystemPrompt, Text};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::Context;
use serde_json::{json, Map, Value};
use std::sync::{Arc, LazyLock};

const CREATE_DESCRIPTION: &str = "Create a persisted goal that keeps this session working across automatic continuation rounds. Use it when the direct human request is a long-running objective, even if the user did not say \"goal\"; not for single-turn work.";
const GET_DESCRIPTION: &str =
    "Read the current session goal, including the id and revision that update_goal requires.";

static CREATE_PARAMETERS: LazyLock<Value> = LazyLock::new(|| {
    json!({"type": "object", "properties": {
        "objective": {"type": "string", "description": "The concrete completion objective inferred from the direct human request."},
        "max_goal_rounds": {"type": "number", "description": "Optional positive safe-integer limit on automatic continuation rounds."}
    }, "required": ["objective"]})
});

static UPDATE_PARAMETERS: LazyLock<Value> = LazyLock::new(|| {
    json!({"type": "object", "properties": {
        "goal_id": {"type": "string", "description": "Exact id returned by get_goal."},
        "revision": {"type": "number", "description": "Exact positive revision returned by get_goal."},
        "action": {"type": "string", "description": "edit, pause, and resume require a direct top-level human request. complete and blocked are also allowed during an automatic continuation of this goal; blocked is rejected before the configured minimum round count.", "enum": ["edit", "pause", "resume", "complete", "blocked"]},
        "objective": {"type": "string", "description": "Replacement objective; valid only with action edit."},
        "max_goal_rounds": {"type": "number", "description": "Replacement cap; valid only with action edit."},
        "blocked_reason": {"type": "string", "description": "Required only with action blocked: the concrete condition that persisted across rounds and blocks progress."}
    }, "required": ["goal_id", "revision", "action"]})
});

/// `guidance(blockedAfter)`.
pub fn guidance(blocked_after: i64) -> String {
    format!(
        "create_goal may infer goal intent from a direct human request in any language. After session resume or fork, an active goal is disarmed: when a human asks to continue or resume in any wording or language, use update_goal action resume to rearm it. Mark complete only when the objective is actually achieved. Mark blocked only after the same blocking condition persists for at least {blocked_after} consecutive goal rounds, and report that concrete condition in blocked_reason; difficulty, uncertainty, or useful remaining work is not blocked."
    )
}

const GROUNDING: &str = "Report only what earlier rounds and tool results in this session actually establish; when a detail is not in the session, say so instead of inventing it. ";

/// `renderWrapupContext(objective, blockedReason?)`.
pub fn render_wrapup_context(objective: &str, blocked_reason: Option<&str>) -> Vec<Value> {
    let heading = format!("Objective: {}\n", json_string(objective));
    let text = match blocked_reason {
        None => format!(
            "<goal_complete>\n{heading}The goal is marked complete and this autonomous run is ending. Write the closing message to the user now: state the outcome, summarize what was done and how it was verified, and point to the concrete results (files, commits, or other artifacts). {GROUNDING}Note anything the user should review or do next. Address the user directly. Do not call any more tools in this run; further work waits for the user's next instruction.\n</goal_complete>"
        ),
        Some(reason) => format!(
            "<goal_blocked>\n{heading}Blocked: {}\nThe goal is marked blocked and this autonomous run is ending. Write the closing message to the user now: state what has been completed so far, describe the concrete blocking condition and what you tried, and say exactly what you need from the user to continue. {GROUNDING}Address the user directly. Do not call any more tools in this run; further work waits for the user's next instruction.\n</goal_blocked>",
            json_string(reason)
        ),
    };
    vec![text_block(text)]
}

fn reject(message: &str, code: &str) -> HarnessError {
    HarnessError::new("HarnessError", message, code)
}

/// `GoalToolExecution`.
pub struct GoalToolExecution {
    pub agent: AgentRef,
    pub events: Vec<Value>,
    pub open_turn_start_seq: u64,
}

/// `goalToolExecution(ctx, exec)`.
pub fn goal_tool_execution(agent: &AgentRef) -> Result<GoalToolExecution, HarnessError> {
    if !is_live(agent)
        || AgentStatusTracker::status(agent) != "running"
        || Initiator::current().as_deref() != Some(agent.id().as_str())
    {
        return Err(reject(
            "goal tools require the exact live calling agent inside its active driver",
            "GOAL_TOOL_DRIVER_REQUIRED",
        ));
    }
    let events = session_of(agent)
        .and_then(|session| session.events())
        .map_err(|error| reject(&error, "GOAL_TOOL_DRIVER_REQUIRED"))?;
    let Some(open_turn_start_seq) = TurnBoundary::of_events(&events).open_turn_start_seq else {
        return Err(reject(
            "goal tools require an open model turn",
            "GOAL_TOOL_DRIVER_REQUIRED",
        ));
    };
    Ok(GoalToolExecution {
        agent: agent.clone(),
        events,
        open_turn_start_seq,
    })
}

fn some_open_turn_event(execution: &GoalToolExecution, predicate: impl Fn(&Value) -> bool) -> bool {
    execution.events.iter().any(|event| {
        event["seq"]
            .as_u64()
            .is_some_and(|seq| seq > execution.open_turn_start_seq)
            && predicate(event)
    })
}

fn has_direct_human_input(execution: &GoalToolExecution) -> bool {
    if !is_live(&execution.agent) || execution.agent.header()["origin"] == "subagent" {
        return false;
    }
    some_open_turn_event(execution, |event| {
        event["type"] == "user/message" && event["data"]["source"]["kind"] == "user"
    })
}

fn is_matching_goal_round(execution: &GoalToolExecution, goal: &GoalView) -> bool {
    some_open_turn_event(execution, |event| {
        let source = &event["data"]["source"];
        event["type"] == "user/message"
            && source["kind"] == "goal"
            && source["goalId"] == goal.goal.id.as_str()
            && source["revision"].as_f64() == Some(goal.goal.revision as f64)
            && source["round"].as_f64() == Some(goal.rounds_started as f64)
    })
}

/// `requireDirectHuman(ctx, execution)`.
pub fn require_direct_human(execution: &GoalToolExecution) -> Result<(), HarnessError> {
    if has_direct_human_input(execution) {
        return Ok(());
    }
    Err(reject(
        "this goal operation requires a direct human turn on a top-level agent",
        "GOAL_TOOL_AUTHORITY_REQUIRED",
    ))
}

/// `GoalToolAuthority`.
pub enum GoalToolAuthority {
    DirectHuman,
    GoalRound(GoalView),
}

/// `completionAuthority(ctx, execution)`.
pub fn completion_authority(
    goals: &GoalService,
    execution: &GoalToolExecution,
) -> Result<GoalToolAuthority, HarnessError> {
    if has_direct_human_input(execution) {
        return Ok(GoalToolAuthority::DirectHuman);
    }
    if let Some(goal) = goals.get(&execution.agent)? {
        if is_matching_goal_round(execution, &goal) {
            return Ok(GoalToolAuthority::GoalRound(goal));
        }
    }
    Err(reject(
        "complete and blocked require a direct human turn or the current goal round",
        "GOAL_TOOL_AUTHORITY_REQUIRED",
    ))
}

/// `goalValue(goal)`.
pub fn goal_value(goal: Option<&GoalView>) -> Value {
    let Some(goal) = goal else {
        return json!({"goal": null});
    };
    let mut inner = Map::new();
    inner.insert("id".into(), goal.goal.id.clone().into());
    inner.insert("revision".into(), goal.goal.revision.into());
    inner.insert("objective".into(), goal.goal.objective.clone().into());
    inner.insert("phase".into(), goal.goal.phase.clone().into());
    inner.insert("roundsStarted".into(), goal.rounds_started.into());
    inner.insert("maxGoalRounds".into(), goal.goal.max_goal_rounds.into());
    if let Some(reason) = &goal.goal.blocked_reason {
        inner.insert(
            "blockedReason".into(),
            json!({"code": reason.code, "message": reason.message}),
        );
    }
    json!({"goal": Value::Object(inner), "activation": goal.activation})
}

fn goal_ref(goal_id: &str, revision: &Value) -> Result<GoalRef, HarnessError> {
    match safe_integer(revision) {
        Some(revision) if !goal_id.is_empty() && js_trim(goal_id) == goal_id && revision >= 1 => {
            Ok(GoalRef {
                id: goal_id.to_owned(),
                revision,
            })
        }
        _ => Err(reject(
            "goal_id must be non-empty and revision must be a positive safe integer",
            "GOAL_TOOL_INVALID_UPDATE",
        )),
    }
}

fn has_text(value: Option<&str>) -> Option<&str> {
    value.filter(|text| !text.is_empty())
}

fn has_round_cap(value: Option<f64>) -> Option<f64> {
    value.filter(|cap| *cap != 0.0)
}

struct Runtime {
    goals: Arc<GoalService>,
    blocked_after: i64,
}

impl Runtime {
    fn get(&self, call: &ToolInvocation) -> Result<Value, HarnessError> {
        let execution = goal_tool_execution(&call.agent)?;
        Ok(goal_value(self.goals.get(&execution.agent)?.as_ref()))
    }

    fn create(&self, call: &ToolInvocation) -> Result<Value, HarnessError> {
        let args = &call.arguments;
        let execution = goal_tool_execution(&call.agent)?;
        require_direct_human(&execution)?;
        let goal = self.goals.create(
            &execution.agent,
            &CreateGoalRequest {
                objective: args["objective"].as_str().unwrap_or_default().to_owned(),
                max_goal_rounds: args.get("max_goal_rounds").and_then(Value::as_f64),
            },
        )?;
        Ok(goal_value(Some(&goal)))
    }

    fn update(&self, call: &ToolInvocation) -> Result<Value, HarnessError> {
        let args = &call.arguments;
        let execution = goal_tool_execution(&call.agent)?;
        let goal_ref = goal_ref(args["goal_id"].as_str().unwrap_or_default(), &args["revision"])?;
        let action = args["action"].as_str().unwrap_or_default();
        let agent = &execution.agent;
        if action == "edit" {
            require_direct_human(&execution)?;
            let goal = self.goals.edit(
                agent,
                &goal_ref,
                &EditGoalRequest {
                    objective: has_text(args.get("objective").and_then(Value::as_str))
                        .map(str::to_owned),
                    max_goal_rounds: has_round_cap(
                        args.get("max_goal_rounds").and_then(Value::as_f64),
                    ),
                },
            )?;
            return Ok(goal_value(Some(&goal)));
        }
        if action == "pause" || action == "resume" {
            require_direct_human(&execution)?;
            let current = self.goals.get(agent)?;
            if action == "resume"
                && current.as_ref().is_some_and(|current| {
                    current.goal.id == goal_ref.id
                        && current.goal.revision == goal_ref.revision
                        && current.goal.phase == "paused"
                })
            {
                return Err(reject(
                    "the model cannot resume a paused goal; the user must resume it",
                    "GOAL_TOOL_RESUME_PAUSED",
                ));
            }
            let goal = if action == "pause" {
                self.goals.pause(agent, &goal_ref)?
            } else {
                self.goals.resume(agent, &goal_ref)?
            };
            return Ok(goal_value(Some(&goal)));
        }
        let authority = completion_authority(&self.goals, &execution)?;
        let blocked_reason = args.get("blocked_reason").and_then(Value::as_str);
        if action == "blocked" && blocked_reason.is_none_or(|reason| js_trim(reason).is_empty()) {
            return Err(reject(
                "blocked_reason is required with action blocked",
                "GOAL_TOOL_INVALID_UPDATE",
            ));
        }
        if let GoalToolAuthority::GoalRound(goal) = &authority {
            if action == "blocked" && goal.rounds_started < self.blocked_after {
                return Err(reject(
                    &format!(
                        "blocked requires at least {} consecutive goal rounds; current round is {}",
                        self.blocked_after, goal.rounds_started
                    ),
                    "GOAL_TOOL_BLOCK_THRESHOLD",
                ));
            }
        }
        let goal = if action == "complete" {
            self.goals.complete(agent, &goal_ref)?
        } else {
            self.goals.block(
                agent,
                &goal_ref,
                &json!({"code": "model-reported", "message": blocked_reason.unwrap_or_default()}),
            )?
        };
        if matches!(authority, GoalToolAuthority::GoalRound(_)) {
            let content = if action == "complete" {
                render_wrapup_context(&goal.goal.objective, None)
            } else {
                render_wrapup_context(&goal.goal.objective, blocked_reason)
            };
            let message = user_message(
                content,
                json!({
                    "kind": "tool-goal",
                    "form": "notice",
                    "summary": bound_context_summary(&format!("{action}: {}", goal.goal.objective)),
                }),
            );
            ToolRunContextExt::defer_context(agent, &message)
                .map_err(|error| HarnessError::new("Error", error, ""))?;
        }
        Ok(goal_value(Some(&goal)))
    }
}

type Body = fn(&Runtime, &ToolInvocation) -> Result<Value, HarnessError>;

fn register(
    ctx: &Context,
    tools: &Arc<Tools>,
    runtime: &Arc<Runtime>,
    name: &str,
    description: &str,
    parameters: Value,
    body: Body,
) -> Result<(), String> {
    let runtime = runtime.clone();
    let schema = parameters.clone();
    tools.register(
        ctx,
        ToolDefinition {
            name: name.into(),
            description: description.into(),
            parameters,
            defer_loading: false,
        },
        Some(Arc::new(OutputFnTool(move |call: ToolInvocation| {
            let runtime = runtime.clone();
            let schema = schema.clone();
            Box::pin(async move {
                let mut call = call;
                call.arguments = super::parse_arguments(&call.arguments);
                let violations = validate_args(&schema, &call.arguments);
                if !violations.is_empty() {
                    return super::args_failure(&violations);
                }
                let agent = call.agent.clone();
                Initiator::with(&agent, async move {
                    match body(&runtime, &call) {
                        Ok(value) => super::tool_success(value.to_string(), value),
                        Err(error) => super::tool_failure(&error),
                    }
                })
                .await
            }) as crate::plugin_host::BoxFuture<'static, ToolOutcome>
        }, name.to_owned()))),
    )?;
    Ok(())
}

struct ToolGoalPlugin;

impl Plugin for ToolGoalPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-tool-goal"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents", "goals", "tools", "systemPrompt"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let blocked_after = match config.get("blockedAfterConsecutiveRounds") {
            None | Some(Value::Null) => 3,
            Some(value) => safe_integer(value)
                .filter(|rounds| *rounds >= 1)
                .ok_or("blockedAfterConsecutiveRounds must be a positive safe integer")?,
        };
        AgentStatusTracker::track(ctx)?;
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("systemPrompt service is unavailable")?;
        prompt.section_with(
            ctx,
            PromptSection {
                name: "tool:goal".into(),
                order: crate::plugins::core::section_order("TOOL_GOAL")?,
                text: Text::Static(guidance(blocked_after)),
                interpolate: true,
            },
            SectionLifecycle { retirement: Some("The goal-management tools are no longer available. Their guidance no longer applies.".into()), ..SectionLifecycle::default() },
        )?;
        let tools = ctx.get::<Tools>("tools").ok_or("tools service is unavailable")?;
        let runtime = Arc::new(Runtime {
            goals: ctx
                .get::<GoalService>("goals")
                .ok_or("goals service is unavailable")?,
            blocked_after,
        });
        register(ctx, &tools, &runtime, "get_goal", GET_DESCRIPTION, json!({"type": "object", "properties": {}}), Runtime::get)?;
        register(ctx, &tools, &runtime, "create_goal", CREATE_DESCRIPTION, CREATE_PARAMETERS.clone(), Runtime::create)?;
        register(ctx, &tools, &runtime, "update_goal", "Update the current goal.", UPDATE_PARAMETERS.clone(), Runtime::update)?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-tool-goal").then(|| Arc::new(ToolGoalPlugin) as Arc<dyn Plugin>)
}
