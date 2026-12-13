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
