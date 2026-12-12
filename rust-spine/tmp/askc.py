import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port-checks/rust-spine/work/runtime/src/plugins/agent_loop.rs'; s=open(p).read()
def rep(old,new,count=1):
    global s
    assert s.count(old)==count, (s.count(old), old[:90])
    s=s.replace(old,new)
rep("""    /// A wake that arrived while settling; it starts the next driver.
    deferred_wake: bool,
}""","""    /// A wake that arrived while settling; it starts the next driver.
    deferred_wake: bool,
    /// The activity is a maintenance task (`runMaintenance`): status stays
    /// `idle`, and waking input is latched until it settles.
    maintenance: bool,
}""")
rep("""                // A live driver claims queued work itself; only an aborted
                // activity (or maintenance) latches the wake for replay.
                if *self.caller.borrow() {""","""                // A live driver claims queued work itself; only an aborted
                // activity (or maintenance) latches the wake for replay.
                if *self.caller.borrow() || activity.maintenance {""")
rep("""        let activity = self.running.lock().unwrap();
        if activity.running && !activity.settling {""","""        let activity = self.running.lock().unwrap();
        if activity.running && !activity.settling && !activity.maintenance {""")
# add methods before set_status helper emit_frame
rep("""    /// `agent/assistant-stream`: one live attempt frame; `body` is the frame""","""    /// `agent.runMaintenance(job)`: claim the true idle phase for one
    /// non-turn task. Waking input received meanwhile stays queued (latched)
    /// and starts a driver once the task settles; `cancel` aborts the
    /// task's signal; status stays `idle`; `when_idle` follows the task and
    /// any work released behind it. Fails at once if the agent already has
    /// active work.
    pub async fn run_maintenance<T, F, Fut>(&self, job: F) -> Result<T, String>
    where
        F: FnOnce(Signal) -> Fut,
        Fut: std::future::Future<Output = Result<T, String>>,
    {
        {
            let mut activity = self.running.lock().unwrap();
            if activity.running || activity.settling {
                return Err(format!("agent \\"{}\\" already has active work", self.id));
            }
            activity.running = true;
            activity.maintenance = true;
            activity.wake_requested = false;
            activity.generation += 1;
            self.idle.send_replace(false);
            self.rearm();
        }
        // Settle the phase even if the task panics or is dropped.
        struct Settle<'a>(&'a Agent);
        impl Drop for Settle<'_> {
            fn drop(&mut self) {
                self.0.end_maintenance();
            }
        }
        let _settle = Settle(self);
        job(self.caller.subscribe()).await
    }

    fn end_maintenance(&self) {
        let restart = {
            let mut activity = self.running.lock().unwrap();
            let pending = self
                .session
                .inbox()
                .map(|inbox| inbox.has_pending())
                .unwrap_or(false);
            let disposed = matches!(
                *self.cancel_reason.lock().unwrap(),
                Some(CancelCause::Disposed)
            ) || *self.shutdown.borrow();
            let restart = activity.wake_requested && pending && !disposed;
            activity.running = false;
            activity.maintenance = false;
            activity.wake_requested = false;
            if !restart {
                self.idle.send_replace(true);
            }
            restart
        };
        if restart {
            self.wake();
            // A wake that lost the race to another starter still resolves.
            if !self.running.lock().unwrap().running {
                self.idle.send_replace(true);
            }
        }
    }

    /// Append one event only while the log holds exactly `expected` events
    /// (check and write atomic under the Session's commit lock).
    pub fn append_if_seq(
        &self,
        expected: u64,
        kind: &str,
        data: Value,
        source_event_seqs: Option<Vec<u64>>,
        surface_append: bool,
    ) -> Result<Option<u64>, String> {
        self.refuse_reentry()?;
        let input = SessionEventInput {
            event_type: kind.into(),
            data: to_raw_value(&data).map_err(|error| error.to_string())?,
            source_event_seqs,
            surface_op: surface_append.then_some(SessionSurfaceOperation::Append),
        };
        let Some(committed) = self.session.append_if_len(expected as usize, vec![input])? else {
            return Ok(None);
        };
        let seq = committed
            .first()
            .and_then(|raw| serde_json::from_str::<Value>(raw.get()).ok())
            .and_then(|event| event["seq"].as_u64())
            .ok_or("appended event has no sequence")?;
        self.pump();
        Ok(Some(seq))
    }

    /// `agent/assistant-stream`: one live attempt frame; `body` is the frame""")
