//! `@deepseek-ai/dsh-plan-mode` (packages/plan/plan-mode): logged per-agent
//! plan state (`plan/mode`), the `plan:policy` / `plan:status` sections, the
//! `/plan` command and the step-boundary commit of selected state
//! (`ctx.planMode`).
//!
//! `exit_plan_mode` is not registered: it needs per-agent tool admission and
//! `userQuestions`, which the Rust host does not expose yet.
use super::interim_host::{
    session_of, AgentControl, ProjectionDefinition, ProjectionHandle, SessionProjections,
    SurfaceOp, TurnBoundary,
};
use super::{js_trim, text_block, user_message, HarnessError};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepDecision, PreStepNext};
use crate::plugin_host::registries::commands::{
    CommandDefinition, CommandInvocation, CommandResult, Commands,
};
use crate::plugin_host::registries::system_prompt::{
    AssembleContext, PromptSection, SystemPrompt, Text,
};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The model-facing exit tool's name.
pub const EXIT_PLAN_MODE: &str = "exit_plan_mode";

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
    pending: Mutex<HashMap<String, Intent>>,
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
        self.pending.lock().unwrap().get(&agent.id()).copied()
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
                agent.id(),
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
            self.pending.lock().unwrap().remove(&agent.id());
            return Ok(SetOutcome::Cancelled);
        }
        session_of(agent)
            .and_then(|session| {
                session.append("plan/mode", json!({"active": active}), None, SurfaceOp::None)
            })
            .map_err(|error| HarnessError::new("Error", error, ""))?;
        self.pending.lock().unwrap().remove(&agent.id());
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
            self.pending.lock().unwrap().remove(&agent.id());
            return Ok(None);
        }
        session_of(agent)?.append(
            "plan/mode",
            json!({"active": pending.active}),
            None,
            SurfaceOp::None,
        )?;
        self.pending.lock().unwrap().remove(&agent.id());
        Ok(pending.narrate.then(|| narration(pending.active)))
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

struct PlanModePlugin;

impl Plugin for PlanModePlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-plan-mode"
    }
    fn inject(&self) -> Inject {
        // The original also injects `tools` and `sessionProjections`.
        Inject::required(&["systemPrompt", "agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let section = resolve_config(&config)?;
        let controller = Arc::new(PlanModeController {
            section,
            projection: SessionProjections::register(plan_projection_definition()),
            pending: Mutex::default(),
        });
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("systemPrompt service is unavailable")?;
        let order = crate::plugins::core::section_order("PLAN_POLICY")?;
        // The original sections also declare `retirement` texts and
        // `plan:status` a `replacement: ''` (index.ts:204,217-219); the Rust
        // systemPrompt registry has neither yet.
        let policy = controller.clone();
        prompt.section(
            ctx,
            PromptSection {
                name: "plan:policy".into(),
                order,
                text: Text::Provided(Arc::new(move |context| policy.policy_text(context))),
                interpolate: true,
            },
        )?;
        let status = controller.clone();
        prompt.section(
            ctx,
            PromptSection {
                name: "plan:status".into(),
                order: order + 1.0,
                text: Text::Provided(Arc::new(move |context| status.status_text(context))),
                interpolate: true,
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
        if let Some(commands) = ctx.get::<Commands>("commands") {
            let handler = controller.clone();
            commands.register(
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
            )?;
        }
        ctx.provide("planMode", controller, Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-plan-mode").then(|| Arc::new(PlanModePlugin) as Arc<dyn Plugin>)
}
