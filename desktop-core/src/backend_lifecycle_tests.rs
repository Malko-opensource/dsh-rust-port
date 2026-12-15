//! Windows acceptance through the real profile loader, native Host and request guards.
//! The test owner has no window, so shell disposal cannot touch a user's active UI.
use super::*;
use ported_runtime::desktop_backend::FailureCallback;
use std::time::Duration;

struct Fixture {
    _directory: tempfile::TempDir,
    owner: Backend,
    phases: Arc<Mutex<Vec<&'static str>>>,
}

/// A shell that is already gone: the test owner has no window.
struct NoShell;
impl BackendShell for NoShell {
    fn backend_state(&self, _: BackendState) {}
    fn reset_requests(&self) {}
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let paths = Arc::new(Paths {
            home: directory.path().join("home"),
            data: directory.path().join("data"),
            user_home: directory.path().join("user"),
            resources: directory.path().join("resources"),
            migrate_legacy: false,
        });
        for path in [&paths.home, &paths.data, &paths.user_home, &paths.resources] {
            std::fs::create_dir_all(path).unwrap();
        }
        let prepared = Arc::new(Mutex::new(None));
        let phases = Arc::new(Mutex::new(vec![]));
        let attempts = paths.clone();
        let selection = prepared.clone();
        let trace = phases.clone();
        let thread = HostThread::start("dsh-host-test").unwrap();
        let attempt_thread = thread.clone();
        let runtime = tokio::runtime::Handle::current();
        let attempt_runtime = runtime.clone();
        let controller = Controller::new(
            runtime.clone(),
            move |fail: FailureCallback| {
                let profile = selection
                    .lock()
                    .unwrap()
                    .take()
                    .expect("profile prepared by Backend::start");
                Ok(Arc::new(NativeHost::new(
                    Weak::<NoShell>::new(),
                    attempts.clone(),
                    profile,
                    fail,
                    attempt_thread.clone(),
                    attempt_runtime.clone(),
                )))
            },
            move |state| trace.lock().unwrap().push(state.phase()),
        );
        let owner = Backend {
            controller,
            paths,
            prepared,
            shell: Mutex::new(None),
            thread,
            runtime,
        };
        Self {
            _directory: directory,
            owner,
            phases,
        }
    }
    fn access(&self) -> Option<HostUse> {
        self.owner.controller.host().and_then(|host| host.acquire())
    }
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows native Host comparison")]
async fn real_host_withdraws_admission_and_waits_for_a_detached_blocking_request_on_close() {
    let f = Fixture::new();
    assert!(f.access().is_none());
    let startup = f.owner.start();
    assert!(startup.same(&f.owner.start()));
    assert!(f.access().is_none());
    startup.await.unwrap();
    let native = f.owner.controller.host().unwrap();
    let request = f.access().unwrap();
    assert!(request.module_bootstrap.is_object());
    let (entered, started) = tokio::sync::oneshot::channel();
    let (release, held) = std::sync::mpsc::channel();
    let work = request.blocking(move || {
        entered.send(()).unwrap();
        held.recv_timeout(Duration::from_secs(15))
            .expect("release held request");
    });
    started.await.unwrap();
    drop(work); // The renderer can abandon its waiter while the disk task still runs.
    drop(request);
    let close = f.owner.controller.close();
    assert!(close.same(&f.owner.controller.close()));
    assert!(f.access().is_none());
    tokio::time::timeout(Duration::from_secs(10), async {
        while native.services.lock().unwrap().is_some() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert!(native.acquire().is_none());
    assert!(
        tokio::time::timeout(Duration::from_millis(20), close.wait())
            .await
            .is_err()
    );
    release.send(()).unwrap();
    close.await.unwrap();
    f.owner.close().await.unwrap();
    tokio::time::timeout(Duration::from_secs(1), native.admission.drain())
        .await
        .expect("all admitted requests have finished");
    assert!(f.owner.start().await.is_err());
    assert_eq!(*f.phases.lock().unwrap(), ["starting", "ready"]);
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows native Host comparison")]
async fn malformed_selected_profile_publishes_the_original_startup_failure_and_blocks_host_access()
{
    let f = Fixture::new();
    std::fs::write(f.owner.paths.home.join("cordis.patch.yml"), "[unclosed\n").unwrap();
    let rejected = f.owner.start().await.unwrap_err();
    assert!(f.access().is_none());
    let BackendState::Error { failure, message } = f.owner.controller.state() else {
        panic!("expected Host startup error")
    };
    assert!(failure.same_value(&rejected));
    assert_eq!(message, failure.desktop_message());
    assert_eq!(*f.phases.lock().unwrap(), ["starting", "error"]);
    let (first, second) = tokio::join!(f.owner.close(), f.owner.close());
    first.unwrap();
    second.unwrap();
    assert!(f.owner.start().await.is_err());
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows native Host comparison")]
async fn only_an_uncaught_blocking_host_failure_revokes_the_ready_attempt() {
    let f = Fixture::new();
    f.owner.start().await.unwrap();
    let admitted = f.access().unwrap();
    let local = admitted
        .blocking(|| Err::<(), _>("request rejected"))
        .await
        .unwrap();
    assert_eq!(local, Err("request rejected"));
    assert!(f.access().is_some());
    let outcome = admitted
        .blocking(|| -> () { panic!("uncaught native request failure") })
        .await;
    assert!(outcome.is_err());
    assert!(f.access().is_none());
    let BackendState::Error { failure, .. } = f.owner.controller.state() else {
        panic!("expected failed Host")
    };
    assert!(failure
        .message_string()
        .contains("uncaught native request failure"));
    let close = f.owner.controller.close();
    assert!(close.same(&f.owner.controller.close()));
    assert!(
        tokio::time::timeout(Duration::from_millis(20), close.wait())
            .await
            .is_err()
    );
    drop(admitted);
    close.await.unwrap();
    assert_eq!(*f.phases.lock().unwrap(), ["starting", "ready", "error"]);
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows native Host comparison")]
async fn quit_inspection_belongs_to_the_published_host_generation() {
    let f = Fixture::new();
    let inspector = || f.access().map(HostUse::detach);
    assert!(crate::quit::inspection(inspector()).await.is_none());

    let starting = f.owner.start();
    assert!(inspector().is_none());
    starting.await.unwrap();
    let previous = inspector().unwrap();
    // The published Host carries its agent roster and local jobs (the spine
    // sessions): an idle roster inspects as no active or scheduled task.
    let result = crate::quit::inspection(Some(previous.clone())).await;
    let idle = ported_runtime::desktop_tasks::Inspection { active_tasks: false, scheduled_tasks: false };
    assert_eq!(result.as_ref().unwrap().as_ref().unwrap(), &idle);
    assert_eq!(crate::quit::decision_row(result), 2);

    let stopping = f.owner.controller.stop();
    assert!(inspector().is_none());
    stopping.await.unwrap();
    assert_eq!(
        previous
            .spawn(|host| async move { host.quit_inspection.inspect().await })
            .await
            .unwrap()
            .unwrap_err(),
        "desktop quit: Host is stopping"
    );

    f.owner.start().await.unwrap();
    let current = inspector().unwrap();
    assert!(!Arc::ptr_eq(&previous.host, &current.host));
    assert_eq!(
        crate::quit::decision_row(crate::quit::inspection(Some(current)).await),
        2
    );
    f.owner.close().await.unwrap();
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows native Host comparison")]
async fn invalid_existing_profile_manifest_is_a_host_fatal_with_recovery_detail() {
    let f = Fixture::new();
    let dir = f.owner.profile_directory();
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("package.json");
    std::fs::write(&path, "[]").unwrap();
    let error = f.owner.start().await.unwrap_err();
    let message = format!(
        "dsh: profile manifest {} must hold a JSON object",
        path.display()
    );
    assert_eq!(error.message_string(), message);
    assert!(error.host_diagnostic().is_some());
    assert!(f.access().is_none());
    assert_eq!(*f.phases.lock().unwrap(), ["starting", "error"]);
    f.owner.close().await.unwrap();
}

/// Thread policy: Host requests and Host teardown run on the host thread, in
/// the original desktop-host's shutdown order, and the backend waits for the
/// host thread's exit.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn host_requests_and_teardown_run_on_the_host_thread_in_shutdown_order() {
    let f = Fixture::new();
    f.owner.start().await.unwrap();
    let host = f.access().unwrap();

    // Off the host thread, Host state is refused (debug assertion).
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        host.streams.generation()
    }));
    assert!(refused.is_err(), "Host state was reachable off the host thread");

    // Round trips through the host thread keep the command contracts.
    let on_host = host
        .run(|host| {
            let _ = host.streams.generation();
            crate::host_thread::policy::is_host_thread()
        })
        .await
        .unwrap();
    assert!(on_host);
    let id = uuid::Uuid::new_v4();
    // host_stream_close: closing an unknown stream is not an error.
    assert_eq!(host.run(move |host| host.streams.close(id)).await.unwrap(), Ok(()));
    // host_stream_next: a closed stream answers with the same error.
    let pulled = host
        .clone()
        .detach()
        .spawn(move |host| async move { host.streams.next(id).await })
        .await
        .unwrap();
    assert_eq!(pulled, Err("Host stream was closed".to_owned()));
    // An uncaught panic in a host request still revokes the ready attempt
    // only for `run`, never for a spawned task.
    let spawned = host
        .spawn(|_| async { panic!("host task failure") })
        .await
        .map(|()| ())
        .unwrap_err();
    assert_eq!(spawned, HostJobError::Panicked("host task failure".into()));
    assert!(f.access().is_some());

    let native = f.owner.controller.host().unwrap();
    drop(host);
    f.owner.close().await.unwrap();
    let trace = native.trace.lock().unwrap().clone();
    let steps: Vec<_> = trace.iter().map(|(step, _)| *step).collect();
    assert_eq!(
        steps,
        [
            "quit_inspection.dispose",
            "schedule_driver.dispose",
            "plugin_root.dispose",
            "session_signals.close",
            "streams.retire",
            "uploads.close",
            "renderer.reset",
            "office_preview.dispose",
            "admission.drain",
            "model_updates.close",
            "agents.close",
            "local_jobs.dispose",
            "schedule.close",
            "sessions.close",
            "renderer.reset",
        ]
    );
    assert!(trace.iter().all(|(_, on_host)| *on_host), "{trace:?}");
    assert!(f.owner.thread.has_exited());
    // A request after close is refused, not run off the thread.
    assert!(f.access().is_none());
}

/// RunEvent::Exit: the UI thread waits for teardown and pumps nothing, while
/// teardown drains every admission. A welcome request that was waiting on a
/// UI-thread round trip must not hold its admission there.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn exit_teardown_does_not_wait_for_an_admission_parked_on_the_ui_thread() {
    let f = Fixture::new();
    f.owner.start().await.unwrap();
    let admission = f.access().unwrap();
    // The UI thread's queue: nobody pumps it while Exit waits.
    let (ui, parked) = std::sync::mpsc::channel::<Box<dyn FnOnce() + Send>>();
    let (posted, on_ui) = tokio::sync::oneshot::channel();
    let round_trip = tokio::spawn(ui_round_trip(
        Some(admission),
        move |job| {
            let sent = ui.send(job).map_err(|error| error.to_string());
            let _ = posted.send(());
            sent
        },
        || Ok(7),
    ));
    on_ui.await.unwrap();
    // Exit: the Host closes while the round trip is parked on the UI thread.
    tokio::time::timeout(Duration::from_secs(10), f.owner.close())
        .await
        .expect("teardown waited for an admission parked on the UI thread")
        .unwrap();
    // The UI thread runs again only after Exit's wait returns.
    parked.recv().unwrap()();
    assert_eq!(round_trip.await.unwrap(), Ok(7));
}

/// A headless desktop owner turn: the real backend mounts the desktop
/// profile on the plugin root, owner Session commands run on its agent
/// loop with a loopback model under the desktop route's id (no network,
/// no key), the Session host observes the root, and teardown unloads the
/// root before the streams retire.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn owner_sessions_run_on_the_plugin_root_agent_loop() {
    use ported_runtime::{
        live_agents::{OwnerPrompt, OwnerPromptPart},
        plugin_host::registries::llm::{Adapter, BoxStream, Chunks, GenerateOptions, Llm, ModelInfo},
        session_inbox::InboxTarget,
        wire::WireText,
    };
    use serde_json::{json, Value};
    struct Loopback(Arc<Mutex<Vec<String>>>);
    impl Adapter for Loopback {
        fn model_info(&self, _: &str, _: &str) -> Result<ModelInfo, String> {
            Ok(ModelInfo::default())
        }
        fn stream(&self, options: GenerateOptions) -> BoxStream {
            self.0.lock().unwrap().push(format!("{}/{}", options.provider, options.model));
            Box::new(Chunks(vec![
                json!({"type": "block-start", "index": 0, "blockType": "text"}),
                json!({"type": "text-delta", "index": 0, "text": "hi"}),
                json!({"type": "block-end", "index": 0, "block": {"type": "text", "text": "hi"}}),
                json!({"type": "finish", "reason": {"kind": "stop"}}),
            ].into()))
        }
    }
    let f = Fixture::new();
    f.owner.start().await.unwrap();
    let host = f.access().unwrap();
    let cwd = f.owner.paths.user_home.join("project");
    let outcome = host
        .spawn(move |host| async move {
            let root = host.plugin_root.as_ref().map_err(Clone::clone)?.clone();
            let sessions = host.spine_sessions.as_ref().cloned().ok_or("the root serves no Agents")?;
            let provider = host.deepseek_api_key.as_ref().map_err(Clone::clone)?.clone().ok_or("no desktop route")?;
            let default = ported_runtime::desktop_sessions::default_selection(&provider);
            let requests = Arc::new(Mutex::new(Vec::new()));
            let llm = root.context().get::<Llm>("llm").ok_or("no llm")?;
            let _model = llm.register_adapter(root.context(), vec!["deepseek-official".into()], Arc::new(Loopback(requests.clone())))?;
            let request = serde_json::from_str(&json!({"cwd": cwd}).to_string()).map_err(|e| e.to_string())?;
            let created = sessions
                .create(host.workspace_file.as_ref().ok(), request, default.clone())
                .await
                .map_err(|e| e.message)?;
            let id = created.f_sessionId.value().clone();
            let store = host.session_store.as_ref().map_err(Clone::clone)?.clone();
            let (header, _) = store.workspace_file_session(&id, false)?.ok_or("not stored")?;
            let agent = sessions.resolve(&header, default).await?;
            let content: Vec<OwnerPromptPart> = serde_json::from_str(r#"[{"type":"text","text":"hello"}]"#).map_err(|e| e.to_string())?;
            let request_id = WireText::from("request-1");
            let workspace = host.workspace_file.as_ref().map_err(Clone::clone)?;
            sessions
                .prompt(&agent, Some(&provider), workspace, host.attachments.as_ref().ok(), OwnerPrompt {
                    request_id: &request_id,
                    target: InboxTarget::NextTurn,
                    content,
                    client_time_zone: None,
                })
                .await
                .map_err(|e| e.message)?;
            agent.when_idle().await;
            agent.session().flush(None).await?;
            // The Host's own Session host lists the Session with its live Agent.
            let session_host = host.session_host.as_ref().ok_or("no Session host")?;
            let listed = session_host.summary_for(&id).ok_or("not attached")?;
            use ported_runtime::plugin_host::registries::AgentHandle;
            let kinds: Vec<String> = agent
                .snapshot_events(0, None)
                .iter()
                .map(|event: &Arc<Value>| event["type"].as_str().unwrap_or("").to_owned())
                .collect();
            let requests = requests.lock().unwrap().clone();
            Ok::<_, String>((listed.agent_available, kinds, requests))
        })
        .await
        .unwrap();
    let (available, kinds, requests) = outcome.unwrap_or_else(|error| panic!("{error}"));
    assert!(available, "the Session host sees the spine Agent");
    assert!(kinds.iter().any(|kind| kind == "assistant/message") && kinds.iter().any(|kind| kind == "turn/end"), "{kinds:?}");
    assert_eq!(requests.len(), 1);
    assert!(requests[0].starts_with("deepseek-official/"), "{requests:?}");
    let signals = host.session_signals.subscribe();
    let native = f.owner.controller.host().unwrap();
    drop(host);
    f.owner.close().await.unwrap();
    // The root unloaded while the signal hub still delivered: the Session's
    // writer release reached the Session host's subscribers.
    let seen: Vec<_> = std::iter::from_fn(|| signals.try_next()).collect();
    assert!(
        seen.iter().any(|signal| matches!(signal, ported_runtime::session_events::SessionSignal::Disposed { .. })),
        "the root's Sessions are released before the hub closes"
    );
    let steps: Vec<_> = native.trace.lock().unwrap().iter().map(|(step, _)| *step).collect();
    let at = |name| steps.iter().position(|step| *step == name).unwrap();
    assert!(at("plugin_root.dispose") < at("session_signals.close") && at("session_signals.close") < at("streams.retire"), "{steps:?}");
}

/// The shell callbacks (`BackendShell`): every state change reaches the
/// shell, teardown resets its requests twice on a blocking worker (never on
/// the host thread), and close releases the shell. A request's blocking
/// work starts without being polled, on the Backend's runtime.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_shell_hears_state_changes_and_resets_requests_on_teardown() {
    #[derive(Default)]
    struct Recording {
        states: Mutex<Vec<&'static str>>,
        resets: Mutex<Vec<bool>>,
    }
    impl BackendShell for Recording {
        fn backend_state(&self, state: BackendState) {
            self.states.lock().unwrap().push(state.phase());
        }
        fn reset_requests(&self) {
            self.resets.lock().unwrap().push(crate::host_thread::policy::is_host_thread());
        }
    }
    let directory = tempfile::tempdir().unwrap();
    let paths = Paths {
        home: directory.path().join("home"),
        data: directory.path().join("data"),
        user_home: directory.path().join("user"),
        resources: directory.path().join("resources"),
        migrate_legacy: false,
    };
    for path in [&paths.home, &paths.data, &paths.user_home, &paths.resources] {
        std::fs::create_dir_all(path).unwrap();
    }
    let shell = Arc::new(Recording::default());
    let backend = Backend::new(shell.clone(), tokio::runtime::Handle::current(), paths);
    assert!(backend.acquire().is_none());
    backend.start().await.unwrap();
    assert!(matches!(backend.state(), BackendState::Ready));
    let host = backend.acquire().unwrap();
    let (entered, started) = tokio::sync::oneshot::channel();
    drop(host.blocking(move || entered.send(()).unwrap()));
    tokio::time::timeout(Duration::from_secs(10), started)
        .await
        .expect("blocking work starts without its handle being polled")
        .unwrap();
    drop(host);
    assert!(shell.resets.lock().unwrap().is_empty());
    backend.close().await.unwrap();
    assert!(backend.acquire().is_none());
    assert_eq!(*shell.states.lock().unwrap(), ["starting", "ready"]);
    assert_eq!(*shell.resets.lock().unwrap(), [false, false]);
    assert_eq!(Arc::strong_count(&shell), 1, "close releases the shell");
}
