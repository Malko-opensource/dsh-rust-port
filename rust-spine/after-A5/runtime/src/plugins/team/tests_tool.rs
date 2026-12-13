//! The tool-agent-team package's spec (packages/team/tool-agent-team/tests/
//! tool-team.spec.ts) over the in-memory tree: per-agent tool sync, the
//! four tools through the host tool pipeline, and the guidance section.
use super::service::TeamService;
use super::testkit::*;
use super::testkit::Discovery;
use super::tool::*;
use super::types::*;
use crate::plugin_host::registries::system_prompt::{AssembleContext, SystemPrompt};
use crate::plugin_host::registries::tools::{ToolDefinition, Tools};
use crate::plugin_host::registries::{never, AgentRef, Signal};
use crate::plugin_host::{Context, Plugin};
use crate::plugins::agentflow::validate_args;
use crate::plugins::subagent::error::{Failure, SubagentError, SubagentErrorCode};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::watch;

struct Live(Arc<FakeTree>);

impl LiveAgents for Live {
    fn list(&self) -> Vec<AgentRef> {
        self.0.live.lock().unwrap().iter().map(|agent| agent.clone() as AgentRef).collect()
    }
    fn get(&self, id: &str) -> Option<AgentRef> {
        self.0.live.lock().unwrap().iter().find(|agent| agent.id == id).map(|agent| agent.clone() as AgentRef)
    }
}

struct Harness {
    ctx: Context,
    tools: Arc<Tools>,
    team: Team,
    set: Arc<TeamTools>,
    calls: std::sync::atomic::AtomicU64,
}

/// One settled call as recorded in the caller's log.
#[derive(Debug)]
struct Called {
    text: String,
    is_error: bool,
    info: Value,
}

impl Called {
    fn json(&self) -> Value {
        serde_json::from_str(&self.text).unwrap_or_else(|_| panic!("not JSON: {}", self.text))
    }
    fn code(&self) -> &str {
        self.info["code"].as_str().unwrap_or_default()
    }
}

impl Harness {
    fn new(enabled: bool) -> Self {
        let ctx = root();
        let tools = Tools::new();
        let team = Team::new(256, enabled);
        attach_scope(&ctx, &team.lead);
        let set = TeamTools::new(team.service.clone(), tools.clone(), Arc::new(Live(team.tree.clone())));
        set.sync_all(&|message| panic!("{message}"));
        Self { ctx, tools, team, set, calls: Default::default() }
    }

    fn child(&self, id: &str, path: Option<&str>) -> Arc<FakeAgent> {
        let child = self.team.tree.child(&self.team.lead, id, path);
        attach_scope(&self.ctx, &child);
        self.set.sync_started(&json!({ "id": id })).unwrap();
        child
    }

    fn service(&self) -> &Arc<TeamService> {
        &self.team.service
    }

    async fn exec_with(&self, agent: &Arc<FakeAgent>, name: &str, args: Value, signal: Signal) -> Called {
        let number = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let handle: AgentRef = agent.clone();
        let call = json!({ "id": format!("team-call-{number}"), "name": name, "arguments": args });
        settle(self.tools.execute(&handle, 1, 1, &[call], &signal)).await.unwrap();
        let result = agent.all().iter().rev().find(|event| event["type"] == "tool/result").unwrap().clone();
        let message = &result["data"]["message"];
        Called {
            text: message["content"].as_array().unwrap().iter().filter_map(|block| block["text"].as_str()).collect(),
            is_error: message["isError"] == true,
            info: result["data"]["error"].clone(),
        }
    }

    async fn exec(&self, agent: &Arc<FakeAgent>, name: &str, args: Value) -> Called {
        self.exec_with(agent, name, args, never()).await
    }

    fn visible(&self, agent: &Arc<FakeAgent>) -> Vec<String> {
        let mut names: Vec<String> = self
            .tools
            .definitions_for(&agent.id)
            .into_iter()
            .map(|tool| tool.name)
            .filter(|name| TEAM_TOOL_NAMES.contains(&name.as_str()))
            .collect();
        names.sort();
        names
    }

    fn policy(&self, agent: Option<&Arc<FakeAgent>>) -> Result<String, String> {
        self.set.policy(&AssembleContext {
            agent: agent.map(|agent| agent.clone() as AgentRef),
            provider: "mock".into(),
            model: "mock".into(),
        })
    }
}

