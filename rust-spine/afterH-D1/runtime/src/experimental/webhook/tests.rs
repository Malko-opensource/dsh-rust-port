//! Cases translated from `packages/experimental/webhook/tests/{runtime,session}.spec.ts`.

use super::*;
use serde_json::json;

fn delivery(kind: &str) -> VerifiedWebhookDelivery {
    VerifiedWebhookDelivery {
        kind: kind.into(),
        source: "primary".into(),
        delivery_id: "d-1".into(),
        event: json!({ "action": "opened" }),
        received_at: 1.0,
    }
}

#[test]
fn rejects_malformed_registrations_and_duplicate_ids() {
    let mut rules = WebhookRules::default();
    assert!(rules
        .register("", "fixture")
        .unwrap_err()
        .contains("id must be a non-empty string"));
    assert!(rules
        .register("bad-kind", "")
        .unwrap_err()
        .contains("kind must be a non-empty string"));
    let first = rules.register("same", "fixture").unwrap();
    assert!(rules
        .register("same", "fixture")
        .unwrap_err()
        .contains("already registered"));
    rules.unregister(first);
    rules.register("same", "fixture").unwrap();
    // The first registration's disposer does not remove the rule that reused its id.
    rules.unregister(first);
    assert_eq!(rules.dispatch(&delivery("fixture")).unwrap(), vec!["same"]);
}

#[test]
fn starts_matching_rules_in_registration_order_and_repeats_for_a_repeated_delivery() {
    let mut rules = WebhookRules::default();
    rules.register("a", "fixture").unwrap();
    rules.register("other", "github").unwrap();
    rules.register("b", "fixture").unwrap();
    assert_eq!(
        rules.dispatch(&delivery("fixture")).unwrap(),
        vec!["a", "b"]
    );
    assert_eq!(
        rules.dispatch(&delivery("fixture")).unwrap(),
        vec!["a", "b"]
    );
    rules.close();
    assert_eq!(
        rules.dispatch(&delivery("fixture")).unwrap_err(),
        "webhook runtime is closing"
    );
    assert_eq!(
        rules.register("c", "fixture").unwrap_err(),
        "webhook runtime is closing"
    );
}

#[test]
fn checks_deliveries() {
    let rules = WebhookRules::default();
    let mut bad = delivery(" ");
    assert_eq!(
        rules.dispatch(&bad).unwrap_err(),
        "webhook delivery kind must be a non-empty string"
    );
    bad = delivery("k");
    bad.received_at = -1.0;
    assert_eq!(
        check_delivery(&bad).unwrap_err(),
        "webhook delivery receivedAt must be a non-negative safe integer"
    );
    bad.received_at = 1.5;
    assert!(check_delivery(&bad).is_err());
    let mut lossy = delivery("k");
    lossy.event = json!({ "n": -0.0 });
    assert_eq!(
        check_delivery(&lossy).unwrap_err(),
        "webhook delivery must be lossless JSON"
    );
    assert_eq!(
        invocation_label(&delivery("k"), "r"),
        r#"webhook: provider="k" source="primary" delivery="d-1" rule="r""#
    );
}

