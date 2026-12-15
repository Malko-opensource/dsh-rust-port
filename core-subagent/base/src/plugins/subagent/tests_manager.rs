//! Manager, service and tool behaviour over an in-memory host.
//! Expected strings are the original's (manager.ts, index.ts, the
//! tool packages) and the captured SDK catalog.
use super::activation::Delivery;
use super::error::{Failure, SubagentErrorCode};
use super::interim_host::*;
use super::manager::{ActivationSpec, Authority, ContinuableCreateSpec, Prepare, SubagentManager};
use super::providers::{ForkInProcessProvider, SpawnInProcessProvider};
use super::service::{Config, SubagentProvider, SubagentRuntime};
use super::structured::STRUCTURED_OUTPUT_TOOL;
use super::tool_control::identity_text;
use super::tool_subagent::{guidance_text, ToolSubagentConfig};
use super::types::{AgentOptions, ModelSelection, StopReason};
use crate::plugin_host::registries::{never, Signal};
use crate::plugin_host::BoxFuture;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

// ---- the fake agent ----

/// The owner scopes' global listeners (`session/event`, `agent/disposed`).
type OwnerSlot = (u64, Arc<dyn Fn(&AgentRc, &Value) + Send + Sync>, Arc<dyn Fn(&AgentRc) + Send + Sync>);
type Owners = Arc<Mutex<Vec<OwnerSlot>>>;

struct FakeAgent {
    id: String,
    header: Value,
    events: Mutex<Vec<Arc<Value>>>,
    idle: watch::Sender<bool>,
    inbox: Mutex<Vec<Value>>,
    listeners: Mutex<Vec<(u64, AgentEvent, AgentListener)>>,
    next_listener: std::sync::atomic::AtomicU64,
    owners: Owners,
    /// The seeded (inherited) prefix length.
    inherited: u64,
    /// Every `cancel(kind, keep_inbox)` call.
    cancels: Mutex<Vec<(CancelKind, bool)>>,
    /// Refuse maintenance (a busy agent).
    refuse_maintenance: std::sync::atomic::AtomicBool,
    /// Report options/model/inbox as unavailable (the spine's seams).
    unavailable: std::sync::atomic::AtomicBool,
    /// Refuse listener registration.
    refuse_listeners: std::sync::atomic::AtomicBool,
    /// Reply text of each turn; `None` leaves input unclaimed.
    reply: Mutex<Option<String>>,
    turns: Mutex<u64>,
    received: Mutex<Vec<Value>>,
    me: std::sync::Weak<FakeAgent>,
}

impl FakeAgent {
    fn new(id: &str, header: Value, reply: Option<&str>) -> Arc<Self> {
        Self::with(id, header, reply, Owners::default(), Vec::new())
    }

    fn with(id: &str, header: Value, reply: Option<&str>, owners: Owners, seed: Vec<Value>) -> Arc<Self> {
        let mut header = header;
        header["id"] = id.into();
        header["createdAt"] = 1.into();
        Arc::new_cyclic(|me| Self {
            id: id.into(),
            header,
            inherited: seed.len() as u64,
            events: Mutex::new(
                seed.into_iter()
                    .enumerate()
                    .map(|(seq, event)| {
                        let mut event = event;
                        event["seq"] = seq.into();
                        Arc::new(event)
                    })
                    .collect(),
            ),
            idle: watch::channel(true).0,
            inbox: Mutex::default(),
            listeners: Mutex::default(),
            next_listener: Default::default(),
            owners,
            cancels: Mutex::default(),
            refuse_maintenance: Default::default(),
            unavailable: Default::default(),
            refuse_listeners: Default::default(),
            reply: Mutex::new(reply.map(str::to_owned)),
            turns: Mutex::new(0),
            received: Mutex::default(),
            me: me.clone(),
        })
    }

    fn fire(&self, kind: AgentEvent, event: Option<&Value>) {
        let listeners: Vec<AgentListener> =
            self.listeners.lock().unwrap().iter().filter(|(_, k, _)| *k == kind).map(|(_, _, l)| l.clone()).collect();
        for listener in listeners {
            listener(event);
        }
    }

    /// The spine's disposal: the agent's scope stops, then the global
    /// `agent/disposed` is dispatched.
    fn dispose_now(self: &Arc<Self>) {
        // `agent/disposed` listeners live in the service context (as
        // SpineAgent registers them), so they outlive the agent's scope.
        let disposal: Vec<AgentListener> = {
            let mut listeners = self.listeners.lock().unwrap();
            let kept = listeners.iter().filter(|(_, k, _)| *k == AgentEvent::Disposed).map(|(_, _, l)| l.clone()).collect();
            listeners.clear();
            kept
        };
        let owners: Vec<_> = self.owners.lock().unwrap().iter().map(|(_, _, disposed)| disposed.clone()).collect();
        let rc: AgentRc = self.clone();
        for disposed in owners {
            disposed(&rc);
        }
        for listener in disposal {
            listener(None);
        }
    }

    fn run_turn(self: Arc<Self>) {
        let Some(reply) = self.reply.lock().unwrap().clone() else { return };
        self.idle.send_replace(false);
        tokio::spawn(async move {
            tokio::task::yield_now().await;
            let claimed: Vec<Value> = std::mem::take(&mut *self.inbox.lock().unwrap());
            self.received.lock().unwrap().extend(claimed);
            self.fire(AgentEvent::InboxClaimed, None);
            let turn = {
                let mut turns = self.turns.lock().unwrap();
                *turns += 1;
                *turns
            };
            self.append("turn/start", json!({ "turn": turn })).unwrap();
            self.append("step/start", json!({ "turn": turn })).unwrap();
            self.append(
                "assistant/message",
                json!({ "turn": turn, "step": 1, "stream": [], "message": { "role": "assistant", "content": [{ "type": "text", "text": reply }] } }),
            )
            .unwrap();
            self.append("turn/end", json!({ "turn": turn, "reason": { "kind": "completed" } })).unwrap();
            self.idle.send_replace(true);
        });
    }
}

impl HostAgent for FakeAgent {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn header(&self) -> Value {
        self.header.clone()
    }
    fn seq(&self) -> u64 {
        self.events.lock().unwrap().len() as u64
    }
    fn inherited_event_count(&self) -> u64 {
        self.inherited
    }
    fn snapshot_events(&self) -> Vec<Arc<Value>> {
        self.events.lock().unwrap().clone()
    }
    fn append(&self, kind: &str, data: Value) -> Result<u64, Failure> {
        let event = {
            let mut events = self.events.lock().unwrap();
            let seq = events.len() as u64;
            let event = Arc::new(json!({ "seq": seq, "type": kind, "data": data }));
            events.push(event.clone());
            event
        };
        // The owner scopes registered first, so their global fold runs first.
        if let Some(me) = self.me.upgrade() {
            let rc: AgentRc = me;
            let owners: Vec<_> = self.owners.lock().unwrap().iter().map(|(_, on_event, _)| on_event.clone()).collect();
            for on_event in owners {
                on_event(&rc, &event);
            }
        }
        self.fire(AgentEvent::SessionEvent, Some(&event));
        Ok(event["seq"].as_u64().unwrap())
    }
    fn is_idle(&self) -> bool {
        *self.idle.borrow()
    }
    fn when_idle(&self) -> BoxFuture<'static, ()> {
        let mut idle = self.idle.subscribe();
        Box::pin(async move {
            let _ = idle.wait_for(|idle| *idle).await;
        })
    }
    fn followup(&self, message: Value) -> Result<(), Failure> {
        self.inbox.lock().unwrap().push(message);
        self.fire(AgentEvent::InboxInserted, None);
        if self.is_idle() {
            self.me.upgrade().unwrap().run_turn();
        }
        Ok(())
    }
    fn steer(&self, message: Value) -> Result<(), Failure> {
        // Steering lands in the next step; an idle agent wakes with it.
        let mut message = message;
        message["steer"] = true.into();
        self.followup(message)
    }
    fn inject(&self, message: Value) -> Result<(), Failure> {
        self.received.lock().unwrap().push(message);
        Ok(())
    }
    fn cancel(&self, kind: CancelKind, keep_inbox: bool) -> Result<(), Failure> {
        self.cancels.lock().unwrap().push((kind, keep_inbox));
        if !keep_inbox {
            self.inbox.lock().unwrap().clear();
        }
        Ok(())
    }
    fn inbox_pending(&self) -> Result<usize, Failure> {
        if self.unavailable.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(Failure::Other("inbox sizes unavailable".into()));
        }
        Ok(self.inbox.lock().unwrap().len())
    }
    fn run_maintenance(&self, task: MaintenanceTask) -> Result<BoxFuture<'static, Result<(), Failure>>, Failure> {
        if self.refuse_maintenance.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(Failure::Other("maintenance unavailable".into()));
        }
        Ok(task())
    }
    fn options(&self) -> Result<AgentOptions, Failure> {
        if self.unavailable.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(Failure::Other("agent.options unavailable".into()));
        }
        Ok(AgentOptions { provider: Some("p".into()), model: Some("m".into()), ..AgentOptions::default() })
    }
    fn model_current(&self) -> Result<Option<ModelSelection>, Failure> {
        if self.unavailable.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(Failure::Other("agent.model.current unavailable".into()));
        }
        Ok(Some(ModelSelection { provider: "p".into(), model: "m".into(), reasoning_effort: None }))
    }
    fn model_select(&self, _selection: &ModelSelection) -> Result<(), Failure> {
        Ok(())
    }
    fn flush(&self) -> BoxFuture<'static, Result<bool, Failure>> {
        Box::pin(async { Ok(true) })
    }
    fn is_active(&self) -> bool {
        true
    }
    fn on(&self, event: AgentEvent, listener: AgentListener) -> Result<Subscription, Failure> {
        if self.refuse_listeners.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(Failure::Other("listeners refused".into()));
        }
        let id = self.next_listener.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.listeners.lock().unwrap().push((id, event, listener));
        let me = self.me.clone();
        Ok(Subscription::new(move || {
            if let Some(me) = me.upgrade() {
                me.listeners.lock().unwrap().retain(|(held, _, _)| *held != id);
            }
        }))
    }
    fn policy_facts(&self) -> Result<PolicyFacts, Failure> {
        Ok(PolicyFacts::default())
    }
    fn next_step_ids(&self) -> Result<Vec<String>, Failure> {
        Ok(self.inbox.lock().unwrap().iter().filter_map(|message| message["id"].as_str().map(str::to_owned)).collect())
    }
}

