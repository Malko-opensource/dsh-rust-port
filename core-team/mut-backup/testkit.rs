//! Test doubles for the Team packages: in-memory agents with scripted
//! flushes, and a subagent tree with scripted discovery.
use super::host::TeamTree;
use super::service::TeamService;
use crate::plugin_host::registries::{AgentHandle, AgentRef, AgentStatusKind, Signal};
use crate::plugin_host::{BoxFuture, Context, Plugin, Root, RootFacts};
use crate::plugins::subagent::error::{Failure, SubagentError, SubagentErrorCode};
use crate::plugins::subagent::interim_host::*;
use crate::plugins::subagent::types::{AgentOptions, ModelSelection};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot;

/// The expected data recorded from the original (expected/record.mjs).
pub fn recorded() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../expected/pure.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("recorded expectations")).unwrap()
}

/// A scripted `sessions.flush` outcome.
pub enum Flush {
    /// Settle with this result.
    Done(Result<bool, String>),
    /// Report entry, then wait for the release before flushing (`true`).
    Held { entered: oneshot::Sender<()>, release: oneshot::Receiver<()> },
}

pub struct FakeAgent {
    pub id: String,
    pub header: Value,
    pub events: Mutex<Vec<Arc<Value>>>,
    pub inherited: u64,
    pub flushes: Mutex<VecDeque<Flush>>,
    /// Number of flushes requested.
    pub flushed: Mutex<u64>,
    /// The agent scope (tool registrations land here).
    pub scope: Mutex<Option<Context>>,
}

impl FakeAgent {
    pub fn new(id: &str, header: Value, seed: Vec<Value>) -> Arc<Self> {
        let mut header = header;
        header["id"] = id.into();
        let inherited = seed.len() as u64;
        Arc::new(Self {
            id: id.into(),
            header,
            events: Mutex::new(
                seed.into_iter()
                    .enumerate()
                    .map(|(seq, mut event)| {
                        event["seq"] = seq.into();
                        Arc::new(event)
                    })
                    .collect(),
            ),
            inherited,
            flushes: Mutex::default(),
            flushed: Mutex::new(0),
            scope: Mutex::new(None),
        })
    }

    pub fn push(&self, kind: &str, data: Value) -> u64 {
        let mut events = self.events.lock().unwrap();
        let seq = events.len() as u64;
        events.push(Arc::new(json!({ "seq": seq, "time": seq, "type": kind, "data": data })));
        seq
    }

    /// Own events of one type.
    pub fn own(&self, kind: &str) -> Vec<Value> {
        self.events
            .lock()
            .unwrap()
            .iter()
            .skip(self.inherited as usize)
            .filter(|event| event["type"] == kind)
            .map(|event| event["data"].clone())
            .collect()
    }

    pub fn count(&self) -> u64 {
        self.events.lock().unwrap().len() as u64
    }

    pub fn all(&self) -> Vec<Arc<Value>> {
        self.events.lock().unwrap().clone()
    }

    pub fn script_flush(&self, flush: Flush) {
        self.flushes.lock().unwrap().push_back(flush);
    }

    /// Hold the next flush: returns (entered, release).
    pub fn hold_flush(&self) -> (oneshot::Receiver<()>, oneshot::Sender<()>) {
        let (entered_tx, entered) = oneshot::channel();
        let (release, release_rx) = oneshot::channel();
        self.script_flush(Flush::Held { entered: entered_tx, release: release_rx });
        (entered, release)
    }

    pub fn rc(self: &Arc<Self>) -> AgentRc {
        self.clone()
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
        Ok(self.push(kind, data))
    }
    fn is_idle(&self) -> bool {
        true
    }
    fn when_idle(&self) -> BoxFuture<'static, ()> {
        Box::pin(async {})
    }
    fn followup(&self, _message: Value) -> Result<(), Failure> {
        Err(Failure::Other("followup is outside these tests".into()))
    }
    fn steer(&self, _message: Value) -> Result<(), Failure> {
        Err(Failure::Other("steer is outside these tests".into()))
    }
    fn inject(&self, _message: Value) -> Result<(), Failure> {
        Err(Failure::Other("inject is outside these tests".into()))
    }
    fn cancel(&self, _kind: CancelKind, _keep_inbox: bool) -> Result<(), Failure> {
        Ok(())
    }
    fn inbox_pending(&self) -> Result<usize, Failure> {
        Ok(0)
    }
    fn run_maintenance(&self, task: MaintenanceTask) -> Result<BoxFuture<'static, Result<(), Failure>>, Failure> {
        Ok(task())
    }
    fn options(&self) -> Result<AgentOptions, Failure> {
        Ok(AgentOptions::default())
    }
    fn model_current(&self) -> Result<Option<ModelSelection>, Failure> {
        Ok(None)
    }
    fn model_select(&self, _selection: &ModelSelection) -> Result<(), Failure> {
        Ok(())
    }
    fn flush(&self) -> BoxFuture<'static, Result<bool, Failure>> {
        *self.flushed.lock().unwrap() += 1;
        let next = self.flushes.lock().unwrap().pop_front();
        Box::pin(async move {
            match next {
                None => Ok(true),
                Some(Flush::Done(result)) => result.map_err(Failure::Other),
                Some(Flush::Held { entered, release }) => {
                    let _ = entered.send(());
                    let _ = release.await;
                    Ok(true)
                }
            }
        })
    }
    fn is_active(&self) -> bool {
        true
    }
    fn on(&self, _event: AgentEvent, _listener: AgentListener) -> Result<Subscription, Failure> {
        Ok(Subscription::none())
    }
    fn next_step_ids(&self) -> Result<Vec<String>, Failure> {
        Ok(Vec::new())
    }
    fn policy_facts(&self) -> Result<PolicyFacts, Failure> {
        Ok(PolicyFacts::default())
    }
}