#[test]
fn rejects_malformed_rule_results_before_side_effects() {
    let absolute = |p: &str| p.starts_with('/');
    let base = json!({ "workspacePath": "/w", "title": "t", "prompt": "p", "agentPreset": "a", "permissionPreset": "x" });
    let with = |key: &str, value: serde_json::Value| {
        let mut v = base.clone();
        v[key] = value;
        v
    };
    let cases = [
        (json!({}), "workspacePath"),
        (with("workspacePath", json!("relative")), "must be absolute"),
        (with("title", json!(" ")), "title"),
        (with("prompt", json!("")), "prompt"),
        (with("agentPreset", json!("")), "agentPreset"),
        (with("permissionPreset", json!("")), "permissionPreset"),
        (with("model", json!(null)), "model must be an object"),
        (with("model", json!({})), "provider"),
        (
            with(
                "model",
                json!({ "provider": "p", "model": "m", "maxTokens": 0 }),
            ),
            "maxTokens",
        ),
        (json!([1]), "must be null or a Session request object"),
    ];
    for (input, message) in cases {
        let err = resolve_request(&input, absolute, &|| {
            panic!("default model read before a failure")
        })
        .unwrap_err();
        assert!(err.contains(message), "{input}: {err}");
    }
    let default = || json!({ "provider": "default-provider", "model": "default-model", "reasoningEffort": "high" });
    let ok = resolve_request(
        &with(
            "model",
            json!({ "provider": "p", "model": "m", "maxTokens": 8 }),
        ),
        absolute,
        &|| panic!("session.spec.ts: an explicit model never reads the default"),
    )
    .unwrap();
    assert_eq!(
        ok.agent_options,
        json!({ "provider": "p", "model": "m", "maxTokens": 8 })
    );
    // session.spec.ts:217: the default route and reasoning effort become the initial Agent options.
    assert_eq!(
        resolve_request(&base, absolute, &default)
            .unwrap()
            .agent_options,
        default()
    );
}

mod runtime_cases {
    //! `tests/runtime.spec.ts` and the Session effects of `createWebhookSession`.
    use super::super::*;
    use serde_json::{json, Value};
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct Starter {
        sessions: Mutex<Vec<(String, String, ResolvedSessionRequest)>>,
    }

    impl SessionStarter for Starter {
        fn default_model(&self) -> Value {
            json!({ "provider": "p", "model": "m" })
        }

        fn create_session(
            &self,
            delivery: &VerifiedWebhookDelivery,
            rule_id: &str,
            request: &ResolvedSessionRequest,
            signal: &AbortSignal,
        ) -> Result<(), String> {
            signal.throw_if_aborted()?;
            self.sessions.lock().unwrap().push((
                delivery.delivery_id.clone(),
                rule_id.to_string(),
                request.clone(),
            ));
            Ok(())
        }
    }

    fn delivery(id: &str) -> VerifiedWebhookDelivery {
        VerifiedWebhookDelivery {
            kind: "fixture".into(),
            source: "primary".into(),
            delivery_id: id.into(),
            event: json!({ "value": 1 }),
            received_at: 1.0,
        }
    }

    type Logs = Arc<Mutex<Vec<(LogLevel, String)>>>;

    fn runtime() -> (WebhookRuntime, Arc<Starter>, Logs) {
        let starter = Arc::new(Starter::default());
        let logs: Logs = Arc::default();
        let sink = Arc::clone(&logs);
        let runtime = WebhookRuntime::new(starter.clone(), move |level, line| {
            sink.lock().unwrap().push((level, line.to_string()))
        });
        (runtime, starter, logs)
    }