// ---- the fake child scope ----

#[derive(Default)]
struct FakeScope {
    tools: Mutex<Vec<ScopedTool>>,
    guards: Mutex<Vec<Arc<dyn Fn(&ToolExec) -> Option<String> + Send + Sync>>>,
    results: Mutex<Vec<Arc<dyn Fn(&ToolExec, bool) + Send + Sync>>>,
    sections: Mutex<Vec<(String, String)>>,
}

impl ChildScope for FakeScope {
    fn register_tool(&self, tool: ScopedTool) -> Result<(), Failure> {
        self.tools.lock().unwrap().push(tool);
        Ok(())
    }
    fn guard(&self, guard: Arc<dyn Fn(&ToolExec) -> Option<String> + Send + Sync>) -> Result<(), Failure> {
        self.guards.lock().unwrap().push(guard);
        Ok(())
    }
    fn on_tool_result(&self, listener: Arc<dyn Fn(&ToolExec, bool) + Send + Sync>) -> Result<(), Failure> {
        self.results.lock().unwrap().push(listener);
        Ok(())
    }
    fn restrict(&self, _restriction: ToolRestriction) -> Result<(), Failure> {
        Ok(())
    }
    fn section(&self, name: &str, _order: &str, text: &str) -> Result<(), Failure> {
        self.sections.lock().unwrap().push((name.into(), text.into()));
        Ok(())
    }
    fn context(&self, name: &str, _order: &str, text: &str) -> Result<(), Failure> {
        self.sections.lock().unwrap().push((name.into(), text.into()));
        Ok(())
    }
    fn has_working_directory(&self) -> bool {
        true
    }
    fn set_working_directory(&self, _cwd: &str, _signal: Signal) -> BoxFuture<'static, Result<(), Failure>> {
        Box::pin(async { Ok(()) })
    }
    fn has_agent_presets(&self) -> bool {
        false
    }
    fn mount_preset(&self, _preset: &str) -> BoxFuture<'static, Result<(), Failure>> {
        Box::pin(async { Ok(()) })
    }
    fn compose_from(&self, _parent: &AgentRc) -> Result<(), Failure> {
        Ok(())
    }
}

// ---- the fake host ----

#[derive(Default)]
struct FakeHost {
    agents: Arc<Mutex<HashMap<String, AgentRc>>>,
    owners: Owners,
    next_owner: std::sync::atomic::AtomicU64,
    fakes: Mutex<HashMap<String, Arc<FakeAgent>>>,
    scopes: Mutex<HashMap<String, Arc<FakeScope>>>,
    lifecycle: Mutex<Vec<(String, Value)>>,
    warnings: Mutex<Vec<String>>,
    child_reply: Mutex<Option<String>>,
    no_llm: std::sync::atomic::AtomicBool,
    /// Child creation never completes (a startup dropped mid-await).
    stall_create: std::sync::atomic::AtomicBool,
    /// Children refuse listener registration (publication fails).
    refuse_child_listeners: std::sync::atomic::AtomicBool,
    /// Child disposal never completes.
    stall_dispose: std::sync::atomic::AtomicBool,
    /// The `subagentCatalog` projection value `sessionQuery` reports, if any.
    catalog_view: Mutex<Option<Value>>,
}

impl FakeHost {
    fn add_root(&self, id: &str) -> AgentRc {
        let agent = FakeAgent::with(id, json!({ "cwd": "/work" }), None, self.owners.clone(), Vec::new());
        self.fakes.lock().unwrap().insert(id.into(), agent.clone());
        let rc: AgentRc = agent;
        self.agents.lock().unwrap().insert(id.into(), rc.clone());
        rc
    }
    fn fake(&self, id: &str) -> Arc<FakeAgent> {
        self.fakes.lock().unwrap()[id].clone()
    }
}