# trait impl: add after cancel_cause impl in AgentHandle for Agent
rep("""    fn start_source(&self) -> SessionStartSource {
        *self.source.lock().unwrap()""","""    fn run_maintenance(
        &self,
        job: crate::plugin_host::registries::MaintenanceJob,
    ) -> crate::plugin_host::BoxFuture<'static, Result<Value, String>> {
        let agent = self.me.upgrade().expect("live agent");
        Box::pin(async move { Agent::run_maintenance(&agent, job).await })
    }
    fn append_if_seq(
        &self,
        expected: u64,
        kind: &str,
        data: Value,
        source_event_seqs: Option<Vec<u64>>,
        surface_append: bool,
    ) -> Result<Option<u64>, String> {
        Agent::append_if_seq(self, expected, kind, data, source_event_seqs, surface_append)
    }
    fn start_source(&self) -> SessionStartSource {
        *self.source.lock().unwrap()""")
anchor="""        /// spine3 blocker 3: a service disposes only its own agents."""
rep(anchor, '''        /// Ask 11: maintenance claims the idle phase; a wake meanwhile stays
        /// queued and starts the driver once it settles; a second claim and a
        /// stale `append_if_seq` are refused; status stays idle.
        #[tokio::test]
        async fn maintenance_holds_waking_input_until_it_settles() {
            let host = host();
            let steps = Arc::new(AtomicUsize::new(0));
            host.ctx
                .on::<AgentPreStep>(Arc::new({
                    let steps = steps.clone();
                    move |_input: Arc<PreStep>, _next| {
                        steps.fetch_add(1, Ordering::SeqCst);
                        Box::pin(async { Ok(PreStepDecision::Reject) })
                    }
                }))
                .unwrap();
            let agent = host.create("k1").await.unwrap();
            let (release, gate) = watch::channel(false);
            let maintenance = tokio::spawn({
                let agent = agent.clone();
                async move {
                    agent
                        .run_maintenance(|_signal| async move {
                            let mut gate = gate;
                            let _ = gate.wait_for(|open| *open).await;
                            Ok(7)
                        })
                        .await
                }
            });
            while AgentHandle::status(&*agent) == AgentStatusKind::Idle
                && !agent.running.lock().unwrap().maintenance
            {
                tokio::task::yield_now().await;
            }
            let refused = agent.run_maintenance(|_| async { Ok(()) }).await;
            assert!(refused.unwrap_err().contains("already has active work"));
            assert_eq!(AgentHandle::status(&*agent), AgentStatusKind::Idle);
            let seq = agent.seq();
            agent.followup(reminder("held")).unwrap();
            tokio::task::yield_now().await;
            assert_eq!(steps.load(Ordering::SeqCst), 0, "a turn started during maintenance");
            assert_eq!(
                agent
                    .append_if_seq(seq, "session/title", json!({"title": "x", "messageSeqs": [], "source": {"kind": "user"}}), None, false)
                    .unwrap(),
                None
            );
            release.send_replace(true);
            assert_eq!(maintenance.await.unwrap().unwrap(), 7);
            agent.when_idle().await;
            assert_eq!(steps.load(Ordering::SeqCst), 1, "the held wake did not start a turn");
            host.agents().dispose_agent(&agent).await.unwrap();
        }

'''+anchor)
open(p,'w').write(s)
print("askc applied")
