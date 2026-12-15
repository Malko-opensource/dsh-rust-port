//! Both packages mounted on the real host: the agent loop, JSONL
//! persistence, the session-projection registry, the tools pipeline, the
//! system prompt and the ported subagent runtime.
use super::service::TeamService;
use super::tool::TEAM_TOOL_NAMES;
use crate::plugin_host::context::Scope;
use crate::plugin_host::registries::system_prompt::{AssembleContext, SystemPrompt};
use crate::plugin_host::registries::tools::Tools;
use crate::plugin_host::registries::{never, AgentRef};
use crate::plugin_host::{Context, FiberState, Plugin, Root, RootFacts};
use crate::plugins::agent_loop::Agents;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

struct Host {
    ctx: Context,
    dir: tempfile::TempDir,
}

fn package(name: &str) -> Arc<dyn Plugin> {
    crate::plugins::core::plugin(name)
        .or_else(|| crate::plugins::agent_loop::plugin(name))
        .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
        .or_else(|| crate::plugins::subagent::plugin(name))
        .or_else(|| super::plugin(name))
        .unwrap_or_else(|| panic!("no plugin {name}"))
}

fn host(team: Value) -> Host {
    let dir = crate::plugins::context::testkit::scratch("team-host-");
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: dir.path().to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let sessions = dir.path().join("sessions").to_string_lossy().into_owned();
    let host = Host { ctx, dir };
    for (name, config) in [
        ("@deepseek-ai/dsh-session-persistence-jsonl", json!({ "root": sessions, "compression": "none" })),
        ("@deepseek-ai/dsh-llm", json!({})),
        ("@deepseek-ai/dsh-agent", json!({})),
        ("@deepseek-ai/dsh-agent-loop", json!({})),
        ("@deepseek-ai/dsh-system-prompt", json!({})),
        ("@deepseek-ai/dsh-tools", json!({})),
        ("@deepseek-ai/dsh-session-projection", json!({})),
    ] {
        host.mount(name, config);
    }
    // The subagent runtime only needs the service to exist here.
    host.ctx.provide("workingDirectory", Arc::new(()), None).unwrap();
    host.mount("@deepseek-ai/dsh-subagent", json!({}));
    host.mount("@deepseek-ai/dsh-agent-team", team);
    host.mount("@deepseek-ai/dsh-tool-agent-team", json!({}));
    host
}

impl Host {
    fn mount(&self, name: &str, config: Value) -> Arc<crate::plugin_host::Fiber> {
        let fiber = self.ctx.plugin(package(name), config, Scope::default()).unwrap();
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
        fiber
    }

    async fn create(&self, id: &str) -> AgentRef {
        let agents = self.ctx.get::<Agents>("agents").unwrap();
        let cwd = self.dir.path().to_string_lossy().into_owned();
        agents.create(id, &cwd, "mock", "mock").await.unwrap() as AgentRef
    }

    fn team_tools(&self, agent: &AgentRef) -> Vec<String> {
        let mut names: Vec<String> = self
            .ctx
            .get::<Tools>("tools")
            .unwrap()
            .definitions_for(&agent.id())
            .into_iter()
            .map(|tool| tool.name)
            .filter(|name| TEAM_TOOL_NAMES.contains(&name.as_str()))
            .collect();
        names.sort();
        names
    }

    fn policy(&self, agent: &AgentRef) -> bool {
        let prompt = self.ctx.get::<SystemPrompt>("systemPrompt").unwrap();
        let assembly = prompt
            .assemble(&AssembleContext { agent: Some(agent.clone()), provider: "mock".into(), model: "mock".into() })
            .unwrap();
        assembly.sections.iter().any(|section| section.name == "team:policy" && section.text.contains("Agent Teams is available"))
    }

    async fn call(&self, agent: &AgentRef, name: &str, arguments: Value) -> Value {
        let tools = self.ctx.get::<Tools>("tools").unwrap();
        let call = json!({ "id": format!("call-{}", agent.seq()), "name": name, "arguments": arguments });
        tools.execute(agent, 1, 1, &[call], &never()).await.unwrap();
        let events = agent.snapshot_events(0, None);
        events.iter().rev().find(|event| event["type"] == "tool/result").unwrap()["data"].clone()
    }
}

