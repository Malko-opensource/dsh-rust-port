//! Owner Session commands over the desktop root's spine Agents: create,
//! prompt (receipts, continuation), cancel, model selection, the Session
//! host roster/resume and the quit roster.
use super::*;
use crate::desktop_profile::DesktopProfile;
use crate::desktop_root::{compose_rows, DesktopRoot, DesktopRootParts, RootProfile};
use crate::desktop_tasks::AgentRoster;
use crate::live_agents::OwnerPromptPart;
use crate::mailbox::Mailbox;
use crate::plugin_host::registries::llm::{Adapter, BoxStream, ChunkStream, Chunks, GenerateOptions, Llm, ModelInfo};
use crate::plugins::session_host::SessionAgents;
use crate::plugins::session_persistence_jsonl::SessionPersistence;
use crate::sqlite_sessions::LiveSqliteSessions;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The loopback model: a scripted reply per request; `hold` keeps the
/// stream open until the test releases it (a running turn to cancel).
struct Scripted {
    requests: Arc<Mutex<Vec<GenerateOptions>>>,
    hold: Option<tokio::sync::watch::Receiver<bool>>,
}

fn reply() -> std::collections::VecDeque<Value> {
    vec![
        json!({"type": "block-start", "index": 0, "blockType": "text"}),
        json!({"type": "text-delta", "index": 0, "text": "hi"}),
        json!({"type": "block-end", "index": 0, "block": {"type": "text", "text": "hi"}}),
        json!({"type": "finish", "reason": {"kind": "stop"}}),
    ]
    .into()
}

impl Adapter for Scripted {
    fn model_info(&self, _: &str, _: &str) -> Result<ModelInfo, String> {
        Ok(ModelInfo::default())
    }
    fn list_models(&self, provider: &str) -> BoxFuture<'static, Result<Vec<Value>, String>> {
        let listed = json!({"id": "listed", "name": "Listed", "provider": provider});
        Box::pin(async move { Ok(vec![listed]) })
    }
    fn stream(&self, options: GenerateOptions) -> BoxStream {
        self.requests.lock().unwrap().push(options.clone());
        match &self.hold {
            None => Box::new(Chunks(reply())),
            Some(hold) => Box::new(Held { hold: hold.clone(), signal: options.signal, rest: reply() }),
        }
    }
}

/// A stream that answers only after `hold` turns true; the request's abort
/// ends it.
struct Held {
    hold: tokio::sync::watch::Receiver<bool>,
    signal: crate::plugin_host::registries::Signal,
    rest: std::collections::VecDeque<Value>,
}

impl ChunkStream for Held {
    fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
        Box::pin(async move {
            tokio::select! {
                _ = self.hold.wait_for(|released| *released) => self.rest.pop_front(),
                _ = crate::plugin_host::registries::aborted(&mut self.signal) => None,
            }
        })
    }
}

struct Fixture {
    _dir: tempfile::TempDir,
    home: PathBuf,
    profile: DesktopProfile,
    persistence: Arc<SessionPersistence>,
    workspace: WorkspaceFile,
}

impl Fixture {
    /// The desktop's API-key route (mounted inside the runtime).
    fn provider(&self) -> Arc<DeepSeekApiKeyProvider> {
        Arc::new(self.profile.deepseek_api_key_provider(&self.home, &self.home, None).unwrap().expect("the desktop route"))
    }
}

fn fixture() -> Fixture {
    let work = Path::new(env!("CARGO_MANIFEST_DIR")).join("../work");
    std::fs::create_dir_all(&work).unwrap();
    let dir = tempfile::Builder::new().prefix("desktop-sessions-").tempdir_in(&work).unwrap();
    let home = dunce::canonicalize(dir.path()).unwrap();
    let profile = DesktopProfile::open(&home).unwrap();
    let store = profile.jsonl_session_store(&home).unwrap().unwrap();
    let live = Arc::new(LiveSqliteSessions::new(store.clone()));
    let persistence = Arc::new(SessionPersistence::new(store, live));
    let workspace = profile.workspace_file(&home).unwrap();
    Fixture { _dir: dir, home, profile, persistence, workspace }
}

