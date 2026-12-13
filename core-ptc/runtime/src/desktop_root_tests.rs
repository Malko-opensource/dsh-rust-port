//! The desktop profile on the plugin-host root: composition, a turn through
//! the spine's agent loop, the Session host attached to it, and teardown.
use super::*;
use crate::plugin_host::registries::llm::{Adapter, BoxStream, Chunks, GenerateOptions, Llm, ModelInfo};
use crate::plugins::agent_loop::Agents;
use crate::session_events::{SessionSignal, SessionSignals};
use crate::sqlite_sessions::LiveSqliteSessions;
use crate::wire::WireText;
use std::time::Duration;

struct Scripted(Vec<Value>);
impl Adapter for Scripted {
    fn model_info(&self, _: &str, _: &str) -> Result<ModelInfo, String> {
        Ok(ModelInfo::default())
    }
    fn stream(&self, _: GenerateOptions) -> BoxStream {
        Box::new(Chunks(self.0.clone().into()))
    }
}

struct Fixture {
    _home: tempfile::TempDir,
    home: PathBuf,
    profile: DesktopProfile,
    persistence: Arc<SessionPersistence>,
}

fn fixture() -> Fixture {
    let work = Path::new(env!("CARGO_MANIFEST_DIR")).join("../work");
    std::fs::create_dir_all(&work).unwrap();
    let dir = tempfile::Builder::new().prefix("desktop-root-").tempdir_in(&work).unwrap();
    let home = dunce::canonicalize(dir.path()).unwrap();
    let profile = DesktopProfile::open(&home).unwrap();
    let store = profile.jsonl_session_store(&home).unwrap().expect("the desktop profile stores JSONL Sessions");
    let live = Arc::new(LiveSqliteSessions::new(store.clone()));
    let persistence = Arc::new(SessionPersistence::new(store, live));
    Fixture { _home: dir, home, profile, persistence }
}

/// Run `body` as the host thread runs a job: a current_thread runtime, a
/// `LocalSet`, and the host mailbox's loop beside it.
fn on_host<F, Fut>(body: F)
where
    F: FnOnce(Mailbox) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = ()> + 'static,
{
    std::thread::Builder::new()
        .name("desktop-root-test".into())
        .spawn(move || {
            crate::host_thread::enter();
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            let local = tokio::task::LocalSet::new();
            local.block_on(&runtime, async move {
                let (mailbox, lane) = crate::mailbox::mailbox("dsh-host");
                let host = tokio::task::spawn_local(lane.run(crate::mailbox::HostCx::new(None)));
                body(mailbox.clone()).await;
                mailbox.shutdown();
                mailbox.stopped().await;
                let _ = host.await;
            });
        })
        .unwrap()
        .join()
        .unwrap();
}

fn parts(fixture: &Fixture, mailbox: Mailbox) -> DesktopRootParts {
    DesktopRootParts {
        home: fixture.home.clone(),
        profile: RootProfile::of(&fixture.profile, &fixture.home).unwrap(),
        env: fixture.profile.launch_environment.process_env(),
        launch_environment: fixture.profile.launch_environment.snapshot.clone(),
        telemetry_disabled_env: None,
        mailbox,
        persistence: Some(fixture.persistence.clone()),
        compose: Some(compose_rows()),
    }
}

/// The desktop profile (dsh-base + dsh-web-app) mounts on the root: the
/// shell's own packages stay out, the Agents, model seam and tools start,
/// and `sessionPersistence` is the Host's store.
#[test]
fn the_desktop_profile_mounts_on_the_plugin_root() {
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let root = DesktopRoot::mount(parts(&fixture, mailbox)).unwrap();
        // The shell publishes its window (`appReady`).
        root.ready();
        let report = root.report();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        let names: Vec<String> = fixture
            .profile
            .tree()
            .unwrap()
            .rows()
            .iter()
            .flat_map(row_names)
            .collect();
        assert!(names.iter().any(|name| name == "@deepseek-ai/dsh-web-app"), "the web-app bundle is composed");
        let shell_rows: Vec<&String> = names.iter().filter(|name| shell_served(name)).collect();
        for name in ["@deepseek-ai/dsh-host-webserver", "@deepseek-ai/dsh-api-session-controller", "@deepseek-ai/dsh-client-ui-chat"] {
            assert!(shell_rows.iter().any(|row| row.as_str() == name), "{name} is a shell-served row of the profile");
        }
        for name in shell_rows {
            assert!(
                report
                    .unsupported
                    .iter()
                    .any(|row| row.contains(&format!("package {name} is served by the desktop shell"))),
                "{name} must not start in the root: {:?}",
                report.unsupported
            );
        }
        let ctx = root.context();
        for service in ["agents", "llm", "tools", "commands", "systemPrompt", "profileContext", "liveLoader", "profileRecomposer"] {
            assert!(ctx.has(service), "{service} is provided; diagnostics: {:?}", ctx.root().diagnostics());
        }
        let persistence = ctx.get::<SessionPersistence>("sessionPersistence").unwrap();
        assert!(Arc::ptr_eq(&persistence, &fixture.persistence), "the Host's Session store is shared");
        let profile = ctx.bridge("profileContext").and_then(|bridge| bridge.project()).unwrap();
        assert_eq!(profile["name"], "desktop");
        assert_eq!(profile["startedBundles"], json!(["@deepseek-ai/dsh-base", "@deepseek-ai/dsh-web-app"]));
        assert_eq!(ctx.facts().cwd, profile["dir"].as_str().unwrap());
        assert!(ctx.get::<crate::launch_environment::Snapshot>(crate::launch_environment::CONTEXT_KEY).is_some());
        if std::env::var_os("DSH_DESKTOP_ROOT_REPORT").is_some() {
            for row in &report.unsupported {
                eprintln!("not started: {row}");
            }
            for diagnostic in ctx.root().diagnostics() {
                eprintln!("diagnostic: {diagnostic}");
            }
        }
        root.dispose().await;
    });
}

