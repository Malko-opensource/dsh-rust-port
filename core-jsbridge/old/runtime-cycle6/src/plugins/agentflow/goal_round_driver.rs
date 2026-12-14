//! `@deepseek-ai/dsh-goal-round-driver` (packages/goal/goal-round-driver):
//! automatic same-session goal rounds and their race fences.
//!
//! Host facts come through `interim_host` seams. Host facts the Rust host
//! does not offer yet (`subagents.waitForTreeWork`, `startsRequestSeries`)
//! are listed as known differences.
use super::goal::{GoalChangedEvent, GoalRef, GoalService, GoalView};
use super::interim_host::{
    is_live, on_session_event, session_of, AgentControl, AgentStatusTracker, CancelCause,
    Initiator,
};
use super::{json_string, text_block, user_message};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::fiber::FiberState;
use crate::plugin_host::registries::agents::{
    AgentCreated, AgentDisposed, AgentError, AgentInboxClaimed, AgentInboxDiscarded,
    AgentInboxInserted, AgentPreStep, AgentStatus, PreStep, PreStepDecision, PreStepNext,
};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
#[cfg(test)]
use std::sync::LazyLock;
use tokio::task::JoinHandle;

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
    /// The serialized driver tasks (`state.run`), retained for unload.
    runs: Vec<JoinHandle<()>>,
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
    /// Set when unloading starts; states created afterwards start stopped.
    unloading: AtomicBool,
    /// Test probe: `runs.len()` seen right after `request_drive` releases
    /// the state lock.
    #[cfg(test)]
    runs_at_release: Mutex<Vec<usize>>,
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
            runs: Vec::new(),
            stopping: self.unloading.load(Ordering::SeqCst),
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
        self.ctx.fiber().state() == FiberState::Active
            && !stopping
            && is_live(agent)
            && AgentStatusTracker::status(agent) == "idle"
            && !competing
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
        #[cfg(test)]
        before_install(agent);
        // Installed only while the driver is not stopping, under the lock
        // unload's snapshot takes: unload either sees this attempt or this
        // drive sees it stopping and submits nothing.
        let installed = self.with_state(agent, |state| {
            if state.stopping {
                return false;
            }
            state.attempt = Some(attempt);
            true
        });
        if !installed {
            return Ok(());
        }
        let queued = AgentControl::followup(agent, &message);
        if queued.is_ok() && self.with_state(agent, |state| state.stopping) {
            // Unload began while this round was being submitted; its close
            // cancels a reserved agent (index.ts:470), and the Rust followup
            // reserves the agent only after publishing, so retract it here.
            if let Err(error) = AgentControl::cancel(agent, CancelCause::Parent, false) {
                self.ctx.warn(format!(
                    "goal-round-driver: could not cancel agent \"{}\": {error}",
                    agent.id()
                ));
            }
            if let Ok(wait) = AgentControl::when_idle(agent) {
                wait.await;
            }
            return Ok(());
        }
        if let Err(error) = queued {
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
    /// The task is spawned while the state lock is held and its handle is
    /// stored before the lock is released, so unload always sees it; the
    /// task's first step waits on that lock.
    fn request_drive(self: &Arc<Self>, agent: &AgentRef) {
        let runtime = tokio::runtime::Handle::try_current();
        let started = self.with_state(agent, |state| {
            if state.stopping {
                return Ok(false);
            }
            state.requested = true;
            if state.running {
                return Ok(false);
            }
            let Ok(runtime) = &runtime else {
                return Err(());
            };
            state.running = true;
            let driver = self.clone();
            let agent = agent.clone();
            let handle = runtime.spawn(Initiator::without(async move {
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
            // A retiring task may still be finishing: keep every live handle.
            state.runs.retain(|run| !run.is_finished());
            state.runs.push(handle);
            Ok(true)
        });
        #[cfg(test)]
        {
            let runs = self.with_state(agent, |state| state.runs.len());
            self.runs_at_release.lock().unwrap().push(runs);
        }
        if started.is_err() {
            self.ctx.warn(format!(
                "goal-round-driver: could not start driver for agent \"{}\": no async runtime",
                agent.id()
            ));
            self.disarm(agent);
        }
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

    fn on_inbox_inserted(&self, agent: &AgentRef, message: &Value) {
        let id = message["id"].as_str().unwrap_or_default();
        if !AgentControl::next_turn_contains(agent, id).unwrap_or(false) {
            return;
        }
        self.with_state(agent, |state| {
            if state
                .attempt
                .as_ref()
                .is_some_and(|attempt| same_queued(&message["content"], &message["source"], attempt))
            {
                return;
            }
            state.competing_queued = true;
            if let Some(attempt) = state.attempt.as_mut().filter(|attempt| attempt.phase == Phase::Queued) {
                attempt.stale = true;
            }
        });
    }

    fn on_inbox_claimed(&self, agent: &AgentRef, message: &Value) {
        self.with_state(agent, |state| {
            if let Some(attempt) = state.attempt.as_mut() {
                if same_queued(&message["content"], &message["source"], attempt) {
                    attempt.phase = Phase::Claimed;
                }
            }
        });
    }

    fn on_inbox_discarded(&self, agent: &AgentRef, message: &Value) {
        self.with_state(agent, |state| {
            if let Some(attempt) = state.attempt.as_mut() {
                if same_queued(&message["content"], &message["source"], attempt) {
                    attempt.cancelled = true;
                }
            }
        });
    }

    /// The unload close: stop every driver, disarm and cancel at once (the
    /// original's close runs synchronously up to its first `await`), then
    /// join the driver tasks (`Promise.allSettled(waits)`).
    fn unload(self: Arc<Self>) -> impl std::future::Future<Output = ()> + Send + 'static {
        self.unloading.store(true, Ordering::SeqCst);
        let stopped: Vec<(AgentRef, bool, Vec<JoinHandle<()>>)> = {
            let mut states = self.states.lock().unwrap();
            states
                .values_mut()
                .map(|state| {
                    state.stopping = true;
                    let attempt = state.attempt.as_mut().map(|attempt| attempt.stale = true).is_some();
                    (state.agent.clone(), attempt, std::mem::take(&mut state.runs))
                })
                .collect()
        };
        let mut idle = Vec::new();
        let mut runs = Vec::new();
        for (agent, attempt, run) in stopped {
            self.disarm(&agent);
            if attempt && AgentStatusTracker::status(&agent) == "running" {
                if let Err(error) = AgentControl::cancel(&agent, CancelCause::Parent, false) {
                    self.ctx.warn(format!(
                        "goal-round-driver: could not cancel agent \"{}\": {error}",
                        agent.id()
                    ));
                }
                if let Ok(wait) = AgentControl::when_idle(&agent) {
                    idle.push(wait);
                }
            }
            runs.extend(run);
        }
        async move {
            for wait in idle {
                wait.await;
            }
            for run in runs {
                let _ = run.await;
            }
            self.states.lock().unwrap().clear();
        }
    }

    fn on_goal_changed(self: &Arc<Self>, agent: &AgentRef, operation: &str) {
        self.with_state(agent, |state| state.needs_checkpoint = true);
        // A host-initiated pause stops goal execution: abort the live turn so
        // the model cannot keep acting or resume in the same turn. A
        // model-initiated pause (update_goal inside its own turn) finishes
        // normally (index.ts:304-309).
        if operation == "pause"
            && AgentStatusTracker::status(agent) == "running"
            && Initiator::current().as_deref() != Some(agent.id().as_str())
        {
            if let Err(error) = AgentControl::cancel(agent, CancelCause::User, true) {
                self.ctx.warn(format!(
                    "goal-round-driver: could not cancel agent \"{}\": {error}",
                    agent.id()
                ));
            }
        }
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
        if self.ctx.fiber().state() != FiberState::Active {
            return Ok(false);
        }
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
            unloading: AtomicBool::new(false),
            #[cfg(test)]
            runs_at_release: Mutex::default(),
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
        ctx.on::<GoalChangedEvent>(Arc::new(move |agent: &AgentRef, change: &super::goal::GoalChanged| {
            changed.on_goal_changed(agent, &change.operation)
        }))?;
        let events = driver.clone();
        on_session_event(ctx, move |agent: &AgentRef, event: &Value| {
            events.on_session_event(agent, event)
        })?;
        let steps = driver.clone();
        ctx.on::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
            Box::pin(steps.clone().pre_step(input, next))
                as BoxFuture<'static, Result<PreStepDecision, String>>
        }))?;
        let errors = driver.clone();
        ctx.on::<AgentError>(Arc::new(move |agent: &AgentRef, _turn, _step, _error: &str| {
            errors.with_state(agent, |_| ());
            errors.disarm(agent);
        }))?;
        let disposed = Arc::downgrade(&driver);
        ctx.on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| {
            if let Some(driver) = disposed.upgrade() {
                driver.states.lock().unwrap().remove(&agent.id());
            }
        }))?;
        let inserted = driver.clone();
        ctx.on::<AgentInboxInserted>(Arc::new(move |agent: &AgentRef, message: &Value| {
            inserted.on_inbox_inserted(agent, message)
        }))?;
        let claimed = driver.clone();
        ctx.on::<AgentInboxClaimed>(Arc::new(move |agent: &AgentRef, message: &Value, _turn| {
            claimed.on_inbox_claimed(agent, message)
        }))?;
        let discarded = driver.clone();
        ctx.on::<AgentInboxDiscarded>(Arc::new(move |agent: &AgentRef, message: &Value| {
            discarded.on_inbox_discarded(agent, message)
        }))?;
        // Loading over existing agents never inherits hidden automatic
        // authority from an earlier producer instance (index.ts:457).
        if let Some(agents) = ctx.get::<crate::plugins::agent_loop::Agents>("agents") {
            for agent in agents.list() {
                driver.with_state(&agent, |_| ());
                driver.disarm(&agent);
            }
        }
        let unload = Arc::downgrade(&driver);
        ctx.effect_async(move || {
            // Runs when the disposer runs, before the fiber releases the
            // listeners that keep the driver alive; only the joins wait.
            let settle = unload.upgrade().map(Driver::unload);
            Box::pin(async move {
                if let Some(settle) = settle {
                    settle.await;
                }
            }) as BoxFuture<'static, ()>
        })?;
        Ok(())
    }
}