fn on_host<F, Fut>(body: F)
where
    F: FnOnce(Mailbox) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = ()> + 'static,
{
    std::thread::Builder::new()
        .name("desktop-sessions-test".into())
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

fn mount(fixture: &Fixture, mailbox: Mailbox) -> DesktopRoot {
    let mut env = fixture.profile.launch_environment.process_env();
    env.insert("DSH_HOME".into(), fixture.home.to_string_lossy().into_owned());
    let root = DesktopRoot::mount(DesktopRootParts {
        home: fixture.home.clone(),
        profile: RootProfile::of(&fixture.profile, &fixture.home).unwrap(),
        env,
        launch_environment: fixture.profile.launch_environment.snapshot.clone(),
        telemetry_disabled_env: None,
        mailbox,
        persistence: Some(fixture.persistence.clone()),
        compose: Some(compose_rows()),
    })
    .unwrap();
    root.ready();
    root
}

/// The scripted model under the desktop route's id (`deepseek-official`):
/// it shadows the real route, so no request leaves the process.
fn loopback(root: &DesktopRoot, hold: Option<tokio::sync::watch::Receiver<bool>>) -> (Arc<Mutex<Vec<GenerateOptions>>>, crate::plugin_host::Effect) {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let llm = root.context().get::<Llm>("llm").unwrap();
    let adapter = llm
        .register_adapter(root.context(), vec!["deepseek-official".into()], Arc::new(Scripted { requests: requests.clone(), hold }))
        .unwrap();
    (requests, adapter)
}

/// Wire records read UTF-16 text through their own deserializers: parse from text.
fn wire<T: serde::de::DeserializeOwned>(value: Value) -> T {
    serde_json::from_str(&value.to_string()).unwrap()
}

fn create_request(value: Value) -> T_SessionCreateRequest {
    wire(value)
}

fn text(content: &str) -> Vec<OwnerPromptPart> {
    wire(json!([{"type": "text", "text": content}]))
}

fn header(fixture: &Fixture, id: &WireText) -> Header {
    fixture.persistence.store.workspace_file_session(id, false).unwrap().expect("stored").0
}

fn events(fixture: &Fixture, id: &WireText) -> Vec<Value> {
    let writer = fixture.persistence.live.bound(id).expect("bound");
    fixture
        .persistence
        .live
        .observe_bound(&writer, |snapshot| snapshot.event_wires().map(|event| serde_json::from_str(event.get()).unwrap()).collect())
        .unwrap()
}

fn default(provider: &DeepSeekApiKeyProvider) -> Option<ModelSelection> {
    default_selection(provider)
}

fn failed(error: PromptFailure) -> String {
    format!("{}: {} ({:?})", error.code, error.message, error.reason)
}

/// A desktop owner turn on the root: create, prompt, the loopback model's
/// reply committed in the Host's store, a retried request id accepted once.
#[test]
fn an_owner_prompt_runs_a_turn_through_the_agent_loop() {
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let root = mount(&fixture, mailbox);
        let provider = fixture.provider();
        let (requests, _model) = loopback(&root, None);
        let sessions = DesktopSessions::new(root.context()).unwrap();
        let cwd = fixture.home.join("project");
        let created = sessions
            .create(Some(&fixture.workspace), create_request(json!({"cwd": cwd})), default(&provider))
            .await
            .unwrap_or_else(|error| panic!("{}", failed(error)));
        let id = created.f_sessionId.value().clone();
        let stored = header(&fixture, &id);
        assert_eq!(
            stored.cwd.as_ref().map(|cwd| PathBuf::from(String::from_utf16_lossy(&cwd.0))),
            Some(dunce::canonicalize(&cwd).unwrap())
        );
        let agent = sessions.resolve(&stored, default(&provider)).await.unwrap();
        assert!(Arc::ptr_eq(&agent, &sessions.get(&id).unwrap()), "the created Agent is live");
        let request_id = WireText::from("request-1");
        let prompt = |content| OwnerPrompt { request_id: &request_id, target: InboxTarget::NextTurn, content, client_time_zone: None };
        sessions
            .prompt(&agent, Some(&provider), &fixture.workspace, None, prompt(text("hello")))
            .await
            .unwrap_or_else(|error| panic!("{}", failed(error)));
        tokio::time::timeout(Duration::from_secs(30), agent.when_idle()).await.expect("the turn settles");
        // The same request again is acknowledged without a second message.
        sessions
            .prompt(&agent, Some(&provider), &fixture.workspace, None, prompt(text("hello")))
            .await
            .unwrap_or_else(|error| panic!("{}", failed(error)));
        tokio::time::timeout(Duration::from_secs(30), agent.when_idle()).await.unwrap();
        agent.session().flush(None).await.unwrap();
        let log = events(&fixture, &id);
        let kinds: Vec<&str> = log.iter().filter_map(|event| event["type"].as_str()).collect();
        let owners: Vec<&Value> = log
            .iter()
            .filter(|event| event["type"] == "user/message" && event["data"]["source"]["rpcId"] == "request-1")
            .collect();
        assert_eq!(owners.len(), 1, "{kinds:?}");
        assert_eq!(owners[0]["data"]["source"], json!({"kind": "user", "rpcId": "request-1"}));
        assert_eq!(owners[0]["data"]["content"], json!([{"type": "text", "text": "hello"}]));
        assert!(
            log.iter().any(|event| event["type"] == "assistant/message" && event.to_string().contains("\"hi\"")),
            "{kinds:?}"
        );
        assert_eq!(requests.lock().unwrap().len(), 1, "one model request");
        let selected = default(&provider).expect("the desktop profile has a default model");
        {
            let requests = requests.lock().unwrap();
            assert_eq!((requests[0].provider.as_str(), requests[0].model.as_str()), ("deepseek-official", selected.model.as_str()));
        }
        // A steered prompt goes to the next step's queue.
        let steered = WireText::from("request-2");
        sessions
            .prompt(&agent, Some(&provider), &fixture.workspace, None, OwnerPrompt {
                request_id: &steered,
                target: InboxTarget::NextStep,
                content: text("also"),
                client_time_zone: None,
            })
            .await
            .unwrap_or_else(|error| panic!("{}", failed(error)));
        tokio::time::timeout(Duration::from_secs(30), agent.when_idle()).await.unwrap();
        agent.session().flush(None).await.unwrap();
        let log = events(&fixture, &id);
        assert!(
            log.iter().any(|event| event["type"] == "agent/inbox/spliced"
                && event["data"]["target"] == "next-step"
                && event["data"]["inserted"][0]["source"]["rpcId"] == "request-2"),
            "{log:?}"
        );
        // An uploaded file is staged for the Session and consumed by the
        // prompt naming its receipt; a retry of that request is acknowledged
        // (not "not staged"), a new request cannot reuse the receipt.
        let attachments = fixture.profile.attachment_store(&fixture.home, &fixture.home).unwrap();
        let upload: crate::live_agents::EncodedUpload = wire(json!({"data": "aGVsbG8=", "name": "notes.txt"}));
        let staged = DesktopSessions::admit_file(&attachments, upload).await.unwrap_or_else(|e| panic!("{}", failed(e)));
        let value = sessions.stage_upload(&agent, staged).await.unwrap_or_else(|e| panic!("{}", failed(e)));
        let receipt = serde_json::to_value(&value).unwrap()["receiptId"].as_str().unwrap().to_owned();
        let file = || -> Vec<OwnerPromptPart> { wire(json!([{"type": "file", "receiptId": receipt}])) };
        let with_file = WireText::from("request-3");
        let file_prompt = |request_id, content| OwnerPrompt { request_id, target: InboxTarget::NextTurn, content, client_time_zone: None };
        sessions
            .prompt(&agent, Some(&provider), &fixture.workspace, Some(&attachments), file_prompt(&with_file, file()))
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        tokio::time::timeout(Duration::from_secs(30), agent.when_idle()).await.unwrap();
        sessions
            .prompt(&agent, Some(&provider), &fixture.workspace, Some(&attachments), file_prompt(&with_file, file()))
            .await
            .unwrap_or_else(|e| panic!("retry: {}", failed(e)));
        let reused = WireText::from("request-4");
        let refused = sessions
            .prompt(&agent, Some(&provider), &fixture.workspace, Some(&attachments), file_prompt(&reused, file()))
            .await
            .err()
            .expect("a consumed receipt");
        assert_eq!((refused.code, refused.reason.as_deref()), ("session/attachment-invalid", Some("FILE_NOT_STAGED")));
        agent.session().flush(None).await.unwrap();
        let log = events(&fixture, &id);
        assert!(
            log.iter().any(|event| event["type"] == "user/message"
                && event["data"]["source"]["rpcId"] == "request-3"
                && event["data"]["content"][0]["type"] == "file"),
            "{log:?}"
        );
        // A create naming the started Session makes a new one.
        let again = sessions
            .create(Some(&fixture.workspace), create_request(json!({"cwd": cwd, "sessionId": id})), default(&provider))
            .await
            .unwrap_or_else(|error| panic!("{}", failed(error)));
        assert_ne!(again.f_sessionId.value(), &id);
        root.dispose().await;
    });
}