impl SubagentHost for FakeHost {
    fn agent(&self, id: &str) -> Option<AgentRc> {
        self.agents.lock().unwrap().get(id).cloned()
    }
    fn agents(&self) -> Vec<AgentRc> {
        self.agents.lock().unwrap().values().cloned().collect()
    }
    fn session_open(&self, id: &str) -> Result<bool, Failure> {
        Ok(self.agents.lock().unwrap().contains_key(id))
    }
    fn has_sessions(&self) -> bool {
        true
    }
    fn create_agent(&self, options: CreateChild) -> BoxFuture<'static, Result<OwnedChild, Failure>> {
        if self.stall_create.load(std::sync::atomic::Ordering::Relaxed) {
            return Box::pin(std::future::pending());
        }
        let reply = self.child_reply.lock().unwrap().clone();
        let agent = FakeAgent::with(
            &options.session_id,
            options.meta.clone(),
            reply.as_deref(),
            self.owners.clone(),
            options.seed.clone().unwrap_or_default().iter().map(|event| (**event).clone()).collect(),
        );
        agent.refuse_listeners.store(
            self.refuse_child_listeners.load(std::sync::atomic::Ordering::Relaxed),
            std::sync::atomic::Ordering::Relaxed,
        );
        let stall_dispose = self.stall_dispose.load(std::sync::atomic::Ordering::Relaxed);
        let scope = Arc::new(FakeScope::default());
        self.fakes.lock().unwrap().insert(options.session_id.clone(), agent.clone());
        self.scopes.lock().unwrap().insert(options.session_id.clone(), scope.clone());
        let rc: AgentRc = agent.clone();
        self.agents.lock().unwrap().insert(options.session_id.clone(), rc.clone());
        let agents = self.agents.clone();
        let id = options.session_id.clone();
        Box::pin(async move {
            (options.setup)(scope, rc.clone()).await?;
            Ok(OwnedChild {
                agent: rc,
                dispose: Arc::new(move || {
                    if stall_dispose {
                        return Box::pin(std::future::pending());
                    }
                    let removed = agents.lock().unwrap().remove(&id).is_some();
                    if removed {
                        agent.dispose_now();
                    }
                    Box::pin(async { Ok(()) })
                }),
            })
        })
    }
    fn resume_agent(&self, _options: ResumeChild) -> BoxFuture<'static, Result<OwnedChild, Failure>> {
        Box::pin(async { Err(Failure::Other("no resume".into())) })
    }
    fn own_listeners(&self, listeners: OwnerListeners) -> Result<OwnerScope, Failure> {
        let id = self.next_owner.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.owners.lock().unwrap().push((id, listeners.on_event, listeners.on_disposed));
        let owners = self.owners.clone();
        Ok(Box::new(move || owners.lock().unwrap().retain(|(held, _, _)| *held != id)))
    }
    fn caller(&self, agent: &crate::plugin_host::registries::AgentRef) -> AgentRc {
        // Fake agents have no spine handle; tests reach the tools through
        // the runtime with explicit agents instead.
        self.agent(&agent.id()).expect("a fake caller")
    }
    fn has_persistence(&self) -> bool {
        true
    }
    fn stat(&self, _id: &str, _signal: Signal) -> BoxFuture<'static, Result<Option<Value>, Failure>> {
        Box::pin(async { Ok(None) })
    }
    fn read_event(&self, _id: &str, _seq: u64) -> BoxFuture<'static, Result<(Value, Option<Value>), Failure>> {
        Box::pin(async { Err(Failure::Other("no log".into())) })
    }
    fn has_session_query(&self) -> bool {
        self.catalog_view.lock().unwrap().is_some()
    }
    fn observe_session(&self, _id: &str, _signal: Signal) -> BoxFuture<'static, Result<Observation, QueryFailure>> {
        let view = self.catalog_view.lock().unwrap().clone();
        Box::pin(async move {
            let view = view.ok_or_else(|| QueryFailure { code: None, message: "none".into() })?;
            let mut projections = serde_json::Map::new();
            projections.insert("subagentCatalog".into(), view);
            Ok(Observation { header: json!({}), events: Vec::new(), inherited_event_count: 0, projections: Some(projections) })
        })
    }
    fn has_llm(&self) -> bool {
        false
    }
    fn resolve_call_config(&self, _s: &ModelSelection, _signal: Signal) -> BoxFuture<'static, Result<(), Failure>> {
        Box::pin(async { Ok(()) })
    }
    fn resolve_model_info(&self, _p: &str, _m: &str, _signal: Signal) -> BoxFuture<'static, Result<ModelFacts, Failure>> {
        Box::pin(async { Ok(ModelFacts::default()) })
    }
    fn is_model_in_catalog(&self, _p: &str, _m: &str) -> BoxFuture<'static, Result<bool, Failure>> {
        Box::pin(async { Ok(true) })
    }
    fn ensure_working_directory(&self, _agent: &AgentRc, _signal: Signal) -> BoxFuture<'static, Result<String, Failure>> {
        Box::pin(async { Ok("/work".to_owned()) })
    }
    fn llm_catalog(&self) -> Option<Arc<dyn super::tool_list_models::LlmCatalog>> {
        if self.no_llm.load(std::sync::atomic::Ordering::Relaxed) {
            return None;
        }
        Some(Arc::new(FakeCatalog))
    }
    fn emit_lifecycle(&self, event: LifecycleEvent, _root: &AgentRc) {
        let entry = match event {
            LifecycleEvent::Start(info) => ("start".to_owned(), info),
            LifecycleEvent::End(info) => ("end".to_owned(), info),
        };
        self.lifecycle.lock().unwrap().push(entry);
    }
    fn warn(&self, message: &str) {
        self.warnings.lock().unwrap().push(message.into());
    }
}

// ---- helpers ----

fn prepare() -> Prepare {
    Arc::new(|_request| Box::pin(async { Ok(ContinuableCreateSpec::default()) }))
}

fn spec(parent: &AgentRc, name: Option<&str>) -> ActivationSpec {
    ActivationSpec {
        provider: "spawn".into(),
        label: "review the diff".into(),
        name: name.map(str::to_owned),
        child_id: None,
        signal: never(),
        delivery: Delivery::Parent,
        cwd: None,
        agent_preset: None,
        prompt: vec![json!({ "type": "text", "text": "check it" })],
        parent: parent.clone(),
        agent_options: None,
        output_schema: None,
        max_depth: Some(1),
    }
}

fn setup(limit: u64, reply: Option<&str>) -> (Arc<FakeHost>, Arc<SubagentManager>, AgentRc) {
    let host = Arc::new(FakeHost::default());
    *host.child_reply.lock().unwrap() = reply.map(str::to_owned);
    let root = host.add_root("root-1");
    let manager = SubagentManager::new(host.clone(), Arc::new(move || limit)).unwrap();
    (host, manager, root)
}

fn code(error: &Failure) -> Option<SubagentErrorCode> {
    error.subagent_code()
}

async fn settle<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::time::timeout(std::time::Duration::from_secs(5), future).await.expect("settled in time")
}

