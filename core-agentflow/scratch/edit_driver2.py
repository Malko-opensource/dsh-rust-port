import sys
p = sys.argv[1]
s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, old[:90]
    s = s.replace(old, new)
rep('''//! Host facts come through `interim_host` seams. Host facts the Rust host
//! does not offer yet (`agent.cancel`, `ctx.agents.list()`,
//! `subagents.waitForTreeWork`, `startsRequestSeries`) are listed as known
//! differences.''', '''//! Host facts come through `interim_host` seams. Host facts the Rust host
//! does not offer yet (`subagents.waitForTreeWork`, `startsRequestSeries`)
//! are listed as known differences.''')
rep('''    is_live, on_session_event, session_of, AgentControl, AgentStatusTracker, Initiator,
};''', '''    is_live, on_session_event, session_of, AgentControl, AgentStatusTracker, CancelCause,
    Initiator,
};''')
rep('''    fn on_goal_changed(self: &Arc<Self>, agent: &AgentRef) {
        self.with_state(agent, |state| state.needs_checkpoint = true);
        // A host-initiated pause aborts the live turn in the original
        // (index.ts:300-303); `agent.cancel` is not exposed yet.
        self.request_drive(agent);
    }''', '''    fn on_goal_changed(self: &Arc<Self>, agent: &AgentRef, operation: &str) {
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
                    "goal-round-driver: could not cancel agent \\"{}\\": {error}",
                    agent.id()
                ));
            }
        }
        self.request_drive(agent);
    }''')
rep('''        changed.on_goal_changed(agent)''', '''        changed.on_goal_changed(agent, &change.operation)''')
rep('''        let stopped: Vec<(AgentRef, Vec<JoinHandle<()>>)> = {
            let mut states = self.states.lock().unwrap();
            states
                .values_mut()
                .map(|state| {
                    state.stopping = true;
                    if let Some(attempt) = state.attempt.as_mut() {
                        // The original also cancels a running agent with
                        // `{ kind: 'parent' }` and waits for idle
                        // (index.ts:470); `agent.cancel` is host-dependent.
                        attempt.stale = true;
                    }
                    (state.agent.clone(), std::mem::take(&mut state.runs))
                })
                .collect()
        };
        let mut waits = Vec::new();
        for (agent, run) in stopped {
            self.disarm(&agent);
            waits.extend(run);
        }
        for wait in waits {
            let _ = wait.await;
        }''', '''        let stopped: Vec<(AgentRef, bool, Vec<JoinHandle<()>>)> = {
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
                        "goal-round-driver: could not cancel agent \\"{}\\": {error}",
                        agent.id()
                    ));
                }
                if let Ok(wait) = AgentControl::when_idle(&agent) {
                    idle.push(wait);
                }
            }
            runs.extend(run);
        }
        for wait in idle {
            wait.await;
        }
        for run in runs {
            let _ = run.await;
        }''')
rep('''        // The original also disarms every agent already live at load
        // (`ctx.agents.list()`, index.ts:457); the list is host-dependent.
''', '''        // Loading over existing agents never inherits hidden automatic
        // authority from an earlier producer instance (index.ts:457).
        if let Some(agents) = ctx.get::<crate::plugins::agent_loop::Agents>("agents") {
            for agent in agents.list() {
                driver.with_state(&agent, |_| ());
                driver.disarm(&agent);
            }
        }
''')
open(p, 'w').write(s)
print("ok")
