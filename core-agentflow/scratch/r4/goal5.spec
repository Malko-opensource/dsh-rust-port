<<<<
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
====
struct PendingActivation {
    key: String,
    activation: Activation,
    applied: bool,
}

/// The activation one commit publishes: a fixed one, or the activation in
/// force when its event applies (`edit` keeps the current one, which an
/// earlier external change may have disarmed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Activation {
    Set(&'static str),
    Keep,
}

impl Activation {
    fn resolve(self, current: &'static str) -> &'static str {
        match self {
            Self::Set(activation) => activation,
            Self::Keep => current,
        }
    }
}

struct RuntimeState {
    activation: &'static str,
    pending: Vec<PendingActivation>,
    /// Own commits whose event the committer applied before its delivery:
    /// that late delivery changes nothing.
    own_undelivered: HashSet<u64>,
    /// The seq of the latest own commit that set (not kept) the activation:
    /// an external change delivered late but logged before it is
    /// superseded by it; any other external change disarms.
    last_own_set_seq: u64,
}

impl Default for RuntimeState {
    fn default() -> Self {
        Self {
            activation: "disarmed",
            pending: Vec::new(),
            own_undelivered: HashSet::new(),
            last_own_set_seq: 0,
        }
    }
}
>>>>
<<<<
        for listener in self.ctx.listeners::<GoalActivationChangedEvent>() {
====
        // Listeners may start and join work that mutates this agent.
        let _lend = self.dispatch.lend(&agent.id());
        for listener in self.ctx.listeners::<GoalActivationChangedEvent>() {
>>>>
<<<<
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
====
    /// The `session/event` listener for one `goal/change`, on the agent's
    /// dispatcher, in delivery (session) order: the in-flight commit's own
    /// event applies its pending activation once; an own event the committer
    /// already applied changes nothing; an external change disarms, unless a
    /// later own commit already set the activation (index.ts:262).
    fn apply_goal_change_event(&self, agent: &AgentRef, event: &Value) {
        let key = event["data"].to_string();
        let seq = event["seq"].as_u64().unwrap_or(u64::MAX);
        let changed = {
            let mut runtime = self.runtime.lock().unwrap();
            let runtime = runtime.entry(agent.id()).or_default();
            let current = runtime.activation;
            let activation = match runtime.pending.iter_mut().find(|pending| pending.key == key) {
                Some(pending) if pending.applied => None,
                Some(pending) => {
                    pending.applied = true;
                    Some(pending.activation.resolve(current))
                }
                None if runtime.own_undelivered.remove(&seq) => None,
                None if seq < runtime.last_own_set_seq => None,
                None => Some("disarmed"),
            };
            activation.filter(|activation| Self::store_activation(runtime, activation))
        };
>>>>
<<<<
    /// Enter the agent's dispatcher, run `f`, then drain events left for it.
    fn on_dispatcher<T>(&self, agent: &AgentRef, f: impl FnOnce() -> T) -> T {
        let turn = self.dispatch.acquire(&agent.id());
        let value = f();
        turn.finish(|event| self.apply_goal_change_event(agent, event));
        value
    }
====
    /// Enter the agent's dispatcher, apply the events other threads left
    /// for it (so `f` reads current activation), run `f`, then drain again.
    /// A `mutation` that would re-enter a publishing `goal/change` fails as
    /// the pinned nested append does (session index.ts:659).
    fn on_dispatcher<T>(
        &self,
        agent: &AgentRef,
        mutation: bool,
        f: impl FnOnce() -> T,
    ) -> Result<T, HarnessError> {
        let turn = self
            .dispatch
            .acquire(&agent.id(), mutation)
            .map_err(|_| HarnessError::new("Error", REENTRANT_APPEND, ""))?;
        turn.drain(|event| self.apply_goal_change_event(agent, event));
        let value = f();
        turn.finish(|event| self.apply_goal_change_event(agent, event));
        Ok(value)
    }
>>>>
<<<<
    fn notify(&self, agent: &AgentRef, notification: &GoalChanged) {
====
    fn notify(&self, agent: &AgentRef, notification: &GoalChanged) {
        // Observers may start and join work that mutates this agent.
        let _lend = self.dispatch.lend(&agent.id());
>>>>
<<<<
        self.on_dispatcher(agent, || self.set_activation(agent, "disarmed"));
        let state = self.state(agent)?;
====
        self.on_dispatcher(agent, false, || self.set_activation(agent, "disarmed"))?;
        let state = self.state(agent)?;
>>>>
<<<<
        self.commit_snapshot(agent, "create", goal, 0, now, now, "armed")
====
        self.commit_snapshot(agent, "create", goal, 0, now, now, Activation::Set("armed"))
>>>>
<<<<
        let activation = self.activation(agent);
        self.commit_current(agent, &state, "edit", goal, activation)
====
        self.commit_current(agent, &state, "edit", goal, Activation::Keep)
>>>>
<<<<
            self.commit_current(agent, &state, operation, goal, activation)
====
            self.commit_current(agent, &state, operation, goal, Activation::Set(activation))
>>>>
<<<<
        self.commit_current(agent, &state, "resume", goal, "armed")
====
        self.commit_current(agent, &state, "resume", goal, Activation::Set("armed"))
>>>>
<<<<
        self.commit_current(agent, &state, "block", goal, "disarmed")
====
        self.commit_current(agent, &state, "block", goal, Activation::Set("disarmed"))
>>>>
<<<<
        let notification = self.commit(agent, &change, "disarmed")?;
====
        let notification = self.commit(agent, &change, Activation::Set("disarmed"))?;
>>>>
