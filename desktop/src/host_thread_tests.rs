//! The host thread: one thread, arrival order, replies, panics, shutdown.
use super::*;
use std::{panic::AssertUnwindSafe, rc::Rc, time::Duration};
use tokio::sync::oneshot;

fn thread() -> Arc<HostThread> {
    HostThread::start("dsh-host-test").unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn requests_run_on_the_one_host_thread_and_reply() {
    let host = thread();
    assert!(!policy::is_host_thread());
    let (name, entered) = host
        .run(|| {
            (
                std::thread::current().name().map(str::to_owned),
                policy::is_host_thread(),
            )
        })
        .await
        .unwrap();
    assert_eq!(name.as_deref(), Some("dsh-host-test"));
    assert!(entered);
    // A second request lands on the same thread.
    let first = host.run(|| std::thread::current().id()).await.unwrap();
    let second = host.spawn(|| async { std::thread::current().id() }).await.unwrap();
    assert_eq!(first, second);
    assert_ne!(first, std::thread::current().id());
    host.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn synchronous_jobs_run_in_arrival_order_while_an_async_job_waits() {
    let host = thread();
    let order = Arc::new(Mutex::new(Vec::new()));
    let (release, held) = oneshot::channel::<()>();
    let log = order.clone();
    // An async job that waits does not hold back later jobs, as on the Node loop.
    let waiting = host.spawn(move || async move {
        log.lock().unwrap().push("async: start");
        held.await.unwrap();
        log.lock().unwrap().push("async: end");
    });
    let mut replies = Vec::new();
    for index in 0..5 {
        let log = order.clone();
        replies.push(host.run(move || log.lock().unwrap().push(["0", "1", "2", "3", "4"][index])));
    }
    let log = order.clone();
    host.post(move || log.lock().unwrap().push("posted")).unwrap();
    for reply in replies {
        reply.await.unwrap();
    }
    host.run(|| ()).await.unwrap();
    release.send(()).unwrap();
    waiting.await.unwrap();
    assert_eq!(
        *order.lock().unwrap(),
        ["async: start", "0", "1", "2", "3", "4", "posted", "async: end"]
    );
    host.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn host_tasks_may_hold_values_that_never_leave_the_thread() {
    let host = thread();
    let value = host
        .spawn(|| async {
            let shared = Rc::new(41);
            tokio::task::yield_now().await;
            *shared + 1
        })
        .await
        .unwrap();
    assert_eq!(value, 42);
    host.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_panicking_job_fails_its_request_and_the_loop_goes_on() {
    let host = thread();
    let error = host
        .run(|| -> () { panic!("host job failure") })
        .await
        .unwrap_err();
    assert_eq!(error, HostJobError::Panicked("host job failure".into()));
    let error = host
        .spawn(|| async { panic!("host task failure") })
        .await
        .map(|()| ())
        .unwrap_err();
    assert_eq!(error, HostJobError::Panicked("host task failure".into()));
    assert_eq!(host.run(|| 7).await.unwrap(), 7);
    host.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn shutdown_runs_what_was_sent_before_refuses_later_jobs_and_acknowledges_exit() {
    let host = thread();
    let order = Arc::new(Mutex::new(Vec::new()));
    let (_never, idle) = oneshot::channel::<()>();
    // An idle local task (a stream pull) is dropped when the thread exits.
    let pending = host.spawn(move || async move {
        let _ = idle.await;
    });
    let log = order.clone();
    let before = host.run(move || {
        std::thread::sleep(Duration::from_millis(50));
        log.lock().unwrap().push("before");
    });
    let exited = host.shutdown();
    let refused = host.run(|| ());
    assert_eq!(refused.await, Err(HostJobError::Unavailable));
    assert_eq!(host.post(|| ()), Err(HostJobError::Unavailable));
    exited.await;
    assert!(host.has_exited());
    assert_eq!(*order.lock().unwrap(), ["before"]);
    before.await.unwrap();
    assert_eq!(pending.await, Err(HostJobError::Unavailable));
    // Idempotent.
    host.shutdown().await;
}

#[test]
fn host_only_state_reached_off_the_host_thread_panics() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    // Once a host thread has entered the policy, every other thread is foreign.
    let host = thread();
    assert!(runtime.block_on(host.run(policy::is_host_thread)).unwrap());
    let state = Arc::new(HostOnly::new("Host.test", vec![1, 2, 3]));
    let caught = std::panic::catch_unwind(AssertUnwindSafe(|| state.len()));
    let message = panic_message(caught.unwrap_err().as_ref());
    assert!(
        message.starts_with("host state reached off the runtime thread at Host.test"),
        "{message}"
    );
    let shared = state.clone();
    assert_eq!(runtime.block_on(host.run(move || shared.len())).unwrap(), 3);
    runtime.block_on(host.shutdown());
}

/// desktop-on-plugin_host stage 1: the desktop profile mounts as a plugin-host
/// root on the dsh-host thread, with that thread's mailbox as `hostMailbox`
/// and the Host's Session store shared; one desktop Session turn runs through
/// the spine's agent loop there and its writer closes with the root.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_plugin_host_root_runs_a_turn_on_the_host_thread() {
    use ported_runtime::{
        desktop_profile::DesktopProfile,
        desktop_root::{compose_rows, DesktopRoot, DesktopRootParts, RootProfile},
        plugin_host::registries::llm::{Adapter, BoxStream, Chunks, GenerateOptions, Llm, ModelInfo},
        plugins::{agent_loop::Agents, session_persistence_jsonl::SessionPersistence},
        sqlite_sessions::LiveSqliteSessions,
    };
    use serde_json::json;
    struct Scripted;
    impl Adapter for Scripted {
        fn model_info(&self, _: &str, _: &str) -> Result<ModelInfo, String> {
            Ok(ModelInfo::default())
        }
        fn stream(&self, _: GenerateOptions) -> BoxStream {
            Box::new(Chunks(vec![
                json!({"type": "block-start", "index": 0, "blockType": "text"}),
                json!({"type": "text-delta", "index": 0, "text": "hi"}),
                json!({"type": "block-end", "index": 0, "block": {"type": "text", "text": "hi"}}),
                json!({"type": "finish", "reason": {"kind": "stop"}}),
            ].into()))
        }
    }
    let host = thread();
    let home = tempfile::tempdir().unwrap();
    let home_path = std::fs::canonicalize(home.path()).unwrap();
    let mailbox = host.mailbox();
    let outcome = host
        .spawn(move || async move {
            let profile = DesktopProfile::open(&home_path)?;
            let store = profile.jsonl_session_store(&home_path)?.ok_or("no JSONL store")?;
            let reader = store.clone();
            let live = Arc::new(LiveSqliteSessions::new(store.clone()));
            let persistence = Arc::new(SessionPersistence::new(store, live.clone()));
            let root = DesktopRoot::mount(DesktopRootParts {
                home: home_path.clone(),
                profile: RootProfile::of(&profile, &home_path)?,
                env: profile.launch_environment.process_env(),
                launch_environment: profile.launch_environment.snapshot.clone(),
                telemetry_disabled_env: None,
                mailbox,
                persistence: Some(persistence),
                compose: Some(compose_rows()),
            })?;
            // The shell publishes its window (`appReady`).
            root.ready();
            let ctx = root.context().clone();
            let llm = ctx.get::<Llm>("llm").ok_or("no llm")?;
            let _adapter = llm.register_adapter(&ctx, vec!["scripted".into()], Arc::new(Scripted))?;
            let agents = ctx.get::<Agents>("agents").ok_or("no agents")?;
            let agent = agents.create("s1", &home_path.to_string_lossy(), "scripted", "m").await?;
            let on_host = policy::is_host_thread();
            agent.followup(json!({"role": "user", "id": "m1", "source": {"kind": "user"},
                "content": [{"type": "text", "text": "hello"}]}))?;
            agent.when_idle().await;
            root.dispose().await;
            let stored = reader.headers()?;
            Ok::<_, String>((on_host, stored.len()))
        })
        .await
        .unwrap();
    let (on_host, sessions) = outcome.unwrap();
    assert!(on_host, "the root's Agents run on the dsh-host thread");
    assert_eq!(sessions, 1, "the turn's Session is stored in the Host's store");
    host.shutdown().await;
}
