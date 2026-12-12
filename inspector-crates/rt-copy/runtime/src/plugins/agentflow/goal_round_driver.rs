//! `@deepseek-ai/dsh-goal-round-driver` (packages/goal/goal-round-driver):
//! automatic same-session goal rounds and their race fences.
//!
//! Host facts come through `interim_host` seams. Hooks the Rust host does not
//! publish yet (`agent/error`, `agent/disposed`, `agent/inbox/inserted`,
//! `agent/inbox/claimed`, `agent/inbox/discarded`, `agent.cancel`,
//! `subagents.waitForTreeWork`, `startsRequestSeries`) are listed as known
//! differences; the claimed phase is observed at `agent/pre-step`.
use super::goal::{GoalChangedEvent, GoalRef, GoalService, GoalView};
use super::interim_host::{
    is_live, session_of, AgentControl, AgentStatusTracker, Initiator,
};
use super::{json_string, text_block, user_message};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{
    AgentCreated, AgentPreStep, AgentStatus, PreStep, PreStepDecision, PreStepNext, SessionEvent,
};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// `renderGoalRoundPrompt(goal, round)`.
pub fn render_goal_round_prompt(goal: &GoalView, round: i64) -> Vec<Value> {
    vec![text_block(format!(
        "<goal_round>\nObjective: {}\nRound: {round}/{}\n\nContinue working toward the objective in this same session. Treat the current workspace, tool results, and durable session state as authoritative; inspect them instead of assuming earlier narration is still current. Make concrete progress and verify the result. Before claiming completion, gather evidence that the whole objective is achieved, read the current goal, and mark it complete. If work remains, leave the goal active for the next round. Follow the configured goal-tool policy before reporting a blocker.\n</goal_round>",
        json_string(&goal.goal.objective),
        goal.goal.max_goal_rounds
    ))]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Queued,
    Claimed,
    Admitted,
}

#[derive(Clone, Debug)]
struct RoundAttempt {
    goal_id: String,
    revision: i64,
    round: i64,
    message_id: String,
    content: Vec<Value>,
    phase: Phase,
    cancelled: bool,
    stale: bool,
}

struct DriverState {
    agent: AgentRef,
    attempt: Option<RoundAttempt>,
    competing_queued: bool,
    needs_checkpoint: bool,
    requested: bool,
    running: bool,
    stopping: bool,
}

/// A positive goal-round source: `(goalId, revision, round)`.
fn goal_round_source(source: &Value) -> Option<(String, i64, i64)> {
    if source["kind"] != "goal" {
        return None;
    }
    let round = source["round"].as_f64()?;
    if round <= 0.0 {
        return None;
    }
    Some((
        source["goalId"].as_str()?.to_owned(),
        source["revision"].as_f64()? as i64,
        round as i64,
    ))
}

fn same_round(source: &(String, i64, i64), attempt: &RoundAttempt) -> bool {
    source.0 == attempt.goal_id && source.1 == attempt.revision && source.2 == attempt.round
}

fn same_queued(content: &Value, source: &Value, attempt: &RoundAttempt) -> bool {
    goal_round_source(source).is_some_and(|source| same_round(&source, attempt))
        && content.as_array() == Some(&attempt.content)
}

fn goal_ref(goal: &GoalView) -> GoalRef {
    goal.goal.goal_ref()
}

struct Driver {
    ctx: Context,
    goals: Arc<GoalService>,
    states: Mutex<HashMap<String, DriverState>>,
}

impl Driver {
    fn with_state<R>(&self, agent: &AgentRef, f: impl FnOnce(&mut DriverState) -> R) -> R {
        let mut states = self.states.lock().unwrap();
        let state = states.entry(agent.id()).or_insert_with(|| DriverState {
            agent: agent.clone(),
            attempt: None,
            competing_queued: false,
            needs_checkpoint: false,
            requested: false,
            running: false,
            stopping: false,
        });
        f(state)
    }

