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
        // The desktop's home is `DSH_HOME` resolved (main.rs); the Host inherits it.
        env: {
            let mut env = fixture.profile.launch_environment.process_env();
            env.insert("DSH_HOME".into(), fixture.home.to_string_lossy().into_owned());
            env
        },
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
        // plugin-manager's detail-file route reaches the shell's Connection.
        assert_eq!(root.connection().paths(), [crate::plugins::plugin_manager::bundle_detail::DETAIL_FILE_PATH]);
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
        // The base bundle composes `@deepseek-ai/dsh-agent-team`: the plugin
        // gateway's `agentTeams/setEnabled` reaches its service (an unknown
        // agent fails the lookup, not the invocation).
        assert!(ctx.has("agentTeams"), "agent-team is composed");
        let refused = crate::plugin_host::gateway::call(ctx, "agentTeams/setEnabled", &json!({"agentId": "missing", "enabled": true}))
            .await
            .unwrap_err();
        assert_eq!(refused.code, "gateway/lookup-not-found");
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

/// Prerequisite 1: the welcome flow's key is the one the root's
/// `credentials` (dsh-credentials-local) resolves for the
/// `deepseek-official` route: the same `.credentials.yaml` under the
/// desktop home, read relative to the Host's facts, and a later save is
/// picked up by the provider's watcher.
#[test]
fn a_key_the_welcome_flow_saved_reaches_the_root_credentials() {
    use crate::plugins::credentials::Credentials;
    let fixture = fixture();
    let welcome = fixture.profile.mount_welcome(&fixture.home).unwrap();
    assert!(welcome.save("sk-welcome-1"), "the welcome flow stores the key");
    on_host(move |mailbox| async move {
        let root = DesktopRoot::mount(parts(&fixture, mailbox)).unwrap();
        root.ready();
        let credentials = root.context().get::<Credentials>("credentials").expect("credentials-local starts");
        let resolved = credentials.resolve("DEEPSEEK_API_KEY").await.unwrap().expect("the saved key resolves");
        assert_eq!((resolved.value.as_str(), resolved.source.as_str()), ("sk-welcome-1", "file"));
        assert!(welcome.save("sk-welcome-2"));
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            let value = credentials.resolve("DEEPSEEK_API_KEY").await.unwrap().map(|resolved| resolved.value);
            if value.as_deref() == Some("sk-welcome-2") {
                break;
            }
            assert!(std::time::Instant::now() < deadline, "a later save reaches the root: {value:?}");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        root.dispose().await;
    });
}

/// Prerequisite 2 and Q4: the account route's `deepseekAccount` is the
/// desktop adapter, and interim/captured packages (recorded shapes) do not
/// start in the desktop root.
#[test]
fn the_root_provides_the_account_and_hides_recorded_shapes() {
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let root = DesktopRoot::mount(parts(&fixture, mailbox)).unwrap();
        root.ready();
        let ctx = root.context();
        assert!(ctx.has("deepseekAccount"), "{:?}", ctx.root().diagnostics());
        assert!(
            !ctx.root().diagnostics().iter().any(|line| line.contains("deepseekAccount")),
            "the account route's running-task report is active: {:?}",
            ctx.root().diagnostics()
        );
        let names: Vec<String> = fixture.profile.tree().unwrap().rows().iter().flat_map(row_names).collect();
        let recorded: Vec<&String> = names.iter().filter(|name| crate::plugins::recorded_only(name)).collect();
        assert!(!recorded.is_empty(), "the desktop profile names recorded-only packages: {recorded:?}");
        let catalog = DesktopCatalog { persistence: None };
        for name in &recorded {
            let refused = catalog.resolve(ctx, name).err().unwrap_or_else(|| panic!("{name} must not resolve"));
            assert!(refused.contains("has only a recorded shape"), "{refused}");
        }
        // Rows the profile mounts are reported.
        for name in &recorded {
            assert!(
                root.report().unsupported.iter().any(|row| row.contains(&format!("package {name} has only a recorded shape"))),
                "{name} must not start: {:?}",
                root.report().unsupported
            );
        }
        // Interim ports keep serving (the subagent package injects the working directory).
        assert!(ctx.has("workingDirectory"));
        // PTC and workflows are served (a run without Node fails loudly).
        for name in ["@deepseek-ai/dsh-ptc-runtime-node", "@deepseek-ai/dsh-workflow-ptc", "@deepseek-ai/dsh-tool-workflow"] {
            assert!(catalog.resolve(ctx, name).is_ok(), "{name} resolves");
        }
        // A real port wins over a recorded shape of the same package.
        assert!(catalog.resolve(ctx, "@deepseek-ai/dsh-credentials-local").is_ok());
        root.dispose().await;
    });
}

/// Q3: a profile that enables the segmented SQLite Session store is refused.
#[test]
fn a_segmented_session_store_profile_is_refused() {
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let mut parts = parts(&fixture, mailbox);
        parts.profile.segmented_sessions = true;
        let error = DesktopRoot::mount(parts).err().expect("refused");
        assert!(error.contains(SEGMENTED_SESSIONS), "{error}");
    });
}