fn kinds(agent: &AgentRef, kind: &str) -> Vec<Value> {
    agent.snapshot_events(0, None).iter().filter(|event| event["type"] == kind).map(|event| event["data"].clone()).collect()
}

/// The Remote `agentTeams/setEnabled` switches one root's tools and
/// guidance; the task tools run through the real pipeline and commit to
/// the Lead's persisted log.
#[tokio::test]
async fn mounted_packages_serve_a_real_root() {
    let host = host(json!({}));
    let lead = host.create("team-root").await;
    let service = host.ctx.get::<TeamService>("agentTeams").unwrap();
    let bridge = host.ctx.bridge("agentTeams").unwrap();
    let rc = service.tree().caller(&lead);
    assert!(!service.is_enabled(&rc).unwrap());
    assert!(host.team_tools(&lead).is_empty());
    assert!(!host.policy(&lead));
    assert_eq!(bridge.call(host.ctx.clone(), "setEnabled".into(), vec![json!("team-root"), json!(true)]).await, Ok(Value::Null));
    assert_eq!(kinds(&lead, "team/mode"), vec![json!({ "enabled": true })]);
    let mut all: Vec<String> = TEAM_TOOL_NAMES.iter().map(|name| (*name).to_owned()).collect();
    all.sort();
    assert_eq!(host.team_tools(&lead), all);
    assert!(host.policy(&lead));
    let created = host.call(&lead, "team_task_create", json!({ "subject": "s", "description": "d" })).await;
    assert_eq!(created["message"]["isError"], false, "{created}");
    assert_eq!(
        created["message"]["content"][0]["text"],
        r#"{"id":"task-1","revision":1,"subject":"s","description":"d","status":"pending","blockedBy":[],"writeScopes":[],"ready":true,"writeScopeWarnings":[]}"#
    );
    let claimed = host.call(&lead, "team_task_update", json!({ "task_id": "task-1", "expected_revision": 1, "action": "claim" })).await;
    assert!(claimed["message"]["content"][0]["text"].as_str().unwrap().ends_with(r#""owner":"lead"}"#), "{claimed}");
    assert_eq!(kinds(&lead, "team/task").len(), 2);
    let listed = bridge.call(host.ctx.clone(), "listTasks".into(), vec![json!("team-root")]).await.unwrap();
    assert_eq!(listed[0]["ownerName"], "lead");
    // A second root keeps its own mode.
    let other = host.create("other-root").await;
    assert!(host.team_tools(&other).is_empty());
    assert_eq!(bridge.call(host.ctx.clone(), "setEnabled".into(), vec![json!("team-root"), json!(false)]).await, Ok(Value::Null));
    assert!(host.team_tools(&lead).is_empty());
    assert!(!host.policy(&lead));
    let unknown = host.call(&lead, "team_task_list", json!({})).await;
    assert_eq!(unknown["error"]["code"], "UNKNOWN_TOOL");
}

/// `defaultEnabled`: a new root is enabled while it is announced, and its
/// tools are installed before its first step.
#[tokio::test]
async fn default_enabled_roots_start_in_team_mode() {
    let host = host(json!({ "defaultEnabled": true }));
    let lead = host.create("team-root").await;
    assert_eq!(kinds(&lead, "team/mode"), vec![json!({ "enabled": true })]);
    assert_eq!(host.team_tools(&lead).len(), 4);
    assert!(host.policy(&lead));
}

/// The Remote `agentTeams/setEnabled` through the gateway route a host
/// serves itself: exact arguments, codec checks, the `agent` lookup, then
/// the service's bridge.
#[tokio::test]
async fn the_gateway_routes_set_enabled_to_the_service() {
    use crate::plugin_host::gateway;
    let host = host(json!({}));
    let lead = host.create("team-root").await;
    let endpoint = "agentTeams/setEnabled";
    assert!(gateway::serves(endpoint));
    let called = gateway::call(&host.ctx, endpoint, &json!({ "agentId": "team-root", "enabled": true })).await;
    assert_eq!(called, Ok(None));
    assert_eq!(gateway::success_packet(None).to_string(), r#"{"ok":true}"#, "a void result has no value");
    assert_eq!(gateway::success_packet(Some(json!(null))).to_string(), r#"{"ok":true,"value":null}"#);
    assert_eq!(kinds(&lead, "team/mode"), vec![json!({ "enabled": true })]);
    assert_eq!(host.team_tools(&lead).len(), 4);
    let failure = |args: Value| {
        let ctx = host.ctx.clone();
        async move { gateway::call(&ctx, endpoint, &args).await.unwrap_err() }
    };
    let missing = failure(json!({ "agentId": "nobody", "enabled": false })).await;
    assert_eq!(missing.code, "gateway/lookup-not-found");
    assert_eq!(
        missing.message,
        "typert gateway: agentTeams/setEnabled: lookup provider \"agent\" did not resolve the requested identity"
    );
    assert_eq!(missing.details, json!({ "endpoint": endpoint, "field": "agentId" }));
    let fields = failure(json!({ "enabled": false, "extra": 1 })).await;
    assert_eq!(fields.code, "gateway/arguments-invalid");
    assert_eq!(
        fields.message,
        "typert gateway: agentTeams/setEnabled: args fields do not match the descriptor: missing \"agentId\"; unexpected \"extra\""
    );
    assert_eq!(fields.details, json!({ "endpoint": endpoint }));
    let invalid = failure(json!({ "agentId": "team-root", "enabled": "yes" })).await;
    assert_eq!(invalid.code, "gateway/input-invalid");
    assert_eq!(invalid.details, json!({ "endpoint": endpoint, "field": "enabled" }));
    let id = failure(json!({ "agentId": 7, "enabled": true })).await;
    assert_eq!((id.code.as_str(), id.details["field"].as_str()), ("gateway/input-invalid", Some("agentId")));
    assert_eq!(failure(json!([])).await.code, "gateway/arguments-invalid");
    let other = gateway::call(&host.ctx, "agentTeams/listTasks", &json!({})).await.unwrap_err();
    assert_eq!(other.code, "gateway/invocation-unavailable");
    assert_eq!(kinds(&lead, "team/mode").len(), 1, "no failed call appended");
}

struct Catalogs(HashMap<String, Value>);

impl crate::plugins::subagent::interim_host::ObserveSession for Catalogs {
    fn observe(
        &self,
        id: &str,
        _signal: crate::plugin_host::registries::Signal,
    ) -> crate::plugin_host::BoxFuture<
        'static,
        Result<crate::plugins::subagent::interim_host::Observation, crate::plugins::subagent::interim_host::QueryFailure>,
    > {
        use crate::plugins::subagent::interim_host::{Observation, QueryFailure};
        let catalog = self.0.get(id).cloned();
        Box::pin(async move {
            let catalog = catalog.ok_or(QueryFailure { code: Some("SESSION_QUERY_NOT_FOUND".into()), message: "missing".into() })?;
            let mut values = serde_json::Map::new();
            values.insert("subagentCatalog".into(), catalog);
            Ok(Observation { header: json!({}), events: Vec::new(), inherited_event_count: 0, projections: Some(values) })
        })
    }
}

/// `listDescendants` reads the spine's Session store (`sessionPersistence`)
/// for each child's activity, and `ctx.sessions.flush` reaches a spine
/// agent's own Session.
#[tokio::test]
async fn descendants_list_through_the_session_store_and_agents_flush() {
    use crate::plugins::subagent::interim_host::SessionQueryService;
    let host = host(json!({}));
    let lead = host.create("team-root").await;
    let child = json!({ "id": "child-1", "name": "worker", "mode": "continuable", "createdAt": 1 });
    let catalogs = HashMap::from([
        ("team-root".to_owned(), json!([child])),
        ("child-1".to_owned(), json!([])),
    ]);
    host.ctx.provide("sessionQuery", Arc::new(SessionQueryService(Arc::new(Catalogs(catalogs)))), None).unwrap();
    let service = host.ctx.get::<TeamService>("agentTeams").unwrap();
    let rows = service.tree().list_descendants("team-root", None).await.unwrap();
    assert_eq!(
        rows,
        vec![json!({ "id": "child-1", "name": "worker", "mode": "continuable", "kind": "child", "parentId": "team-root",
            "depth": 1, "path": "worker", "activity": "inactive", "hasChildren": false })]
    );
    // A live Session under the child's id is `running`.
    let _live = host.create("child-1").await;
    let rows = service.tree().list_descendants("team-root", None).await.unwrap();
    assert_eq!(rows[0]["activity"], "running");
    let rc = service.tree().caller(&lead);
    assert_eq!(rc.flush().await.map_err(|error| error.message()), Ok(true));
}