/// What [`unload_drain_probe`] observed.
#[cfg(test)]
pub(super) struct DrainProbe {
    pub runs_at_release: Vec<usize>,
    pub runs_before_unload: usize,
    pub finished_after_unload: Vec<bool>,
}

/// A driver over `ctx` with a retiring task (its loop cleared `running`
/// but it has not finished) and its replacement both in flight, then
/// unloaded. Run on a current-thread runtime: neither task is polled before
/// `unload` awaits it.
#[cfg(test)]
pub(super) async fn unload_drain_probe(ctx: &Context, agent: &AgentRef) -> DrainProbe {
    let driver = Arc::new(Driver {
        ctx: ctx.clone(),
        goals: ctx.get::<GoalService>("goals").expect("goals service"),
        states: Mutex::default(),
        unloading: AtomicBool::new(false),
        runs_at_release: Mutex::default(),
    });
    driver.request_drive(agent);
    driver.with_state(agent, |state| state.running = false);
    driver.request_drive(agent);
    let handles: Vec<tokio::task::AbortHandle> =
        driver.with_state(agent, |state| state.runs.iter().map(JoinHandle::abort_handle).collect());
    driver.clone().unload().await;
    let runs_at_release = std::mem::take(&mut *driver.runs_at_release.lock().unwrap());
    DrainProbe {
        runs_at_release,
        runs_before_unload: handles.len(),
        finished_after_unload: handles.iter().map(tokio::task::AbortHandle::is_finished).collect(),
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-goal-round-driver")
        .then(|| Arc::new(GoalRoundDriverPlugin) as Arc<dyn Plugin>)
}

/// Test hooks run just before a drive installs its round, by agent id.
#[cfg(test)]
pub(crate) static BEFORE_INSTALL: LazyLock<Mutex<HashMap<String, Box<dyn Fn() + Send>>>> =
    LazyLock::new(Mutex::default);

#[cfg(test)]
fn before_install(agent: &AgentRef) {
    let hook = BEFORE_INSTALL.lock().unwrap().remove(&agent.id());
    if let Some(hook) = hook {
        hook();
    }
}
