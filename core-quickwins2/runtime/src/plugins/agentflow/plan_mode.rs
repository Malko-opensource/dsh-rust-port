//! `@deepseek-ai/dsh-plan-mode` (packages/plan/plan-mode): logged per-agent
//! plan state (`plan/mode`), the `plan:policy` / `plan:status` sections, the
//! `/plan` command and the step-boundary commit of selected state
//! (`ctx.planMode`).
//!
//! `exit_plan_mode` presents the plan for review through `userQuestions`
//! and, on approval, leaves plan mode at the next accepted step. The Rust
//! tools registry has no per-agent admission (spine ask 24), so the tool is
//! offered to every agent and refuses outside plan mode.
use super::interim_host::{
    session_of, user_questions, AgentControl, ProjectionDefinition, ProjectionHandle,
    SessionProjections, SurfaceOp, TurnBoundary,
};
use super::repeat_tool_reminder::instance_of;
use super::{args_error, js_trim, text_block, user_message, validate_args, FnTool, HarnessError};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{
    AgentDisposed, AgentPreStep, PreStep, PreStepDecision, PreStepNext,
};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::registries::commands::{
    CommandDefinition, CommandInvocation, CommandResult, Commands,
};
use crate::plugin_host::registries::system_prompt::{
    AssembleContext, PromptSection, SectionLifecycle, SystemPrompt, Text,
};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

/// The model-facing exit tool's name.
pub const EXIT_PLAN_MODE: &str = "exit_plan_mode";

/// The review question's id, echoed in the answer.
const REVIEW_ID: &str = "plan-review";
const APPROVE_LABEL: &str = "Approve";
const KEEP_PLANNING_LABEL: &str = "Keep planning";

const EXIT_DESCRIPTION: &str = "Use only in plan mode. Present your plan for the user's review and, on approval, leave plan mode. The user may approve (carry out the plan from your next step) or keep planning — their feedback comes back in the tool result; revise and present again.";

static EXIT_PARAMETERS: LazyLock<Value> = LazyLock::new(|| {
    json!({"type": "object", "properties": {
        "plan": {"type": "string", "description": "The complete plan, as markdown, starting with a # heading that names it."}
    }, "required": ["plan"]})
});

static PLAN_HEADING: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"^#\s+\S").expect("heading pattern"));

/// `PlanUnitState`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanUnitState {
    pub active: bool,
    pub wanted: Option<bool>,
    /// `(commandId, wanted)`.
    pub running: Option<(String, bool)>,
    pub entered: bool,
}

impl PlanUnitState {
    /// The wire view `{ active, pending }`.
    pub fn view(&self) -> Value {
        let wanted = self.running.as_ref().map(|running| running.1).or(self.wanted);
        json!({"active": self.active, "pending": wanted.is_some_and(|wanted| wanted != self.active)})
    }
}

/// `planProjectionDefinition.apply`.
pub fn apply_plan_projection(mut state: PlanUnitState, event: &Value) -> PlanUnitState {
    let data = &event["data"];
    match event["type"].as_str().unwrap_or_default() {
        "command/run" if data["name"] == "plan" => {
            let Some(args) = data["args"].as_str() else {
                return state;
            };
            let wanted = js_trim(args) != "off";
            state.running = Some((data["commandId"].as_str().unwrap_or_default().to_owned(), wanted));
        }
        "command/done"
            if state
                .running
                .as_ref()
                .is_some_and(|running| data["commandId"] == running.0.as_str()) =>
        {
            let running_wanted = state.running.take().expect("running").1;
            state.wanted = (data["kind"] == "success" && running_wanted != state.active)
                .then_some(running_wanted);
        }
        "plan/mode" => {
            let active = data["active"].as_bool().unwrap_or(false);
            state.active = active;
            state.wanted = None;
            state.entered = state.entered || active;
        }
        _ => {}
    }
    state
}

/// `planProjectionDefinition`.
pub fn plan_projection_definition() -> ProjectionDefinition<PlanUnitState> {
    ProjectionDefinition {
        key: "plan",
        init: PlanUnitState::default,
        apply: apply_plan_projection,
    }
}

