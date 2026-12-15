//! Test doubles shared by the context and skill cases: a host root and an
//! in-memory Session agent whose events carry a controllable time.
use crate::plugin_host::context::Scope;
use crate::plugin_host::registries::agents::{pre_step_chain, AgentPreStep, PreStep, PreStepDecision};
use crate::plugin_host::registries::projections::SessionProjections;
use crate::plugin_host::registries::{never, AgentHandle, AgentRef, AgentStatusKind, Signal};
use crate::plugin_host::{Context, Fiber, Plugin, Root, RootFacts};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Test scratch space under the crate's own target directory (portable, and
/// never the system temp directory), joined natively so a Windows scratch path
/// has no `/`.
pub fn scratch(prefix: &str) -> tempfile::TempDir {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("test-scratch");
    std::fs::create_dir_all(&base).unwrap();
    tempfile::Builder::new().prefix(prefix).tempdir_in(&base).unwrap()
}

/// A directory link at `link`: a symlink on Unix; on Windows a directory
/// symlink, or a junction when the test user may not create symlinks.
/// `true` for a symbolic link; `false` for the junction fallback, which
/// `lstat` (and Node's `isSymbolicLink()`) does not report as a link, so a
/// symlink-specific assertion does not apply to it.
pub fn link_dir(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).unwrap();
        true
    }
    #[cfg(windows)]
    {
        if std::os::windows::fs::symlink_dir(target, link).is_ok() {
            return true;
        }
        junction::create(target, link).unwrap();
        false
    }
}

/// A file symlink at `link`; `false` on Windows when symlinks need a
/// privilege the test user lacks (no junction exists for files).
pub fn link_file(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).unwrap();
        true
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_file(target, link).is_ok()
    }
}

/// A root whose cwd and home are `dir`.
pub fn root_at(dir: &Path, env: HashMap<String, String>) -> Context {
    Root::new(RootFacts {
        home: dir.to_path_buf(),
        cwd: dir.to_string_lossy().into_owned(),
        env,
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    })
}

/// Provide a fresh `sessionProjections` registry on `ctx`.
pub fn provide_projections(ctx: &Context) -> Arc<SessionProjections> {
    let projections = SessionProjections::new();
    ctx.provide("sessionProjections", projections.clone(), None).unwrap();
    projections
}

/// Mount `plugin` with `config`; returns its fiber.
pub fn mount(ctx: &Context, plugin: Arc<dyn Plugin>, config: Value) -> Arc<Fiber> {
    ctx.plugin(plugin, config, Scope::default()).unwrap()
}

/// A controllable clock in epoch milliseconds.
#[derive(Clone)]
pub struct Clock(pub Arc<Mutex<f64>>);

impl Clock {
    pub fn at(ms: f64) -> Self {
        Self(Arc::new(Mutex::new(ms)))
    }
    pub fn set(&self, ms: f64) {
        *self.0.lock().unwrap() = ms;
    }
    pub fn now(&self) -> f64 {
        *self.0.lock().unwrap()
    }
    pub fn source(&self) -> Arc<dyn Fn() -> f64 + Send + Sync> {
        let clock = self.clone();
        Arc::new(move || clock.now())
    }
}

/// An in-memory Session agent.
pub struct TestAgent {
    pub id: String,
    pub cwd: String,
    pub ctx: Option<Context>,
    pub clock: Clock,
    pub events: Mutex<Vec<Arc<Value>>>,
    /// Messages queued with `inject` (the next-step inbox).
    pub injected: Mutex<Vec<Value>>,
}

impl TestAgent {
    pub fn new(id: &str, clock: &Clock) -> Arc<Self> {
        Self::with(id, clock, String::new(), None)
    }

    pub fn with(id: &str, clock: &Clock, cwd: String, ctx: Option<Context>) -> Arc<Self> {
        Arc::new(Self {
            id: id.to_owned(),
            cwd,
            ctx,
            clock: clock.clone(),
            events: Mutex::default(),
            injected: Mutex::default(),
        })
    }