fn all_tools() -> Vec<String> {
    let mut names: Vec<String> = TEAM_TOOL_NAMES.iter().map(|name| (*name).to_owned()).collect();
    names.sort();
    names
}

/// The declarations, output schemas, concurrency classes and guidance are
/// the original's (recorded through its `apply`).
#[test]
fn declarations_and_guidance_match_the_original() {
    let recorded = recorded();
    let ours = definitions();
    assert_eq!(ours.len(), 4);
    for (tool, expected) in ours.iter().zip(recorded["tools"].as_array().unwrap()) {
        assert_eq!(tool.name, expected["name"].as_str().unwrap());
        assert_eq!(tool.description, expected["description"].as_str().unwrap());
        assert_eq!(serde_json::to_string(&tool.parameters).unwrap(), serde_json::to_string(&expected["parameters"]).unwrap(), "{}", tool.name);
        assert_eq!(serde_json::to_string(&output_schema(&tool.name)).unwrap(), serde_json::to_string(&expected["output"]).unwrap(), "{}", tool.name);
        assert_eq!(is_concurrency_safe(&tool.name).map(Value::Bool).unwrap_or(Value::Null), expected["concurrencySafe"], "{}", tool.name);
        assert!(!tool.defer_loading);
    }
    let policy = &recorded["policy"];
    assert_eq!(policy["name"], "team:policy");
    assert_eq!(policy["text"].as_str().unwrap(), TEAM_POLICY);
    assert_eq!(policy["noAgent"], "");
    assert_eq!(policy["retirement"].as_str().unwrap(), TEAM_POLICY_RETIREMENT);
    assert_eq!(policy["order"].as_f64().unwrap(), crate::plugins::core::section_order("TEAM_POLICY").unwrap());
}

/// Argument validation reports the original's violations.
#[test]
fn argument_violations_match_the_original() {
    let recorded = recorded();
    let declared: Vec<ToolDefinition> = definitions();
    for case in recorded["args"].as_array().unwrap() {
        let tool = declared.iter().find(|tool| tool.name == case[0].as_str().unwrap()).unwrap();
        let expected: Vec<String> = serde_json::from_value(case[2].clone()).unwrap();
        assert_eq!(validate_args(&tool.parameters, &case[1]), expected, "{case}");
    }
}

/// "adds task tools and policy …", "switches tools and guidance for one tree
/// while preserving tasks and ordinary subagents".
#[tokio::test]
async fn tools_and_guidance_follow_the_tree_mode() {
    let h = Harness::new(false);
    let other = FakeAgent::new("other-root", json!({}), Vec::new());
    h.team.tree.add(&other);
    attach_scope(&h.ctx, &other);
    h.set.sync_all(&|message| panic!("{message}"));
    let child = h.child("ordinary-child", Some("agent-1"));
    for agent in [&h.team.lead, &child, &other] {
        assert!(h.visible(agent).is_empty());
        assert_eq!(h.policy(Some(agent)).unwrap(), "");
    }
    h.service().set_enabled(&h.team.lead.rc(), true, None).await.unwrap();
    // The `team/mode` session event syncs every live agent.
    h.set.sync_all(&|message| panic!("{message}"));
    for agent in [&h.team.lead, &child] {
        assert_eq!(h.visible(agent), all_tools());
        assert_eq!(h.policy(Some(agent)).unwrap(), TEAM_POLICY);
    }
    assert!(h.visible(&other).is_empty());
    assert!(h.tools.definitions().iter().all(|tool| !TEAM_TOOL_NAMES.contains(&tool.name.as_str())));
    let task = h.service().create_task(&child.rc(), CreateTaskRequest { subject: "shared".into(), description: "retained".into(), ..Default::default() }, None).await.unwrap();
    h.service().set_enabled(&h.team.lead.rc(), false, None).await.unwrap();
    h.set.sync_all(&|message| panic!("{message}"));
    for agent in [&h.team.lead, &child] {
        assert!(h.visible(agent).is_empty());
        assert_eq!(h.policy(Some(agent)).unwrap(), "");
    }
    // "keeps step declarations stable while calls follow the current mode":
    // a call after Team turned off no longer resolves.
    let unknown = h.exec(&h.team.lead, "team_task_list", json!({})).await;
    assert!(unknown.is_error);
    assert_eq!(unknown.code(), "UNKNOWN_TOOL");
    h.service().set_enabled(&h.team.lead.rc(), true, None).await.unwrap();
    h.set.sync_all(&|message| panic!("{message}"));
    assert_eq!(h.service().list_tasks(&h.team.lead.rc()).unwrap(), vec![task]);
    assert_eq!(h.set.installed(), ["ordinary-child", "team-root"]);
    // An agent that left the registry loses its registrations even while
    // its scope stays live.
    h.team.tree.dispose(&child);
    h.set.sync_all(&|message| panic!("{message}"));
    assert!(h.visible(&child).is_empty());
    assert_eq!(h.set.installed(), ["team-root"]);
    // Unloading withdraws every registration.
    h.set.clear();
    assert!(h.visible(&h.team.lead).is_empty() && h.visible(&child).is_empty());
    assert_eq!(h.policy(None).unwrap(), "");
}

