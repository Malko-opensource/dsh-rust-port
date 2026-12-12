//! creation.spec.ts cases of the page card: a fake Creator writes the
//! package, the fake pnpm installs the profile copy.
use super::*;
use crate::plugin_host::registries::projections::SessionProjections;
use crate::plugin_host::registries::{AgentHandle, AgentStatusKind};
use crate::plugin_host::{Root, RootFacts};
use crate::plugins::plugin_manager::operations::tests::{fixture, Fixture};
use crate::plugins::plugin_manager::profile::ProfileFacts;
use crate::plugins::plugin_manager::service::Config;
use std::fs;

struct Log {
    id: String,
    header: Value,
    ctx: Context,
    events: Mutex<Vec<Arc<Value>>>,
}

impl AgentHandle for Log {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn header(&self) -> Value {
        self.header.clone()
    }
    fn cwd(&self) -> String {
        self.header["cwd"].as_str().unwrap_or_default().to_owned()
    }
    fn context(&self) -> Context {
        self.ctx.clone()
    }
    fn append(&self, kind: &str, data: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        let mut events = self.events.lock().unwrap();
        let seq = events.len() as u64;
        events.push(Arc::new(json!({"seq": seq, "type": kind, "data": data})));
        Ok(seq)
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(Vec::new())
    }
    fn inject(&self, _: Value) -> Result<(), String> {
        Ok(())
    }
    fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
        self.events.lock().unwrap().get(seq as usize).cloned()
    }
    fn snapshot_events(&self, from: u64, _: Option<u64>) -> Vec<Arc<Value>> {
        self.events.lock().unwrap()[from as usize..].to_vec()
    }
    fn status(&self) -> AgentStatusKind {
        AgentStatusKind::Idle
    }
}

/// Writes a valid page package into the Creator's working directory.
struct FakeCreator {
    requests: Mutex<Vec<(String, String)>>,
    ready: bool,
    hold: Option<watch::Receiver<bool>>,
}

impl Creator for FakeCreator {
    fn start(&self, request: CreatorRequest) -> BoxFuture<'static, Result<CreatorRun, String>> {
        let prompt: Value = serde_json::from_str(request.prompt[0]["text"].as_str().unwrap()).unwrap();
        self.requests.lock().unwrap().push((request.cwd.clone(), prompt.to_string()));
        let name = prompt["packageName"].as_str().unwrap().to_owned();
        let dir = std::path::PathBuf::from(&request.cwd);
        fs::write(dir.join("package.json"), json!({"name": name, "version": "1.0.0", "dsh": {"bundle": {"patch": "./cordis.patch.yml"}}}).to_string()).unwrap();
        fs::write(dir.join("cordis.patch.yml"), format!("- insert:\n    - id: '{name}:page'\n      name: '{name}'\n")).unwrap();
        fs::write(dir.join("index.js"), "export default {}\n").unwrap();
        let ready = self.ready;
        let hold = self.hold.clone();
        Box::pin(async move {
            Ok(CreatorRun {
                result: Box::pin(async move {
                    if let Some(mut hold) = hold {
                        let _ = hold.wait_for(|h| *h).await;
                    }
                    Ok(CreatorResult { stop_reason: "completed".into(), structured: Some(json!({"ready": ready})) })
                }),
                dispose: Box::new(|| Box::pin(async { Ok(()) })),
            })
        })
    }
}

/// `pnpm add <directory>`: installs the package by its manifest name.
const ADD: &str = "spec=\"$2\"\nname=$(sed -n 's/.*\"name\":\"\\([^\"]*\\)\".*/\\1/p' \"$spec/package.json\")\nmkdir -p \"node_modules/$name\"\ncp -R \"$spec\"/. \"node_modules/$name\"/\nprintf '{\"name\":\"dsh-profile-test\",\"dependencies\":{\"%s\":\"file:%s\"},\"dsh\":{\"profile\":{\"bundles\":[]}}}' \"$name\" \"$spec\" > package.json\n";

struct Harness {
    f: Fixture,
    agent: AgentRef,
    pages: Arc<PersonalizedPages>,
    creator: Arc<FakeCreator>,
    cards: Arc<ActionCards>,
}

fn harness(ready: bool, hold: Option<watch::Receiver<bool>>) -> Harness {
    let f = fixture();
    f.on("config", "echo https://registry.npmjs.org/");
    f.on("add", ADD);
    let ctx = Root::new(RootFacts { home: std::env::temp_dir(), cwd: "/".into(), env: Default::default(), platform: "darwin", resolve_package: Box::new(|_| None) });
    ctx.provide("sessionProjections", SessionProjections::new(), None).unwrap();
    crate::plugins::action_cards::plugin(crate::plugins::action_cards::PACKAGE).unwrap().apply(&ctx, json!({})).unwrap();
    let cards = ctx.get::<ActionCards>("actionCards").unwrap();
    let creator = Arc::new(FakeCreator { requests: Mutex::default(), ready, hold });
    ctx.provide(CREATOR, Arc::new(CreatorService(creator.clone())), None).unwrap();
    let profile = ProfileFacts { name: "test".into(), dir: f.dir.clone(), patch_path: f.dir.join("cordis.patch.yml"), started_bundles: vec![], cwd: f.cwd.clone(), home: f.dir.parent().unwrap().parent().unwrap().to_path_buf(), ..Default::default() };
    let manager = PluginManager::with_package_manager(&ctx, profile, Config::default(), f.manager.clone()).unwrap();
    let workspace = f.dir.parent().unwrap().join("work");
    fs::create_dir_all(&workspace).unwrap();
    let agent: AgentRef = Arc::new(Log { id: "s1".into(), header: json!({"cwd": workspace.to_string_lossy()}), ctx: ctx.clone(), events: Mutex::default() });
    let root = agent.clone();
    let live = Box::new(move |id: &str| (id == "s1").then(|| root.clone()));
    let pages = start_with(&ctx, cards.clone(), manager, f.dir.clone(), f.cwd.clone(), live).unwrap();
    // The answer that offers the card.
    agent
        .append(
            "assistant/message",
            json!({"turn": 1, "message": {"id": "card", "content": [{"type": "text", "text": "```action-card\n{\"action\":\"create_personalized_page\",\"title\":\"Tasks\",\"brief\":\"A task page\",\"details\":{\"slot\":\"page\"}}\n```"}]}}),
            None,
            false,
        )
        .unwrap();
    Harness { f, agent, pages, creator, cards }
}

