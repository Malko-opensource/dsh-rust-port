<<<<
        goal: GoalSnapshot,
        activation: &'static str,
    ) -> Result<(GoalView, GoalChanged), HarnessError> {
        self.commit_snapshot(
====
        goal: GoalSnapshot,
        activation: Activation,
    ) -> Result<(GoalView, GoalChanged), HarnessError> {
        self.commit_snapshot(
>>>>
<<<<
        updated_at: i64,
        activation: &'static str,
    ) -> Result<(GoalView, GoalChanged), HarnessError> {
====
        updated_at: i64,
        activation: Activation,
    ) -> Result<(GoalView, GoalChanged), HarnessError> {
>>>>
<<<<
        change: &GoalChange,
        activation: &'static str,
    ) -> Result<GoalChanged, HarnessError> {
====
        change: &GoalChange,
        activation: Activation,
    ) -> Result<GoalChanged, HarnessError> {
>>>>
<<<<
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
                    if pending.is_some_and(|pending| pending.applied) {
                        // Its listener published the edge; the original
                        // still reassigns without an event (index.ts:615).
                        runtime.activation = activation;
                        false
                    } else {
                        // Delivered elsewhere or not yet: publish it here.
                        Self::store_activation(runtime, activation)
                    }
                }
            }
        };
        appended.map_err(|error| HarnessError::new("Error", error, ""))?;
        if changed {
            self.emit_activation(agent, activation);
        }
====
        let appended = {
            let _publishing = self.dispatch.publishing(&agent.id());
            session.append("goal/change", data, None, SurfaceOp::None)
        };
        let undelivered = {
            let mut runtime = self.runtime.lock().unwrap();
            let runtime = runtime.get_mut(&agent.id()).expect("runtime state of a committing agent");
            let position = runtime.pending.iter().rposition(|pending| pending.key == key);
            let pending = position.map(|position| runtime.pending.remove(position));
            match &appended {
                Err(_) => false,
                Ok(seq) => {
                    if let Activation::Set(_) = activation {
                        runtime.last_own_set_seq = runtime.last_own_set_seq.max(*seq);
                    }
                    if pending.is_some_and(|pending| pending.applied) {
                        // Its listener published the edge; the original
                        // still reassigns without an event (index.ts:615).
                        runtime.activation = activation.resolve(runtime.activation);
                        false
                    } else {
                        // Another thread is delivering it: apply it here.
                        runtime.own_undelivered.insert(*seq);
                        true
                    }
                }
            }
        };
        appended.map_err(|error| HarnessError::new("Error", error, ""))?;
        if undelivered {
            // The events that delivery already left for this dispatcher
            // precede ours; then ours, published as its delivery would be:
            // a mutation from its activation listeners re-enters.
            let _publishing = self.dispatch.publishing(&agent.id());
            if let Ok(turn) = self.dispatch.acquire(&agent.id(), false) {
                turn.drain(|event| self.apply_goal_change_event(agent, event));
                turn.finish(|event| self.apply_goal_change_event(agent, event));
            }
            let changed = {
                let mut runtime = self.runtime.lock().unwrap();
                let runtime = runtime.entry(agent.id()).or_default();
                let target = activation.resolve(runtime.activation);
                Self::store_activation(runtime, target).then_some(target)
            };
            if let Some(target) = changed {
                self.emit_activation(agent, target);
            }
        }
>>>>
<<<<
        if publishing(agent) {
            return Err(HarnessError::new("Error", REENTRANT_APPEND, ""));
        }
        self.on_dispatcher(agent, mutation).map(|(value, _)| value)
====
        if publishing(agent) {
            return Err(HarnessError::new("Error", REENTRANT_APPEND, ""));
        }
        self.on_dispatcher(agent, true, mutation)?.map(|(value, _)| value)
>>>>
<<<<
                service.on_dispatcher(&agent, || service.set_activation(&agent, "disarmed"));
====
                let _ = service.on_dispatcher(&agent, false, || service.set_activation(&agent, "disarmed"));
>>>>
<<<<
            if let Some(turn) = offered {
                service.apply_goal_change_event(agent, event);
====
            if let Some(turn) = offered {
                // Events other threads left for this holder precede it.
                turn.drain(|event| service.apply_goal_change_event(agent, event));
                service.apply_goal_change_event(agent, event);
>>>>