/// "keeps Team tools absent while an orphaned subagent continues ordinary
/// work", "omits Team guidance when its root is unavailable", "fails Agent
/// creation when reading the Team mode fails for a reason other than an
/// unavailable root", "propagates unexpected identity lookup failures".
#[tokio::test]
async fn an_unavailable_root_hides_the_tools_and_other_failures_propagate() {
    let h = Harness::new(true);
    let orphan = FakeAgent::new("orphan", json!({ "origin": "subagent" }), Vec::new());
    h.team.tree.add(&orphan);
    attach_scope(&h.ctx, &orphan);
    let handle: AgentRef = orphan.clone();
    h.set.sync(&handle).unwrap();
    assert!(h.visible(&orphan).is_empty());
    assert_eq!(h.policy(Some(&orphan)).unwrap(), "");
    let unknown = h.exec(&orphan, "team_task_list", json!({})).await;
    assert!(unknown.text.contains("unknown tool"), "{unknown:?}");
    let failure: Failure = SubagentError::new("Team root data is unreadable", SubagentErrorCode::PersistenceUnavailable).into();
    *h.team.tree.root_failure.lock().unwrap() = Some(failure);
    let handle: AgentRef = h.team.lead.clone();
    assert_eq!(h.set.sync(&handle).unwrap_err(), "Team root data is unreadable");
    assert_eq!(h.policy(Some(&h.team.lead)).unwrap_err(), "Team root data is unreadable");
    let unavailable: Failure = SubagentError::new("Team root is unavailable", SubagentErrorCode::Unauthorized).into();
    *h.team.tree.root_failure.lock().unwrap() = Some(unavailable);
    assert_eq!(h.policy(Some(&h.team.lead)).unwrap(), "");
}