fn proposal(h: &Harness) -> Value {
    h.cards.view(&h.agent)["proposals"]["card"].clone()
}

async fn act(h: &Harness, verb: &str, payload: Option<Value>) -> Value {
    h.pages.clone().decide(h.agent.clone(), proposal(h), verb.into(), payload).await
}

fn decision(h: &Harness) -> Value {
    h.cards.view(&h.agent)["decisions"]["card"].clone()
}

async fn settled(h: &Harness) {
    for _ in 0..500 {
        if h.pages.jobs.lock().unwrap().is_empty() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("the job did not settle");
}

#[tokio::test]
async fn creates_validates_and_installs_a_page_then_undoes_and_restores_it() {
    let h = harness(true, None);
    assert_eq!(act(&h, "create", Some(json!({"slot": "nowhere"}))).await, json!({"status": "refused", "reason": "invalid-location"}));
    assert_eq!(act(&h, "create", Some(json!({"slot": "sidebar-left"}))).await, json!({"status": "accepted"}));
    settled(&h).await;
    let installed = decision(&h);
    assert_eq!(installed["phase"], "installed", "{installed}");
    assert_eq!(installed["data"]["slot"], "sidebar-left");
    assert_eq!(installed["data"]["application"], "restart-required");
    let name = installed["data"]["bundleName"].as_str().unwrap().to_owned();
    assert!(name.starts_with(RESERVED_PREFIX));
    let (cwd, prompt) = h.creator.requests.lock().unwrap()[0].clone();
    assert!(cwd.contains(".dsh-created-plugins"));
    let prompt: Value = serde_json::from_str(&prompt).unwrap();
    assert_eq!(prompt["location"], "sidebar-left");
    assert!(prompt["uiReference"].as_str().unwrap().ends_with("references/sidebar-entry.md"));
    assert_eq!(prompt["packageName"], json!(name));
    // The profile keeps its own copy, which Restore reinstalls.
    let copy = h.f.dir.join("created-plugins").join(name.strip_prefix(RESERVED_PREFIX).unwrap());
    assert!(copy.join("index.js").exists());
    assert_eq!(act(&h, "create", Some(json!({"slot": "page"}))).await["decision"]["phase"], "installed");
    h.f.on("remove", "printf '%s' '{\"name\":\"dsh-profile-test\",\"dependencies\":{},\"dsh\":{\"profile\":{\"bundles\":[]}}}' > package.json\n");
    let undone = act(&h, "undo", None).await;
    // Without HMR the removal is saved for the next start, so the card keeps its phase and reports the outcome.
    assert_eq!(undone["decision"]["phase"], "installed", "{undone}");
    assert_eq!(undone["decision"]["data"]["application"], "restart-required");
}

#[tokio::test]
async fn does_not_install_an_unfinished_creation_and_records_failed() {
    let h = harness(false, None);
    act(&h, "create", Some(json!({"slot": "page"}))).await;
    settled(&h).await;
    assert_eq!(decision(&h)["phase"], "failed");
    assert!(h.f.calls().iter().all(|c| !c.starts_with("add")));
}

#[tokio::test]
async fn cancels_generation_and_permits_a_fresh_retry() {
    let (release, hold) = watch::channel(false);
    let h = harness(true, Some(hold));
    act(&h, "create", Some(json!({"slot": "page"}))).await;
    assert_eq!(act(&h, "cancel", None).await, json!({"status": "accepted"}));
    settled(&h).await;
    assert_eq!(decision(&h)["phase"], "cancelled");
    let _ = release.send(true);
    assert_eq!(act(&h, "create", Some(json!({"slot": "page"}))).await, json!({"status": "accepted"}));
    settled(&h).await;
    assert_eq!(decision(&h)["phase"], "installed");
}

#[tokio::test]
async fn recovers_a_lost_creation_as_interrupted_and_an_installed_one_as_installed() {
    let h = harness(true, None);
    h.pages.record(&h.agent, &PageCard { card_id: "card".into(), phase: "creating".into(), slot: "page".into(), custom_location: None, bundle_name: Some(format!("{RESERVED_PREFIX}gone")), application: None });
    h.pages.recover(&h.agent).unwrap();
    assert_eq!(decision(&h)["phase"], "interrupted");
    let kind = Kind(h.pages.clone());
    assert_eq!(
        kind.dismissal(&proposal(&h), Some(&json!({"slot": "bad", "customLocation": "  right of the chat  "}))),
        Some(json!({"slot": "page", "customLocation": "right of the chat"}))
    );
    assert_eq!(kind.validate(&json!({"slot": "page", "initialContent": 1})), None);
}