    #[test]
    fn starts_matching_siblings_independently_and_contains_one_failure() {
        let (runtime, _, logs) = runtime();
        let started = Arc::new(Mutex::new(Vec::new()));
        for (id, kind, fails) in [
            ("throws", "fixture", true),
            ("succeeds", "fixture", false),
            ("other-kind", "other", false),
        ] {
            let started = Arc::clone(&started);
            runtime
                .register(
                    id,
                    kind,
                    Arc::new(move |_, _| {
                        started.lock().unwrap().push(id);
                        if fails {
                            Err("fixture failure".into())
                        } else {
                            Ok(None)
                        }
                    }),
                )
                .unwrap();
        }
        runtime.dispatch(&delivery("d-1")).unwrap();
        runtime.settle();
        let mut seen = started.lock().unwrap().clone();
        seen.sort();
        assert_eq!(seen, ["succeeds", "throws"]);
        assert_eq!(
            *logs.lock().unwrap(),
            [(LogLevel::Warn, r#"webhook: provider="fixture" source="primary" delivery="d-1" rule="throws" failed: fixture failure"#.to_string())]
        );
    }

    #[test]
    fn rejects_malformed_registrations_and_reuses_a_disposed_id() {
        let (runtime, _, _) = runtime();
        let run: RuleRun = Arc::new(|_, _| Ok(None));
        assert!(runtime
            .register("", "fixture", run.clone())
            .unwrap_err()
            .contains("id must be a non-empty string"));
        assert!(runtime
            .register("bad-kind", " ", run.clone())
            .unwrap_err()
            .contains("kind must be a non-empty string"));
        let first = runtime.register("same", "fixture", run.clone()).unwrap();
        assert!(runtime
            .register("same", "fixture", run.clone())
            .unwrap_err()
            .contains("already registered"));
        first.dispose();
        runtime.register("same", "fixture", run).unwrap();
        // A repeated disposer of the first registration leaves its replacement registered.
        first.dispose();
        assert_eq!(runtime.rule_ids(), ["same"]);
    }

    // The upstream disposer is bound to its registration: disposing A while A still drains, then registering B under
    // A's id, then disposing A again, leaves B routed and unaborted.
    #[test]
    fn an_old_disposer_never_removes_a_rule_that_reuses_its_id() {
        let (runtime, _, _) = runtime();
        let runtime = Arc::new(runtime);
        let (entered_tx, entered_rx) = mpsc::channel::<()>();
        let entered_tx = Mutex::new(entered_tx);
        let release = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
        let gate = Arc::clone(&release);
        let first = runtime
            .register(
                "same",
                "fixture",
                Arc::new(move |_, _| {
                    entered_tx.lock().unwrap().send(()).unwrap();
                    let mut open = gate.0.lock().unwrap();
                    while !*open {
                        open = gate.1.wait(open).unwrap();
                    }
                    Ok(None)
                }),
            )
            .unwrap();
        runtime.dispatch(&delivery("d-1")).unwrap();
        entered_rx.recv().unwrap();
        let draining = {
            let first = first.clone();
            std::thread::spawn(move || first.dispose())
        };
        while runtime.rule_ids().contains(&"same".to_string()) {
            std::thread::yield_now();
        }
        let calls = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&calls);
        let second = runtime
            .register(
                "same",
                "fixture",
                Arc::new(move |d: &VerifiedWebhookDelivery, signal: &AbortSignal| {
                    seen.lock()
                        .unwrap()
                        .push((d.delivery_id.clone(), signal.aborted()));
                    Ok(None)
                }),
            )
            .unwrap();
        *release.0.lock().unwrap() = true;
        release.1.notify_all();
        draining.join().unwrap();
        first.dispose();
        assert_eq!(runtime.rule_ids(), ["same"]);
        runtime.dispatch(&delivery("d-2")).unwrap();
        runtime.settle();
        assert_eq!(*calls.lock().unwrap(), [("d-2".to_string(), false)]);
        second.dispose();
        assert!(runtime.rule_ids().is_empty());
    }

    #[test]
    fn hides_aborts_and_drains_a_registration_before_disposal_returns() {
        let (runtime, _, logs) = runtime();
        let (entered_tx, entered_rx) = mpsc::channel::<AbortSignal>();
        let entered_tx = Mutex::new(entered_tx);
        let calls = Arc::new(Mutex::new(0));
        let finished = Arc::new(Mutex::new(false));
        let (c, f) = (Arc::clone(&calls), Arc::clone(&finished));
        let disposer = runtime
            .register(
                "draining",
                "fixture",
                Arc::new(move |_, signal| {
                    *c.lock().unwrap() += 1;
                    entered_tx.lock().unwrap().send(signal.clone()).unwrap();
                    while !signal.aborted() {
                        std::thread::sleep(std::time::Duration::from_millis(1));
                    }
                    *f.lock().unwrap() = true;
                    Ok(None)
                }),
            )
            .unwrap();
        runtime.dispatch(&delivery("d-1")).unwrap();
        let signal = entered_rx.recv().unwrap();
        disposer.dispose();
        assert!(signal.aborted());
        assert_eq!(
            signal.reason().unwrap(),
            "webhook rule \"draining\" was disposed"
        );
        assert!(
            *finished.lock().unwrap(),
            "disposal returned before the invocation settled"
        );
        runtime.dispatch(&delivery("after-dispose")).unwrap();
        runtime.settle();
        assert_eq!(*calls.lock().unwrap(), 1);
        disposer.dispose();
        assert!(logs
            .lock()
            .unwrap()
            .iter()
            .all(|(level, _)| *level != LogLevel::Warn));
    }

    #[test]
    fn aborts_active_rules_and_refuses_later_work_when_the_runtime_disposes() {
        let (runtime, starter, logs) = runtime();
        let (tx, rx) = mpsc::channel::<()>();
        let tx = Mutex::new(tx);
        runtime
            .register("runtime-disposal", "fixture", Arc::new(move |_, signal| {
                tx.lock().unwrap().send(()).unwrap();
                while !signal.aborted() {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                // A request after the abort never starts a Session.
                Ok(Some(json!({ "workspacePath": "/w", "title": "t", "prompt": "p", "agentPreset": "a", "permissionPreset": "x" })))
            }))
            .unwrap();
        runtime.dispatch(&delivery("d-1")).unwrap();
        rx.recv().unwrap();
        runtime.dispose();
        assert!(starter.sessions.lock().unwrap().is_empty());
        assert_eq!(
            logs.lock().unwrap()[0],
            (LogLevel::Debug, r#"webhook: provider="fixture" source="primary" delivery="d-1" rule="runtime-disposal" stopped after disposal: webhook rule "runtime-disposal" was disposed"#.to_string())
        );
        assert!(runtime
            .dispatch(&delivery("d-2"))
            .unwrap_err()
            .contains("closing"));
        assert!(runtime
            .register("late", "fixture", Arc::new(|_, _| Ok(None)))
            .unwrap_err()
            .contains("closing"));
    }

    #[test]
    fn dispose_aborts_every_rule_before_waiting_for_any() {
        let (runtime, _, _) = runtime();
        let aborted = Arc::new(Mutex::new(Vec::new()));
        let started = Arc::new(Mutex::new(0));
        for id in ["first", "second"] {
            let aborted = Arc::clone(&aborted);
            let started = Arc::clone(&started);
            runtime
                .register(
                    id,
                    "fixture",
                    Arc::new(move |_, signal: &AbortSignal| {
                        *started.lock().unwrap() += 1;
                        // Each rule only stops once aborted; the first records the second's abort before returning,
                        // which needs both aborted before either is joined.
                        while !signal.aborted() {
                            std::thread::yield_now();
                        }
                        aborted.lock().unwrap().push(id);
                        if id == "first" {
                            while aborted.lock().unwrap().len() < 2 {
                                std::thread::yield_now();
                            }
                        }
                        Ok(None)
                    }),
                )
                .unwrap();
        }
        runtime.dispatch(&delivery("d-1")).unwrap();
        while *started.lock().unwrap() < 2 {
            std::thread::yield_now();
        }
        runtime.dispose();
        assert_eq!(aborted.lock().unwrap().len(), 2);
    }

    #[test]
    fn disposal_waits_for_an_invocation_dispatched_concurrently() {
        for round in 0..50 {
            let (runtime, _, _) = runtime();
            let runtime = Arc::new(runtime);
            let finished = Arc::new(Mutex::new(0));
            let done = Arc::clone(&finished);
            let disposer = runtime
                .register(
                    "rule",
                    "fixture",
                    Arc::new(move |_, _| {
                        std::thread::sleep(std::time::Duration::from_millis(1));
                        *done.lock().unwrap() += 1;
                        Ok(None)
                    }),
                )
                .unwrap();
            let dispatcher = Arc::clone(&runtime);
            let id = format!("d-{round}");
            let thread = std::thread::spawn(move || dispatcher.dispatch(&delivery(&id)));
            disposer.dispose();
            let after_unregister = *finished.lock().unwrap();
            thread.join().unwrap().unwrap();
            runtime.settle();
            // Whatever started before the disposer returned has finished by then; nothing starts afterwards.
            assert_eq!(*finished.lock().unwrap(), after_unregister);
        }
    }

    // runtime.spec.ts memoises a registration's disposal: every caller of the disposer, and service disposal running
    // beside it, returns only after the rule's running callback has finished.
    #[test]
    fn every_concurrent_disposer_waits_for_the_running_callback() {
        for round in 0..20 {
            let (runtime, _, _) = runtime();
            let runtime = Arc::new(runtime);
            let started = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
            let finished = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let (gate, done) = (Arc::clone(&started), Arc::clone(&finished));
            let disposer = runtime
                .register(
                    "rule",
                    "fixture",
                    Arc::new(move |_, _| {
                        *gate.0.lock().unwrap() = true;
                        gate.1.notify_all();
                        std::thread::sleep(std::time::Duration::from_millis(20));
                        done.store(true, std::sync::atomic::Ordering::SeqCst);
                        Ok(None)
                    }),
                )
                .unwrap();
            runtime.dispatch(&delivery(&format!("d-{round}"))).unwrap();
            {
                let mut ready = started.0.lock().unwrap();
                while !*ready {
                    ready = started.1.wait(ready).unwrap();
                }
            }
            let callers: Vec<_> = (0..4)
                .map(|k| {
                    let runtime = Arc::clone(&runtime);
                    let finished = Arc::clone(&finished);
                    let disposer = disposer.clone();
                    std::thread::spawn(move || {
                        if k == 3 {
                            runtime.dispose();
                        } else {
                            disposer.dispose();
                        }
                        finished.load(std::sync::atomic::Ordering::SeqCst)
                    })
                })
                .collect();
            for caller in callers {
                assert!(
                    caller.join().unwrap(),
                    "a disposer returned before the callback finished"
                );
            }
            // A later repeated disposer returns at once: nothing is running.
            disposer.dispose();
        }
    }

    #[test]
    fn rejects_malformed_deliveries_synchronously() {
        let (runtime, _, _) = runtime();
        let mut bad = delivery("d");
        bad.received_at = -1.0;
        assert!(runtime.dispatch(&bad).unwrap_err().contains("receivedAt"));
        let mut bad = delivery("d");
        bad.source = " ".into();
        assert!(runtime.dispatch(&bad).unwrap_err().contains("source"));
    }

    // runtime.spec.ts:217 'creates one Session per matching repeated delivery', with the default model.
    #[test]
    fn creates_one_session_per_matching_repeated_delivery() {
        let (runtime, starter, logs) = runtime();
        runtime
            .register("sessions", "fixture", Arc::new(|d: &VerifiedWebhookDelivery, _: &AbortSignal| {
                Ok(Some(json!({ "workspacePath": "/workspace", "title": format!("t-{}", d.delivery_id), "prompt": "p", "agentPreset": "a", "permissionPreset": "x" })))
            }))
            .unwrap();
        runtime.dispatch(&delivery("same")).unwrap();
        runtime.dispatch(&delivery("same")).unwrap();
        runtime.settle();
        let sessions = starter.sessions.lock().unwrap();
        assert_eq!(sessions.len(), 2);
        assert!(sessions.iter().all(|(id, rule, request)| id == "same"
            && rule == "sessions"
            && request.agent_options == json!({ "provider": "p", "model": "m" })));
        assert!(logs.lock().unwrap().is_empty());
    }

    // A rule result that fails resolution is logged as the invocation's failure, with no Session.
    #[test]
    fn logs_an_invalid_rule_result_without_a_session() {
        let (runtime, starter, logs) = runtime();
        runtime
            .register(
                "bad",
                "fixture",
                Arc::new(|_, _| Ok(Some(json!({ "workspacePath": "relative" })))),
            )
            .unwrap();
        runtime.dispatch(&delivery("d-1")).unwrap();
        runtime.settle();
        assert!(starter.sessions.lock().unwrap().is_empty());
        assert!(logs.lock().unwrap()[0].1.ends_with(
            r#"failed: webhook Session request workspacePath must be absolute, got "relative""#
        ));
    }
}