fn texts(message: &Value) -> String {
    message["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("|")
}

// ---- tests ----

#[tokio::test]
async fn local_child_runs_settles_and_notifies_its_parent() {
    let (host, manager, root) = setup(8, Some("all good"));
    let receipt = settle(manager.start_local(spec(&root, None), prepare())).await.unwrap();
    assert_eq!(receipt.name, "agent-1");
    assert!(receipt.message_id.is_some());
    let result = settle(receipt.result.wait()).await.unwrap();
    assert_eq!(result.stop_reason, StopReason::Completed);
    assert_eq!(result.output, vec![json!({ "type": "text", "text": "all good" })]);
    // The parent's catalog records the child under its name.
    let catalog: Vec<Value> = root
        .snapshot_events()
        .iter()
        .filter(|event| event["type"] == "subagent/catalog")
        .map(|event| event["data"].clone())
        .collect();
    assert_eq!(catalog.len(), 1);
    assert_eq!(catalog[0]["name"], "agent-1");
    assert_eq!(catalog[0]["mode"], "continuable");
    assert_eq!(catalog[0]["label"], "review the diff");
    // Settlement reached the idle parent as queued input.
    settle(async {
        while host.fake("root-1").received.lock().unwrap().is_empty() && host.fake("root-1").inbox_pending().unwrap() == 0 {
            tokio::task::yield_now().await;
        }
    })
    .await;
    let lifecycle = host.lifecycle.lock().unwrap().clone();
    assert_eq!(lifecycle.iter().map(|(kind, _)| kind.as_str()).collect::<Vec<_>>(), ["start", "end"]);
    assert_eq!(lifecycle[1].1["stopReason"], "completed");
    assert_eq!(lifecycle[0].1["parentSessionId"], "root-1");
    assert_eq!(lifecycle[0].1["local"], true);
    assert_eq!(manager.capacity_of(&root).unwrap().running, 0);
    // The child got its task with the result-delivery guidance appended.
    let child = host.fake(&receipt.child_id);
    let task = texts(&child.received.lock().unwrap()[0]);
    assert!(task.starts_with("Agent lead sent a message: |check it|"), "{task}");
}

#[tokio::test]
async fn capacity_is_shared_per_tree() {
    let (_host, manager, root) = setup(1, None);
    let first = settle(manager.start_local(spec(&root, None), prepare())).await.unwrap();
    assert_eq!(manager.capacity_of(&root).unwrap().running, 1);
    let error = settle(manager.start_local(spec(&root, None), prepare())).await.err().unwrap();
    assert_eq!(code(&error), Some(SubagentErrorCode::ActivationLimitReached));
    settle((first.dispose)()).await.unwrap();
    assert_eq!(manager.capacity_of(&root).unwrap().running, 0);
}

#[tokio::test]
async fn sibling_names_are_unique() {
    let (_host, manager, root) = setup(8, None);
    settle(manager.start_local(spec(&root, Some("rev")), prepare())).await.unwrap();
    let error = settle(manager.start_local(spec(&root, Some("rev")), prepare())).await.err().unwrap();
    assert_eq!(code(&error), Some(SubagentErrorCode::DuplicateAgentName));
    let second = settle(manager.start_local(spec(&root, None), prepare())).await.unwrap();
    assert_eq!(second.name, "agent-1");
}

#[tokio::test]
async fn tree_access_requires_the_exact_live_caller() {
    let (_host, manager, _root) = setup(8, None);
    let stranger: AgentRc = FakeAgent::new("stranger", json!({}), None);
    let error = manager.root_of(&stranger).err().unwrap();
    assert_eq!(code(&error), Some(SubagentErrorCode::Unauthorized));
    assert_eq!(error.message(), "subagent tree access requires the exact live caller");
}

#[tokio::test]
async fn names_and_identity_text() {
    let (host, manager, root) = setup(8, None);
    let receipt = settle(manager.start_local(spec(&root, Some("reviewer")), prepare())).await.unwrap();
    assert_eq!(receipt.name, "reviewer");
    let child: AgentRc = host.fake(&receipt.child_id);
    let names = manager.names_of(&child).unwrap();
    assert_eq!(names.self_name, "reviewer");
    assert_eq!(names.parent.as_deref(), Some("lead"));
    let root_names = manager.names_of(&root).unwrap();
    assert_eq!(root_names.self_name, "lead");
    assert_eq!(root_names.parent, None);
}

#[tokio::test]
async fn messaging_and_interrupt_authority() {
    let (host, manager, root) = setup(8, None);
    let a = settle(manager.start_local(spec(&root, Some("a")), prepare())).await.unwrap();
    let b = settle(manager.start_local(spec(&root, Some("b")), prepare())).await.unwrap();
    let a_agent: AgentRc = host.fake(&a.child_id);
    let error = settle(manager.send_message(&a_agent, &a.child_id, vec![], never())).await.err().unwrap();
    assert_eq!(error.message(), "send_message requires another agent in the subagent tree");
    let error = manager.interrupt(&b.child_id, &Authority::Ancestor(a_agent.clone())).err().unwrap();
    assert_eq!(
        error.message(),
        format!("subagent \"{}\" is not a live descendant of agent \"{}\"", b.child_id, a.child_id)
    );
    let error = manager.interrupt(&a.child_id, &Authority::Ancestor(a_agent.clone())).err().unwrap();
    assert_eq!(error.message(), format!("agent \"{}\" cannot interrupt itself", a.child_id));
    manager.interrupt(&b.child_id, &Authority::Ancestor(root.clone())).unwrap();
    // A sibling message reaches b as an agent-authored user message.
    settle(manager.send_message(&a_agent, &b.child_id, vec![json!({ "type": "text", "text": "hi" })], never()))
        .await
        .unwrap();
    let inbox = host.fake(&b.child_id).inbox.lock().unwrap().clone();
    assert_eq!(inbox.len(), 2);
    assert_eq!(texts(&inbox[1]), "Agent a sent a message: |hi");
}

#[tokio::test]
async fn draining_refuses_new_work() {
    let (_host, manager, root) = setup(8, None);
    settle(manager.start_local(spec(&root, None), prepare())).await.unwrap();
    settle(manager.drain()).await.unwrap();
    let error = settle(manager.start_local(spec(&root, None), prepare())).await.err().unwrap();
    assert_eq!(code(&error), Some(SubagentErrorCode::Draining));
    assert_eq!(error.message(), "subagents are draining; the operation was not admitted");
}

#[tokio::test]
async fn structured_output_is_captured() {
    let (host, manager, root) = setup(8, None);
    let mut request = spec(&root, None);
    request.output_schema = Some(json!({
        "type": "object",
        "properties": { "verdict": { "type": "string" } },
        "required": ["verdict"],
        "additionalProperties": false,
    }));
    let receipt = settle(manager.start_local(request, prepare())).await.unwrap();
    let scope = host.scopes.lock().unwrap()[&receipt.child_id].clone();
    let tool = scope.tools.lock().unwrap().iter().find(|tool| tool.name == STRUCTURED_OUTPUT_TOOL).cloned().unwrap();
    let concluded = Arc::new(Mutex::new(false));
    let flag = concluded.clone();
    let exec = ToolExec {
        token: 7,
        parent: None,
        name: STRUCTURED_OUTPUT_TOOL.into(),
        conclude_turn: Arc::new(move || *flag.lock().unwrap() = true),
    };
    // Input is still queued: the submission is refused.
    let error = (tool.execute)(json!({ "verdict": "ok" }), &exec).err().unwrap();
    assert_eq!(error.message(), "Process pending messages before submitting structured output.");
    host.fake(&receipt.child_id).inbox.lock().unwrap().clear();
    let error = (tool.execute)(json!({ "verdict": 1 }), &exec).err().unwrap();
    assert!(matches!(error, Failure::ToolArgs(_)));
    assert_eq!((tool.execute)(json!({ "verdict": "ok" }), &exec).unwrap(), json!({ "recorded": true }));
    assert!(*concluded.lock().unwrap());
    for listener in scope.results.lock().unwrap().iter() {
        listener(&exec, false);
    }
    let guard = scope.guards.lock().unwrap()[0].clone();
    let other = ToolExec { name: "bash".into(), ..exec.clone() };
    assert_eq!(
        guard(&other).as_deref(),
        Some("structured output already recorded: the run is complete, so `bash` is not executed")
    );
    // The turn ends; the epoch settles with the structured value.
    let child = host.fake(&receipt.child_id);
    child.append("turn/start", json!({ "turn": 1 })).unwrap();
    child.append("step/start", json!({ "turn": 1 })).unwrap();
    child.append("turn/end", json!({ "turn": 1, "reason": { "kind": "completed" } })).unwrap();
    child.fire(AgentEvent::InboxClaimed, None);
    let result = settle(receipt.result.wait()).await.unwrap();
    assert_eq!(result.structured, Some(json!({ "verdict": "ok" })));
    assert_eq!(result.stop_reason, StopReason::Completed);
}

// ---- service ----

fn context() -> crate::plugin_host::Context {
    crate::plugin_host::Root::new(crate::plugin_host::RootFacts {
        home: std::env::temp_dir(),
        cwd: "/work".into(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    })
}

#[test]
fn provider_registration_rolls_back_when_provider_added_throws() {
    use super::lifecycle::{ProviderAdded, ProviderRemoved};
    let ctx = context();
    let host = Arc::new(FakeHost::default());
    let runtime = SubagentRuntime::new(ctx.clone(), Config::parse(&json!({})).unwrap(), host);
    let removed = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen = removed.clone();
    ctx.on::<ProviderRemoved>(Arc::new(move |name: &str| seen.lock().unwrap().push(name.to_owned()))).unwrap();
    ctx.on::<ProviderAdded>(Arc::new(|_: &Arc<dyn SubagentProvider>| panic!("added boom"))).unwrap();
    let provider: Arc<dyn SubagentProvider> = Arc::new(ForkInProcessProvider { name: "alpha".into() });
    let error = runtime.register_provider(&ctx, provider).err().unwrap();
    assert_eq!(error.message(), "added boom");
    assert!(runtime.get_provider("alpha").is_none());
    assert_eq!(*removed.lock().unwrap(), vec!["alpha".to_owned()]);
}

#[tokio::test]
async fn service_provider_registry_and_admission() {
    let ctx = context();
    let host = Arc::new(FakeHost::default());
    let root = host.add_root("root-1");
    let runtime = SubagentRuntime::new(ctx.clone(), Config::parse(&json!({})).unwrap(), host.clone());
    let error = settle(runtime.start_activation(spec(&root, None))).await.err().unwrap();
    assert_eq!(error.message(), "no subagent provider registered for \"spawn\"");
    let fork: Arc<dyn SubagentProvider> = Arc::new(ForkInProcessProvider { name: "fork".into() });
    runtime.register_provider(&ctx, fork).unwrap();
    let again: Arc<dyn SubagentProvider> = Arc::new(ForkInProcessProvider { name: "fork".into() });
    let error = runtime.register_provider(&ctx, again).err().unwrap();
    assert_eq!(error.message(), "a subagent provider named \"fork\" is already registered");
    let mut request = spec(&root, None);
    request.provider = "fork".into();
    request.agent_preset = Some("reviewer".into());
    let error = settle(runtime.start_activation(request)).await.err().unwrap();
    assert_eq!(code(&error), Some(SubagentErrorCode::UnsupportedCapability));
    assert_eq!(error.message(), "subagent provider \"fork\" does not support independent agent preset selection");
    let mut request = spec(&root, None);
    request.provider = "fork".into();
    let error = settle(runtime.start_activation(request)).await.err().unwrap();
    assert_eq!(error.message(), "continuable subagents require the agents service");
    let manager = runtime.bind_manager().unwrap();
    let stranger: AgentRc = FakeAgent::new("root-1", json!({}), None);
    let mut request = spec(&stranger, None);
    request.provider = "fork".into();
    let error = settle(runtime.start_activation(request)).await.err().unwrap();
    assert_eq!(error.message(), "subagent creation requires the exact live parent agent");
    runtime.unbind_manager(&manager);
    assert_eq!(Config::parse(&json!({})).unwrap(), Config { max_depth: 1, max_active_subagents: 8 });
    assert!(Config::parse(&json!({ "maxActiveSubagents": 0 })).is_err());
}

#[tokio::test]
async fn remote_controls_validate_their_requests() {
    let ctx = context();
    let host = Arc::new(FakeHost::default());
    let runtime = SubagentRuntime::new(ctx, Config::parse(&json!({})).unwrap(), host);
    let error = runtime
        .prompt(
            &json!({ "requestId": "r1", "childSessionId": "c1", "content": [{ "type": "text", "text": "x" }], "delivery": "queue", "clientTimeZone": "Mars/Olympus" }),
            never(),
        )
        .await
        .err()
        .unwrap();
    assert_eq!(error.code, "subagent/invalid-time-zone");
    assert_eq!(error.details, json!({ "value": "Mars/Olympus" }));
    assert_eq!(runtime.interrupt_by_user(&json!("c1")).unwrap(), json!({ "accepted": true }));
    let error = runtime.interrupt_by_user(&json!("")).err().unwrap();
    assert_eq!(error.code, "gateway/bad-request");
}

// ---- tool declarations against the captured catalog ----

fn captured(name: &str) -> Value {
    crate::plugins::captured::CATALOG["tools"][name].clone()
}

#[test]
fn tool_definitions_match_the_captured_catalog() {
    let spawn = SpawnInProcessProvider { name: "spawn".into() };
    let config = ToolSubagentConfig::parse(&json!({ "provider": "spawn" })).unwrap();
    let definition = config.definition(&spawn);
    assert_eq!(definition.name, "subagent");
    assert_eq!(definition.description, captured("subagent")["description"]);
    assert_eq!(definition.parameters, captured("subagent")["parameters"]);
    let fork = ForkInProcessProvider { name: "fork".into() };
    let config = ToolSubagentConfig::parse(&json!({ "provider": "fork", "toolName": "subagent_fork" })).unwrap();
    let definition = config.definition(&fork);
    assert_eq!(definition.description, captured("subagent_fork")["description"]);
    assert_eq!(definition.parameters, captured("subagent_fork")["parameters"]);
    let guidance = &crate::plugins::captured::CATALOG["guidance"]["tool:subagent"]["text"];
    assert_eq!(guidance_text(&["subagent", "subagent_fork"], 8), guidance.as_str().unwrap());
    assert_eq!(
        ToolSubagentConfig::parse(&json!({ "provider": "spawn", "persona": "x" })).err().unwrap(),
        "tool-subagent: persona is no longer supported; configure persona and tool plugins in an Agent Preset and select it with agentPreset (spawn only)"
    );
}

#[tokio::test]
async fn root_identity_matches_the_captured_context() {
    let ctx = context();
    let host = Arc::new(FakeHost::default());
    let root = host.add_root("root-1");
    let runtime = SubagentRuntime::new(ctx, Config::parse(&json!({})).unwrap(), host);
    runtime.bind_manager().unwrap();
    assert_eq!(
        identity_text(&runtime, &root, false).unwrap(),
        "You are the root agent. Your name is \"lead\".\n\nTo message other agents, use send_message({ agent: \"<agent-name>\", message: \"...\" }).\nUse list_agents({}) to find your collaborator agents and their names."
    );
}

// ---- wait_agent and list_subagent_models ----

struct FakeCatalog;

impl super::tool_list_models::LlmCatalog for FakeCatalog {
    fn list_providers(&self) -> Result<Vec<super::tool_list_models::ProviderInfo>, Failure> {
        Ok(vec![
            super::tool_list_models::ProviderInfo { id: "p".into(), name: "Provider P".into() },
            super::tool_list_models::ProviderInfo { id: "q".into(), name: "Provider Q".into() },
        ])
    }
    fn list_models(&self, _provider: &str) -> BoxFuture<'static, Result<Vec<super::tool_list_models::ModelInfo>, Failure>> {
        Box::pin(async { Ok(Vec::new()) })
    }
    fn resolve_model_info(&self, _p: &str, model: &str, _signal: Signal) -> BoxFuture<'static, Result<super::tool_list_models::ModelInfo, Failure>> {
        let model = model.to_owned();
        Box::pin(async move {
            Ok(super::tool_list_models::ModelInfo {
                id: model,
                name: "Model M".into(),
                description: Some("fast".into()),
                efforts: vec![
                    super::tool_list_models::EffortInfo { id: "low".into(), name: "Low".into(), description: None },
                    super::tool_list_models::EffortInfo { id: "high".into(), name: "High".into(), description: Some("deep".into()) },
                ],
                default_effort: Some("high".into()),
            })
        })
    }
}

