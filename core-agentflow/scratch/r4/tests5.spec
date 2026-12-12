<<<<
    #[tokio::test]
    #[ignore = "spine ask 34: the fiber drops the driver's pre-step hook when its async unload starts, so the queued round is admitted (the Rust followup also publishes before it reserves the agent, so the close finds it idle and does not cancel)"]
    async fn driver_unload_cancels_a_queued_round() {
====
    #[tokio::test]
    async fn driver_unload_cancels_a_queued_round() {
>>>>
<<<<
    #[tokio::test]
    async fn host_pause_aborts_the_running_turn() {
====
    /// A drive that passed its readiness check while unload snapshots the
    /// driver installs nothing and submits nothing (index.ts:455-480).
    #[tokio::test]
    async fn drive_after_the_unload_snapshot_submits_nothing() {
        use super::super::goal_round_driver::BEFORE_INSTALL;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let driver = h.mount("@deepseek-ai/dsh-goal-round-driver", json!({}));
        let script = h.script();
        let agent = h.agent("install-race").await;
        let ctx = h.ctx.clone();
        BEFORE_INSTALL.lock().unwrap().insert("install-race".into(), Box::new(move || driver.stop(&ctx)));
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        goals.create(&agent, &CreateGoalRequest { objective: "race".into(), max_goal_rounds: None }).unwrap();
        assert!(wait_until(|| !BEFORE_INSTALL.lock().unwrap().contains_key("install-race")).await, "the drive never reached installation");
        tokio::time::timeout(Duration::from_secs(10), h.ctx.root().settle()).await.expect("unload settles");
        tokio::time::timeout(Duration::from_secs(10), h.live(&agent).when_idle()).await.unwrap();
        let view = goals.get(&agent).unwrap().unwrap();
        let events = h.events(&agent);
        assert_eq!((view.activation, view.rounds_started), ("disarmed", 0), "{}", trace(&events));
        assert_eq!(script.bodies.lock().unwrap().len(), 0, "{}", trace(&events));
    }

    /// Run `f` on its own thread and fail instead of hanging.
    fn bounded<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(f());
        });
        rx.recv_timeout(Duration::from_secs(10)).expect("finishes without hanging")
    }

    fn external_edit(goals: &GoalService, agent: &AgentRef, objective: &str) -> Value {
        let current = goals.get(agent).unwrap().unwrap();
        let mut edited = current.goal.to_json();
        edited["revision"] = json!(current.goal.revision + 1);
        edited["objective"] = json!(objective);
        json!({"kind": "goal/change", "version": 1, "operation": "edit", "goal": edited,
            "roundsStarted": current.rounds_started, "createdAt": current.created_at, "updatedAt": current.updated_at})
    }

    /// An external change appended on another thread while a `goal/changed`
    /// observer runs disarms before a nested edit reads the activation, and
    /// the edit keeps it disarmed (goal index.ts:262, 598).
    #[tokio::test]
    async fn nested_edit_after_an_external_change_keeps_it_disarmed() {
        use super::super::goal::{EditGoalRequest, GoalChangedEvent};
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("external-nested").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let service = goals.clone();
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(move |agent: &AgentRef, change| {
                if change.operation != "create" {
                    return;
                }
                let external = external_edit(&service, agent, "external");
                let writer = agent.clone();
                std::thread::spawn(move || writer.append("goal/change", external, None, false).unwrap()).join().unwrap();
                let current = service.get(agent).unwrap().unwrap();
                let request = EditGoalRequest { objective: Some("local".into()), max_goal_rounds: None };
                service.edit(agent, &current.goal.goal_ref(), &request).unwrap();
            }))
            .unwrap();
        let service = goals.clone();
        let target = agent.clone();
        bounded(move || {
            service.create(&target, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        });
        let current = goals.get(&agent).unwrap().unwrap();
        assert_eq!((current.goal.revision, current.goal.objective.as_str(), current.activation), (3, "local", "disarmed"));
    }

    /// A `goal/changed` observer that starts and joins a worker which pauses
    /// the same agent completes, as the synchronous nested call does in the
    /// original (dispatch.ts:127).
    #[tokio::test]
    async fn observer_joining_a_worker_that_mutates_the_agent_completes() {
        use super::super::goal::GoalChangedEvent;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("join-worker").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let service = goals.clone();
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(move |agent: &AgentRef, change| {
                if change.operation != "create" {
                    return;
                }
                let (service, agent, goal_ref) = (service.clone(), agent.clone(), change.goal_ref.clone());
                std::thread::spawn(move || service.pause(&agent, &goal_ref).map(|_| ()).map_err(|error| error.message))
                    .join()
                    .unwrap()
                    .unwrap();
            }))
            .unwrap();
        let service = goals.clone();
        let target = agent.clone();
        bounded(move || {
            service.create(&target, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        });
        let current = goals.get(&agent).unwrap().unwrap();
        assert_eq!((current.goal.revision, current.goal.phase.as_str(), current.activation), (2, "paused", "disarmed"));
    }

    /// A cycle across two agents' publications: B's listener pausing A
    /// while A publishes its create (and waits on B) fails as the pinned
    /// nested append does, instead of committing a pause that A's create
    /// then overwrites with `armed` (session index.ts:659).
    #[tokio::test]
    async fn cycle_mutation_into_a_publishing_goal_is_refused() {
        use super::super::goal::EditGoalRequest;
        use super::super::interim_host::{on_session_event, REENTRANT_APPEND};
        use std::sync::mpsc;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let a = h.agent("cycle-a").await;
        let b = h.agent("cycle-b").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let (a_publishing, a_published) = mpsc::channel::<()>();
        let (b_publishing, b_published) = mpsc::channel::<()>();
        let (a_published, b_published) = (Mutex::new(a_published), Mutex::new(b_published));
        let paused: Arc<Mutex<Option<Result<(), String>>>> = Arc::default();
        let edited: Arc<Mutex<Option<Result<(), String>>>> = Arc::default();
        let (service, (a_id, b_id)) = (goals.clone(), (a.clone(), b.clone()));
        let (paused_slot, edited_slot) = (paused.clone(), edited.clone());
        on_session_event(&h.ctx, move |agent: &AgentRef, event: &Value| {
            if event["type"] != "goal/change" || event["data"]["operation"] != "create" {
                return;
            }
            if agent.id() == a_id.id() {
                // A publishes its create, then waits on B's dispatcher.
                let _ = a_publishing.send(());
                b_published.lock().unwrap().recv_timeout(Duration::from_secs(10)).unwrap();
                let current = service.get(&b_id).unwrap().unwrap();
                let request = EditGoalRequest { objective: Some("from A".into()), max_goal_rounds: None };
                let outcome = service.edit(&b_id, &current.goal.goal_ref(), &request).map(|_| ()).map_err(|error| error.message);
                *edited_slot.lock().unwrap() = Some(outcome);
            } else if agent.id() == b_id.id() {
                // B publishes its create, lets A block on it, then pauses A.
                let _ = b_publishing.send(());
                a_published.lock().unwrap().recv_timeout(Duration::from_secs(10)).unwrap();
                std::thread::sleep(Duration::from_millis(200));
                let current = service.get(&a_id).unwrap().unwrap();
                let outcome = service.pause(&a_id, &current.goal.goal_ref()).map(|_| ()).map_err(|error| error.message);
                *paused_slot.lock().unwrap() = Some(outcome);
            }
        })
        .unwrap();
        let (first, second) = (goals.clone(), goals.clone());
        let (target_a, target_b) = (a.clone(), b.clone());
        let thread_a = std::thread::spawn(move || {
            first.create(&target_a, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).map(|_| ()).map_err(|error| error.message)
        });
        let thread_b = std::thread::spawn(move || {
            second.create(&target_b, &CreateGoalRequest { objective: "B".into(), max_goal_rounds: None }).map(|_| ()).map_err(|error| error.message)
        });
        bounded(move || {
            thread_a.join().unwrap().unwrap();
            thread_b.join().unwrap().unwrap();
        });
        assert_eq!(paused.lock().unwrap().clone(), Some(Err(REENTRANT_APPEND.to_owned())));
        assert_eq!(edited.lock().unwrap().clone(), Some(Ok(())));
        let current = goals.get(&a).unwrap().unwrap();
        assert_eq!((current.goal.revision, current.goal.phase.as_str(), current.activation), (1, "active", "armed"));
    }

    /// When another thread delivers the session's events, the committer
    /// publishes its own activation edge as that delivery would: a mutation
    /// from an activation listener re-enters and fails (session index.ts:659).
    #[tokio::test]
    async fn activation_edge_published_by_the_committer_refuses_mutation() {
        use super::super::goal::GoalActivationChangedEvent;
        use super::super::interim_host::{on_session_event, REENTRANT_APPEND};
        use std::sync::mpsc;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("fallback").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let (delivering, delivered) = mpsc::channel::<()>();
        let (go, wait) = mpsc::channel::<()>();
        let wait = Mutex::new(wait);
        on_session_event(&h.ctx, move |_agent: &AgentRef, event: &Value| {
            if event["type"] == "user/message" && event["data"]["id"] == "hold" {
                let _ = delivering.send(());
                let _ = wait.lock().unwrap().recv_timeout(Duration::from_secs(10));
            }
        })
        .unwrap();
        let writer = agent.clone();
        let holder = std::thread::spawn(move || {
            writer.append("user/message", json!({"role": "user", "content": [{"type": "text", "text": "hold"}], "source": {"kind": "user"}, "id": "hold"}), None, true).unwrap();
        });
        delivered.recv_timeout(Duration::from_secs(10)).unwrap();
        let outcome: Arc<Mutex<Option<Result<(), String>>>> = Arc::default();
        let (slot, service, target) = (outcome.clone(), goals.clone(), agent.clone());
        h.ctx
            .on::<GoalActivationChangedEvent>(Arc::new(move |payload: &Value| {
                if payload["goal"]["activation"] != "armed" || slot.lock().unwrap().is_some() {
                    return;
                }
                let current = service.get(&target).unwrap().unwrap();
                let result = service.pause(&target, &current.goal.goal_ref()).map(|_| ()).map_err(|error| error.message);
                *slot.lock().unwrap() = Some(result);
            }))
            .unwrap();
        let (service, target) = (goals.clone(), agent.clone());
        let created = bounded(move || service.create(&target, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap());
        let _ = go.send(());
        holder.join().unwrap();
        assert_eq!(outcome.lock().unwrap().clone(), Some(Err(REENTRANT_APPEND.to_owned())));
        assert_eq!(created.activation, "armed");
        let current = goals.get(&agent).unwrap().unwrap();
        assert_eq!((current.goal.revision, current.goal.phase.as_str(), current.activation), (1, "active", "armed"));
    }

    /// A context-window overflow compacts the routed session and retries the
    /// request once (compaction-basic index.ts:240).
    #[tokio::test]
    async fn context_overflow_compacts_and_retries() {
        let h = compaction_host();
        let script = h.script();
        let agent = h.agent("overflow").await;
        h.turn(&agent, &"long history ".repeat(400)).await;
        h.turn(&agent, "and a short follow-up").await;
        let calls = script.bodies.lock().unwrap().len();
        let failure = json!({"type": "finish", "reason": {"kind": "error", "failure": {"code": "CONTEXT_WINDOW_EXCEEDED", "message": "context window exceeded"}}});
        script.replies.lock().unwrap().extend([
            Reply { gate: None, chunks: vec![failure] },
            Reply { gate: None, chunks: vec![json!({"type": "text-delta", "index": 0, "text": "Summary."}), json!({"type": "finish", "reason": {"kind": "stop"}})] },
            text_reply("after recovery"),
        ]);
        h.turn(&agent, "third").await;
        let events = h.events(&agent);
        let bodies = script.bodies.lock().unwrap().clone();
        assert_eq!(bodies.len(), calls + 3, "{}", trace(&events));
        assert_eq!(bodies[calls + 1]["purpose"], "compaction");
        assert_eq!(of_type(&events, "compaction/end").len(), 1, "{}", trace(&events));
        let end = of_type(&events, "turn/end");
        assert_eq!(end.last().unwrap()["data"]["reason"]["kind"], "completed", "{}", trace(&events));
        let answer = of_type(&events, "assistant/message");
        assert_eq!(answer.last().unwrap()["data"]["message"]["content"][0]["text"], "after recovery");
    }

    /// `IMAGE_OFFLOAD_REQUIRED` offloads the oldest surface image and retries
    /// without spending a retry (compaction-image-offload index.ts:27).
    #[tokio::test]
    async fn image_offload_request_error_retries() {
        let h = host(&[("@deepseek-ai/dsh-compaction-image-offload", json!({}))]);
        let script = h.script();
        let agent = h.agent("offload").await;
        let failure = json!({"type": "finish", "reason": {"kind": "error", "failure": {"code": "IMAGE_OFFLOAD_REQUIRED", "message": "too many images", "offloadImages": 1}}});
        script.replies.lock().unwrap().extend([Reply { gate: None, chunks: vec![failure] }, text_reply("seen")]);
        let live = h.live(&agent);
        let image = json!({"type": "image", "data": "aGVsbG8=", "mimeType": "image/png"});
        live.followup(super::super::user_message(vec![super::super::text_block("look"), image], json!({"kind": "user"}))).unwrap();
        tokio::time::timeout(Duration::from_secs(10), live.when_idle()).await.unwrap();
        let events = h.events(&agent);
        assert_eq!(of_type(&events, "image/offload").len(), 1, "{}", trace(&events));
        assert_eq!(script.bodies.lock().unwrap().len(), 2, "{}", trace(&events));
        assert_eq!(of_type(&events, "turn/end").last().unwrap()["data"]["reason"]["kind"], "completed");
    }

    /// A scripted `userQuestions` channel.
    struct Questions(Mutex<VecDeque<Result<Value, super::super::interim_host::QuestionFailure>>>);

    impl super::super::interim_host::QuestionChannel for Questions {
        fn ask(&self, _agent: &AgentRef, questions: Value, _signal: crate::plugin_host::registries::Signal)
            -> BoxFuture<'static, Result<Value, super::super::interim_host::QuestionFailure>> {
            assert_eq!(questions[0]["id"], "plan-review");
            let answer = self.0.lock().unwrap().pop_front().expect("a scripted answer");
            Box::pin(async move { answer })
        }
    }

    fn plan_host(answers: Option<Vec<Result<Value, super::super::interim_host::QuestionFailure>>>) -> Harness {
        let h = host(&[]);
        if let Some(answers) = answers {
            let channel = Questions(Mutex::new(answers.into()));
            h.ctx.provide("userQuestions", Arc::new(super::super::interim_host::UserQuestions(Arc::new(channel))), None).unwrap();
        }
        h.mount("@deepseek-ai/dsh-plan-mode", json!({"section": "Plan carefully."}));
        h
    }

    fn review(selected: &[&str], custom: Option<&str>) -> Value {
        let mut item = json!({"id": "plan-review", "selected": selected});
        if let Some(custom) = custom {
            item["custom"] = json!(custom);
        }
        json!({"answers": [item]})
    }

    /// `exit_plan_mode` (plan-mode index.ts:312): refused outside plan mode,
    /// without a heading or without a review channel; feedback keeps
    /// planning; approval leaves plan mode at the next accepted step.
    #[tokio::test]
    async fn exit_plan_mode_reviews_the_plan() {
        use super::super::plan_mode::PlanModeController;
        let plan = json!({"plan": "# Ship it\n- step"});
        let h = plan_host(None);
        let agent = h.agent("no-channel").await;
        let controller = h.ctx.get::<PlanModeController>("planMode").unwrap();
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await, ("Error: exit_plan_mode is only available in plan mode".into(), true));
        controller.set(&agent, true).unwrap();
        assert_eq!(h.call(&agent, "exit_plan_mode", json!({"plan": "no heading"})).await,
            ("Error: invalid arguments: exit_plan_mode requires a non-empty markdown plan starting with a # heading".into(), true));
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await,
            ("Error: no user-questions channel is available to review the plan; ask the user to switch the session mode instead".into(), true));

        let h = plan_host(Some(vec![
            Ok(review(&["Keep planning"], None)),
            Ok(review(&["Approve"], Some("more detail"))),
            Err(super::super::interim_host::QuestionFailure { message: "cancelled".into(), code: Some("ASK_CANCELLED".into()) }),
            Ok(review(&["Approve"], None)),
        ]));
        let agent = h.agent("review").await;
        let controller = h.ctx.get::<PlanModeController>("planMode").unwrap();
        controller.set(&agent, true).unwrap();
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await,
            ("Error: The user chose to keep planning; revise the plan and present it again.".into(), true));
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await,
            ("Error: The user chose to keep planning; their feedback: more detail".into(), true));
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await,
            ("The user dismissed the plan review to reply in their own words; plan mode remains active.".into(), false));
        assert_eq!(controller.get(&agent).unwrap(), json!({"active": true}));
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await,
            ("Plan approved — plan mode exited; carry out the plan starting with your next step.".into(), false));
        assert_eq!(controller.get(&agent).unwrap(), json!({"active": true, "pending": false}));
    }

    #[tokio::test]
    async fn host_pause_aborts_the_running_turn() {
>>>>