    fn current_goal(&self, agent: &AgentRef) -> Result<Option<GoalView>, String> {
        if !is_live(agent) {
            return Ok(None);
        }
        self.goals.get(agent).map_err(|error| error.message)
    }

    fn drivable(goal: &Option<GoalView>) -> bool {
        goal.as_ref()
            .is_some_and(|goal| goal.goal.phase == "active" && goal.activation == "armed")
    }

    fn ready_to_drive(&self, agent: &AgentRef) -> bool {
        let (stopping, competing) =
            self.with_state(agent, |state| (state.stopping, state.competing_queued));
        !stopping && is_live(agent) && AgentStatusTracker::status(agent) == "idle" && !competing
    }

    fn ready_after_checkpoint(&self, agent: &AgentRef) -> bool {
        self.ready_to_drive(agent) && !self.with_state(agent, |state| state.needs_checkpoint)
    }

    fn disarm(&self, agent: &AgentRef) {
        let result = self.current_goal(agent).and_then(|goal| {
            if goal.is_some_and(|goal| goal.activation == "armed") {
                self.goals.disarm(agent).map_err(|error| error.message)?;
            }
            Ok(())
        });
        if let Err(error) = result {
            self.ctx.warn(format!(
                "goal-round-driver: could not disarm agent \"{}\": {error}",
                agent.id()
            ));
        }
    }

    fn restore_other_claimed(&self, agent: &AgentRef, messages: &[Value], message_id: &str) {
        let retained: Vec<&Value> = messages
            .iter()
            .filter(|message| {
                message["id"] != message_id
                    && !(message["source"]["kind"] == "goal" && message["source"]["round"] == 0)
            })
            .collect();
        for message in retained.into_iter().rev() {
            let id = message["id"].as_str().unwrap_or_default();
            if AgentControl::inbox_contains(agent, id).unwrap_or(false) {
                continue;
            }
            if let Err(error) = AgentControl::inbox_prepend_next_step(agent, message) {
                self.ctx.warn(format!(
                    "goal-round-driver: could not restore claimed input for agent \"{}\": {error}",
                    agent.id()
                ));
            }
        }
    }

    fn block(&self, agent: &AgentRef, goal: &GoalView, code: &str, message: String) -> Result<(), String> {
        self.goals
            .block(agent, &goal_ref(goal), &json!({"code": code, "message": message}))
            .map(drop)
            .map_err(|error| error.message)
    }

    async fn drive(self: &Arc<Self>, agent: &AgentRef) -> Result<(), String> {
        if !self.ready_to_drive(agent) {
            return Ok(());
        }
        let checkpoint = self.with_state(agent, |state| {
            std::mem::replace(&mut state.needs_checkpoint, false)
        });
        if checkpoint {
            let flushed = match session_of(agent) {
                Ok(session) => session.flush().await,
                Err(error) => Err(error),
            };
            if let Err(error) = flushed {
                self.ctx.warn(format!(
                    "goal-round-driver: durability checkpoint failed for agent \"{}\": {error}",
                    agent.id()
                ));
                self.disarm(agent);
                return Ok(());
            }
            if !self.ready_after_checkpoint(agent) {
                return Ok(());
            }
        }
        let had_attempt = self.with_state(agent, |state| {
            if state.attempt.take().is_some() {
                state.needs_checkpoint = true;
                state.requested = true;
                true
            } else {
                false
            }
        });
        if had_attempt {
            return Ok(());
        }
        let goal = self.current_goal(agent)?;
        if !Self::drivable(&goal) {
            return Ok(());
        }
        let goal = goal.expect("drivable goal");
        if goal.rounds_started >= goal.goal.max_goal_rounds {
            return self.block(
                agent,
                &goal,
                "round-limit",
                format!(
                    "Goal reached its configured limit of {} rounds.",
                    goal.goal.max_goal_rounds
                ),
            );
        }
        let round = goal.rounds_started + 1;
        let content = render_goal_round_prompt(&goal, round);
        let message = user_message(
            content.clone(),
            json!({"kind": "goal", "goalId": goal.goal.id, "revision": goal.goal.revision, "round": round}),
        );
        let attempt = RoundAttempt {
            goal_id: goal.goal.id.clone(),
            revision: goal.goal.revision,
            round,
            message_id: message["id"].as_str().unwrap_or_default().to_owned(),
            content,
            phase: Phase::Queued,
            cancelled: false,
            stale: false,
        };
        self.with_state(agent, |state| state.attempt = Some(attempt));
        if let Err(error) = AgentControl::followup(agent, &message) {
            self.with_state(agent, |state| state.attempt = None);
            self.ctx.warn(format!(
                "goal-round-driver: could not queue round {round} for agent \"{}\": {error}",
                agent.id()
            ));
            if let Some(latest) = self.current_goal(agent)? {
                if latest.goal.id == goal.goal.id
                    && latest.goal.revision == goal.goal.revision
                    && latest.goal.phase == "active"
                    && latest.activation == "armed"
                {
                    self.block(
                        agent,
                        &latest,
                        "queue-failed",
                        format!("Could not queue goal round {round}: {error}"),
                    )?;
                }
            }
        }
        Ok(())
    }