#[tokio::test]
async fn list_subagent_models_reads_the_parent_route() {
    use super::tool_list_models::list_subagent_models;
    let host = Arc::new(FakeHost::default());
    host.add_root("root-1");
    let list = |args: Value| {
        let host = host.clone();
        async move { list_subagent_models(host.as_ref(), None, host.agent("root-1"), &args, never()).await }
    };
    assert_eq!(list(json!({})).await.unwrap(), "p — Provider P");
    assert_eq!(list(json!({ "provider": "p" })).await.unwrap(), "p/m — Model M: fast");
    assert_eq!(
        list(json!({ "provider": "p", "model": "m" })).await.unwrap(),
        "p/m — Model M: fast\nReasoning efforts:\nlow — Low\nhigh (default) — High: deep"
    );
    assert_eq!(
        list(json!({ "provider": "q" })).await.err().unwrap().message(),
        "LLM provider \"q\" is not allowed by the current subagent model selection setting"
    );
    assert_eq!(
        list(json!({ "provider": "p", "model": "x" })).await.err().unwrap().message(),
        "child LLM route \"p/x\" is not allowed by the current subagent model selection setting"
    );
    assert!(matches!(list(json!({ "model": "m" })).await.err().unwrap(), Failure::ToolArgs(_)));
    host.no_llm.store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(
        list(json!({})).await.err().unwrap().message(),
        "cannot discover child LLM routes because the `llm` service is unavailable"
    );
}

#[tokio::test]
async fn wait_agent_validates_its_timeout() {
    use super::tool_control::WaitAgent;
    let host = Arc::new(FakeHost::default());
    let me = Some(host.add_root("root-1"));
    let wait = WaitAgent::new(host.clone(), never());
    for timeout in [json!(9_999), json!(3_600_001), json!(10_000.5), json!("10000")] {
        let error = wait.wait(me.clone(), "call-1", &json!({ "timeout_ms": timeout }), never()).await.err().unwrap();
        assert_eq!(error.message(), "timeout_ms must be an integer from 10000 through 3600000");
        assert!(matches!(error, Failure::Wait { code: "WAIT_INVALID_TIMEOUT", .. }));
    }
    let error = wait.wait(None, "call-1", &json!({}), never()).await.err().unwrap();
    assert_eq!(error.message(), "wait_agent requires a calling agent");
    assert!(matches!(error, Failure::Wait { code: "WAIT_UNAVAILABLE", .. }));
    // A replaced agent under the same id is not the exact live caller.
    let stale: AgentRc = FakeAgent::new("root-1", json!({}), None);
    let error = wait.wait(Some(stale), "call-1", &json!({}), never()).await.err().unwrap();
    assert_eq!(error.message(), "wait_agent requires the exact live calling agent");
}

fn listener_count(host: &FakeHost, id: &str) -> usize {
    host.fake(id).listeners.lock().unwrap().len()
}

