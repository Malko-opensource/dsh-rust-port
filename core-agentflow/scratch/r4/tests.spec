<<<<
    assert!(!wildcard("read").is_match("read_file"));
}
====
    assert!(!wildcard("read").is_match("read_file"));
}

/// A late result of an old agent instance continues its own chain and never
/// touches the chain of a later instance with the same id (the original's
/// `WeakMap<Agent, Chain>`, repeat-tool-reminder index.ts).
#[test]
fn repeat_chains_are_per_agent_instance() {
    let guard = super::repeat_tool_reminder::Guard::new(&json!({"thresholds": [2]})).unwrap();
    let arguments = json!({"path": "a"});
    let observe = |instance| guard.observe_text("a", instance, "read", &arguments, false).map(|(_, count)| count);
    assert_eq!(observe(1), None);
    assert_eq!(observe(2), None);
    assert_eq!(observe(1), Some(2));
    assert_eq!(observe(2), Some(2));
}

/// toolHistory compares definitions by `JSON.stringify` text
/// (tool-history.ts:34): `1` and `1.0`, and array-index keys in another
/// order, are the same definition; a changed value starts a new series.
#[test]
fn tool_history_redeclaration_uses_javascript_stringify() {
    use super::repeat_tool_reminder::js_stringify;
    assert_eq!(js_stringify(&json!({"b": 1.0, "2": [1.5e21, 0.1], "1": -0.0, "__proto__": null})), r#"{"1":0,"2":[1.5e+21,0.1],"b":1,"__proto__":null}"#);
    let parse = |text: &str| serde_json::from_str::<Value>(text).unwrap();
    let header = |seq: u64, tools: &str| json!({"seq": seq, "type": "request/header", "data": {"reason": "step", "header": {"tools": parse(tools)}}});
    let first = r#"[{"name":"a","parameters":{"2":true,"1":1,"x":1}}]"#;
    let same = r#"[{"name":"a","parameters":{"1":1.0,"2":true,"x":1.0}}]"#;
    let changed = r#"[{"name":"a","parameters":{"1":1,"2":true,"x":2}}]"#;
    let history = super::compaction_basic::tool_history(&[header(1, first), header(2, same)]).unwrap();
    assert_eq!(history["tools"].to_string(), parse(first).to_string());
    let history = super::compaction_basic::tool_history(&[header(1, first), header(2, changed)]).unwrap();
    assert_eq!(history["tools"].to_string(), parse(changed).to_string());
}

/// The goal dispatcher's owner checks its inbox and gives the dispatcher up
/// in one critical section: a `goal/change` offered on another thread while
/// the dispatcher is owned is applied before the release, never left for a
/// later turn (goal.spec.ts:528). Each episode races one turn against one
/// offer, sweeping the offer across the turn, and checks before the next
/// turn can drain the inbox.
#[test]
fn dispatcher_never_strands_an_offered_event() {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    const EPISODES: usize = 20_000;
    let dispatch = super::dispatcher::Dispatchers::default();
    let applied = AtomicUsize::new(0);
    let (started, turned) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let mut stranded = None;
    std::thread::scope(|scope| {
        scope.spawn(|| {
            for episode in 1..=EPISODES {
                while started.load(SeqCst) < episode {
                    std::hint::spin_loop();
                }
                dispatch.acquire("agent").finish(|_| {
                    applied.fetch_add(1, SeqCst);
                });
                turned.store(episode, SeqCst);
            }
        });
        for episode in 1..=EPISODES {
            started.store(episode, SeqCst);
            for _ in 0..(episode * 7) % 512 {
                std::hint::spin_loop();
            }
            if let Some(turn) = dispatch.offer("agent", &json!(episode)) {
                applied.fetch_add(1, SeqCst);
                turn.finish(|_| {
                    applied.fetch_add(1, SeqCst);
                });
            }
            while turned.load(SeqCst) < episode {
                std::hint::spin_loop();
            }
            if applied.load(SeqCst) < episode && stranded.is_none() {
                stranded = Some(episode);
            }
        }
    });
    assert_eq!(stranded, None, "an offered event was left in the inbox after the release");
}
>>>>
<<<<
        fn mount(&self, name: &str, config: Value) {
            let fiber = self.ctx.plugin(package(name), config, Scope::default()).expect("plugin");
            assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
        }
====
        fn mount(&self, name: &str, config: Value) -> Arc<crate::plugin_host::Fiber> {
            let fiber = self.ctx.plugin(package(name), config, Scope::default()).expect("plugin");
            assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
            fiber
        }
>>>>
<<<<
                if let Some(gate) = self.gate.take() {
                    gate.acquire().await.unwrap().forget();
                }
                self.chunks.pop_front()
====
                if let Some(gate) = self.gate.take() {
                    gate.acquire().await.unwrap().forget();
                }
                let chunk = self.chunks.pop_front();
                if chunk.as_ref().is_some_and(|chunk| chunk["type"] == STALL) {
                    std::future::pending::<()>().await;
                }
                chunk
>>>>
<<<<
    struct ScriptedAdapter(Arc<Script>);
====
    /// A scripted chunk at which the stream stalls for ever.
    const STALL: &str = "test/stall";

    struct ScriptedAdapter(Arc<Script>);
>>>>
<<<<
    #[tokio::test]
    async fn dropped_compaction_closes_before_the_next_one() {
====
    /// The summarizer fails on the first invalid chunk, as the original's
    /// `for await (…) assembler.push(chunk)` does (summarizer.ts:161), even
    /// when the provider stalls after it.
    #[tokio::test]
    async fn summarizer_fails_on_the_first_invalid_chunk() {
        let h = compaction_host();
        let script = h.script();
        let agent = h.agent("invalid").await;
        h.turn(&agent, &"long history ".repeat(400)).await;
        h.turn(&agent, "and a short follow-up").await;
        script.replies.lock().unwrap().push_back(Reply {
            gate: None,
            chunks: vec![json!({"type": "bogus-chunk"}), json!({"type": STALL})],
        });
        let engine = h.ctx.get::<Engine>("compaction").unwrap();
        let (_tx, signal) = watch::channel(false);
        let failure = tokio::time::timeout(Duration::from_secs(10), engine.compact_now(&agent, &signal, None))
            .await
            .expect("fails without waiting for the stream to end")
            .unwrap_err();
        let text = super::super::compaction_basic::error_chain(&failure);
        assert!(text.contains("unreachable variant in BlockAssembler.push"), "{text}");
    }

    #[tokio::test]
    async fn dropped_compaction_closes_before_the_next_one() {
>>>>
<<<<
    #[tokio::test]
    async fn host_pause_aborts_the_running_turn() {
====
    /// Pinned teardown (goal-round-driver.spec.ts:1100): unloading the driver
    /// when its queued round reaches the inbox cancels the round and awaits
    /// the driver task. The goal stays active and disarmed with no round
    /// started, and the model is never called.
    #[tokio::test]
    async fn driver_unload_cancels_a_queued_round() {
        use crate::plugin_host::registries::agents::AgentInboxInserted;
        use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let driver = h.mount("@deepseek-ai/dsh-goal-round-driver", json!({}));
        let script = h.script();
        let agent = h.agent("teardown").await;
        let unloading = Arc::new(AtomicBool::new(false));
        let (ctx, flag) = (h.ctx.clone(), unloading.clone());
        h.ctx
            .on::<AgentInboxInserted>(Arc::new(move |_agent: &AgentRef, message: &Value| {
                if message["source"]["kind"] == "goal" && !flag.swap(true, SeqCst) {
                    driver.stop(&ctx);
                }
            }))
            .unwrap();
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        goals.create(&agent, &CreateGoalRequest { objective: "unload while queued".into(), max_goal_rounds: None }).unwrap();
        assert!(wait_until(|| unloading.load(SeqCst)).await, "the round never reached the inbox");
        tokio::time::timeout(Duration::from_secs(10), h.ctx.root().settle()).await.expect("unload settles");
        tokio::time::timeout(Duration::from_secs(10), h.live(&agent).when_idle()).await.unwrap();
        let view = goals.get(&agent).unwrap().unwrap();
        let events = h.events(&agent);
        assert_eq!((view.goal.phase.as_str(), view.activation, view.rounds_started), ("active", "disarmed", 0), "{}", trace(&events));
        assert_eq!(script.bodies.lock().unwrap().len(), 0, "{}", trace(&events));
    }

    #[tokio::test]
    async fn host_pause_aborts_the_running_turn() {
>>>>
