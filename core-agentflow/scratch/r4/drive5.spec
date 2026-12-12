<<<<
        self.with_state(agent, |state| state.attempt = Some(attempt));
        if let Err(error) = AgentControl::followup(agent, &message) {
====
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
>>>>