    /// A copy of `events` under another id (a resumed Session).
    pub fn seeded(id: &str, clock: &Clock, events: Vec<Arc<Value>>) -> Arc<Self> {
        let agent = Self::new(id, clock);
        *agent.events.lock().unwrap() = events;
        agent
    }

    pub fn push(&self, kind: &str, data: Value) -> u64 {
        let mut events = self.events.lock().unwrap();
        let seq = events.len() as u64;
        events.push(Arc::new(json!({"type": kind, "seq": seq, "time": self.clock.now(), "data": data})));
        seq
    }

    pub fn user_message(&self, text: &str, source: Value) -> u64 {
        self.push(
            "user/message",
            crate::plugins::agentflow::user_message(vec![json!({"type": "text", "text": text})], source),
        )
    }

    /// `turn/start` and a user message, optionally with a browser zone.
    pub fn open_turn(&self, turn: u64, zone: Option<&str>) {
        self.push("turn/start", json!({"turn": turn}));
        let source = match zone {
            Some(zone) => json!({"kind": "user", "rpcId": format!("turn-{turn}"), "clientTimeZone": zone}),
            None => json!({"kind": "user"}),
        };
        self.user_message(&format!("turn {turn}"), source);
    }

    pub fn snapshot(&self) -> Vec<Arc<Value>> {
        self.events.lock().unwrap().clone()
    }
}

impl AgentHandle for TestAgent {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn header(&self) -> Value {
        json!({"id": self.id})
    }
    fn cwd(&self) -> String {
        self.cwd.clone()
    }
    fn context(&self) -> Context {
        self.ctx.clone().expect("test agent context")
    }
    fn append(&self, kind: &str, data: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        Ok(self.push(kind, data))
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(self
            .events
            .lock()
            .unwrap()
            .iter()
            .filter(|event| matches!(event["type"].as_str(), Some("user/message" | "assistant/message")))
            .map(|event| event["data"].clone())
            .collect())
    }
    fn inject(&self, message: Value) -> Result<(), String> {
        self.injected.lock().unwrap().push(message);
        Ok(())
    }
    fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
        self.events.lock().unwrap().get(seq as usize).cloned()
    }
    fn snapshot_events(&self, from: u64, to: Option<u64>) -> Vec<Arc<Value>> {
        let events = self.events.lock().unwrap();
        let end = to.map_or(events.len(), |to| (to as usize).min(events.len()));
        events.get(from as usize..end).unwrap_or_default().to_vec()
    }
    fn status(&self) -> AgentStatusKind {
        AgentStatusKind::Running
    }
}

/// Run the `agent/pre-step` waterfall around a proposal of one message and
/// append every message a listener added (the agent loop's commit).
pub async fn fire(ctx: &Context, agent: &Arc<TestAgent>, turn: u64, step: u64, signal: Option<Signal>) -> Result<(), String> {
    let proposed = crate::plugins::agentflow::user_message(
        vec![json!({"type": "text", "text": "request proposal"})],
        json!({"kind": "time-context-test"}),
    );
    let handle: AgentRef = agent.clone();
    let input = Arc::new(PreStep {
        agent: handle,
        turn,
        step,
        messages: vec![proposed.clone()],
        provider: "mock".into(),
        model: "mock".into(),
        signal: signal.unwrap_or_else(never),
        starts_request_series: Default::default(),
    });
    let inner_messages = vec![proposed.clone()];
    let decision = pre_step_chain(
        ctx.listeners::<AgentPreStep>(),
        input,
        Box::new(move || Box::pin(async move { Ok(PreStepDecision::Enter { messages: inner_messages }) })),
    )
    .await?;
    if let PreStepDecision::Enter { messages } = decision {
        for message in messages {
            if message == proposed {
                continue;
            }
            agent.push("user/message", message);
        }
    }
    Ok(())
}