impl AgentHandle for FakeAgent {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn header(&self) -> Value {
        self.header.clone()
    }
    fn cwd(&self) -> String {
        "/work".into()
    }
    fn context(&self) -> Context {
        self.scope.lock().unwrap().clone().expect("fake agent scope")
    }
    fn append(&self, kind: &str, data: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        Ok(self.push(kind, data))
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(Vec::new())
    }
    fn inject(&self, _message: Value) -> Result<(), String> {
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
        AgentStatusKind::Idle
    }
}

/// One scripted `listDescendants` call.
pub enum Discovery {
    /// Report entry, then wait for the release before answering.
    Held { entered: oneshot::Sender<Option<bool>>, release: oneshot::Receiver<()> },
    Fail(String),
}

/// The subagent tree: live agents, children with their root and path.
#[derive(Default)]
pub struct FakeTree {
    pub live: Mutex<Vec<Arc<FakeAgent>>>,
    /// child id → (root id, catalog path, mode).
    pub children: Mutex<Vec<(String, String, Option<String>, &'static str)>>,
    /// Extra durable rows (historical or diagnostic) by root id.
    pub extra_rows: Mutex<Vec<(String, Value)>>,
    pub discoveries: Mutex<VecDeque<Discovery>>,
    pub discovery_calls: Mutex<u64>,
    /// A forced `rootOf` failure.
    pub root_failure: Mutex<Option<Failure>>,
}

fn unauthorized(message: &str) -> Failure {
    SubagentError::new(message, SubagentErrorCode::Unauthorized).into()
}

impl FakeTree {
    pub fn add(&self, agent: &Arc<FakeAgent>) {
        self.live.lock().unwrap().push(agent.clone());
    }

    pub fn dispose(&self, agent: &Arc<FakeAgent>) {
        self.live.lock().unwrap().retain(|live| !Arc::ptr_eq(live, agent));
    }

    /// A live continuable child of `root` named by `path`.
    pub fn child(&self, root: &Arc<FakeAgent>, id: &str, path: Option<&str>) -> Arc<FakeAgent> {
        let agent = FakeAgent::new(id, json!({ "origin": "subagent", "parentSession": root.id }), Vec::new());
        self.add(&agent);
        self.children.lock().unwrap().push((id.into(), root.id.clone(), path.map(str::to_owned), "continuable"));
        agent
    }

    fn is_live(&self, agent: &AgentRc) -> bool {
        self.live.lock().unwrap().iter().any(|live| same_agent(&live.rc(), agent))
    }

    fn live_by_id(&self, id: &str) -> Option<Arc<FakeAgent>> {
        self.live.lock().unwrap().iter().find(|live| live.id == id).cloned()
    }