/// `resolveConfig(config)`.
pub fn resolve_config(config: &Value) -> Result<String, String> {
    let section = config
        .get("section")
        .and_then(Value::as_str)
        .ok_or("PlanModeConfig needs a string `section`")?;
    if js_trim(section).is_empty() {
        return Err("PlanModeConfig needs a non-empty `section`".into());
    }
    let unknown: Vec<&str> = config
        .as_object()
        .into_iter()
        .flat_map(|map| map.keys())
        .map(String::as_str)
        .filter(|key| *key != "section")
        .collect();
    if !unknown.is_empty() {
        return Err(format!(
            "PlanModeConfig has unknown key(s) {} — config is {{ section }}",
            unknown.join(", ")
        ));
    }
    Ok(section.to_owned())
}

/// The outcome of [`PlanModeController::set`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetOutcome {
    Committed,
    Queued,
    Cancelled,
    Noop,
}

#[derive(Clone, Copy)]
struct Intent {
    active: bool,
    narrate: bool,
}

/// `ctx.planMode`.
pub struct PlanModeController {
    section: String,
    projection: ProjectionHandle<PlanUnitState>,
    /// Pending selections per agent instance (the original's
    /// `WeakMap<Session, …>`): a replacement agent with the same id never
    /// inherits one.
    pending: Mutex<HashMap<(String, usize), Intent>>,
    /// Set when the plugin unloads (a review may outlive it).
    disposed: AtomicBool,
}

fn key(agent: &AgentRef) -> (String, usize) {
    (agent.id(), instance_of(agent))
}

fn plan_error(message: impl Into<String>, code: &str) -> HarnessError {
    HarnessError::new("PlanModeError", message, code)
}

/// `narration(target)`.
pub fn narration(target: bool) -> Value {
    let text = if target {
        "The user switched this session to plan mode."
    } else {
        "The user switched this session back to the default mode."
    };
    user_message(
        vec![text_block(text)],
        json!({"kind": "plan-mode", "form": "notice", "summary": text}),
    )
}

impl PlanModeController {
    fn plan_state(&self, agent: &AgentRef) -> Result<PlanUnitState, HarnessError> {
        let session =
            session_of(agent).map_err(|error| plan_error(error, "PLAN_STATE_UNAVAILABLE"))?;
        self.projection
            .state_of(&*session)
            .map_err(|error| plan_error(error, "PLAN_STATE_UNAVAILABLE"))
    }

    fn logged_active(&self, agent: &AgentRef) -> Result<bool, HarnessError> {
        Ok(self.plan_state(agent)?.active)
    }

    fn pending(&self, agent: &AgentRef) -> Option<Intent> {
        self.pending.lock().unwrap().get(&key(agent)).copied()
    }

    fn has_open_turn(&self, agent: &AgentRef) -> Result<bool, HarnessError> {
        let events = session_of(agent)
            .and_then(|session| session.events())
            .map_err(|error| plan_error(error, "PLAN_STATE_UNAVAILABLE"))?;
        Ok(TurnBoundary::of_events(&events).open_turn_start_seq.is_some())
    }

    fn policy_text(&self, context: &AssembleContext) -> String {
        let Some(agent) = &context.agent else {
            return String::new();
        };
        let pending = self.pending(agent);
        let entered = self.plan_state(agent).map(|state| state.entered).unwrap_or(false);
        if entered || pending.is_some_and(|pending| pending.active) {
            format!(
                "The following instructions apply only while plan mode is active.\n\n{}",
                self.section
            )
        } else {
            String::new()
        }
    }

    fn status_text(&self, context: &AssembleContext) -> String {
        let Some(agent) = &context.agent else {
            return String::new();
        };
        let Ok(state) = self.plan_state(agent) else {
            return String::new();
        };
        let active = self
            .pending(agent)
            .map_or(state.active, |pending| pending.active);
        if !state.entered && !active {
            return String::new();
        }
        if active {
            "Plan mode is active. Follow the plan-mode instructions.".into()
        } else {
            "Plan mode is inactive. The plan-mode instructions no longer apply.".into()
        }
    }