#[tokio::test]
async fn wait_agent_reports_new_next_step_input_once_per_root_call() {
    use super::tool_control::WaitAgent;
    let host = Arc::new(FakeHost::default());
    let root = host.add_root("root-1");
    let wait = Arc::new(WaitAgent::new(host.clone(), never()));
    root.followup(json!({ "id": "m1", "role": "user", "content": [] })).unwrap();
    let first = wait.wait(Some(root.clone()), "root-call", &json!({ "timeout_ms": 10_000 }), never()).await.unwrap();
    assert_eq!(first, json!({ "timedOut": false }));
    assert_eq!(listener_count(&host, "root-1"), 0);
    // A nested call under the same root call already reported m1: it waits
    // for newer input.
    let (waiter, caller) = (wait.clone(), root.clone());
    let pending = tokio::spawn(async move {
        waiter.wait(Some(caller), "root-call", &json!({ "timeout_ms": 10_000 }), never()).await
    });
    for _ in 0..5 {
        tokio::task::yield_now().await;
    }
    assert!(!pending.is_finished());
    root.followup(json!({ "id": "m2", "role": "user", "content": [] })).unwrap();
    assert_eq!(settle(pending).await.unwrap().unwrap(), json!({ "timedOut": false }));
    assert_eq!(listener_count(&host, "root-1"), 0);
}

#[tokio::test]
async fn wait_agent_reports_queued_input_once_per_call() {
    use super::tool_control::WaitAgent;
    let host = Arc::new(FakeHost::default());
    let root = host.add_root("root-1");
    let wait = Arc::new(WaitAgent::new(host.clone(), never()));
    root.followup(json!({ "id": "m1", "role": "user", "content": [] })).unwrap();
    let first = wait.wait(Some(root.clone()), "call-1", &json!({ "timeout_ms": 10_000 }), never()).await.unwrap();
    assert_eq!(first, json!({ "timedOut": false }));
    // The same call already reported m1, so it keeps waiting until aborted.
    let (abort, signal) = tokio::sync::watch::channel(false);
    let (waiter, caller) = (wait.clone(), root.clone());
    let pending =
        tokio::spawn(async move { waiter.wait(Some(caller), "call-1", &json!({ "timeout_ms": 10_000 }), signal).await });
    for _ in 0..5 {
        tokio::task::yield_now().await;
    }
    assert!(!pending.is_finished());
    assert_eq!(listener_count(&host, "root-1"), 2);
    abort.send_replace(true);
    assert!(matches!(settle(pending).await.unwrap(), Err(Failure::Aborted)));
    assert_eq!(listener_count(&host, "root-1"), 0);
    // Another root call has not seen m1 yet.
    let other = wait.wait(Some(root.clone()), "call-2", &json!({ "timeout_ms": 10_000 }), never()).await.unwrap();
    assert_eq!(other, json!({ "timedOut": false }));
}

#[tokio::test]
async fn wait_agent_ends_on_deadline_unload_and_disposal_and_cleans_up() {
    use super::tool_control::WaitAgent;
    let host = Arc::new(FakeHost::default());
    let root = host.add_root("root-1");
    // Deadline.
    let wait = Arc::new(WaitAgent::new(host.clone(), never()));
    let timed = wait
        .wait_for(root.clone(), "call-1", std::time::Duration::from_millis(20), never())
        .await
        .unwrap();
    assert_eq!(timed, json!({ "timedOut": true }));
    assert_eq!(listener_count(&host, "root-1"), 0);
    // Plugin unload while waiting, then at entry.
    let (unload, lifetime) = tokio::sync::watch::channel(false);
    let wait = Arc::new(WaitAgent::new(host.clone(), lifetime));
    let (waiter, caller) = (wait.clone(), root.clone());
    let pending = tokio::spawn(async move { waiter.wait(Some(caller), "call-2", &json!({}), never()).await });
    for _ in 0..5 {
        tokio::task::yield_now().await;
    }
    unload.send_replace(true);
    let error = settle(pending).await.unwrap().err().unwrap();
    assert_eq!(error.message(), "wait_agent ended because its plugin was unloaded");
    assert_eq!(listener_count(&host, "root-1"), 0);
    let error = wait.wait(Some(root.clone()), "call-3", &json!({}), never()).await.err().unwrap();
    assert_eq!(error.message(), "wait_agent ended because its plugin was unloaded");
    // The calling agent's disposal.
    let wait = Arc::new(WaitAgent::new(host.clone(), never()));
    let (waiter, caller) = (wait.clone(), root.clone());
    let pending = tokio::spawn(async move { waiter.wait(Some(caller), "call-4", &json!({}), never()).await });
    for _ in 0..5 {
        tokio::task::yield_now().await;
    }
    host.agents.lock().unwrap().remove("root-1");
    // Disposal stops the agent's scope first; `agent/disposed` still reaches the wait.
    host.fake("root-1").dispose_now();
    let error = settle(pending).await.unwrap().err().unwrap();
    assert_eq!(error.message(), "wait_agent ended because the calling agent was disposed");
    assert_eq!(listener_count(&host, "root-1"), 0);
}

// ---- sub1 blockers ----

fn plain_context_with(runtime: &Arc<SubagentRuntime>) -> (crate::plugin_host::Context, Arc<crate::plugin_host::registries::tools::Tools>, Arc<crate::plugin_host::registries::system_prompt::SystemPrompt>) {
    let ctx = runtime_context(runtime);
    let tools = crate::plugin_host::registries::tools::Tools::new();
    let prompt = crate::plugin_host::registries::system_prompt::SystemPrompt::new();
    ctx.provide("tools", tools.clone(), None).unwrap();
    ctx.provide("systemPrompt", prompt.clone(), None).unwrap();
    ctx.provide("agents", Arc::new(()), None).unwrap();
    (ctx, tools, prompt)
}

fn runtime_context(runtime: &Arc<SubagentRuntime>) -> crate::plugin_host::Context {
    let ctx = runtime.context();
    ctx.provide("subagents", runtime.clone(), None).unwrap();
    ctx
}

/// B1: unloading the manager binding drains the manager it bound.
#[tokio::test]
async fn unloading_the_binding_drains_its_manager() {
    let ctx = context();
    let host = Arc::new(FakeHost::default());
    let root = host.add_root("root-1");
    let runtime = SubagentRuntime::new(ctx.clone(), Config::parse(&json!({})).unwrap(), host.clone());
    let binding = super::providers::ManagerBinding { runtime: runtime.clone() };
    let fiber = ctx.plugin(Arc::new(binding), Value::Null, crate::plugin_host::context::Scope::default()).unwrap();
    let manager = runtime.manager().expect("bound");
    let receipt = settle(manager.start_local(spec(&root, None), prepare())).await.unwrap();
    assert!(host.agent(&receipt.child_id).is_some());
    settle(fiber.stop_and_settle(&ctx)).await;
    assert!(runtime.manager().is_none());
    // The drain disposed the child and refuses new work.
    assert!(host.agent(&receipt.child_id).is_none());
    let error = settle(manager.start_local(spec(&root, None), prepare())).await.err().unwrap();
    assert_eq!(code(&error), Some(SubagentErrorCode::Draining));
}

/// B6: a startup future dropped mid-await settles its tracking and frees
/// its sibling name, so a drain does not wait for it.
#[tokio::test]
async fn a_dropped_startup_releases_its_tracking_and_name() {
    let (_host, manager, root) = setup(8, Some("done"));
    let stuck: Prepare = Arc::new(|_request| Box::pin(std::future::pending()));
    let started = tokio::time::timeout(
        std::time::Duration::from_millis(20),
        manager.start_local(spec(&root, Some("worker")), stuck),
    )
    .await;
    assert!(started.is_err(), "the startup was still pending");
    let receipt = settle(manager.start_local(spec(&root, Some("worker")), prepare())).await.unwrap();
    assert_eq!(receipt.name, "worker");
    settle(manager.drain()).await.unwrap();
}

/// B5: concurrent startups asking for one sibling name: exactly one wins.
#[tokio::test]
async fn concurrent_siblings_cannot_share_a_name() {
    let (_host, manager, root) = setup(8, Some("done"));
    let (first, second) = tokio::join!(
        manager.start_local(spec(&root, Some("twin")), prepare()),
        manager.start_local(spec(&root, Some("twin")), prepare()),
    );
    assert_eq!([first.is_ok(), second.is_ok()].iter().filter(|ok| **ok).count(), 1);
}