/// `create` reuses a blank named Session and refuses another directory.
#[test]
fn create_reuses_a_blank_session_and_guards_its_directory() {
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let root = mount(&fixture, mailbox);
        let provider = fixture.provider();
        let sessions = DesktopSessions::new(root.context()).unwrap();
        let cwd = fixture.home.join("a");
        let request = |cwd: &Path| create_request(json!({"cwd": cwd, "sessionId": "blank-1"}));
        let first = sessions.create(Some(&fixture.workspace), request(&cwd), default(&provider)).await.unwrap_or_else(|e| panic!("{}", failed(e)));
        assert_eq!(first.f_sessionId.value(), &WireText::from("blank-1"));
        let reused = sessions.create(Some(&fixture.workspace), request(&cwd), default(&provider)).await.unwrap_or_else(|e| panic!("{}", failed(e)));
        assert_eq!(reused.f_sessionId.value(), &WireText::from("blank-1"));
        let conflict = sessions.create(Some(&fixture.workspace), request(&fixture.home.join("b")), default(&provider)).await.err().unwrap();
        assert_eq!(conflict.code, "session/conflict");
        let both = sessions
            .create(Some(&fixture.workspace), create_request(json!({"cwd": cwd, "workspaceId": "w"})), default(&provider))
            .await
            .err()
            .unwrap();
        assert_eq!(both.code, "gateway/bad-request");
        root.dispose().await;
    });
}

