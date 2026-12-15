//! Ports of packages/interaction/tool-ask-user/tests/tool-ask-user.spec.ts and
//! packages/extensions/tool-cordis/tests/tool.spec.ts, plus the registry
//! behaviour of cordis-host-runner's inspect-registry.ts. Expected data is
//! recorded from the pinned original (core-ask-cordis/record/tools.record.ts):
//! testdata/expected.json.
use super::ask_user::{resolve_config, Mode, PENDING_NOTICE};
use super::inspect::{
    CordisInspectQuery, CordisInspectRegistry, HostInspectProvider, InspectFailure, QueryContext, Resolution,
};
use crate::plugin_host::context::Scope;
use crate::plugin_host::registries::agents::AgentOptions;
use crate::plugin_host::registries::tools::{ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::registries::{AgentHandle, AgentRef, AgentStatusKind, Signal};
use crate::plugin_host::{BoxFuture, Context, Event, FiberState, Root, RootFacts};
use crate::plugin_host::fiber::{Fiber, Plugin};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::plugins::permissions::user_questions::{
    AskUserQuestionAnswer, AskUserQuestionAnswerItem, AskUserQuestionItem, AskUserQuestionOption,
    AskUserQuestionRequest, QuestionError, QuestionWait, UserQuestionRequestEvent,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

fn expected() -> Value {
    serde_json::from_str(include_str!("testdata/expected.json")).unwrap()
}

fn root(home: &std::path::Path) -> Context {
    Root::new(RootFacts {
        home: home.to_path_buf(),
        cwd: "/process/cwd".into(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    })
}

fn package(name: &str) -> Arc<dyn Plugin> {
    super::plugin(name)
        .or_else(|| crate::plugins::permissions::plugin(name))
        .or_else(|| crate::plugins::core::plugin(name))
        .or_else(|| crate::plugins::agent_loop::plugin(name))
        .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
        .unwrap_or_else(|| panic!("no plugin {name}"))
}

fn mount(ctx: &Context, name: &str, config: Value) -> Arc<Fiber> {
    let fiber = ctx.plugin(package(name), config, Scope::default()).expect("plugin");
    assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
    fiber
}

fn never() -> Signal {
    let (sender, signal) = watch::channel(false);
    std::mem::forget(sender);
    signal
}

/// The model-facing projection of one registered tool, and its handler.
fn described(ctx: &Context, name: &str, probes: &Value) -> Value {
    let tools = ctx.get::<Tools>("tools").unwrap();
    let entry = tools.entry_for(name, None).unwrap().expect("registered");
    let handler = entry.handler.clone().unwrap();
    let probes = probes.as_array().unwrap();
    json!({
        "schema": entry.definition.to_json(),
        "output": handler.output_schema(),
        "cards": probes.iter().map(|args| json!({ "args": args, "card": handler.present_call(args) })).collect::<Vec<_>>(),
        "safe": probes.iter().map(|args| handler.is_concurrency_safe(args)).collect::<Vec<_>>(),
    })
}

/// The recorded counterpart of [`described`] (an undeclared
/// `isConcurrencySafe` is `false`).
fn recorded(entry: &Value) -> Value {
    json!({
        "schema": entry["schema"],
        "output": entry["output"],
        "cards": entry["cards"],
        "safe": entry["concurrencySafe"].as_array().unwrap().iter().map(|probe| probe["safe"] == true).collect::<Vec<_>>(),
    })
}

fn probes(entry: &Value) -> Value {
    Value::Array(entry["cards"].as_array().unwrap().iter().map(|card| card["args"].clone()).collect())
}

// ------------------------------------------------------------ tool-ask-user

struct AskHost {
    ctx: Context,
    _dir: tempfile::TempDir,
    tool: Arc<Fiber>,
}

fn ask_host(config: Value) -> AskHost {
    let dir = tempfile::Builder::new().prefix("ask-cordis-test-").tempdir().unwrap();
    let ctx = root(dir.path());
    let sessions = dir.path().join("sessions").to_string_lossy().into_owned();
    mount(&ctx, "@deepseek-ai/dsh-session-persistence-jsonl", json!({ "root": sessions, "compression": "none" }));
    for name in ["@deepseek-ai/dsh-llm", "@deepseek-ai/dsh-agent", "@deepseek-ai/dsh-agent-loop", "@deepseek-ai/dsh-tools"] {
        mount(&ctx, name, json!({}));
    }
    mount(&ctx, crate::plugins::permissions::user_questions::PACKAGE, json!({}));
    let tool = mount(&ctx, super::ask_user::PACKAGE, config);
    AskHost { ctx, _dir: dir, tool }
}

type Seen = Arc<Mutex<Vec<Arc<AskUserQuestionRequest>>>>;

impl AskHost {
    async fn agent(&self, id: &str) -> AgentRef {
        let agents = self.ctx.get::<Agents>("agents").unwrap();
        let agent: Arc<Agent> = agents.create(id, "/ws", "mock", "mock").await.unwrap();
        agent
    }

    /// Answer every request with `answer`, recording it.
    fn answer_with(&self, answer: AskUserQuestionAnswer) -> Seen {
        let seen: Seen = Arc::default();
        let recorded = seen.clone();
        self.ctx
            .on::<UserQuestionRequestEvent>(Arc::new(move |request, _next| {
                recorded.lock().unwrap().push(request.clone());
                let answer = answer.clone();
                Box::pin(async move { Ok(answer) })
            }))
            .unwrap();
        seen
    }

    async fn call(&self, agent: &AgentRef, call_id: &str, args: Value) -> ToolOutcome {
        let tools = self.ctx.get::<Tools>("tools").unwrap();
        let handler = tools.entry_for("ask_user_question", Some(&agent.id())).unwrap().unwrap().handler.unwrap();
        handler
            .execute(ToolInvocation {
                agent: agent.clone(),
                turn: 1,
                step: 1,
                call_id: call_id.into(),
                name: "ask_user_question".into(),
                arguments: args,
                call_seq: 0,
                signal: never(),
            })
            .await
    }
}

fn text(outcome: &ToolOutcome) -> &str {
    outcome.content[0]["text"].as_str().unwrap()
}

fn info(outcome: &ToolOutcome) -> (String, String) {
    let info = outcome.error.as_ref().and_then(|error| error.info.clone()).unwrap_or_default();
    (info.name, info.code)
}

fn batch(id: &str, selected: &[&str], custom: Option<&str>) -> AskUserQuestionAnswer {
    AskUserQuestionAnswer {
        answers: vec![AskUserQuestionAnswerItem {
            id: id.into(),
            selected: selected.iter().map(|label| label.to_string()).collect(),
            custom: custom.map(str::to_owned),
        }],
    }
}

#[tokio::test]
async fn every_row_registers_the_recorded_schema_output_and_no_card() {
    let expected = expected();
    for (key, config) in [
        ("ask_legacy", Value::Null),
        ("ask_legacyRow", json!({ "mode": "legacy" })),
        ("ask_timed", json!({ "mode": "timed" })),
        ("ask_timed45", json!({ "mode": "timed", "timeout": 45 })),
        ("ask_timedForever", json!({ "mode": "timed", "timeout": -1 })),
    ] {
        let host = ask_host(config);
        let entry = &expected[key];
        assert_eq!(described(&host.ctx, "ask_user_question", &probes(entry)), recorded(entry), "{key}");
        // The header the SDK snapshots record (desktop-context) is the legacy tool.
        if key == "ask_legacy" {
            assert_eq!(
                entry["schema"]["description"],
                format!("Ask the user a concise question when you need confirmation, a choice, or missing information before proceeding. {}", super::ask_user::SKIPPED_ANSWER_GUIDANCE)
            );
        }
    }
}

#[test]
fn the_row_is_checked_as_schemastery_checks_it() {
    for case in expected()["ask_config"].as_array().unwrap() {
        let resolved = resolve_config(&case["config"]);
        if case["ok"] == true {
            assert!(resolved.is_ok(), "{case}");
        } else {
            assert_eq!(resolved.unwrap_err(), case["message"].as_str().unwrap(), "{case}");
        }
    }
    assert_eq!(resolve_config(&Value::Null), Ok(Mode::Legacy));
    assert_eq!(resolve_config(&json!({ "mode": "timed" })), Ok(Mode::Timed(120)));
    assert_eq!(resolve_config(&json!({ "mode": "timed", "timeout": -1 })), Ok(Mode::Timed(-1)));
    // An invalid row fails the plugin instead of registering a tool.
    let dir = tempfile::tempdir().unwrap();
    let ctx = root(dir.path());
    mount(&ctx, "@deepseek-ai/dsh-tools", json!({}));
    mount(&ctx, crate::plugins::permissions::user_questions::PACKAGE, json!({}));
    let fiber = ctx.plugin(package(super::ask_user::PACKAGE), json!({ "mode": "other" }), Scope::default());
    assert!(fiber.map_or(true, |fiber| fiber.state() != FiberState::Active));
    assert!(ctx.get::<Tools>("tools").unwrap().registrations(None).is_empty());
}

#[tokio::test]
async fn the_legacy_tool_asks_unkeyed_and_projects_the_answer() {
    let host = ask_host(Value::Null);
    let agent = host.agent("legacy-agent").await;
    let seen = host.answer_with(batch("continue", &["yes"], None));
    let outcome = host.call(&agent, "ask-legacy", json!({ "questions": [{ "id": "continue", "question": "Continue?" }] })).await;
    assert!(!outcome.is_error, "{:?}", outcome.content);
    assert_eq!(text(&outcome), r#"{"answers":[{"id":"continue","selected":["yes"]}]}"#);
    assert_eq!(outcome.value, Some(json!({ "answers": [{ "id": "continue", "selected": ["yes"] }] })));
    let request = seen.lock().unwrap()[0].clone();
    assert_eq!(request.wait, None);
    assert_eq!(request.agent.as_ref().map(|agent| agent.id()), Some("legacy-agent".into()));
    assert_eq!(request.questions, vec![AskUserQuestionItem::new("continue", "Continue?")]);
}

#[tokio::test]
async fn every_optional_field_crosses_the_seam_and_a_custom_answer_returns_verbatim() {
    let host = ask_host(json!({ "mode": "legacy" }));
    let agent = host.agent("legacy-detailed").await;
    let seen = host.answer_with(batch("pkg", &[], Some("bun")));
    let outcome = host
        .call(
            &agent,
            "ask-legacy-detailed",
            json!({ "questions": [{
                "id": "pkg", "question": "Which package manager?", "header": "Setup", "multi_select": false, "extra": 1,
                "options": [{ "label": "pnpm (Recommended)", "description": "Workspace default." }, { "label": "npm" }]
            }] }),
        )
        .await;
    assert_eq!(text(&outcome), r#"{"answers":[{"id":"pkg","selected":[],"custom":"bun"}]}"#);
    let request = seen.lock().unwrap()[0].clone();
    assert_eq!(
        request.questions,
        vec![AskUserQuestionItem {
            header: Some("Setup".into()),
            multi_select: Some(false),
            options: Some(vec![
                AskUserQuestionOption { label: "pnpm (Recommended)".into(), description: Some("Workspace default.".into()) },
                AskUserQuestionOption { label: "npm".into(), description: None },
            ]),
            ..AskUserQuestionItem::new("pkg", "Which package manager?")
        }]
    );
}

#[tokio::test]
async fn service_errors_and_invalid_arguments_are_structured() {
    let host = ask_host(Value::Null);
    let agent = host.agent("errors").await;
    let empty = host.call(&agent, "ask-empty", json!({ "questions": [] })).await;
    assert_eq!(text(&empty), "Error: ask_user_question requires at least one question");
    assert_eq!(info(&empty), ("UserQuestionError".into(), "EMPTY_QUESTIONS".into()));
    let missing = host.call(&agent, "ask-missing", json!({ "questions": [{ "id": "a" }] })).await;
    assert_eq!(info(&missing), ("ToolArgsError".into(), "INVALID_ARGS".into()));
    assert_eq!(text(&missing), "Error: invalid arguments: missing required property \"questions[0].question\"");
    // No answerer: the service's own coded error.
    let unanswered = host.call(&agent, "ask-none", json!({ "questions": [{ "id": "a", "question": "q" }] })).await;
    assert_eq!(info(&unanswered), ("UserQuestionError".into(), "NO_PROVIDER".into()));
    // A plain Error from the answerer keeps its message and has no info.
    host.ctx
        .on::<UserQuestionRequestEvent>(Arc::new(|_request, _next| {
            Box::pin(async { Err(QuestionError::error("Error", "answerer broke", None)) })
        }))
        .unwrap();
    let broken = host.call(&agent, "ask-broken", json!({ "questions": [{ "id": "a", "question": "q" }] })).await;
    assert!(broken.is_error);
}

#[tokio::test]
async fn the_timed_tool_keys_the_wait_and_returns_an_in_time_batch() {
    let host = ask_host(json!({ "mode": "timed", "timeout": 30 }));
    let agent = host.agent("timed-in-time").await;
    let seen = host.answer_with(batch("continue", &["yes"], None));
    let outcome = host.call(&agent, "ask-in-time", json!({ "questions": [{ "id": "continue", "question": "Continue?" }] })).await;
    assert_eq!(text(&outcome), r#"{"answers":[{"id":"continue","selected":["yes"]}]}"#);
    assert_eq!(seen.lock().unwrap()[0].wait, Some(QuestionWait { call_id: "ask-in-time".into(), timed: Some(true) }));
}

#[tokio::test]
async fn an_unclaimed_timed_question_reports_pending_at_the_deadline() {
    let host = ask_host(json!({ "mode": "timed", "timeout": 30 }));
    let agent = host.agent("timed-pending").await;
    let started = std::time::Instant::now();
    let outcome = host
        .call(&agent, "ask-pending", json!({ "questions": [{ "id": "continue", "question": "Continue?" }], "timeout": 1 }))
        .await;
    assert!(started.elapsed() >= std::time::Duration::from_millis(900));
    let value = json!({ "pending": true, "callId": "ask-pending", "message": PENDING_NOTICE });
    assert_eq!(outcome.value, Some(value.clone()));
    assert_eq!(text(&outcome), value.to_string());
}

#[tokio::test]
async fn an_indefinite_timed_call_keys_the_card_without_a_foreground_wait() {
    let host = ask_host(json!({ "mode": "timed", "timeout": -1 }));
    let agent = host.agent("timed-forever").await;
    let seen = host.answer_with(batch("continue", &["no"], None));
    let outcome = host.call(&agent, "ask-forever", json!({ "questions": [{ "id": "continue", "question": "Continue?" }] })).await;
    assert_eq!(outcome.value, Some(json!({ "answers": [{ "id": "continue", "selected": ["no"] }] })));
    assert_eq!(seen.lock().unwrap()[0].wait, Some(QuestionWait { call_id: "ask-forever".into(), timed: None }));
}

#[tokio::test]
async fn invalid_timeouts_and_duplicate_ids_are_refused_before_dispatch() {
    let host = ask_host(json!({ "mode": "timed" }));
    let agent = host.agent("timed-invalid").await;
    let seen = host.answer_with(batch("a", &["yes"], None));
    let question = json!([{ "id": "a", "question": "q" }]);
    for timeout in [json!(0), json!(2_147_484)] {
        let outcome = host.call(&agent, "ask-bad", json!({ "questions": question, "timeout": timeout })).await;
        assert_eq!(text(&outcome), "Error: invalid arguments: timeout must be -1 or a positive integer up to 2147483 seconds");
        assert_eq!(info(&outcome), ("ToolArgsError".into(), "INVALID_ARGS".into()));
    }
    let fractional = host.call(&agent, "ask-bad", json!({ "questions": question, "timeout": 1.5 })).await;
    assert_eq!(text(&fractional), "Error: invalid arguments: \"timeout\" must be an integer");
    let duplicate = host
        .call(&agent, "ask-dup", json!({ "questions": [{ "id": "a", "question": "q" }, { "id": "a", "question": "r" }] }))
        .await;
    assert_eq!(text(&duplicate), "Error: invalid arguments: question id \"a\" must be unique within this call");
    assert!(seen.lock().unwrap().is_empty());
    // Separate calls may reuse an id.
    for call in ["ask-one", "ask-two"] {
        assert!(!host.call(&agent, call, json!({ "questions": question })).await.is_error);
    }
}

#[tokio::test]
async fn disposing_the_plugin_withdraws_the_tool() {
    let host = ask_host(Value::Null);
    let tools = host.ctx.get::<Tools>("tools").unwrap();
    assert!(tools.entry_for("ask_user_question", None).unwrap().is_some());
    host.tool.stop_and_settle(&host.ctx).await;
    assert!(tools.entry_for("ask_user_question", None).unwrap().is_none());
}

// ------------------------------------------------------------ tool-cordis

struct FakeAgent {
    id: String,
    ctx: Context,
}

impl AgentHandle for FakeAgent {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn header(&self) -> Value {
        json!({ "id": self.id })
    }
    fn cwd(&self) -> String {
        "/".into()
    }
    fn context(&self) -> Context {
        self.ctx.clone()
    }
    fn append(&self, _kind: &str, _data: Value, _sources: Option<Vec<u64>>, _surface: bool) -> Result<u64, String> {
        Ok(0)
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(vec![])
    }
    fn inject(&self, _message: Value) -> Result<(), String> {
        Ok(())
    }
    fn event_at(&self, _seq: u64) -> Option<Arc<Value>> {
        None
    }
    fn snapshot_events(&self, _from: u64, _to: Option<u64>) -> Vec<Arc<Value>> {
        vec![]
    }
    fn status(&self) -> AgentStatusKind {
        AgentStatusKind::Idle
    }
    fn options(&self) -> AgentOptions {
        AgentOptions::default()
    }
    fn flush(&self) -> BoxFuture<'static, Result<bool, String>> {
        Box::pin(async { Ok(true) })
    }
}

struct CordisHost {
    ctx: Context,
    _dir: tempfile::TempDir,
    runner: Arc<Fiber>,
    tool: Arc<Fiber>,
    agent: AgentRef,
}

fn cordis_host() -> CordisHost {
    let dir = tempfile::tempdir().unwrap();
    let ctx = root(dir.path());
    mount(&ctx, "@deepseek-ai/dsh-tools", json!({}));
    let runner = mount(&ctx, super::inspect::RUNNER_PACKAGE, json!({}));
    let tool = mount(&ctx, super::tool::PACKAGE, json!({}));
    let agent: AgentRef = Arc::new(FakeAgent { id: "session-1".into(), ctx: ctx.clone() });
    CordisHost { ctx, _dir: dir, runner, tool, agent }
}

impl CordisHost {
    fn registry(&self) -> Arc<CordisInspectRegistry> {
        self.ctx.get::<CordisInspectRegistry>("cordisInspect").unwrap()
    }
    async fn call(&self, args: Value) -> ToolOutcome {
        let tools = self.ctx.get::<Tools>("tools").unwrap();
        let handler = tools.entry_for("cordis_inspect", None).unwrap().unwrap().handler.unwrap();
        handler
            .execute(ToolInvocation {
                agent: self.agent.clone(),
                turn: 1,
                step: 1,
                call_id: "inspect-call".into(),
                name: "cordis_inspect".into(),
                arguments: args,
                call_seq: 0,
                signal: never(),
            })
            .await
    }
    async fn query(&self, platform: &str, provider: &str, method: &str, input: Option<Value>) -> Result<Value, InspectFailure> {
        self.registry().query(platform, provider, method, input, self.agent.clone(), never()).await
    }
}

fn settled(result: Result<Value, InspectFailure>) -> Value {
    match result {
        Ok(value) => json!({ "ok": value }),
        Err(error) => json!({ "error": { "name": error.name, "code": error.code, "message": error.message } }),
    }
}

#[tokio::test]
async fn the_tool_matches_the_recorded_schema_cards_and_concurrency() {
    let host = cordis_host();
    let entry = &expected()["cordis"];
    assert_eq!(described(&host.ctx, "cordis_inspect", &probes(entry)), recorded(entry));
}

#[tokio::test]
async fn the_directory_lists_the_five_host_providers_and_renders_as_pretty_json() {
    let host = cordis_host();
    let expected = expected();
    assert_eq!(Value::Array(host.registry().list()), expected["directory"]);
    let outcome = host.call(json!({})).await;
    assert_eq!(outcome.value.as_ref(), Some(&expected["executeDirectory"]));
    assert_eq!(Value::Array(outcome.content.clone()), expected["renderDirectory"]);
}

#[tokio::test]
async fn host_queries_answer_as_the_original_does() {
    let host = cordis_host();
    let expected = expected();
    let cases: [(&str, &str, &str, &str, Option<Value>); 11] = [
        ("serviceExact", "host", "Service", "listService", Some(json!({ "service": "tools" }))),
        ("serviceUnknown", "host", "Service", "listService", Some(json!({ "service": "nope" }))),
        ("serviceBadInput", "host", "Service", "listService", Some(json!({ "service": 1, "extra": true }))),
        ("eventExact", "host", "Event", "listEvents", Some(json!({ "event": "agent/status" }))),
        ("eventCordis", "host", "Event", "listEvents", Some(json!({ "event": "cordis/inspect-query" }))),
        ("runtime", "host", "Runtime", "getVersion", None),
        ("runtimeInput", "host", "Runtime", "getVersion", Some(json!({ "a": 1 }))),
        ("tools", "host", "Tool", "listTools", None),
        ("noProvider", "host", "Nope", "x", None),
        ("noMethod", "host", "Service", "listEvents", None),
        ("clientNone", "client", "Tool", "listTools", None),
    ];
    for (key, platform, provider, method, input) in cases {
        assert_eq!(settled(host.query(platform, provider, method, input).await), expected["queries"][key], "{key}");
    }
    let catalog = host.query("host", "Service", "listService", None).await.unwrap();
    assert_eq!(catalog.to_string(), expected["serviceCatalogText"].as_str().unwrap());
    let events = host.query("host", "Event", "listEvents", None).await.unwrap();
    assert_eq!(events.to_string(), expected["eventCatalogText"].as_str().unwrap());
    // Every exact Service and Event contract renders.
    for service in super::catalog::SERVICE_API.iter() {
        let key = service["key"].as_str().unwrap();
        assert!(host.query("host", "Service", "listService", Some(json!({ "service": key }))).await.is_ok(), "{key}");
    }
    assert_eq!(super::catalog::SERVICE_API.len() as u64, expected["serviceCount"].as_u64().unwrap());
    assert_eq!(super::catalog::EVENT_API.len() as u64, expected["eventCount"].as_u64().unwrap());
    // Known difference: Config schemas are not projected; the query fails loudly.
    let config = host.query("host", "Config", "listConfigs", None).await.unwrap_err();
    assert_eq!(config.code.as_deref(), Some("TOOL_CONTEXT_UNAVAILABLE"));
}

#[tokio::test]
async fn a_tool_query_wraps_the_provider_data_and_reports_errors_with_their_codes() {
    let host = cordis_host();
    let outcome = host.call(json!({ "query": { "platform": "host", "provider": "Runtime", "method": "getVersion" } })).await;
    assert_eq!(outcome.value.as_ref(), Some(&expected()["executeRuntime"]));
    let missing = host.call(json!({ "query": { "platform": "host", "provider": "Nope", "method": "x" } })).await;
    assert_eq!(text(&missing), "Error: Host Cordis inspect provider \"Nope\" is not registered");
    assert_eq!(info(&missing), ("InspectError".into(), "INSPECT_PROVIDER_NOT_FOUND".into()));
}

#[tokio::test]
async fn malformed_queries_are_rejected_before_dispatch() {
    let host = cordis_host();
    let dispatched = Arc::new(Mutex::new(0));
    let counted = dispatched.clone();
    host.ctx.on::<CordisInspectQuery>(Arc::new(move |_request: &Value| *counted.lock().unwrap() += 1)).unwrap();
    for query in [
        json!(null),
        json!({}),
        json!({ "platform": "host", "provider": "Service" }),
        json!({ "platform": "other", "provider": "Service", "method": "listService" }),
    ] {
        let outcome = host.call(json!({ "query": query })).await;
        assert!(outcome.is_error, "{query}");
        assert_eq!(info(&outcome), ("ToolArgsError".into(), "INVALID_ARGS".into()), "{query}");
    }
    assert_eq!(*dispatched.lock().unwrap(), 0);
}

#[tokio::test]
async fn disposal_withdraws_the_tool_and_the_registry() {
    let host = cordis_host();
    let tools = host.ctx.get::<Tools>("tools").unwrap();
    assert_eq!(tools.registrations(None).iter().map(|entry| entry.definition.name.clone()).collect::<Vec<_>>(), ["cordis_inspect"]);
    host.tool.stop_and_settle(&host.ctx).await;
    assert!(tools.registrations(None).is_empty());
    host.runner.stop_and_settle(&host.ctx).await;
    assert!(host.ctx.get::<CordisInspectRegistry>("cordisInspect").is_none());
}

#[tokio::test]
async fn the_tool_needs_the_registry() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = root(dir.path());
    mount(&ctx, "@deepseek-ai/dsh-tools", json!({}));
    let _ = ctx.plugin(package(super::tool::PACKAGE), json!({}), Scope::default());
    assert!(ctx.get::<Tools>("tools").unwrap().registrations(None).is_empty());
}

// ------------------------------------------------------------ the registry

struct Static(Value, Result<Value, InspectFailure>);
impl HostInspectProvider for Static {
    fn manifest(&self) -> Value {
        self.0.clone()
    }
    fn query(&self, _method: &str, _input: Option<Value>, _cx: QueryContext) -> BoxFuture<'static, Result<Value, InspectFailure>> {
        let result = self.1.clone();
        Box::pin(async move { result })
    }
}

fn manifest(id: &str, output: Value) -> Value {
    json!({
        "id": id,
        "description": "A test provider.",
        "methods": [{ "name": "get", "description": "Get it.", "inputSchema": { "type": "object", "properties": {} }, "outputSchema": output }]
    })
}

#[tokio::test]
async fn registration_validates_manifests_and_provider_failures_are_classified() {
    let host = cordis_host();
    let registry = host.registry();
    let ok = |value: Value| Arc::new(Static(manifest("Probe", json!({ "type": "object" })), Ok(value)));
    assert_eq!(
        registry.register(Arc::new(Static(manifest("Service", json!({})), Ok(json!({}))))).unwrap_err(),
        "Host Cordis inspect provider \"Service\" is already registered"
    );
    assert_eq!(registry.register(Arc::new(Static(manifest(" ", json!({})), Ok(json!({}))))).unwrap_err(), "Cordis inspect provider id must not be empty");
    let mut repeated = manifest("Twice", json!({}));
    let method = repeated["methods"][0].clone();
    repeated["methods"].as_array_mut().unwrap().push(method);
    assert_eq!(registry.register(Arc::new(Static(repeated, Ok(json!({}))))).unwrap_err(), "Cordis inspect provider \"Twice\" repeats method \"get\"");
    assert!(registry.register(Arc::new(Static(manifest("Bad", json!({ "type": "object", "format": 1 })), Ok(json!({}))))).is_err());
    assert_eq!(
        registry.register(Arc::new(Static(json!({ "id": "NoMethods", "description": "d" }), Ok(json!({}))))).unwrap_err(),
        "Cordis inspect provider \"NoMethods\" needs a methods array"
    );

    let token = registry.register(ok(json!([1]))).unwrap();
    let invalid = host.query("host", "Probe", "get", None).await.unwrap_err();
    assert_eq!(
        (invalid.code.as_deref(), invalid.message.as_str()),
        (Some("INSPECT_INVALID_OUTPUT"), "Host Cordis inspect Probe.get returned invalid output: \"output\" must be an object")
    );
    registry.unregister(token);
    registry.unregister(token);
    let plain = Arc::new(Static(manifest("Probe", json!({})), Err(InspectFailure::plain("boom"))));
    registry.register(plain).unwrap();
    let failed = host.query("host", "Probe", "get", None).await.unwrap_err();
    assert_eq!((failed.code.as_deref(), failed.message.as_str()), (Some("INSPECT_FAILED"), "Host Cordis inspect Probe.get failed: boom"));
    let coded = Arc::new(Static(manifest("Coded", json!({})), Err(InspectFailure::inspect("missing target", "INSPECT_TARGET_NOT_FOUND"))));
    registry.register(coded).unwrap();
    assert_eq!(host.query("host", "Coded", "get", None).await.unwrap_err(), InspectFailure::inspect("missing target", "INSPECT_TARGET_NOT_FOUND"));
    // A cancelled call never reaches the provider.
    let (abort, signal) = watch::channel(false);
    abort.send(true).unwrap();
    let cancelled = registry.query("host", "Coded", "get", None, host.agent.clone(), signal).await.unwrap_err();
    assert_eq!(cancelled, InspectFailure::aborted());
}

fn client_manifest() -> Vec<Value> {
    vec![manifest("Page", json!({ "type": "object" }))]
}

#[tokio::test]
async fn client_queries_route_through_the_pages_and_settle_once() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = root(dir.path());
    let registry = CordisInspectRegistry::new(&ctx, 200);
    let agent: AgentRef = Arc::new(FakeAgent { id: "session-1".into(), ctx: ctx.clone() });
    assert_eq!(
        registry.sync_client_manifest(&[client_manifest()[0].clone(), client_manifest()[0].clone()]).unwrap_err(),
        "Client Cordis inspect manifest repeats provider \"Page\""
    );
    registry.sync_client_manifest(&client_manifest()).unwrap();
    assert_eq!(registry.list()[0]["platform"], "client");
    let requests: Arc<Mutex<Vec<Value>>> = Arc::default();
    let seen = requests.clone();
    ctx.on::<CordisInspectQuery>(Arc::new(move |request: &Value| seen.lock().unwrap().push(request.clone()))).unwrap();

    // A failure is kept as a diagnostic; another session cannot answer; a valid success settles.
    let pending = tokio::spawn({
        let (registry, agent) = (registry.clone(), agent.clone());
        async move { registry.query("client", "Page", "get", Some(json!({})), agent, never()).await }
    });
    while requests.lock().unwrap().is_empty() {
        tokio::task::yield_now().await;
    }
    let request = requests.lock().unwrap()[0].clone();
    assert_eq!(request, json!({ "requestId": "inspect-1", "agentId": "session-1", "provider": "Page", "method": "get", "input": {} }));
    let failed = Resolution::Failed { reason: "provider-error".into(), message: "page broke".into() };
    assert!(!registry.resolve_client_query("session-1", "inspect-1", failed));
    assert!(!registry.resolve_client_query("session-2", "inspect-1", Resolution::Ok(json!({}))));
    assert!(!registry.resolve_client_query("session-1", "inspect-1", Resolution::Ok(json!([]))));
    assert!(registry.resolve_client_query("session-1", "inspect-1", Resolution::Ok(json!({ "a": 1 }))));
    assert!(!registry.resolve_client_query("session-1", "inspect-1", Resolution::Ok(json!({}))));
    assert_eq!(pending.await.unwrap(), Ok(json!({ "a": 1 })));

    // The deadline reports the first failure.
    let timed_out = tokio::spawn({
        let (registry, agent) = (registry.clone(), agent.clone());
        async move { registry.query("client", "Page", "get", None, agent, never()).await }
    });
    while requests.lock().unwrap().len() < 2 {
        tokio::task::yield_now().await;
    }
    let failed = Resolution::Failed { reason: "provider-error".into(), message: "page broke".into() };
    assert!(!registry.resolve_client_query("session-1", "inspect-2", failed));
    // Only the first failure diagnostic is kept.
    let later = Resolution::Failed { reason: "provider-error".into(), message: "another page broke".into() };
    assert!(!registry.resolve_client_query("session-1", "inspect-2", later));
    assert_eq!(
        timed_out.await.unwrap().unwrap_err(),
        InspectFailure::inspect(
            "Page.get: Client inspect query Page.get timed out after 200ms. Client failure: provider-error: page broke",
            "INSPECT_TIMEOUT"
        )
    );

    // Cancellation and unload.
    let (abort, signal) = watch::channel(false);
    let cancelled = tokio::spawn({
        let (registry, agent) = (registry.clone(), agent.clone());
        async move { registry.query("client", "Page", "get", None, agent, signal).await }
    });
    while requests.lock().unwrap().len() < 3 {
        tokio::task::yield_now().await;
    }
    abort.send(true).unwrap();
    assert_eq!(cancelled.await.unwrap().unwrap_err(), InspectFailure::aborted());
    assert!(!registry.resolve_client_query("session-1", "inspect-3", Resolution::Ok(json!({}))));
}

#[tokio::test]
async fn unloading_the_runner_fails_pending_client_queries_as_unavailable() {
    let host = cordis_host();
    let registry = host.registry();
    registry.sync_client_manifest(&client_manifest()).unwrap();
    let pending = tokio::spawn({
        let (registry, agent) = (registry.clone(), host.agent.clone());
        async move { registry.query("client", "Page", "get", None, agent, never()).await }
    });
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    host.runner.stop_and_settle(&host.ctx).await;
    assert_eq!(
        pending.await.unwrap().unwrap_err(),
        InspectFailure::inspect("Page.get: Client inspect registry was disposed", "INSPECT_CLIENT_UNAVAILABLE")
    );
    let _ = CordisInspectQuery::NAME;
}
