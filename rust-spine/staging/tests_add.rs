
    // ---- client views and the change feed (session-projection registry.spec.ts, summary.spec.ts)

    use crate::plugins::context::testkit;
    use crate::plugins::FnPlugin;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn harness() -> (tempfile::TempDir, Context, Arc<SessionProjections>) {
        let dir = testkit::scratch("projections");
        let ctx = testkit::root_at(dir.path(), HashMap::new());
        let projections = SessionProjections::new();
        (dir, ctx, projections)
    }

    /// A child fiber of `ctx` and a context on it.
    fn child(ctx: &Context) -> (Arc<crate::plugin_host::Fiber>, Context) {
        fn apply(_: &Context, _: Value) -> Result<(), String> {
            Ok(())
        }
        let fiber = testkit::mount(ctx, Arc::new(FnPlugin { name: "child", inject: &[], apply }), Value::Null);
        let inner = ctx.for_fiber(fiber.clone());
        (fiber, inner)
    }

    /// A Session log that drives `projections` on each append, as the
    /// `session/event` listener does.
    struct Session {
        log: Arc<Log>,
        agent: AgentRef,
    }
    fn session(id: &str) -> Session {
        let log = Arc::new(Log(Mutex::default()));
        let agent: AgentRef = Arc::new(Named(id.into(), log.clone()));
        Session { log, agent }
    }
    impl Session {
        fn push(&self, projections: Option<&SessionProjections>, kind: &str, data: Value) -> u64 {
            let seq = {
                let mut events = self.log.0.lock().unwrap();
                let seq = events.len() as u64;
                events.push(Arc::new(json!({"type": kind, "seq": seq, "data": data})));
                seq
            };
            if let Some(projections) = projections {
                let event = self.log.event_at(seq).unwrap();
                let _ = projections.drive(&self.agent, &event);
            }
            seq
        }
        fn mark(&self, projections: &SessionProjections, marks: &[&str]) -> u64 {
            self.push(Some(projections), "test/mark", json!({ "marks": marks }))
        }
    }
    struct Named(String, Arc<Log>);
    impl AgentHandle for Named {
        fn id(&self) -> String {
            self.0.clone()
        }
        fn header(&self) -> Value {
            Value::Null
        }
        fn cwd(&self) -> String {
            String::new()
        }
        fn context(&self) -> Context {
            unreachable!()
        }
        fn append(&self, kind: &str, data: Value, seqs: Option<Vec<u64>>, surface: bool) -> Result<u64, String> {
            self.1.append(kind, data, seqs, surface)
        }
        fn messages(&self) -> Result<Vec<Value>, String> {
            Ok(Vec::new())
        }
        fn inject(&self, _: Value) -> Result<(), String> {
            Ok(())
        }
        fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
            self.1.event_at(seq)
        }
        fn snapshot_events(&self, from: u64, to: Option<u64>) -> Vec<Arc<Value>> {
            let events = self.1 .0.lock().unwrap();
            let to = to.map_or(events.len(), |to| to as usize);
            events[from as usize..to].to_vec()
        }
        fn status(&self) -> super::super::AgentStatusKind {
            super::super::AgentStatusKind::Idle
        }
    }

    /// `marksUnit`: the latest test/mark wins.
    #[derive(Clone)]
    struct Marks(&'static str);
    impl ProjectionDefinition for Marks {
        type State = Option<Value>;
        fn key(&self) -> &'static str {
            self.0
        }
        fn state_version(&self) -> u32 {
            1
        }
        fn init(&self, _: &Value, _: u64) -> Option<Value> {
            None
        }
        fn apply(&self, state: &mut Option<Value>, event: &Value) {
            if event["type"] == "test/mark" {
                *state = Some(event["data"].clone());
            }
        }
    }
    fn marks_view(state: &Option<Value>) -> Value {
        state.clone().unwrap_or_else(|| json!({"marks": []}))
    }
    fn marks_wire() -> WireView<Option<Value>> {
        WireView::new(marks_view)
    }

    /// `countUnit`: host-only, counts every event.
    struct Counting;
    impl ProjectionDefinition for Counting {
        type State = u64;
        fn key(&self) -> &'static str {
            "test/count"
        }
        fn state_version(&self) -> u32 {
            1
        }
        fn init(&self, _: &Value, _: u64) -> u64 {
            0
        }
        fn apply(&self, state: &mut u64, _: &Value) {
            *state += 1;
        }
    }

    #[test]
    fn drives_a_registered_unit_and_snapshots_the_current_value() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let s = session("s");
        s.mark(&projections, &["a"]);
        s.mark(&projections, &["a", "b"]);
        let snapshot = projections.snapshot(&*s.agent, None).unwrap();
        assert_eq!(snapshot.values["test/marks"], json!({"marks": ["a", "b"]}));
        assert_eq!(snapshot.as_of_seq, 1);
    }

    #[test]
    fn builds_the_cell_lazily_for_a_unit_registered_after_events() {
        let (_dir, ctx, projections) = harness();
        let s = session("s");
        s.mark(&projections, &["pre-registration"]);
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        assert_eq!(projections.snapshot(&*s.agent, None).unwrap().values["test/marks"], json!({"marks": ["pre-registration"]}));
        s.mark(&projections, &["after"]);
        assert_eq!(projections.snapshot(&*s.agent, None).unwrap().values["test/marks"], json!({"marks": ["after"]}));
    }

    #[test]
    fn serves_the_init_view_and_as_of_seq_minus_one_for_an_empty_log() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let snapshot = projections.snapshot(&*session("s").agent, None).unwrap();
        assert_eq!(snapshot.as_of_seq, -1);
        assert_eq!(snapshot.values["test/marks"], json!({"marks": []}));
    }

    type Seen = Arc<Mutex<Vec<String>>>;

    #[test]
    fn notifies_on_changed_with_the_view_and_the_causing_seq_and_skips_unchanged_views() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let seen: Seen = Seen::default();
        let sink = seen.clone();
        projections
            .on_changed(&ctx, Arc::new(move |agent: &AgentRef, key: &'static str, value: &Value, seq: u64| {
                sink.lock().unwrap().push(format!("{}:{key}:{value}:{seq}", agent.id()));
            }))
            .unwrap();
        let s = session("s");
        let seq = s.mark(&projections, &["a"]);
        s.push(Some(&projections), "turn/start", json!({"turn": 1}));
        assert_eq!(*seen.lock().unwrap(), [format!("s:test/marks:{}:{seq}", json!({"marks": ["a"]}))]);
    }

    #[test]
    fn notifies_on_event_changed_once_per_event_in_registration_order() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        projections.register(&ctx, Counting).unwrap();
        fn upper(state: &Option<Value>) -> Value {
            let marks: Vec<String> = state.as_ref().map_or(Vec::new(), |state| {
                state["marks"].as_array().unwrap().iter().map(|m| m.as_str().unwrap().to_uppercase()).collect()
            });
            json!({ "marks": marks })
        }
        projections.register_wire(&ctx, Marks("test/stable-view"), WireView::new(upper)).unwrap();
        let order: Seen = Seen::default();
        let (keys, events) = (order.clone(), order.clone());
        projections
            .on_changed(&ctx, Arc::new(move |_: &AgentRef, key: &'static str, _: &Value, _: u64| {
                keys.lock().unwrap().push(format!("key:{key}"));
            }))
            .unwrap();
        projections
            .on_event_changed(&ctx, Arc::new(move |_: &AgentRef, changes: &[(&'static str, Value)], seq: u64| {
                events.lock().unwrap().push(format!("event:{}:{seq}", serde_json::to_string(changes).unwrap()));
            }))
            .unwrap();
        let s = session("s");
        let seq = s.mark(&projections, &["a"]);
        // Host-only and unchanged views publish nothing.
        s.push(Some(&projections), "turn/start", json!({"turn": 1}));
        assert_eq!(
            *order.lock().unwrap(),
            [
                "key:test/marks".to_owned(),
                "key:test/stable-view".to_owned(),
                format!(
                    "event:{}:{seq}",
                    json!([["test/marks", {"marks": ["a"]}], ["test/stable-view", {"marks": ["A"]}]])
                ),
            ]
        );
    }

    #[test]
    fn still_delivers_the_changes_made_before_a_later_unit_fails() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        fn invalid(_: &Value) -> Result<(), String> {
            Err("Expected array, received number".into())
        }
        projections
            .register_wire(&ctx, Marks("test/stable-view"), WireView { schema: Some(invalid), ..marks_wire() })
            .unwrap();
        let seen: Seen = Seen::default();
        let sink = seen.clone();
        projections
            .on_event_changed(&ctx, Arc::new(move |_: &AgentRef, changes: &[(&'static str, Value)], seq: u64| {
                sink.lock().unwrap().push(format!("{}:{seq}", serde_json::to_string(changes).unwrap()));
            }))
            .unwrap();
        let s = session("s");
        s.push(None, "test/mark", json!({"marks": ["a"]}));
        let event = s.log.event_at(0).unwrap();
        assert_eq!(projections.drive(&s.agent, &event).unwrap_err(), "Expected array, received number");
        assert_eq!(*seen.lock().unwrap(), [format!("{}:0", json!([["test/marks", {"marks": ["a"]}]]))]);
    }

    static VIEWS: AtomicUsize = AtomicUsize::new(0);
    fn counted_view(state: &Option<Value>) -> Value {
        VIEWS.fetch_add(1, Ordering::SeqCst);
        marks_view(state)
    }

    #[test]
    fn computes_no_view_without_a_listener_and_stops_after_the_listener_unloads() {
        let (_dir, ctx, projections) = harness();
        let handle = projections.register_wire(&ctx, Marks("test/counted"), WireView::new(counted_view)).unwrap();
        let s = session("s");
        s.mark(&projections, &["a"]);
        s.mark(&projections, &["b"]);
        assert_eq!(handle.state_of(&*s.agent), Some(json!({"marks": ["b"]})));
        assert_eq!(VIEWS.load(Ordering::SeqCst), 0, "a view was computed without a listener");
        let (fiber, inner) = child(&ctx);
        let seen: Seen = Seen::default();
        let sink = seen.clone();
        projections
            .on_event_changed(&inner, Arc::new(move |_: &AgentRef, changes: &[(&'static str, Value)], _: u64| {
                sink.lock().unwrap().push(serde_json::to_string(changes).unwrap());
            }))
            .unwrap();
        s.mark(&projections, &["live"]);
        assert_eq!(VIEWS.load(Ordering::SeqCst), 1);
        fiber.stop(&ctx);
        s.mark(&projections, &["after-stop"]);
        assert_eq!(seen.lock().unwrap().len(), 1);
        assert_eq!(VIEWS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn publishes_the_first_view_after_an_unobserved_change() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let s = session("s");
        s.mark(&projections, &["same"]);
        let seen: Seen = Seen::default();
        let sink = seen.clone();
        projections
            .on_changed(&ctx, Arc::new(move |_: &AgentRef, _: &'static str, value: &Value, _: u64| {
                sink.lock().unwrap().push(value.to_string());
            }))
            .unwrap();
        // The view equals the one before the listener existed, but no
        // listener saw it: it is published.
        s.mark(&projections, &["same"]);
        // Now an equal view is suppressed.
        s.mark(&projections, &["same"]);
        assert_eq!(*seen.lock().unwrap(), [json!({"marks": ["same"]}).to_string()]);
    }

    #[test]
    fn drives_each_session_independently() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let (one, two) = (session("one"), session("two"));
        one.mark(&projections, &["one"]);
        two.mark(&projections, &["two"]);
        assert_eq!(projections.snapshot(&*one.agent, None).unwrap().values["test/marks"], json!({"marks": ["one"]}));
        assert_eq!(projections.snapshot(&*two.agent, None).unwrap().values["test/marks"], json!({"marks": ["two"]}));
    }

    #[test]
    fn snapshots_exclude_host_only_units_and_fold_only_selected_keys() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let count = projections.register(&ctx, Counting).unwrap();
        let s = session("s");
        s.push(None, "test/mark", json!({"marks": ["a", "b"]}));
        let values = projections.snapshot(&*s.agent, None).unwrap().values;
        assert_eq!(values.keys().copied().collect::<Vec<_>>(), ["test/marks"]);
        assert_eq!(count.state_of(&*s.agent), 1);
        fn failing(_: &Value) -> Result<(), String> {
            Err("unselected unit failed".into())
        }
        projections
            .register_wire(&ctx, Marks("test/stable-view"), WireView { schema: Some(failing), ..marks_wire() })
            .unwrap();
        assert_eq!(
            projections.snapshot(&*s.agent, Some(&["test/marks"])).unwrap().values.keys().copied().collect::<Vec<_>>(),
            ["test/marks"]
        );
        assert_eq!(projections.snapshot(&*s.agent, None).unwrap_err(), "unselected unit failed");
    }

    #[test]
    fn releases_units_and_listeners_with_their_owning_fiber() {
        let (_dir, ctx, projections) = harness();
        let (fiber, inner) = child(&ctx);
        let first = projections.register_wire(&inner, Marks("test/marks"), marks_wire()).unwrap();
        let _second = projections.register_wire(&ctx, Marks("test/kept"), marks_wire()).unwrap();
        let seen: Seen = Seen::default();
        let sink = seen.clone();
        projections
            .on_changed(&inner, Arc::new(move |_: &AgentRef, key: &'static str, _: &Value, _: u64| {
                sink.lock().unwrap().push(key.to_owned());
            }))
            .unwrap();
        let s = session("s");
        s.mark(&projections, &["live"]);
        assert_eq!(*seen.lock().unwrap(), ["test/marks", "test/kept"]);
        fiber.stop(&ctx);
        s.mark(&projections, &["after-dispose"]);
        assert_eq!(seen.lock().unwrap().len(), 2);
        let values = projections.snapshot(&*s.agent, None).unwrap().values;
        assert_eq!(values.keys().copied().collect::<Vec<_>>(), ["test/kept"]);
        // A retained handle stays readable.
        assert_eq!(first.state_of(&*s.agent), Some(json!({"marks": ["after-dispose"]})));
        assert_eq!(projections.wire_units().len(), 1);
    }

    #[test]
    fn summary_keys_follow_the_registrations_and_refuse_a_membership_change() {
        let (_dir, ctx, projections) = harness();
        assert!(projections.summary_keys().is_empty());
        let (fiber, inner) = child(&ctx);
        projections.register_wire(&inner, Marks("test/summary-kept"), marks_wire()).unwrap();
        projections
            .register_wire(&ctx, Marks("test/summary-excluded"), WireView { summary: false, ..marks_wire() })
            .unwrap();
        projections.register(&ctx, Counting).unwrap();
        assert_eq!(projections.summary_keys(), ["test/summary-kept"]);
        let error = projections
            .register_wire(&ctx, Marks("test/summary-kept"), WireView { summary: false, ..marks_wire() })
            .err()
            .unwrap();
        assert_eq!(
            error,
            "session projection key \"test/summary-kept\" is already registered with summary=true; refusing to share it with summary=false"
        );
        let error = projections.register(&ctx, Marks("test/summary-kept")).err().unwrap();
        assert!(error.ends_with("summary=true; refusing to share it with summary=undefined"), "{error}");
        fiber.stop(&ctx);
        assert!(projections.summary_keys().is_empty());
    }

    /// The session host's face: a client unit folds and reports changed views.
    #[test]
    fn wire_units_fold_for_the_session_host() {
        let (_dir, ctx, projections) = harness();
        projections.register(&ctx, Counting).unwrap();
        projections
            .register_wire(&ctx, Marks("test/marks"), WireView { summary: false, reads: Some(|name| name == "test/mark"), ..marks_wire() })
            .unwrap();
        let units = projections.wire_units();
        assert_eq!(units.len(), 1);
        let unit = &units[0];
        assert_eq!((unit.key(), unit.version(), unit.summary(), unit.owner()), ("test/marks", 1, false, CLIENT_UNIT_OWNER));
        assert!(unit.reads("test/mark") && !unit.reads("turn/start"));
        let mut state = unit.init(&Value::Null, 0);
        assert_eq!(unit.view(&state).unwrap().get(), r#"{"marks":[]}"#);
        let mark = json!({"type": "test/mark", "seq": 0, "data": {"marks": ["a"]}});
        assert!(unit.apply(&mut state, &mark).unwrap());
        assert!(!unit.apply(&mut state, &mark).unwrap(), "an equal view is not a change");
        assert_eq!(unit.view(&state).unwrap().get(), r#"{"marks":["a"]}"#);
        assert!(unit.read(&serde_json::value::RawValue::from_string("{}".into()).unwrap()).is_none());
    }