fn row_names(row: &Value) -> Vec<String> {
    let mut names: Vec<String> = row["name"].as_str().map(str::to_owned).into_iter().collect();
    for child in row["children"].as_array().into_iter().flatten() {
        names.extend(row_names(child));
    }
    names
}

/// A desktop Session's turn runs through the spine's agent loop on the
/// root, writes the Host's store, and reaches the attached Session host;
/// unloading the root closes and releases its writer.
#[test]
fn a_desktop_turn_runs_through_the_agent_loop() {
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let root = DesktopRoot::mount(parts(&fixture, mailbox)).unwrap();
        root.ready();
        let ctx = root.context().clone();
        let mut host = SessionHost::new(fixture.persistence.store.clone());
        let signals = Arc::new(SessionSignals::default());
        host.signals = Some(signals.clone());
        root.attach_session_host(&mut host).unwrap();
        assert!(Arc::ptr_eq(host.live.as_ref().unwrap(), &fixture.persistence.live));
        let events = signals.subscribe();
        let llm = ctx.get::<Llm>("llm").unwrap();
        let chunks = vec![
            json!({"type": "block-start", "index": 0, "blockType": "text"}),
            json!({"type": "text-delta", "index": 0, "text": "hi"}),
            json!({"type": "block-end", "index": 0, "block": {"type": "text", "text": "hi"}}),
            json!({"type": "finish", "reason": {"kind": "stop"}}),
        ];
        let _adapter = llm.register_adapter(&ctx, vec!["scripted".into()], Arc::new(Scripted(chunks))).unwrap();
        let agents = ctx.get::<Agents>("agents").unwrap();
        let cwd = fixture.home.to_string_lossy().into_owned();
        let agent = agents.create("s1", &cwd, "scripted", "m").await.unwrap();
        let message = json!({"role": "user", "id": "m1", "source": {"kind": "user"}, "content": [{"type": "text", "text": "hello"}]});
        agent.followup(message).unwrap();
        tokio::time::timeout(Duration::from_secs(30), agent.when_idle()).await.expect("the turn settles");
        let id = WireText::from("s1");
        let writer = fixture.persistence.live.bound(&id).expect("the Session is bound in the Host's store");
        let log: Vec<Value> = fixture
            .persistence
            .live
            .observe_bound(&writer, |snapshot| {
                snapshot.event_wires().map(|event| serde_json::from_str(event.get()).unwrap()).collect()
            })
            .unwrap();
        let kinds: Vec<&str> = log.iter().filter_map(|event| event["type"].as_str()).collect();
        assert!(kinds.contains(&"user/message"), "{kinds:?}");
        let reply = log
            .iter()
            .find(|event| event["type"] == "assistant/message")
            .unwrap_or_else(|| panic!("an assistant message is committed: {kinds:?}"));
        assert!(reply.to_string().contains("\"hi\""), "{reply}");
        let seen: Vec<SessionSignal> = std::iter::from_fn(|| events.try_next()).collect();
        assert!(seen.iter().any(|signal| matches!(signal, SessionSignal::AgentCreated { id, .. } if id == &WireText::from("s1"))));
        assert!(seen.iter().any(|signal| matches!(signal, SessionSignal::Published { .. })), "durable events reach the host");
        root.dispose().await;
        assert!(fixture.persistence.live.bound(&id).is_none(), "unload closes and releases the writer");
        // The Session host detaches first (the controller row of dsh-web-app
        // unloads before dsh-base's agent loop); the store still reports the
        // released writer (`session/disposed`).
        let after: Vec<SessionSignal> = std::iter::from_fn(|| events.try_next()).collect();
        assert!(after.iter().any(|signal| matches!(signal, SessionSignal::Disposed { id } if id == &WireText::from("s1"))));
        assert!(!after.iter().any(|signal| matches!(signal, SessionSignal::AgentDisposed { .. })));
    });
}
