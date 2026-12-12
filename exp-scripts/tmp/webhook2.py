import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/webhook/mod.rs'
s=open(p).read()
def rep(old,new,count=1):
    global s
    assert s.count(old)==count,(old[:80],s.count(old))
    s=s.replace(old,new)
rep('''            .filter(|(_, kind)| *kind == delivery.kind)
            .map(|(id, _)| id.clone())''','''            .filter(|(_, kind, _)| *kind == delivery.kind)
            .map(|(id, _, _)| id.clone())''')
rep('''pub use runtime::{AbortSignal, LogLevel, RuleRun, SessionStarter, WebhookRuntime};''','''pub use runtime::{AbortSignal, LogLevel, RuleDisposer, RuleRun, SessionStarter, WebhookRuntime};''')
open(p,'w').write(s)
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/webhook/tests.rs'
s=open(p).read()
rep('''    rules.register("same", "fixture").unwrap();
    assert!(rules
        .register("same", "fixture")
        .unwrap_err()
        .contains("already registered"));
    rules.unregister("same");
    assert!(rules.register("same", "fixture").is_ok());
}''','''    let first = rules.register("same", "fixture").unwrap();
    assert!(rules
        .register("same", "fixture")
        .unwrap_err()
        .contains("already registered"));
    rules.unregister(first);
    rules.register("same", "fixture").unwrap();
    // The first registration's disposer does not remove the rule that reused its id.
    rules.unregister(first);
    assert_eq!(rules.dispatch(&delivery("fixture")).unwrap(), vec!["same"]);
}''')
rep('''        runtime.register("same", "fixture", run.clone()).unwrap();
        assert!(runtime
            .register("same", "fixture", run.clone())
            .unwrap_err()
            .contains("already registered"));
        runtime.unregister("same");
        runtime.register("same", "fixture", run).unwrap();
    }''','''        let first = runtime.register("same", "fixture", run.clone()).unwrap();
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
                    seen.lock().unwrap().push((d.delivery_id.clone(), signal.aborted()));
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
    }''')
rep('''        runtime
            .register(
                "draining",''','''        let disposer = runtime
            .register(
                "draining",''')
rep('''        let signal = entered_rx.recv().unwrap();
        runtime.unregister("draining");''','''        let signal = entered_rx.recv().unwrap();
        disposer.dispose();''')
rep('''        assert_eq!(*calls.lock().unwrap(), 1);
        runtime.unregister("draining");''','''        assert_eq!(*calls.lock().unwrap(), 1);
        disposer.dispose();''')
rep('''            let done = Arc::clone(&finished);
            runtime
                .register(
                    "rule",
                    "fixture",
                    Arc::new(move |_, _| {
                        std::thread::sleep(std::time::Duration::from_millis(1));''','''            let done = Arc::clone(&finished);
            let disposer = runtime
                .register(
                    "rule",
                    "fixture",
                    Arc::new(move |_, _| {
                        std::thread::sleep(std::time::Duration::from_millis(1));''')
rep('''            let thread = std::thread::spawn(move || dispatcher.dispatch(&delivery(&id)));
            runtime.unregister("rule");''','''            let thread = std::thread::spawn(move || dispatcher.dispatch(&delivery(&id)));
            disposer.dispose();''')
rep('''            let (gate, done) = (Arc::clone(&started), Arc::clone(&finished));
            runtime
                .register(''','''            let (gate, done) = (Arc::clone(&started), Arc::clone(&finished));
            let disposer = runtime
                .register(''')
rep('''                    let runtime = Arc::clone(&runtime);
                    let finished = Arc::clone(&finished);
                    std::thread::spawn(move || {
                        if k == 3 {
                            runtime.dispose();
                        } else {
                            runtime.unregister("rule");
                        }''','''                    let runtime = Arc::clone(&runtime);
                    let finished = Arc::clone(&finished);
                    let disposer = disposer.clone();
                    std::thread::spawn(move || {
                        if k == 3 {
                            runtime.dispose();
                        } else {
                            disposer.dispose();
                        }''')
rep('''            // A later repeated disposer returns at once: nothing is running.
            runtime.unregister("rule");''','''            // A later repeated disposer returns at once: nothing is running.
            disposer.dispose();''')
s=s.replace('fn unregister_waits_for_an_invocation_dispatched_concurrently','fn disposal_waits_for_an_invocation_dispatched_concurrently')
open(p,'w').write(s)