/// Cancel stops the running turn; an unknown Session is not found. An
/// empty prompt is refused while nothing failed. The rosters see the turn.
#[test]
fn cancel_stops_the_running_turn_and_empty_prompts_need_a_failure() {
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let root = mount(&fixture, mailbox);
        let provider = fixture.provider();
        let (release, hold) = tokio::sync::watch::channel(false);
        let (requests, _model) = loopback(&root, Some(hold));
        let sessions = DesktopSessions::new(root.context()).unwrap();
        let created = sessions
            .create(Some(&fixture.workspace), create_request(json!({"cwd": fixture.home.join("c")})), default(&provider))
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        let id = created.f_sessionId.value().clone();
        let agent = sessions.get(&id).unwrap();
        let prompt = |request: &'static str, content| OwnerPrompt {
            request_id: Box::leak(Box::new(WireText::from(request))),
            target: InboxTarget::NextTurn,
            content,
            client_time_zone: None,
        };
        let empty = sessions.prompt(&agent, Some(&provider), &fixture.workspace, None, prompt("retry-0", Vec::new())).await.err().unwrap();
        assert_eq!((empty.code, empty.reason.as_deref()), ("session/agent-busy", Some("NO_CONTINUABLE_FAILURE_OR_PENDING_INPUT")));
        sessions
            .prompt(&agent, Some(&provider), &fixture.workspace, None, prompt("request-1", text("wait")))
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        // The model request is out: the turn runs.
        while requests.lock().unwrap().is_empty() {
            assert!(std::time::Instant::now() < deadline, "the turn starts");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let facts = SpineSessionAgents { sessions: sessions.clone(), default: Arc::new(|| None) }.facts();
        assert!(facts.contains(&(id.clone(), true)), "{facts:?}");
        let roster: Vec<(WireText, String)> = sessions.list().unwrap().into_iter().map(|view| (view.id, view.status)).collect();
        assert_eq!(roster, [(id.clone(), "running".to_owned())]);
        assert!(sessions.cancel(&id).unwrap());
        tokio::time::timeout(Duration::from_secs(30), agent.when_idle()).await.expect("cancel ends the turn");
        drop(release);
        assert!(!sessions.cancel(&WireText::from("missing")).unwrap());
        agent.session().flush(None).await.unwrap();
        let log = events(&fixture, &id);
        assert!(log.iter().any(|event| event["type"] == "turn/end"), "{log:?}");
        assert!(!log.iter().any(|event| event["type"] == "assistant/message"), "the held reply never arrived");
        root.dispose().await;
    });
}