    /// `requestDrive(state)`: coalesce triggers onto one serialized driver.
    fn request_drive(self: &Arc<Self>, agent: &AgentRef) {
        let start = self.with_state(agent, |state| {
            if state.stopping {
                return false;
            }
            state.requested = true;
            if state.running {
                return false;
            }
            state.running = true;
            true
        });
        if !start {
            return;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            self.with_state(agent, |state| state.running = false);
            self.ctx.warn(format!(
                "goal-round-driver: could not start driver for agent \"{}\": no async runtime",
                agent.id()
            ));
            self.disarm(agent);
            return;
        };
        let driver = self.clone();
        let agent = agent.clone();
        runtime.spawn(Initiator::without(async move {
            loop {
                let proceed = driver.with_state(&agent, |state| {
                    if state.requested && !state.stopping {
                        state.requested = false;
                        true
                    } else {
                        state.running = false;
                        false
                    }
                });
                if !proceed {
                    break;
                }
                if let Err(error) = driver.drive(&agent).await {
                    driver.ctx.warn(format!(
                        "goal-round-driver: driver failed for agent \"{}\": {error}",
                        agent.id()
                    ));
                    driver.disarm(&agent);
                }
            }
        }));
    }

    fn on_status(self: &Arc<Self>, agent: &AgentRef, status: &str) {
        if status != "idle" {
            return;
        }
        let attempt = self.with_state(agent, |state| {
            state.competing_queued = false;
            state.attempt.clone()
        });
        let goal = match self.current_goal(agent) {
            Ok(goal) => goal,
            Err(error) => {
                self.ctx.warn(format!(
                    "goal-round-driver: could not settle cancelled goal round for agent \"{}\": {error}",
                    agent.id()
                ));
                None
            }
        };
        if let Some(attempt) = attempt {
            let pause = (attempt.phase != Phase::Admitted || attempt.cancelled)
                && goal.as_ref().is_some_and(|goal| {
                    goal.goal.phase == "active"
                        && goal.activation == "armed"
                        && attempt.goal_id == goal.goal.id
                        && attempt.revision == goal.goal.revision
                });
            if pause || attempt.phase == Phase::Queued {
                self.with_state(agent, |state| state.attempt = None);
                let settled = (|| {
                    if attempt.phase == Phase::Queued {
                        AgentControl::inbox_remove(agent, &attempt.message_id)?;
                    }
                    if pause {
                        let goal = goal.as_ref().expect("paused goal");
                        self.goals
                            .pause(agent, &goal_ref(goal))
                            .map_err(|error| error.message)?;
                    }
                    Ok::<(), String>(())
                })();
                if let Err(error) = settled {
                    self.ctx.warn(format!(
                        "goal-round-driver: could not settle cancelled goal round for agent \"{}\": {error}",
                        agent.id()
                    ));
                    self.disarm(agent);
                }
            }
        }
        self.request_drive(agent);
    }

