import sys
p = sys.argv[1]
s = open(p).read()
def rep(old, new, count=1):
    global s
    n = s.count(old)
    assert n == count, (n, old[:80])
    s = s.replace(old, new)

# runtime state
start = s.index("/// `pendingActivation`, keyed by the event's identity")
end = s.index("/// Request input of [`GoalService::create`].")
s = s[:start] + '''/// `pendingActivation`: one in-flight commit's activation, matched by the
/// event's identity (the serialized `goal/change` data) rather than a
/// predicted seq, so an unrelated append cannot take its place.
struct PendingActivation {
    key: String,
    activation: &'static str,
    applied: bool,
}

struct RuntimeState {
    activation: &'static str,
    pending: Vec<PendingActivation>,
    /// The seq of the latest own commit; an event at or before it was
    /// either that commit or superseded by it.
    last_own_seq: u64,
}

impl Default for RuntimeState {
    fn default() -> Self {
        Self { activation: "disarmed", pending: Vec::new(), last_own_seq: 0 }
    }
}

/// The text of a caught panic.
fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|text| (*text).to_owned()))
        .unwrap_or_else(|| "panic".into())
}

''' + s[end:]

# outbox struct + service fields
start = s.index("/// One agent's `goal/changed` notifications, in commit order.")
end = s.index("impl GoalService {")
s = s[:start] + '''/// `ctx.goals`.
pub struct GoalService {
    ctx: Context,
    default_max_goal_rounds: i64,
    runtime: Mutex<HashMap<String, RuntimeState>>,
    projection: ProjectionHandle<GoalProjectionState>,
    /// One dispatcher per agent: every mutation, activation change and
    /// `goal/changed` delivery runs on it.
    dispatch: Dispatchers,
}

''' + s[end:]

# set_activation: store + emit, contained listeners
start = s.index("    /// Publish one process-local activation edge when it actually changes.")
end = s.index("    fn on_goal_change_event(")
end2 = s.index("    /// `get(agent)`.")
s = s[:start] + '''    /// Publish one process-local activation edge when it actually changes.
    /// Runs on the agent's dispatcher.
    fn set_activation(&self, agent: &AgentRef, activation: &'static str) {
        let changed = {
            let mut runtime = self.runtime.lock().unwrap();
            Self::store_activation(runtime.entry(agent.id()).or_default(), activation)
        };
        if changed {
            self.emit_activation(agent, activation);
        }
    }

    fn store_activation(runtime: &mut RuntimeState, activation: &'static str) -> bool {
        if runtime.activation == activation {
            return false;
        }
        runtime.activation = activation;
        true
    }

    fn emit_activation(&self, agent: &AgentRef, activation: &'static str) {
        let Ok(state) = self.projection_state(agent) else {
            return;
        };
        if state.failure.is_some() {
            return;
        }
        let mut payload = json!({"sessionId": agent.id()});
        if let Some(goal) = self.view(state.current, activation) {
            payload["goal"] = json!({
                "id": goal.goal.id,
                "revision": goal.goal.revision,
                "activation": goal.activation,
            });
        }
        for listener in self.ctx.listeners::<GoalActivationChangedEvent>() {
            if let Err(panic) = catch_unwind(AssertUnwindSafe(|| listener(&payload))) {
                self.ctx.warn(format!(
                    "event \\"goal/activation-changed\\" listener threw: {}",
                    panic_text(&*panic)
                ));
            }
        }
    }

    /// The `session/event` listener for one `goal/change`, on the agent's
    /// dispatcher, in delivery (session) order: the in-flight commit's own
    /// event applies its pending activation once; an event at or before the
    /// latest own commit is superseded; any later change disarms.
    fn apply_goal_change_event(&self, agent: &AgentRef, event: &Value) {
        let key = event["data"].to_string();
        let seq = event["seq"].as_u64().unwrap_or(u64::MAX);
        let changed = {
            let mut runtime = self.runtime.lock().unwrap();
            let runtime = runtime.entry(agent.id()).or_default();
            let activation = match runtime.pending.iter_mut().find(|pending| pending.key == key) {
                Some(pending) if pending.applied => None,
                Some(pending) => {
                    pending.applied = true;
                    Some(pending.activation)
                }
                None if seq <= runtime.last_own_seq => None,
                None => Some("disarmed"),
            };
            activation.filter(|activation| Self::store_activation(runtime, activation))
        };
        if let Some(activation) = changed {
            self.emit_activation(agent, activation);
        }
    }

    /// Enter the agent's dispatcher, run `f`, then drain events left for it.
    fn on_dispatcher<T>(&self, agent: &AgentRef, f: impl FnOnce() -> T) -> T {
        let turn = self.dispatch.acquire(&agent.id());
        let value = f();
        turn.finish(|event| self.apply_goal_change_event(agent, event));
        value
    }

    /// Deliver one `goal/changed` to every agent-scoped observer; a failing
    /// observer is reported and the rest still run (dispatch.ts:127).
    fn notify(&self, agent: &AgentRef, notification: &GoalChanged) {
        for listener in self.ctx.listeners_for::<GoalChangedEvent>(&agent.id()) {
            if let Err(panic) = catch_unwind(AssertUnwindSafe(|| listener(agent, notification))) {
                self.ctx.warn(format!(
                    "agent event \\"goal/changed\\" listener threw: {}",
                    panic_text(&*panic)
                ));
            }
        }
    }

''' + s[end2:]