/// `selectModel` validates against the route's catalog and records the
/// selection on the Agent's log; a stored Session no Agent holds resumes
/// through the Session host's `SessionAgents` with that selection.
#[test]
fn model_selection_is_recorded_and_cold_sessions_resume() {
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let root = mount(&fixture, mailbox);
        let provider = fixture.provider();
        let sessions = DesktopSessions::new(root.context()).unwrap();
        let created = sessions
            .create(Some(&fixture.workspace), create_request(json!({"cwd": fixture.home.join("d")})), default(&provider))
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        let id = created.f_sessionId.value().clone();
        let agent = sessions.get(&id).unwrap();
        let unknown: T_ModelSelection = wire(json!({"provider": "deepseek-official", "model": "no-such-model"}));
        let refused = sessions.select_model(&agent, Some(&provider), &unknown).await.err().unwrap();
        assert_eq!(refused.code, "session/model-unavailable");
        let current = default(&provider).unwrap();
        let choice: T_ModelSelection = wire(json!({"provider": current.provider, "model": current.model, "reasoningEffort": "high"}));
        sessions.select_model(&agent, Some(&provider), &choice).await.unwrap_or_else(|e| panic!("{}", failed(e)));
        assert_eq!(agent.current_selection().unwrap().reasoning_effort.as_deref(), Some("high"));
        let log = events(&fixture, &id);
        assert!(
            log.iter().any(|event| event["type"] == "model/selection" && event["data"]["reasoningEffort"] == "high"),
            "{log:?}"
        );
        // Unload the Agent; the Session host's resume brings it back.
        let agents = root.context().get::<crate::plugins::agent_loop::Agents>("agents").unwrap();
        agents.dispose(&String::from_utf16_lossy(&id.0)).await.unwrap();
        assert!(sessions.get(&id).is_none());
        let resume = SpineSessionAgents { sessions: sessions.clone(), default: Arc::new(|| None) };
        resume.resume(&header(&fixture, &id)).await.unwrap();
        let resumed = sessions.get(&id).expect("resumed");
        assert_eq!(resumed.current_selection().unwrap().reasoning_effort.as_deref(), Some("high"), "the log's selection wins");
        root.dispose().await;
    });
}