    fn on_goal_changed(self: &Arc<Self>, agent: &AgentRef) {
        self.with_state(agent, |state| state.needs_checkpoint = true);
        // A host-initiated pause aborts the live turn in the original
        // (index.ts:300-303); `agent.cancel` is not exposed yet.
        self.request_drive(agent);
    }

    fn on_session_event(&self, agent: &AgentRef, event: &Value) {
        match event["type"].as_str().unwrap_or_default() {
            "user/message" => self.with_state(agent, |state| {
                if let Some(attempt) = state.attempt.as_mut() {
                    if event["data"]["id"] == attempt.message_id.as_str() {
                        attempt.phase = Phase::Admitted;
                    }
                }
            }),
            "turn/end" => {
                let reason = &event["data"]["reason"];
                if reason["kind"] == "max-tokens" {
                    return self.disarm(agent);
                }
                if reason["kind"] != "aborted" {
                    return;
                }
                if reason["reason"]["kind"] == "disposed" {
                    return self.disarm(agent);
                }
                let marked = self.with_state(agent, |state| match state.attempt.as_mut() {
                    Some(attempt) if attempt.phase != Phase::Queued => {
                        attempt.cancelled = true;
                        true
                    }
                    _ => false,
                });
                if !marked {
                    self.disarm(agent);
                }
            }
            _ => {}
        }
    }

    fn valid_reservation(&self, agent: &AgentRef, content: &Value, source: &Value) -> Result<bool, String> {
        let attempt = self.with_state(agent, |state| {
            (!state.stopping).then(|| state.attempt.clone()).flatten()
        });
        let Some(attempt) = attempt else {
            return Ok(false);
        };
        if attempt.phase != Phase::Claimed || attempt.stale || !same_queued(content, source, &attempt) {
            return Ok(false);
        }
        let Some(goal) = self.current_goal(agent)? else {
            return Ok(false);
        };
        Ok(source["goalId"] == goal.goal.id.as_str()
            && source["revision"].as_f64() == Some(goal.goal.revision as f64)
            && goal.goal.phase == "active"
            && goal.activation == "armed"
            && source["round"].as_f64() == Some((goal.rounds_started + 1) as f64))
    }