    /// `get(agent)`: `{ active, pending? }`.
    pub fn get(&self, agent: &AgentRef) -> Result<Value, HarnessError> {
        let active = self.logged_active(agent)?;
        Ok(match self.pending(agent) {
            None => json!({"active": active}),
            Some(pending) => json!({"active": active, "pending": pending.active}),
        })
    }

    /// `set(agent, active)`.
    pub fn set(&self, agent: &AgentRef, active: bool) -> Result<SetOutcome, HarnessError> {
        let logged = self.logged_active(agent)?;
        let target = self.pending(agent).map_or(logged, |pending| pending.active);
        if active == target {
            return Ok(SetOutcome::Noop);
        }
        if self.has_open_turn(agent)? {
            self.pending.lock().unwrap().insert(
                key(agent),
                Intent {
                    active,
                    narrate: true,
                },
            );
            return Ok(if logged == active {
                SetOutcome::Cancelled
            } else {
                SetOutcome::Queued
            });
        }
        if active == logged {
            self.pending.lock().unwrap().remove(&key(agent));
            return Ok(SetOutcome::Cancelled);
        }
        session_of(agent)
            .and_then(|session| {
                session.append("plan/mode", json!({"active": active}), None, SurfaceOp::None)
            })
            .map_err(|error| HarnessError::new("Error", error, ""))?;
        self.pending.lock().unwrap().remove(&key(agent));
        AgentControl::inject(agent, &narration(active))
            .map_err(|error| HarnessError::new("Error", error, ""))?;
        Ok(SetOutcome::Committed)
    }

    /// `onBoundary(session)`: commit a pending selection.
    fn on_boundary(&self, agent: &AgentRef) -> Result<Option<Value>, String> {
        let Some(pending) = self.pending(agent) else {
            return Ok(None);
        };
        let logged = self.logged_active(agent).map_err(|error| error.message)?;
        if pending.active == logged {
            self.pending.lock().unwrap().remove(&key(agent));
            return Ok(None);
        }
        session_of(agent)?.append(
            "plan/mode",
            json!({"active": pending.active}),
            None,
            SurfaceOp::None,
        )?;
        self.pending.lock().unwrap().remove(&key(agent));
        Ok(pending.narrate.then(|| narration(pending.active)))
    }

    /// The `exit_plan_mode` body (index.ts:312-416): review the plan through
    /// `userQuestions`; on approval leave plan mode silently at the next
    /// accepted step. `Ok` is the rendered result, `Err` the thrown message.
    async fn exit(&self, ctx: &Context, call: &ToolInvocation) -> Result<bool, HarnessError> {
        let agent = &call.agent;
        if !self.logged_active(agent)? {
            return Err(plan_error(format!("{EXIT_PLAN_MODE} is only available in plan mode"), "PLAN_NOT_ACTIVE"));
        }
        let plan = call.arguments["plan"].as_str().unwrap_or_default();
        if !PLAN_HEADING.is_match(js_trim(plan)) {
            return Err(HarnessError::new(
                "ToolArgsError",
                args_error(&[format!("{EXIT_PLAN_MODE} requires a non-empty markdown plan starting with a # heading")]),
                "INVALID_ARGS",
            ));
        }
        let Some(questions) = user_questions(ctx) else {
            return Err(HarnessError::new(
                "ToolContextUnavailableError",
                "no user-questions channel is available to review the plan; ask the user to switch the session mode instead",
                "TOOL_CONTEXT_UNAVAILABLE",
            ));
        };
        let request = json!([{
            "id": REVIEW_ID,
            "header": "Plan review",
            "question": "Approve this plan and leave plan mode?",
            "detail": plan,
            "options": [
                {"label": APPROVE_LABEL, "description": "Leave plan mode; the plan is carried out from the next step."},
                {"label": KEEP_PLANNING_LABEL, "description": "Stay in plan mode; feedback goes back to the model."},
            ],
            "intent": {"kind": "plan-review", "approve": APPROVE_LABEL, "callId": call.call_id},
        }]);
        let answer = match questions.ask(agent, request, call.signal.clone()).await {
            Ok(answer) => answer,
            // A dismissed review ends the user's say, not the tool
            // (`exec.concludeTurn()` has no Rust host equivalent yet).
            Err(failure) if failure.code.as_deref() == Some("ASK_CANCELLED") => {
                return Ok(false);
            }
            Err(failure) => return Err(HarnessError::new("Error", failure.message, failure.code.unwrap_or_default())),
        };
        if self.disposed.load(Ordering::SeqCst) {
            return Err(plan_error(
                "the plan-mode service was reloaded while the plan was under review; present the plan again",
                "PLAN_REVIEW_INTERRUPTED",
            ));
        }
        let items: Vec<&Value> = answer["answers"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|entry| entry["id"] == REVIEW_ID)
            .collect();
        let item = (items.len() == 1).then(|| items[0]);
        let approved = item.is_some_and(|item| {
            item["selected"].as_array().is_some_and(|selected| selected.len() == 1 && selected[0] == APPROVE_LABEL)
                && item.get("custom").map_or(true, Value::is_null)
        });
        if !approved {
            let feedback = item.and_then(|item| item["custom"].as_str()).unwrap_or_default();
            let message = if feedback.is_empty() {
                "The user chose to keep planning; revise the plan and present it again.".to_owned()
            } else {
                format!("The user chose to keep planning; their feedback: {feedback}")
            };
            return Err(plan_error(message, "PLAN_REVISION_REQUESTED"));
        }
        // Plan guidance stays for the rest of this tool batch; the silent
        // selection is appended at the next accepted in-turn pre-step.
        self.pending.lock().unwrap().insert(key(agent), Intent { active: false, narrate: false });
        Ok(true)
    }
}