# disarm
rep('''        self.assert_live(agent)?;
        self.set_activation(agent, "disarmed");
        let state = self.state(agent)?;''', '''        self.assert_live(agent)?;
        self.on_dispatcher(agent, || self.set_activation(agent, "disarmed"));
        let state = self.state(agent)?;''')

# commit
start = s.index("    fn commit(\n")
end = s.index("    /// Deliver the agent's queued notifications unless another caller is.")
# find end of deliver fn: the closing of impl GoalService "}\n}\n" after deliver
end_deliver = s.index("\n}\n", end) + 1
s = s[:start] + '''    /// Commit one mutation into the goal log and live event stream, then
    /// notify `goal/changed` observers before returning (index.ts:609).
    fn commit(
        &self,
        agent: &AgentRef,
        change: &GoalChange,
        activation: &'static str,
    ) -> Result<GoalChanged, HarnessError> {
        let goal_ref = change.goal_ref();
        let session = session_of(agent).map_err(|error| goal_error(error, "GOAL_AGENT_NOT_LIVE"))?;
        let data = change.to_json();
        let key = data.to_string();
        self.runtime
            .lock()
            .unwrap()
            .entry(agent.id())
            .or_default()
            .pending
            .push(PendingActivation { key: key.clone(), activation, applied: false });
        let appended = session.append("goal/change", data, None, SurfaceOp::None);
        let changed = {
            let mut runtime = self.runtime.lock().unwrap();
            let runtime = runtime.get_mut(&agent.id()).expect("runtime state of a committing agent");
            let position = runtime.pending.iter().rposition(|pending| pending.key == key);
            let pending = position.map(|position| runtime.pending.remove(position));
            match &appended {
                Err(_) => false,
                Ok(seq) => {
                    runtime.last_own_seq = runtime.last_own_seq.max(*seq);
                    // Committed: claim and apply now unless its listener did.
                    !pending.is_some_and(|pending| pending.applied)
                        && Self::store_activation(runtime, activation)
                }
            }
        };
        appended.map_err(|error| HarnessError::new("Error", error, ""))?;
        if changed {
            self.emit_activation(agent, activation);
        }
        let goal = self.view(self.state(agent)?, self.activation(agent));
        let notification = GoalChanged {
            operation: change.operation().to_owned(),
            goal_ref,
            goal,
        };
        self.notify(agent, &notification);
        Ok(notification)
    }

    /// Run one mutation on the agent's dispatcher: check, durable append,
    /// activation and observers as one call stack; a mutation from an
    /// observer on this thread nests depth-first.
    ///
    /// A mutation while this thread publishes the agent's `session/event`
    /// fails as the pinned Session's nested append does (session
    /// index.ts:659).
    fn mutate<T>(
        &self,
        agent: &AgentRef,
        mutation: impl FnOnce() -> Result<(T, GoalChanged), HarnessError>,
    ) -> Result<T, HarnessError> {
        if Publication::active(&agent.id()) {
            return Err(HarnessError::new("Error", REENTRANT_APPEND, ""));
        }
        self.on_dispatcher(agent, mutation).map(|(value, _)| value)
    }
''' + s[end_deliver:]

# plugin construction
rep('''            projection: SessionProjections::register(goal_projection_definition()),
            locks: Mutex::default(),
            outboxes: Mutex::default(),
        });''', '''            projection: SessionProjections::register(goal_projection_definition()),
            dispatch: Dispatchers::default(),
        });''')
rep('''            if let Some(service) = created.upgrade() {
                service.set_activation(&agent, "disarmed");
            }''', '''            if let Some(service) = created.upgrade() {
                service.on_dispatcher(&agent, || service.set_activation(&agent, "disarmed"));
            }''')
rep('''            if let Some(service) = events.upgrade() {
                service.on_goal_change_event(agent, &event["data"]);
            }''', '''            let Some(service) = events.upgrade() else {
                return;
            };
            // Never waits: left in the inbox when another thread owns the
            // agent's dispatcher, whose owner applies it before releasing.
            if let Some(turn) = service.dispatch.offer(&agent.id(), event) {
                service.apply_goal_change_event(agent, event);
                turn.finish(|event| service.apply_goal_change_event(agent, event));
            }''')
rep('''use super::{js_number, js_trim, safe_integer, HarnessError};''', '''use super::dispatcher::Dispatchers;
use super::{js_number, js_trim, safe_integer, HarnessError};''')
open(p, 'w').write(s)
print("ok")