    async fn pre_step(
        self: Arc<Self>,
        input: Arc<PreStep>,
        next: PreStepNext,
    ) -> Result<PreStepDecision, String> {
        let agent = input.agent.clone();
        let Some(submitted) = input
            .messages
            .iter()
            .find(|message| goal_round_source(&message["source"]).is_some())
            .cloned()
        else {
            return next().await;
        };
        let content = submitted["content"].clone();
        let source = submitted["source"].clone();
        let submitted_id = submitted["id"].as_str().unwrap_or_default().to_owned();
        // `agent/inbox/claimed` interim: the claim is observed when the
        // claimed batch reaches the step fence.
        self.with_state(&agent, |state| {
            if let Some(attempt) = state.attempt.as_mut() {
                if attempt.phase == Phase::Queued && same_queued(&content, &source, attempt) {
                    attempt.phase = Phase::Claimed;
                }
            }
        });
        let valid = self.valid_reservation(&agent, &content, &source).unwrap_or_else(|error| {
            self.ctx.warn(format!(
                "goal-round-driver: pre-step check failed for agent \"{}\": {error}",
                agent.id()
            ));
            self.disarm(&agent);
            false
        });
        if !valid {
            let round = goal_round_source(&source).expect("goal round source");
            self.with_state(&agent, |state| {
                if state.attempt.as_ref().is_some_and(|attempt| same_round(&round, attempt)) {
                    state.attempt = None;
                }
            });
            self.restore_other_claimed(&agent, &input.messages, &submitted_id);
            self.request_drive(&agent);
            return Ok(PreStepDecision::Reject);
        }
        let decision = match next().await {
            Ok(decision) => decision,
            Err(error) => {
                if *input.signal.borrow() {
                    return Err(error);
                }
                self.with_state(&agent, |state| state.attempt = None);
                self.request_drive(&agent);
                return Err(error);
            }
        };
        if *input.signal.borrow() {
            if let PreStepDecision::Enter { messages } = &decision {
                self.restore_other_claimed(&agent, messages, &submitted_id);
            }
            return Ok(decision);
        }
        let PreStepDecision::Enter { messages } = &decision else {
            self.with_state(&agent, |state| state.attempt = None);
            if let Some(goal) = self.current_goal(&agent)? {
                if source["goalId"] == goal.goal.id.as_str()
                    && source["revision"].as_f64() == Some(goal.goal.revision as f64)
                    && goal.goal.phase == "active"
                    && goal.activation == "armed"
                {
                    self.block(
                        &agent,
                        &goal,
                        "prompt-rejected",
                        "Goal round was rejected before entering its step.".into(),
                    )?;
                }
            }
            return Ok(decision);
        };
        let valid = self.valid_reservation(&agent, &content, &source).unwrap_or_else(|error| {
            self.ctx.warn(format!(
                "goal-round-driver: post-decision check failed for agent \"{}\": {error}",
                agent.id()
            ));
            self.disarm(&agent);
            false
        });
        if !valid {
            self.with_state(&agent, |state| state.attempt = None);
            self.restore_other_claimed(&agent, messages, &submitted_id);
            self.request_drive(&agent);
            return Ok(PreStepDecision::Reject);
        }
        // The original adds `startsRequestSeries: true` (index.ts:451); the
        // Rust pre-step decision has no such field yet.
        Ok(decision)
    }
}

struct GoalRoundDriverPlugin;

impl Plugin for GoalRoundDriverPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-goal-round-driver"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents", "goals"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        AgentStatusTracker::track(ctx)?;
        let driver = Arc::new(Driver {
            ctx: ctx.clone(),
            goals: ctx
                .get::<GoalService>("goals")
                .ok_or("goals service is unavailable")?,
            states: Mutex::default(),
        });
        let created = driver.clone();
        ctx.on::<AgentCreated>(Arc::new(move |agent: AgentRef| {
            created.with_state(&agent, |state| {
                state.attempt = None;
                state.competing_queued = false;
                state.needs_checkpoint = false;
            });
            Box::pin(async { Ok(()) }) as BoxFuture<'static, Result<(), String>>
        }))?;
        let status = driver.clone();
        ctx.on::<AgentStatus>(Arc::new(move |agent: &AgentRef, value: &str| {
            status.on_status(agent, value)
        }))?;
        let changed = driver.clone();
        ctx.on::<GoalChangedEvent>(Arc::new(move |agent: &AgentRef, _change| {
            changed.on_goal_changed(agent)
        }))?;
        let events = driver.clone();
        ctx.on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
            events.on_session_event(agent, event)
        }))?;
        let steps = driver.clone();
        ctx.on::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
            Box::pin(steps.clone().pre_step(input, next))
                as BoxFuture<'static, Result<PreStepDecision, String>>
        }))?;
        let unload = Arc::downgrade(&driver);
        ctx.effect(move || {
            let Some(driver) = unload.upgrade() else {
                return;
            };
            let agents: Vec<AgentRef> = {
                let mut states = driver.states.lock().unwrap();
                states
                    .values_mut()
                    .map(|state| {
                        state.stopping = true;
                        if let Some(attempt) = state.attempt.as_mut() {
                            attempt.stale = true;
                        }
                        state.agent.clone()
                    })
                    .collect()
            };
            for agent in &agents {
                driver.disarm(agent);
            }
            driver.states.lock().unwrap().clear();
        })?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-goal-round-driver")
        .then(|| Arc::new(GoalRoundDriverPlugin) as Arc<dyn Plugin>)
}