    pub fn hold_discovery(&self) -> (oneshot::Receiver<Option<bool>>, oneshot::Sender<()>) {
        let (entered_tx, entered) = oneshot::channel();
        let (release, release_rx) = oneshot::channel();
        self.discoveries.lock().unwrap().push_back(Discovery::Held { entered: entered_tx, release: release_rx });
        (entered, release)
    }
}

impl TeamTree for FakeTree {
    fn caller(&self, agent: &AgentRef) -> AgentRc {
        let key = Arc::as_ptr(agent) as *const () as usize;
        let live = self.live.lock().unwrap().iter().find(|live| Arc::as_ptr(live) as *const () as usize == key).cloned();
        live.map(|agent| agent.rc()).unwrap_or_else(|| FakeAgent::new(&agent.id(), agent.header(), Vec::new()).rc())
    }
    fn root_of(&self, caller: &AgentRc) -> Result<AgentRc, Failure> {
        if let Some(failure) = self.root_failure.lock().unwrap().clone() {
            return Err(failure);
        }
        if !self.is_live(caller) {
            return Err(unauthorized("subagent tree access requires the exact live caller"));
        }
        let parent = self.children.lock().unwrap().iter().find(|(id, ..)| *id == caller.id()).map(|(_, root, ..)| root.clone());
        match parent {
            Some(root) => self.live_by_id(&root).map(|root| root.rc()).ok_or_else(|| unauthorized("agent has no active runtime owner")),
            None if caller.header()["origin"] == "subagent" => Err(unauthorized("agent has no active runtime owner")),
            None => Ok(caller.clone()),
        }
    }
    fn self_name(&self, agent: &AgentRc) -> Result<String, Failure> {
        let root = self.root_of(agent)?;
        if same_agent(&root, agent) {
            return Ok("lead".into());
        }
        let path = self.children.lock().unwrap().iter().find(|(id, ..)| *id == agent.id()).and_then(|(_, _, path, _)| path.clone());
        Ok(path.unwrap_or_else(|| agent.id()))
    }
    fn list_descendants(&self, root_id: &str, signal: Option<Signal>) -> BoxFuture<'static, Result<Vec<Value>, Failure>> {
        *self.discovery_calls.lock().unwrap() += 1;
        let mut rows: Vec<Value> = self
            .children
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, root, ..)| root == root_id)
            .map(|(id, _, path, mode)| {
                let mut row = json!({ "kind": "child", "id": id, "mode": mode });
                if let Some(path) = path {
                    row["path"] = path.clone().into();
                }
                row
            })
            .collect();
        rows.extend(self.extra_rows.lock().unwrap().iter().filter(|(root, _)| root == root_id).map(|(_, row)| row.clone()));
        let script = self.discoveries.lock().unwrap().pop_front();
        Box::pin(async move {
            match script {
                None => Ok(rows),
                Some(Discovery::Fail(message)) => Err(Failure::Other(message)),
                Some(Discovery::Held { entered, release }) => {
                    let _ = entered.send(signal.as_ref().map(|signal| *signal.borrow()));
                    let _ = release.await;
                    if signal.as_ref().is_some_and(|signal| *signal.borrow()) {
                        return Err(Failure::Aborted);
                    }
                    Ok(rows)
                }
            }
        })
    }
    fn resolve_name(&self, caller: &AgentRc, name: &str, _signal: Signal) -> BoxFuture<'static, Result<String, Failure>> {
        let resolved = self.root_of(caller).map(|root| {
            if name == "lead" {
                return root.id();
            }
            self.children
                .lock()
                .unwrap()
                .iter()
                .find(|(_, owner, path, _)| *owner == root.id() && path.as_deref() == Some(name))
                .map(|(id, ..)| id.clone())
                .unwrap_or_else(|| name.to_owned())
        });
        Box::pin(async move { resolved })
    }
}

/// A Team service over a fake tree with one root `team-root`.
pub struct Team {
    pub tree: Arc<FakeTree>,
    pub service: Arc<TeamService>,
    pub lead: Arc<FakeAgent>,
}

impl Team {
    pub fn new(max_tasks: u64, enabled: bool) -> Self {
        let tree = Arc::new(FakeTree::default());
        let lead = FakeAgent::new("team-root", json!({}), Vec::new());
        tree.add(&lead);
        let service = TeamService::new(tree.clone(), max_tasks, None);
        let team = Self { tree, service, lead };
        if enabled {
            team.lead.push("team/mode", json!({ "enabled": true }));
        }
        team
    }
}

/// A root context for registries and agent scopes.
pub fn root() -> Context {
    Root::new(RootFacts {
        home: "/home/.dsh".into(),
        cwd: "/work".into(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|spec| Some(format!("/pkg/{spec}"))),
    })
}

struct Empty;
impl Plugin for Empty {
    fn name(&self) -> &str {
        "agent-scope"
    }
    fn apply(&self, _ctx: &Context, _config: Value) -> Result<(), String> {
        Ok(())
    }
}

/// Give `agent` an agent scope below `ctx` (receiver = its id).
pub fn attach_scope(ctx: &Context, agent: &Arc<FakeAgent>) -> Arc<crate::plugin_host::Fiber> {
    let fiber = ctx
        .plugin(
            Arc::new(Empty),
            Value::Null,
            crate::plugin_host::context::Scope { receiver: Some(agent.id.clone()), ..Default::default() },
        )
        .unwrap();
    *agent.scope.lock().unwrap() = Some(ctx.for_fiber(fiber.clone()));
    fiber
}

pub fn code(result: &Result<impl std::fmt::Debug, super::error::TeamFailure>) -> Option<&'static str> {
    match result {
        Err(error) => error.team_code(),
        Ok(_) => None,
    }
}

pub async fn settle<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::time::timeout(std::time::Duration::from_secs(5), future).await.expect("settled in time")
}
