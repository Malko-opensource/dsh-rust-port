import sys
p = sys.argv[1]
s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, old[:90]
    s = s.replace(old, new)
rep('''        let nested: Arc<Mutex<Vec<String>>> = Arc::default();
        let (record, service) = (nested.clone(), goals.clone());
        h.ctx
            .on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
                if event["type"] == "goal/change" && event["data"]["operation"] == "create" {
                    let current = service.get(agent).unwrap().unwrap().goal.goal_ref();
                    let outcome = service.pause(agent, &current).map(|_| ()).map_err(|error| error.message);
                    record.lock().unwrap().push(format!("{outcome:?}"));
                }
            }))
            .unwrap();
        let created = goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        assert_eq!(created.activation, "armed");
''', '''        let nested: Arc<Mutex<Vec<String>>> = Arc::default();
        let observed: Arc<Mutex<Option<GoalView>>> = Arc::default();
        let (record, seen, service) = (nested.clone(), observed.clone(), goals.clone());
        h.ctx
            .on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
                if event["type"] == "goal/change" && event["data"]["operation"] == "create" {
                    // goal.spec.ts:500: a reentrant observer reads the committed view.
                    let current = service.get(agent).unwrap().unwrap();
                    *seen.lock().unwrap() = Some(current.clone());
                    let outcome = service.pause(agent, &current.goal.goal_ref()).map(|_| ()).map_err(|error| error.message);
                    record.lock().unwrap().push(format!("{outcome:?}"));
                }
            }))
            .unwrap();
        let created = goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        assert_eq!(created.activation, "armed");
        assert_eq!(observed.lock().unwrap().as_ref(), Some(&created));
''')
rep('''    #[tokio::test]
    async fn goal_activation_survives_interleaved_appends() {''', '''    /// goal/changed listener 1 pauses during create: the nested pause reaches
    /// every listener before listener 2 receives create, and create returns
    /// its own snapshot with the activation read afterwards (index.ts:597).
    #[tokio::test]
    async fn nested_goal_changes_dispatch_depth_first() {
        use super::super::goal::GoalChangedEvent;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("depth").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let order: Arc<Mutex<Vec<String>>> = Arc::default();
        let (first, service) = (order.clone(), goals.clone());
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(move |agent: &AgentRef, change| {
                first.lock().unwrap().push(format!("1:{}", change.operation));
                if change.operation == "create" {
                    service.pause(agent, &change.goal_ref).unwrap();
                }
            }))
            .unwrap();
        let second = order.clone();
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(move |_agent: &AgentRef, change| {
                second.lock().unwrap().push(format!("2:{}", change.operation));
            }))
            .unwrap();
        let created = goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        assert_eq!(*order.lock().unwrap(), ["1:create", "1:pause", "2:pause", "2:create"]);
        assert_eq!((created.goal.revision, created.goal.phase.as_str(), created.activation), (1, "active", "disarmed"));
        let current = goals.get(&agent).unwrap().unwrap();
        assert_eq!((current.goal.revision, current.goal.phase.as_str()), (2, "paused"));
    }

    /// A `session/event` listener on agent A mutates agent B.
    #[tokio::test]
    async fn cross_agent_mutation_from_a_listener_succeeds() {
        use crate::plugin_host::registries::agents::SessionEvent;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let a = h.agent("cross-a").await;
        let b = h.agent("cross-b").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let outcome: Arc<Mutex<Vec<String>>> = Arc::default();
        let (record, service, other) = (outcome.clone(), goals.clone(), b.clone());
        h.ctx
            .on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
                if agent.id() == "cross-a" && event["type"] == "goal/change" {
                    let result = service.create(&other, &CreateGoalRequest { objective: "B".into(), max_goal_rounds: None });
                    record.lock().unwrap().push(format!("{:?}", result.map(|view| view.activation).map_err(|error| error.message)));
                }
            }))
            .unwrap();
        goals.create(&a, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        assert_eq!(*outcome.lock().unwrap(), [format!("{:?}", Ok::<_, String>("armed"))]);
        assert_eq!(goals.get(&b).unwrap().unwrap().goal.objective, "B");
    }

    /// goal.spec.ts:470: a failing observer is contained and later observers run.
    #[tokio::test]
    async fn panicking_goal_observer_is_contained() {
        use super::super::goal::GoalChangedEvent;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("panics").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(|_agent: &AgentRef, _change| panic!("broken observer")))
            .unwrap();
        let seen: Arc<Mutex<Vec<String>>> = Arc::default();
        let record = seen.clone();
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(move |_agent: &AgentRef, change| {
                record.lock().unwrap().push(change.operation.clone());
            }))
            .unwrap();
        let created = goals.create(&agent, &CreateGoalRequest { objective: "notify".into(), max_goal_rounds: None }).unwrap();
        assert_eq!(created.goal.phase, "active");
        assert_eq!(*seen.lock().unwrap(), ["create"]);
        // The dispatcher was released: the next mutation still runs.
        goals.pause(&agent, &created.goal.goal_ref()).unwrap();
        assert_eq!(*seen.lock().unwrap(), ["create", "pause"]);
    }

    /// An external goal/change delivered on another thread while this thread
    /// owns the dispatcher is applied before the dispatcher is released, so
    /// it is never stranded (goal.spec.ts:528 disarm), 200 times.
    #[tokio::test]
    async fn external_change_is_never_stranded_on_release() {
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("stranded").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        for round in 0..200 {
            let created = goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
            assert_eq!(created.activation, "armed");
            let mut edited = created.goal.to_json();
            edited["revision"] = json!(created.goal.revision + 1);
            edited["objective"] = json!(format!("external {round}"));
            let change = json!({"kind": "goal/change", "version": 1, "operation": "edit", "goal": edited,
                "roundsStarted": created.rounds_started, "createdAt": created.created_at, "updatedAt": created.updated_at});
            let done = std::sync::atomic::AtomicBool::new(false);
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    agent.append("goal/change", change.clone(), None, false).unwrap();
                    done.store(true, std::sync::atomic::Ordering::SeqCst);
                });
                // Hold and release the dispatcher repeatedly (a refused resume
                // changes nothing) while the other thread delivers.
                while !done.load(std::sync::atomic::Ordering::SeqCst) {
                    assert!(goals.resume(&agent, &created.goal.goal_ref()).is_err());
                }
            });
            let current = goals.get(&agent).unwrap().unwrap();
            assert_eq!((current.goal.revision, current.activation), (created.goal.revision + 1, "disarmed"), "round {round}");
            goals.complete(&agent, &current.goal.goal_ref()).unwrap();
        }
    }

    #[tokio::test]
    async fn goal_activation_survives_interleaved_appends() {''')
open(p, 'w').write(s)
print("ok")