/// "adapts task CAS operations and waits to canonical JSON" and "accepts and
/// reports task owners by agent name".
#[tokio::test]
async fn results_are_compact_json_with_owner_names() {
    let h = Harness::new(true);
    let child = h.child("json-worker", Some("agent-1"));
    let created = h.exec(&h.team.lead, "team_task_create", json!({ "subject": "tool task", "description": "created through tool", "blocked_by": [], "write_scopes": ["src/team"] })).await;
    assert!(!created.is_error, "{created:?}");
    assert_eq!(created.text, serde_json::to_string(&created.json()).unwrap());
    assert_eq!(
        created.text,
        r#"{"id":"task-1","revision":1,"subject":"tool task","description":"created through tool","status":"pending","blockedBy":[],"writeScopes":["src/team"],"ready":true,"writeScopeWarnings":[]}"#
    );
    let listed = h.exec(&child, "team_task_list", json!({ "ready": true, "limit": 1 })).await;
    assert_eq!(listed.json()["tasks"][0]["id"], "task-1");
    let read = h.exec(&child, "team_task_get", json!({ "task_id": "task-1" })).await;
    assert_eq!(read.json()["revision"], 1);
    let claimed = h.exec(&child, "team_task_update", json!({ "task_id": "task-1", "expected_revision": 1, "action": "claim" })).await;
    assert_eq!(
        claimed.text,
        r#"{"id":"task-1","revision":2,"subject":"tool task","description":"created through tool","status":"in_progress","blockedBy":[],"writeScopes":["src/team"],"ready":false,"writeScopeWarnings":[],"owner":"agent-1"}"#
    );
    let stale = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": "task-1", "expected_revision": 1, "action": "delete" })).await;
    assert!(stale.is_error);
    assert_eq!(stale.text, "Error: stale team task \"task-1\" revision 1; current revision is 2");
    assert_eq!(stale.info, json!({ "name": "TeamError", "code": "TEAM_TASK_STALE_REVISION" }));
    // Reassignment by agent name; the model sees the name, never the id.
    let task = h.service().create_task(&h.team.lead.rc(), CreateTaskRequest { subject: "work".into(), description: "assign by name".into(), ..Default::default() }, None).await.unwrap();
    let reassigned = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": task.id, "expected_revision": 1, "action": "reassign", "owner": "agent-1" })).await;
    let value = reassigned.json();
    assert_eq!(value["owner"], "agent-1");
    assert!(value.get("ownerId").is_none() && value.get("ownerName").is_none());
    let saved = h.service().get_task(&h.team.lead.rc(), &task.id).unwrap();
    assert_eq!((saved.owner_id.as_deref(), saved.owner_name.as_deref()), (Some("json-worker"), Some("agent-1")));
    let by_name = h.exec(&h.team.lead, "team_task_list", json!({ "owner": "agent-1" })).await.json();
    assert_eq!(by_name["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(h.exec(&h.team.lead, "team_task_list", json!({ "owner": "lead" })).await.json(), json!({ "tasks": [] }));
    assert_eq!(h.exec(&h.team.lead, "team_task_get", json!({ "task_id": task.id })).await.json()["owner"], "agent-1");
}

/// "reports why a claim is blocked without changing the task revision".
#[tokio::test]
async fn blocked_claims_report_their_reason() {
    let h = Harness::new(true);
    let lead = h.team.lead.rc();
    let blocker = h.service().create_task(&lead, CreateTaskRequest { subject: "blocker".into(), description: "blocker".into(), ..Default::default() }, None).await.unwrap();
    let task = h
        .service()
        .create_task(&lead, CreateTaskRequest { subject: "dependent".into(), description: "dependent".into(), blocked_by: Some(vec![blocker.id.clone()]), ..Default::default() }, None)
        .await
        .unwrap();
    let blocked = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": task.id, "expected_revision": task.revision, "action": "claim" })).await;
    assert!(blocked.is_error);
    assert_eq!(blocked.info, json!({ "name": "TeamError", "code": "TEAM_TASK_BLOCKED" }));
    assert!(blocked.text.contains("has unfinished dependencies; complete them before claiming"));
    assert_eq!(h.service().get_task(&lead, &task.id).unwrap().revision, task.revision);
    for action in [TaskAction::Claim, TaskAction::Complete] {
        let current = h.service().get_task(&lead, &blocker.id).unwrap();
        let updated = h.service().update_task(&lead, UpdateTaskRequest::new(current.id.clone(), current.revision, action), None).await.unwrap();
        let rejected = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": blocker.id, "expected_revision": updated.revision, "action": "claim" })).await;
        assert_eq!(rejected.info, json!({ "name": "TeamError", "code": "TEAM_TASK_BLOCKED" }));
        assert!(rejected.text.contains(&format!("is {}; claim requires pending", updated.status.as_str())), "{}", rejected.text);
        assert_eq!(h.service().get_task(&lead, &blocker.id).unwrap().revision, updated.revision);
    }
}

/// "keeps omitted write scopes and clears explicit empty scopes on edit".
#[tokio::test]
async fn edits_keep_omitted_scopes_and_clear_empty_ones() {
    let h = Harness::new(true);
    let task = h
        .service()
        .create_task(&h.team.lead.rc(), CreateTaskRequest { subject: "Draft".into(), description: "Task to edit".into(), write_scopes: Some(vec!["src/team".into()]), ..Default::default() }, None)
        .await
        .unwrap();
    let edited = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": task.id, "expected_revision": task.revision, "action": "edit", "subject": "Edited" })).await;
    assert!(!edited.is_error, "{edited:?}");
    assert_eq!((edited.json()["subject"].clone(), edited.json()["writeScopes"].clone()), (json!("Edited"), json!(["src/team"])));
    let cleared = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": task.id, "expected_revision": edited.json()["revision"], "action": "edit", "write_scopes": [] })).await;
    assert_eq!(cleared.json()["writeScopes"], json!([]));
}

/// "adapts optional task filters, mutations, pagination, and default
/// waiting" and "distinguishes an agent named unowned from tasks without an owner".
#[tokio::test]
async fn filters_pagination_and_argument_errors() {
    let h = Harness::new(true);
    h.child("worker", Some("unowned"));
    let first = h.exec(&h.team.lead, "team_task_create", json!({ "subject": "first", "description": "first task" })).await.json();
    let second = h.exec(&h.team.lead, "team_task_create", json!({ "subject": "second", "description": "second task" })).await.json();
    let claim = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": first["id"], "expected_revision": first["revision"], "action": "claim" })).await.json();
    let page = h.exec(&h.team.lead, "team_task_list", json!({ "status": "in_progress", "owner": "team-root", "cursor": 0, "limit": 1 })).await.json();
    assert_eq!(page["tasks"][0]["id"], first["id"]);
    let unowned = h.exec(&h.team.lead, "team_task_list", json!({ "unowned": true, "limit": 1 })).await.json();
    assert_eq!(unowned["tasks"][0]["id"], second["id"]);
    assert_eq!(h.exec(&h.team.lead, "team_task_list", json!({ "cursor": 0, "limit": 1 })).await.json()["nextCursor"], 1);
    assert!(h.exec(&h.team.lead, "team_task_list", json!({ "cursor": 1 })).await.json().get("nextCursor").is_none());
    for (args, message) in [
        (json!({ "cursor": -1 }), "Error: invalid arguments: cursor must be a non-negative safe integer"),
        (json!({ "limit": 101 }), "Error: invalid arguments: limit must be an integer from 1 through 100"),
        (json!({ "limit": 0 }), "Error: invalid arguments: limit must be an integer from 1 through 100"),
        (json!({ "owner": "unowned", "unowned": true }), "Error: invalid arguments: owner and unowned filters cannot be combined"),
        (json!({ "status": "deleted" }), "Error: invalid arguments: \"status\" must be one of [\"pending\",\"in_progress\",\"completed\"]"),
    ] {
        let rejected = h.exec(&h.team.lead, "team_task_list", args).await;
        assert!(rejected.is_error);
        assert_eq!(rejected.text, message);
        assert_eq!(rejected.info, json!({ "name": "ToolArgsError", "code": "INVALID_ARGS" }));
    }
    let edited = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": first["id"], "expected_revision": claim["revision"], "action": "edit", "subject": "edited", "description": "edited description", "write_scopes": ["src/team"] })).await.json();
    let dependency = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": first["id"], "expected_revision": edited["revision"], "action": "set_dependencies", "blocked_by": [second["id"]] })).await;
    assert!(!dependency.is_error, "{dependency:?}");
    let reassign = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": first["id"], "expected_revision": dependency.json()["revision"], "action": "reassign", "owner": "unowned" })).await;
    assert!(reassign.is_error);
    // The agent named `unowned` is an owner filter, not the unowned filter.
    let assign = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": second["id"], "expected_revision": 1, "action": "reassign", "owner": "unowned" })).await;
    assert!(!assign.is_error, "{assign:?}");
    assert_eq!(h.exec(&h.team.lead, "team_task_list", json!({ "owner": "unowned" })).await.json()["tasks"][0]["id"], second["id"]);
    let owned = h.exec(&h.team.lead, "team_task_list", json!({ "unowned": false })).await.json();
    assert_eq!(owned["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(h.exec(&h.team.lead, "team_task_list", json!({ "unowned": true })).await.json(), json!({ "tasks": [] }));
}

/// "reads and edits saved owner names without traversing descendant
/// Sessions", "names a historical task owner by its Session id", "edits a
/// task whose historical owner is outside the readable catalogs".
#[tokio::test]
async fn saved_owner_names_need_no_discovery() {
    let h = Harness::new(true);
    let created = h.service().create_task(&h.team.lead.rc(), CreateTaskRequest { subject: "Review".into(), description: "Saved ownership".into(), ..Default::default() }, None).await.unwrap();
    h.team.lead.push("team/task", json!({ "version": 2, "teamId": "team-root", "task": { "id": created.id, "revision": 2, "subject": "Review", "description": "Saved ownership", "status": "pending", "blockedBy": [], "writeScopes": [], "ownerId": "cold-worker", "ownerName": "reviewer/checker" } }));
    h.team.tree.discoveries.lock().unwrap().push_back(Discovery::Fail("catalog unavailable".into()));
    assert_eq!(h.exec(&h.team.lead, "team_task_get", json!({ "task_id": created.id })).await.json()["owner"], "reviewer/checker");
    assert_eq!(h.exec(&h.team.lead, "team_task_list", json!({})).await.json()["tasks"][0]["owner"], "reviewer/checker");
    let edited = h.exec(&h.team.lead, "team_task_update", json!({ "task_id": created.id, "expected_revision": 2, "action": "edit", "subject": "Edited" })).await;
    assert!(!edited.is_error, "{edited:?}");
    assert_eq!((edited.json()["subject"].clone(), edited.json()["owner"].clone()), (json!("Edited"), json!("reviewer/checker")));
    assert_eq!(*h.team.tree.discovery_calls.lock().unwrap(), 0);
    // A historical owner without a name is named by its Session id.
    h.team.lead.push("team/task", json!({ "version": 2, "teamId": "team-root", "task": { "id": created.id, "revision": 4, "subject": "Edited", "description": "Saved ownership", "status": "pending", "blockedBy": [], "writeScopes": [], "ownerId": "missing-worker" } }));
    assert_eq!(h.exec(&h.team.lead, "team_task_get", json!({ "task_id": created.id })).await.json()["owner"], "missing-worker");
}

/// "cancels reassignment without appending when discovery observes cancellation".
#[tokio::test]
async fn a_cancelled_reassignment_appends_nothing() {
    let h = Harness::new(true);
    h.child("worker", Some("agent-1"));
    let task = h.service().create_task(&h.team.lead.rc(), CreateTaskRequest { subject: "work".into(), description: "assign work".into(), ..Default::default() }, None).await.unwrap();
    let (entered, release) = h.team.tree.hold_discovery();
    let (abort, signal) = watch::channel(false);
    let exec = h.exec_with(&h.team.lead, "team_task_update", json!({ "task_id": task.id, "expected_revision": 1, "action": "reassign", "owner": "worker" }), signal);
    let observer = async {
        // Discovery received the call's signal.
        assert_eq!(settle(entered).await.unwrap(), Some(false));
        abort.send_replace(true);
        release.send(()).unwrap();
    };
    let (result, ()) = tokio::join!(exec, observer);
    assert!(result.is_error);
    assert_eq!(h.service().get_task(&h.team.lead.rc(), &task.id).unwrap(), task);
    assert_eq!(h.team.lead.own("team/task").len(), 1);
}

/// "applies directly without configuration and rejects removed configuration
/// keys" and "rolls back plugin registrations after a global tool collision".
#[test]
fn removed_keys_and_global_collisions_fail_the_plugin() {
    let ctx = root();
    for key in ["interrupt", "freshProvider", "forkProvider"] {
        let error = ToolAgentTeamPlugin.apply(&ctx, json!({ key: "x" })).unwrap_err();
        assert_eq!(error, format!("tool-agent-team: {key} is no longer supported; create teammates with a subagent tool"));
    }
    let team = Team::new(256, true);
    let tools = Tools::new();
    ctx.provide("agentTeams", team.service.clone(), None).unwrap();
    ctx.provide("tools", tools.clone(), None).unwrap();
    ctx.provide("systemPrompt", SystemPrompt::new(), None).unwrap();
    tools
        .register(&ctx, ToolDefinition { name: "team_task_create".into(), description: "intentional collision".into(), parameters: json!({ "type": "object", "properties": {} }), defer_loading: false }, None)
        .unwrap();
    let error = ToolAgentTeamPlugin.apply(&ctx, Value::Null).unwrap_err();
    assert!(error.starts_with("tool \"team_task_create\" has several definitions"), "{error}");
    assert!(error.contains("\"intentional collision\""), "{error}");
    assert_eq!(ToolAgentTeamPlugin.inject().required, ["agentTeams", "subagents", "tools", "systemPrompt", "agents"]);
    assert_eq!(ToolAgentTeamPlugin.name(), "@deepseek-ai/dsh-tool-agent-team");
}