/// The exit tool's rendered `{ approved }` output.
fn render_exit(approved: bool) -> String {
    if approved {
        "Plan approved — plan mode exited; carry out the plan starting with your next step.".into()
    } else {
        "The user dismissed the plan review to reply in their own words; plan mode remains active.".into()
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

fn command(
    controller: &PlanModeController,
    invocation: &CommandInvocation,
) -> Result<CommandResult, String> {
    let success = |text: &str| CommandResult::Success {
        text: Some(text.into()),
        source_event_seq: None,
    };
    let agent = &invocation.agent;
    let message = js_trim(&invocation.raw_input);
    let attachments = &invocation.attachments;
    if message == "off" && !attachments.is_empty() {
        return Ok(CommandResult::Error {
            text: "Attachments cannot accompany /plan off.".into(),
        });
    }
    if message == "off" {
        return Ok(match controller.set(agent, false).map_err(|error| error.message)? {
            SetOutcome::Committed => success("Plan mode off."),
            SetOutcome::Queued => success("Leaving plan mode (applies from the next step)."),
            SetOutcome::Cancelled => success("Plan mode entry cancelled."),
            SetOutcome::Noop => {
                if controller.logged_active(agent).map_err(|error| error.message)? {
                    success("Leaving plan mode (applies from the next step).")
                } else {
                    success("Plan mode is already inactive.")
                }
            }
        });
    }
    let outcome = controller.set(agent, true).map_err(|error| error.message)?;
    if !message.is_empty() || !attachments.is_empty() {
        let mut content = attachments.clone();
        if !message.is_empty() {
            content.push(text_block(message));
        }
        AgentControl::steer(agent, &user_message(content, json!({"kind": "user"})))?;
    }
    Ok(success(if outcome == SetOutcome::Committed {
        "Plan mode on. Use /plan off to leave."
    } else {
        "Entering plan mode (applies from the next step). Use /plan off to leave."
    }))
}

/// The `ctx.inject(['commands'], ...)` child: `/plan` while a command
/// registry is composed, also when it is mounted after plan mode.
struct PlanCommand(Arc<PlanModeController>);

impl Plugin for PlanCommand {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-plan-mode#commands"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["commands"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let commands = ctx.get::<Commands>("commands").ok_or("the commands service is unavailable")?;
        let handler = self.0.clone();
        commands.register_with_input(
            ctx,
            CommandDefinition {
                definition_id: Some("@deepseek-ai/dsh-plan-mode".into()),
                name: "plan".into(),
                description: "Enter or leave plan mode".into(),
                accepts_attachments: true,
                record_input: true,
                handler: Arc::new(move |invocation: CommandInvocation| {
                    let controller = handler.clone();
                    Box::pin(async move { command(&controller, &invocation) })
                }),
            },
            "[off|message]",
        )?;
        Ok(())
    }
}

struct PlanModePlugin;

impl Plugin for PlanModePlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-plan-mode"
    }
    fn inject(&self) -> Inject {
        // The original also injects `sessionProjections`.
        Inject::required(&["tools", "systemPrompt", "agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let section = resolve_config(&config)?;
        let controller = Arc::new(PlanModeController {
            section,
            projection: SessionProjections::register(plan_projection_definition()),
            pending: Mutex::default(),
            disposed: AtomicBool::new(false),
        });
        let closed = controller.clone();
        ctx.effect(move || closed.disposed.store(true, Ordering::SeqCst))?;
        let forget = Arc::downgrade(&controller);
        ctx.on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| {
            if let Some(controller) = forget.upgrade() {
                controller.pending.lock().unwrap().remove(&key(agent));
            }
        }))?;
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("systemPrompt service is unavailable")?;
        let order = crate::plugins::core::section_order("PLAN_POLICY")?;
        let policy = controller.clone();
        prompt.section_with(
            ctx,
            PromptSection {
                name: "plan:policy".into(),
                order,
                text: Text::Provided(Arc::new(move |context| policy.policy_text(context))),
                interpolate: true,
            },
            SectionLifecycle {
                retirement: Some("Plan mode is no longer available. Its instructions no longer apply.".into()),
                ..SectionLifecycle::default()
            },
        )?;
        let status = controller.clone();
        prompt.section_with(
            ctx,
            PromptSection {
                name: "plan:status".into(),
                order: order + 1.0,
                text: Text::Provided(Arc::new(move |context| status.status_text(context))),
                interpolate: true,
            },
            SectionLifecycle {
                replacement: Some(String::new()),
                retirement: Some("Plan mode is inactive.".into()),
                ..SectionLifecycle::default()
            },
        )?;
        let steps = controller.clone();
        let warn = ctx.clone();
        ctx.on::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
            let controller = steps.clone();
            let ctx = warn.clone();
            Box::pin(async move {
                let decision = next().await?;
                let PreStepDecision::Enter { mut messages } = decision else {
                    return Ok(decision);
                };
                if *input.signal.borrow() {
                    return Ok(PreStepDecision::Enter { messages });
                }
                match controller.on_boundary(&input.agent) {
                    Ok(Some(narration)) => messages.push(narration),
                    Ok(None) => {}
                    Err(error) => ctx.warn(format!(
                        "dsh-plan-mode: failed to append selected plan mode at step start: {error}"
                    )),
                }
                Ok(PreStepDecision::Enter { messages })
            }) as BoxFuture<'static, Result<PreStepDecision, String>>
        }))?;
        // `ctx.inject(['commands'], ...)`: the command child activates only
        // when (and whenever) a command registry is composed.
        ctx.plugin(Arc::new(PlanCommand(controller.clone())), Value::Null, Default::default())?;
        let tools = ctx.get::<Tools>("tools").ok_or("tools service is unavailable")?;
        let exit = controller.clone();
        let exit_ctx = ctx.clone();
        tools.register(
            ctx,
            ToolDefinition {
                name: EXIT_PLAN_MODE.into(),
                description: EXIT_DESCRIPTION.into(),
                parameters: EXIT_PARAMETERS.clone(),
                defer_loading: false,
            },
            Some(Arc::new(FnTool(move |mut call: ToolInvocation| {
                let controller = exit.clone();
                let ctx = exit_ctx.clone();
                Box::pin(async move {
                    call.arguments = super::parse_arguments(&call.arguments);
                    let violations = validate_args(&EXIT_PARAMETERS, &call.arguments);
                    if !violations.is_empty() {
                        return super::args_failure(&violations);
                    }
                    match controller.exit(&ctx, &call).await {
                        Ok(approved) => super::tool_success(render_exit(approved), json!({"approved": approved})),
                        Err(error) => super::tool_failure(&error),
                    }
                }) as BoxFuture<'static, ToolOutcome>
            }))),
        )?;
        ctx.provide("planMode", controller, Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-plan-mode").then(|| Arc::new(PlanModePlugin) as Arc<dyn Plugin>)
}