/// B8: the result fold lives in the manager's owner scope, and another
/// owner disposing the child settles and frees the activation.
#[tokio::test]
async fn a_child_disposed_by_another_owner_settles_its_activation() {
    let (host, manager, root) = setup(8, None);
    let receipt = settle(manager.start_local(spec(&root, None), prepare())).await.unwrap();
    assert_eq!(manager.capacity_of(&root).unwrap().running, 1);
    host.agents.lock().unwrap().remove(&receipt.child_id);
    host.fake(&receipt.child_id).dispose_now();
    let _ = settle(receipt.result.wait()).await;
    settle(async {
        while manager.capacity_of(&root).unwrap().running != 0 {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

/// B7 (local-result.spec.ts): fold failures reach the result capture.
#[test]
fn fold_failures_reach_the_result_capture() {
    use super::activation::{capture_from, fold_local_result, Deferred, LocalState};
    use super::assistant_output::{final_assistant_output, AssistantOutputFold};
    use super::consumed_work::ConsumedWork;
    let state = |failure_at: Option<u64>| LocalState {
        output: AssistantOutputFold::new(),
        work: ConsumedWork::default(),
        output_failure: None,
        work_failure: None,
        failure_at,
        poke: Deferred::new(),
        omit_closing_text: false,
    };
    let by_stop_reason = json!({ "type": "agent/inbox/spliced", "data": { "target": "next-turn", "start": 0, "removedCount": 1, "outcome": "canceled" } });
    let by_output = json!({ "type": "assistant/attempt", "data": { "turn": 1, "step": 1 } });
    let answer = json!({ "type": "assistant/message", "data": { "stream": [], "message": { "content": [{ "type": "text", "text": "answer" }] } } });
    // No event: completed with no output.
    let result = capture_from(&state(None), None).unwrap();
    assert_eq!((result.output.len(), result.stop_reason), (0, StopReason::Completed));
    // The first stop-reason fold error is kept and rethrown (Node: TypeError).
    let mut subject = state(None);
    fold_local_result(&mut subject, &by_stop_reason);
    let first = subject.work_failure.clone();
    fold_local_result(&mut subject, &by_stop_reason);
    assert_eq!(subject.work_failure, first);
    let error = capture_from(&subject, None).err().unwrap();
    assert_eq!(error, Failure::Type("Cannot read properties of undefined (reading 'length')".into()));
    // Output keeps folding; a live failure skips the stop-reason failure.
    let mut subject = state(Some(0));
    fold_local_result(&mut subject, &by_stop_reason);
    fold_local_result(&mut subject, &answer);
    let result = capture_from(&subject, None).unwrap();
    assert_eq!(result.output, vec![json!({ "type": "text", "text": "answer" })]);
    assert_eq!(result.stop_reason, StopReason::Error);
    // The output fold error wins over the stop-reason fold error.
    let mut subject = state(None);
    for event in [&by_stop_reason, &by_output, &answer] {
        fold_local_result(&mut subject, event);
    }
    let expected = final_assistant_output([&by_stop_reason, &by_output, &answer]).err().unwrap();
    assert_eq!(expected, "stream is not iterable");
    assert_eq!(capture_from(&subject, None).err().unwrap(), Failure::Type(expected));
}

/// B3: the control package registers its native tools and identity.
#[tokio::test]
async fn the_control_plugin_registers_native_tools_and_identity() {
    use crate::plugin_host::registries::system_prompt::AssembleContext;
    let host = Arc::new(FakeHost::default());
    let runtime = SubagentRuntime::new(context(), Config::parse(&json!({})).unwrap(), host);
    let (ctx, tools, prompt) = plain_context_with(&runtime);
    let plugin = super::tool_plugins::plugin("@deepseek-ai/dsh-tool-subagent-control").unwrap();
    let fiber = ctx.plugin(plugin.clone(), json!({}), crate::plugin_host::context::Scope::default()).unwrap();
    let names: Vec<String> = tools.definitions().into_iter().map(|tool| tool.name).collect();
    // The registry lists definitions by name.
    assert_eq!(names, ["interrupt_agent", "list_agents", "send_message", "wait_agent"]);
    let assembly = prompt.assemble(&AssembleContext { agent: None, provider: "p".into(), model: "m".into() }).unwrap();
    assert!(assembly.contexts.iter().all(|context| context.name != "subagent:identity"));
    fiber.stop(&ctx);
    assert!(tools.definitions().is_empty());
    ctx.plugin(plugin, json!({ "interrupt": false }), crate::plugin_host::context::Scope::default()).unwrap();
    let names: Vec<String> = tools.definitions().into_iter().map(|tool| tool.name).collect();
    assert_eq!(names, ["list_agents", "send_message", "wait_agent"]);
}

/// B3: delegation tools mount with their provider and share one guidance.
#[tokio::test]
async fn delegation_tools_follow_their_providers_and_share_guidance() {
    use crate::plugin_host::registries::system_prompt::AssembleContext;
    let host = Arc::new(FakeHost::default());
    let runtime = SubagentRuntime::new(context(), Config::parse(&json!({})).unwrap(), host);
    let (ctx, tools, prompt) = plain_context_with(&runtime);
    let plugin = super::tool_plugins::plugin("@deepseek-ai/dsh-tool-subagent").unwrap();
    let scope = || crate::plugin_host::context::Scope::default();
    ctx.plugin(plugin.clone(), json!({ "provider": "spawn" }), scope()).unwrap();
    ctx.plugin(plugin, json!({ "provider": "fork", "toolName": "subagent_fork" }), scope()).unwrap();
    assert!(tools.definitions().is_empty());
    let spawn: Arc<dyn SubagentProvider> = Arc::new(SpawnInProcessProvider { name: "spawn".into() });
    let fork: Arc<dyn SubagentProvider> = Arc::new(ForkInProcessProvider { name: "fork".into() });
    runtime.register_provider(&ctx, spawn).unwrap();
    let fork_effect = runtime.register_provider(&ctx, fork).unwrap();
    let names: Vec<String> = tools.definitions().into_iter().map(|tool| tool.name).collect();
    assert_eq!(names, ["subagent", "subagent_fork"]);
    let assemble = || prompt.assemble(&AssembleContext { agent: None, provider: "p".into(), model: "m".into() }).unwrap();
    let guidance = assemble().sections.into_iter().find(|section| section.name == "tool:subagent").unwrap();
    assert_eq!(guidance.text, crate::plugins::captured::CATALOG["guidance"]["tool:subagent"]["text"].as_str().unwrap());
    assert_eq!(guidance.order, 2800.0);
    fork_effect.dispose();
    let names: Vec<String> = tools.definitions().into_iter().map(|tool| tool.name).collect();
    assert_eq!(names, ["subagent"]);
    let guidance = assemble().sections.into_iter().find(|section| section.name == "tool:subagent").unwrap();
    assert_eq!(guidance.text, guidance_text(&["subagent"], 8));
}

/// B12: a relative child directory resolves against the parent's ensured
/// working directory, never "/".
#[test]
fn child_directories_resolve_against_the_host_base() {
    use super::host_paths::{is_absolute, resolve};
    // An absolute base on each platform (`path.win32.resolve` gives a rooted
    // `/work` the current drive).
    #[cfg(unix)]
    let (work, sub) = ("/work", "/work/sub");
    #[cfg(windows)]
    let (work, sub) = (r"C:\work", r"C:\work\sub");
    assert!(is_absolute(work));
    assert_eq!(resolve(&[work, "sub"]), sub);
    assert_eq!(resolve(&[work, "."]), work);
}

/// B11: `agent/pre-step` rejects under an archived ancestor only.
#[test]
fn archived_ancestors_reject_only_under_a_registry() {
    use super::archive_admission::archived_ancestor;
    let ancestors = vec!["root".to_owned(), "mid".to_owned()];
    assert!(!archived_ancestor(&ancestors, None));
    assert!(!archived_ancestor(&ancestors, Some(&["other".to_owned()])));
    assert!(archived_ancestor(&ancestors, Some(&["mid".to_owned()])));
}

/// SHOULD-FIX: a present catalog view that is not an array fails the
/// listing instead of reading as an empty tree.
#[tokio::test]
async fn a_non_array_catalog_view_fails_the_listing() {
    use super::list_children::list_children;
    let host = Arc::new(FakeHost::default());
    *host.catalog_view.lock().unwrap() = Some(json!([]));
    assert!(list_children(host.as_ref(), "root-1", never()).await.ok().unwrap().is_empty());
    *host.catalog_view.lock().unwrap() = Some(Value::Null);
    let error: Failure = list_children(host.as_ref(), "root-1", never()).await.err().unwrap().into();
    assert_eq!(error.message(), "the subagentCatalog projection value is not iterable (null)");
}

// ---- sub2 ----

/// sub2 BLOCKER: a name is returned once. A late second release (the
/// reservation's Drop after an explicit release) must not delete another
/// creation's new claim on the same name.
#[test]
fn a_name_release_takes_effect_once() {
    use super::names::SiblingNameReservations;
    use std::collections::BTreeSet;
    let names = SiblingNameReservations::default();
    let none = BTreeSet::new();
    let first = names.reserve(7, &none, Some("twin")).unwrap();
    first.release();
    // Another creation claims the freed name before the first one drops.
    let second = names.reserve(7, &none, Some("twin")).unwrap();
    drop(first);
    let error = names.reserve(7, &none, Some("twin")).err().unwrap();
    assert_eq!(error.code, SubagentErrorCode::DuplicateAgentName);
    drop(second);
    assert!(names.reserve(7, &none, Some("twin")).is_ok());
}

/// sub2 SHOULD-FIX: a startup dropped after its capacity slot was reserved
/// returns the slot.
#[tokio::test]
async fn a_dropped_startup_returns_its_capacity_slot() {
    let (host, manager, root) = setup(1, Some("done"));
    host.stall_create.store(true, std::sync::atomic::Ordering::Relaxed);
    let started =
        tokio::time::timeout(std::time::Duration::from_millis(20), manager.start_local(spec(&root, None), prepare())).await;
    assert!(started.is_err(), "the startup was still pending");
    assert_eq!(manager.capacity_of(&root).unwrap().running, 0);
    host.stall_create.store(false, std::sync::atomic::Ordering::Relaxed);
    settle(manager.start_local(spec(&root, None), prepare())).await.unwrap();
}

/// A minimal spine handle for driving tool handlers.
struct TestHandle {
    id: String,
    ctx: crate::plugin_host::Context,
}

impl crate::plugin_host::registries::AgentHandle for TestHandle {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn header(&self) -> Value {
        json!({ "id": self.id })
    }
    fn cwd(&self) -> String {
        "/work".into()
    }
    fn context(&self) -> crate::plugin_host::Context {
        self.ctx.clone()
    }
    fn append(&self, _kind: &str, _data: Value, _sources: Option<Vec<u64>>, _surface: bool) -> Result<u64, String> {
        Err("read-only".into())
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(Vec::new())
    }
    fn inject(&self, _message: Value) -> Result<(), String> {
        Err("read-only".into())
    }
    fn event_at(&self, _seq: u64) -> Option<Arc<Value>> {
        None
    }
    fn snapshot_events(&self, _from: u64, _to: Option<u64>) -> Vec<Arc<Value>> {
        Vec::new()
    }
    fn status(&self) -> crate::plugin_host::registries::AgentStatusKind {
        crate::plugin_host::registries::AgentStatusKind::Idle
    }
}

fn invocation(name: &str, arguments: Value) -> crate::plugin_host::registries::tools::ToolInvocation {
    crate::plugin_host::registries::tools::ToolInvocation {
        agent: Arc::new(TestHandle { id: "root-1".into(), ctx: context() }),
        turn: 1,
        step: 1,
        call_id: "call-1".into(),
        name: name.into(),
        arguments,
        call_seq: 0,
        signal: never(),
    }
}

/// sub2 SHOULD-FIX and ask 4: `wait_agent` checks its timeout before the
/// root-call refusal, and failures carry their `{ name, code }` identity.
#[tokio::test]
async fn wait_agent_handler_checks_the_timeout_first_and_keeps_codes() {
    use super::tool_control::WaitAgent;
    use crate::plugin_host::registries::tools::{ToolErrorInfo, ToolHandler};
    let host = Arc::new(FakeHost::default());
    host.add_root("root-1");
    let wait = WaitAgent::new(host, never());
    let outcome = wait.execute(invocation("wait_agent", json!({ "timeout_ms": 5 }))).await;
    assert!(outcome.is_error);
    assert_eq!(outcome.content, vec![json!({ "type": "text", "text": "Error: timeout_ms must be an integer from 10000 through 3600000" })]);
    let failure = outcome.error.unwrap();
    assert_eq!(failure.info, Some(ToolErrorInfo { name: "AgentWaitError".into(), code: "WAIT_INVALID_TIMEOUT".into(), reason: None }));
    let outcome = wait.execute(invocation("wait_agent", json!({}))).await;
    let failure = outcome.error.unwrap();
    assert_eq!(failure.message, super::tool_control::WAIT_ROOT_CALL_UNAVAILABLE);
    assert_eq!(failure.info.unwrap().code, "WAIT_UNAVAILABLE");
}

/// Ask 4: successes carry their canonical value, failures their identity.
#[test]
fn tool_outcomes_carry_values_and_identities() {
    use super::error::SubagentError;
    use super::tool_control::{success, tool_failure};
    let outcome = success(vec![json!({ "type": "text", "text": "ok" })], None, json!({ "messageId": "m1" }));
    assert_eq!(outcome.value, Some(json!({ "messageId": "m1" })));
    assert!(!outcome.is_error);
    let error: Failure = SubagentError::new("no such agent", SubagentErrorCode::Unauthorized).into();
    let info = tool_failure(&error, false).error.unwrap().info.unwrap();
    assert_eq!((info.name.as_str(), info.code.as_str()), ("SubagentError", "UNAUTHORIZED"));
    assert_eq!(tool_failure(&Failure::ToolArgs(vec!["agent is required".into()]), false).error.unwrap().info.unwrap().code, "INVALID_ARGS");
    let aborted = tool_failure(&error, true);
    assert_eq!(aborted.content, vec![json!({ "type": "text", "text": "Error: tool call aborted" })]);
    assert_eq!(aborted.error.unwrap().info.unwrap().code, "ABORTED");
    assert!(tool_failure(&Failure::Other("plain".into()), false).error.unwrap().info.is_none());
}

/// ask 44 (partly): the `tools/execute` body reads `exec.rootCallId`, so a
/// nested call under the same root reports pending input once.
#[tokio::test]
async fn wait_agent_runs_at_tools_execute_with_the_root_call_id() {
    use super::tool_control::WaitAgent;
    use crate::plugin_host::registries::tools::ToolExecution;
    let host = Arc::new(FakeHost::default());
    let root = host.add_root("root-1");
    root.followup(json!({ "id": "m1", "role": "user", "content": [] })).unwrap();
    let wait = WaitAgent::new(host.clone(), never());
    let exec = |call_id: &str, timeout: u64| ToolExecution {
        agent: Some(Arc::new(TestHandle { id: "root-1".into(), ctx: context() })),
        parent: Some("program".into()),
        root_call_id: "root-call".into(),
        turn: 1,
        step: 1,
        call_id: call_id.into(),
        name: "wait_agent".into(),
        arguments: json!({ "timeout_ms": timeout }),
        call_seq: 0,
        signal: never(),
    };
    let outcome = wait.execute_in(&exec("inner-1", 10_000)).await;
    assert_eq!(outcome.content, vec![json!({ "type": "text", "text": "{\"timedOut\":false}" })]);
    assert_eq!(outcome.value, Some(json!({ "timedOut": false })));
    // A second nested call under the same root already reported m1.
    let pending = wait.wait_for(root.clone(), "root-call", std::time::Duration::from_millis(30), never()).await.unwrap();
    assert_eq!(pending, json!({ "timedOut": true }));
    let invalid = wait.execute_in(&exec("inner-2", 5)).await;
    assert_eq!(invalid.error.unwrap().info.unwrap().code, "WAIT_INVALID_TIMEOUT");
}

/// sub3 SHOULD-FIX: once the activation exists it owns its slot. A startup
/// dropped while its rollback disposal is still running keeps the slot
/// until that disposal returns it.
#[tokio::test]
async fn a_slot_stays_held_while_a_cancelled_rollback_disposes() {
    let (host, manager, root) = setup(2, Some("done"));
    host.refuse_child_listeners.store(true, std::sync::atomic::Ordering::Relaxed);
    host.stall_dispose.store(true, std::sync::atomic::Ordering::Relaxed);
    let started =
        tokio::time::timeout(std::time::Duration::from_millis(30), manager.start_local(spec(&root, None), prepare())).await;
    assert!(started.is_err(), "the startup was still in its rollback");
    assert_eq!(manager.capacity_of(&root).unwrap().running, 1);
}