/// The desktop's prompt and queue records parse from their wire JSON (an
/// internally tagged serde enum cannot hold `WireText`/`RawValue` fields).
#[test]
fn owner_prompt_parts_and_queue_actions_parse() {
    let parts: Vec<OwnerPromptPart> = wire(json!([
        {"type": "text", "text": "hello"},
        {"type": "image", "mediaType": "image/png", "data": "AAAA", "name": "a.png"},
        {"type": "file", "receiptId": "r-1"},
    ]));
    assert!(matches!(&parts[0], OwnerPromptPart::Text { text } if text == &WireText::from("hello")));
    assert!(matches!(&parts[1], OwnerPromptPart::Image { name: MaybeMissing::Present(name), .. } if name == &WireText::from("a.png")));
    assert!(matches!(&parts[2], OwnerPromptPart::File { receipt_id } if receipt_id == &WireText::from("r-1")));
    assert!(serde_json::from_str::<Vec<OwnerPromptPart>>(r#"[{"type":"audio"}]"#).is_err());
    assert!(serde_json::from_str::<Vec<OwnerPromptPart>>(r#"[{"type":"text"}]"#).is_err());
    let edit: crate::live_agents::QueueAction = wire(json!({"kind": "edit", "content": [{"type": "text", "text": "x"}]}));
    assert!(matches!(edit, crate::live_agents::QueueAction::Edit { content } if content.len() == 1));
    let remove: crate::live_agents::QueueAction = wire(json!({"kind": "remove"}));
    assert!(matches!(remove, crate::live_agents::QueueAction::Remove));
}

/// A schedule reminder written to a spine Session through its writer (the
/// schedule's `Binding` sink) runs once the Agent is woken
/// (`ScheduleTargets::with_wake`).
#[test]
fn a_reminder_written_through_the_writer_runs_once_woken() {
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let root = mount(&fixture, mailbox);
        let provider = fixture.provider();
        let (requests, _model) = loopback(&root, None);
        let sessions = DesktopSessions::new(root.context()).unwrap();
        let created = sessions
            .create(Some(&fixture.workspace), create_request(json!({"cwd": fixture.home.join("r")})), default(&provider))
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        let id = created.f_sessionId.value().clone();
        let agent = sessions.get(&id).unwrap();
        let writer = fixture.persistence.live.bound(&id).expect("bound");
        let queued = crate::live_agents::QueuedReminder::enqueue(writer, &WireText::from("check the build")).unwrap();
        queued.flush().await.unwrap();
        assert!(requests.lock().unwrap().is_empty(), "nothing runs before the wake");
        assert!(sessions.wake(&id));
        tokio::time::timeout(Duration::from_secs(30), agent.when_idle()).await.unwrap();
        assert_eq!(requests.lock().unwrap().len(), 1, "the reminder's turn ran");
        assert!(!sessions.wake(&WireText::from("missing")));
        // A stored Session no Agent holds is resumed by the wake.
        root.context().get::<crate::plugins::agent_loop::Agents>("agents").unwrap().dispose(&String::from_utf16_lossy(&id.0)).await.unwrap();
        assert!(sessions.get(&id).is_none());
        assert!(sessions.wake(&id));
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while sessions.get(&id).is_none() {
            assert!(std::time::Instant::now() < deadline, "the wake resumes the Session");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        root.dispose().await;
    });
}

/// A route of the root other than the desktop's API-key route (the account
/// route): selection is checked against `llm`'s catalog, and a prompt runs
/// without the API-key provider.
#[test]
fn another_route_of_the_root_selects_and_prompts_without_the_api_key_provider() {
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let root = mount(&fixture, mailbox);
        let requests = Arc::new(Mutex::new(Vec::new()));
        let llm = root.context().get::<Llm>("llm").unwrap();
        let _route = llm
            .register_adapter(root.context(), vec!["loopback-account".into()], Arc::new(Scripted { requests: requests.clone(), hold: None }))
            .unwrap();
        let sessions = DesktopSessions::new(root.context()).unwrap();
        // The desktop's API-key route is mounted too: it must not judge another route.
        let provider = fixture.provider();
        let created = sessions
            .create(Some(&fixture.workspace), create_request(json!({"cwd": fixture.home.join("acct")})), None)
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        let id = created.f_sessionId.value().clone();
        let agent = sessions.get(&id).unwrap();
        let unlisted: T_ModelSelection = wire(json!({"provider": "loopback-account", "model": "other"}));
        let refused = sessions.select_model(&agent, Some(&provider), &unlisted).await.err().unwrap();
        assert_eq!((refused.code, refused.message.as_str()), ("session/model-unavailable", "Select an available model before sending a message."));
        // A listed model with an effort it does not support (`resolveCallConfig`).
        let effort: T_ModelSelection = wire(json!({"provider": "loopback-account", "model": "listed", "reasoningEffort": "max"}));
        let refused = sessions.select_model(&agent, Some(&provider), &effort).await.err().unwrap();
        assert_eq!(refused.code, "session/model-unavailable");
        assert!(refused.message.contains("does not support reasoning effort"), "{}", refused.message);
        let listed: T_ModelSelection = wire(json!({"provider": "loopback-account", "model": "listed"}));
        sessions.select_model(&agent, Some(&provider), &listed).await.unwrap_or_else(|e| panic!("{}", failed(e)));
        let request_id = WireText::from("request-1");
        sessions
            .prompt(&agent, Some(&provider), &fixture.workspace, None, OwnerPrompt { request_id: &request_id, target: InboxTarget::NextTurn, content: text("hi"), client_time_zone: None })
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        tokio::time::timeout(Duration::from_secs(30), agent.when_idle()).await.unwrap();
        let requests = requests.lock().unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!((requests[0].provider.as_str(), requests[0].model.as_str()), ("loopback-account", "listed"));
        drop(requests);
        root.dispose().await;
    });
}

/// `session/updateQueue` on a spine Agent (commands.ts `updateQueue`): a
/// queued next-turn prompt is edited in place, steered into the running
/// turn, and a removed one is gone; a missing item and an item that cannot
/// be steered are refused with the original codes. `running_view` follows
/// the Agent's status.
#[test]
fn queued_prompts_are_edited_steered_and_removed_on_the_spine() {
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let root = mount(&fixture, mailbox);
        let provider = fixture.provider();
        let (release, hold) = tokio::sync::watch::channel(false);
        let (requests, _model) = loopback(&root, Some(hold));
        let sessions = DesktopSessions::new(root.context()).unwrap();
        let running = sessions.running_view();
        let created = sessions
            .create(Some(&fixture.workspace), create_request(json!({"cwd": fixture.home.join("q")})), default(&provider))
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        let id = created.f_sessionId.value().clone();
        let agent = sessions.get(&id).unwrap();
        let prompt = |request: &'static str, content| OwnerPrompt {
            request_id: Box::leak(Box::new(WireText::from(request))),
            target: InboxTarget::NextTurn,
            content,
            client_time_zone: None,
        };
        sessions
            .prompt(&agent, Some(&provider), &fixture.workspace, None, prompt("request-1", text("wait")))
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while requests.lock().unwrap().is_empty() {
            assert!(std::time::Instant::now() < deadline, "the turn starts");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert!(running(&id));
        let queued = |target| -> Vec<(WireText, String)> {
            let inbox = agent.session().inbox().unwrap();
            inbox.queue(target).iter().map(|message| (message.id().clone(), message.json().get().to_owned())).collect()
        };
        sessions
            .prompt(&agent, Some(&provider), &fixture.workspace, None, prompt("request-2", text("second")))
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        let [(item, _)] = queued(InboxTarget::NextTurn).try_into().unwrap();
        let edit: crate::live_agents::QueueAction = wire(json!({"kind": "edit", "content": [{"type": "text", "text": "edited"}]}));
        sessions.update_queue(&agent, &item, edit).await.unwrap_or_else(|e| panic!("{}", failed(e)));
        let [(edited, json)] = queued(InboxTarget::NextTurn).try_into().unwrap();
        assert_eq!(edited, item);
        assert!(json.contains("edited") && !json.contains("second"), "{json}");
        let steer: crate::live_agents::QueueAction = wire(json!({"kind": "steer"}));
        sessions.update_queue(&agent, &item, steer).await.unwrap_or_else(|e| panic!("{}", failed(e)));
        assert!(queued(InboxTarget::NextTurn).is_empty());
        assert_eq!(queued(InboxTarget::NextStep).len(), 1);
        let again: crate::live_agents::QueueAction = wire(json!({"kind": "steer"}));
        let refused = sessions.update_queue(&agent, &item, again).await.err().unwrap();
        assert_eq!(refused.code, "session/steer-unavailable");
        sessions
            .prompt(&agent, Some(&provider), &fixture.workspace, None, prompt("request-3", text("third")))
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        let [(third, _)] = queued(InboxTarget::NextTurn).try_into().unwrap();
        let remove: crate::live_agents::QueueAction = wire(json!({"kind": "remove"}));
        sessions.update_queue(&agent, &third, remove).await.unwrap_or_else(|e| panic!("{}", failed(e)));
        assert!(queued(InboxTarget::NextTurn).is_empty());
        let remove: crate::live_agents::QueueAction = wire(json!({"kind": "remove"}));
        let missing = sessions.update_queue(&agent, &third, remove).await.err().unwrap();
        assert_eq!(missing.code, "session/queue-item-not-found");
        release.send_replace(true);
        tokio::time::timeout(Duration::from_secs(30), agent.when_idle()).await.unwrap();
        assert!(!running(&id));
        agent.session().flush(None).await.unwrap();
        let log = events(&fixture, &id);
        let turns = log.iter().filter(|event| event["type"] == "turn/start").count();
        let steered = log
            .iter()
            .any(|event| event["type"] == "user/message" && event["data"].to_string().contains("edited"));
        assert_eq!((turns, steered), (1, true), "the steered prompt joined the running turn: {log:?}");
        assert!(
            !log.iter().any(|event| event["type"] == "user/message" && event["data"].to_string().contains("third")),
            "the removed prompt never reached the model"
        );
        root.dispose().await;
    });
}

/// Ask B7: the desktop root's `sessionController` (agent.ts
/// `resolveAgent`): the live Agent; a stored Session no Agent holds resumes
/// once for concurrent callers; an unknown identity is
/// `session/not-found`; a Session subagent routing owns is
/// `session/agent-busy`, live or stored.
#[test]
fn the_session_controller_resolves_live_and_stored_sessions() {
    use crate::plugin_host::registries::agents::{AgentMeta, CreateAgentOptions};
    use crate::plugins::leaves2::tool_session_control::SessionController;
    let fixture = fixture();
    on_host(move |mailbox| async move {
        let root = mount(&fixture, mailbox);
        let provider = fixture.provider();
        let sessions = DesktopSessions::new(root.context()).unwrap();
        let controller = SpineSessionAgents { sessions: sessions.clone(), default: Arc::new(|| None) };
        let created = sessions
            .create(Some(&fixture.workspace), create_request(json!({"cwd": fixture.home.join("c")})), default(&provider))
            .await
            .unwrap_or_else(|e| panic!("{}", failed(e)));
        let id = String::from_utf16_lossy(&created.f_sessionId.value().0);
        let live = controller.resolve_agent(&id).await.unwrap();
        assert_eq!(live.id(), id);
        // Cold: two callers share one resume.
        let agents = root.context().get::<crate::plugins::agent_loop::Agents>("agents").unwrap();
        agents.dispose(&id).await.unwrap();
        let (first, second) = tokio::join!(controller.resolve_agent(&id), controller.resolve_agent(&id));
        let (first, second) = (first.unwrap(), second.unwrap());
        assert_eq!(first.id(), id);
        assert!(std::ptr::addr_eq(Arc::as_ptr(&first), Arc::as_ptr(&second)), "one resume serves both callers");
        // A caller that stops waiting does not cancel the resume.
        agents.dispose(&id).await.unwrap();
        drop(controller.resolve_agent(&id));
        tokio::time::timeout(Duration::from_secs(10), async {
            while agents.get(&id).is_none() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the abandoned resume still restores the Session");
        let missing = controller.resolve_agent("no-such-session").await.err().unwrap();
        assert_eq!(
            (missing.code.as_str(), missing.message.as_str()),
            ("session/not-found", "session \"no-such-session\" not found")
        );
        // A Session subagent routing owns, live and then stored.
        let child = agents
            .create_with(
                root.context(),
                CreateAgentOptions {
                    session_id: "child".into(),
                    meta: AgentMeta {
                        cwd: Some(fixture.home.join("c").to_string_lossy().into_owned()),
                        origin: Some("subagent".into()),
                        delegation_depth: 1,
                        ..AgentMeta::default()
                    },
                    agent_options: crate::plugin_host::registries::agents::AgentOptions {
                        provider: Some("deepseek-official".into()),
                        model: Some("deepseek-chat".into()),
                        ..Default::default()
                    },
                    ..CreateAgentOptions::default()
                },
            )
            .await
            .unwrap();
        child.session().flush(None).await.unwrap();
        let busy = controller.resolve_agent("child").await.err().unwrap();
        assert_eq!(
            (busy.code.as_str(), busy.message.as_str()),
            ("session/agent-busy", "session \"child\" is owned by subagent routing")
        );
        agents.dispose("child").await.unwrap();
        let busy = controller.resolve_agent("child").await.err().unwrap();
        assert_eq!(busy.code, "session/agent-busy");
        assert!(agents.get("child").is_none(), "a subagent Session is not resumed");
        root.dispose().await;
    });
}
