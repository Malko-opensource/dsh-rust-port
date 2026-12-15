//! Ported cases of packages/workflow/workflow-ptc/tests (meta.spec.ts,
//! workflow-ptc.spec.ts) and workflow/tool-workflow/tests (rendering). The
//! scripts run in the real Node PTC child with the original guest; the
//! subagent provider is a stub, as in the original's `StubProvider`.
use super::engine::{validate_meta, ChildHandle, ChildStart, Children, Config, EngineHost, PtcWorkflowEngine};
use super::*;
use crate::plugin_host::registries::{AgentHandle, AgentStatusKind, Signal};
use crate::plugin_host::{Root, RootFacts};
use crate::plugins::permissions::sandbox::{SandboxExecutionPolicy, SandboxMode};
use crate::plugins::ptc::node::config::NodeConfig;
use crate::plugins::ptc::node::tests::{node_available, TestHost};
use crate::plugins::ptc::node::NodePtcRuntime;
use crate::plugins::ptc::seam::PtcRuntimeHandle;
use crate::plugins::shell::signal::{AbortController, AbortReason};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;

fn invalid(meta: Value, fragments: &[&str]) {
    let error = validate_meta(&meta).unwrap_err();
    assert_eq!(error.code, WorkflowErrorCode::MetaInvalid);
    for fragment in fragments {
        assert!(error.message.contains(fragment), "{} lacks {fragment}", error.message);
    }
}

#[test]
fn validate_meta_matches_the_original() {
    assert_eq!(validate_meta(&json!({"name": "audit", "description": "audit the repo"})).unwrap(), json!({"name": "audit", "description": "audit the repo"}));
    let full = json!({"name": "migrate", "description": "migrate call sites", "whenToUse": "large mechanical sweeps",
        "phases": [{"title": "Discover", "provider": "openai"}, {"title": "Transform", "detail": "one agent per file", "model": "deepseek-v4-pro"}]});
    assert_eq!(validate_meta(&full).unwrap(), full);
    for meta in [Value::Null, json!("a string"), json!([{"name": "x", "description": "d"}])] {
        invalid(meta, &["meta must be an object"]);
    }
    invalid(json!({"name": "x", "description": "d", "color": "red"}), &["meta.color is not a recognized field"]);
    invalid(json!({"description": "d"}), &["meta.name must be a non-empty string"]);
    invalid(json!({"name": "", "description": "d"}), &["meta.name must be a non-empty string"]);
    invalid(json!({"name": "x"}), &["meta.description must be a non-empty string"]);
    invalid(json!({"name": "x", "description": 42}), &["meta.description must be a non-empty string"]);
    invalid(json!({"name": "x", "description": "d", "whenToUse": 3}), &["meta.whenToUse must be a string"]);
    invalid(json!({"name": "x", "description": "d", "phases": "Scan"}), &["meta.phases must be an array"]);
    invalid(json!({"name": "x", "description": "d", "phases": ["Scan"]}), &["meta.phases[0] must be an object"]);
    invalid(json!({"name": "x", "description": "d", "phases": [{"title": ""}]}), &["meta.phases[0].title must be a non-empty string"]);
    invalid(json!({"name": "x", "description": "d", "phases": [{"title": "Scan", "order": 1}]}), &["meta.phases[0].order is not a recognized field"]);
    for key in ["detail", "provider", "model"] {
        invalid(json!({"name": "x", "description": "d", "phases": [{"title": "Scan", key: 9}]}), &[&format!("meta.phases[0].{key} must be a string")]);
    }
    invalid(
        json!({"description": 7, "extra": true, "phases": [{"title": "Scan"}, "bad"]}),
        &["meta.extra is not a recognized field", "meta.name must be a non-empty string", "meta.description must be a non-empty string", "meta.phases[1] must be an object"],
    );
    assert_eq!(
        validate_meta(&json!({"description": 7, "extra": true})).unwrap_err().message,
        "invalid meta: meta.extra is not a recognized field (name/description/whenToUse/phases); meta.name must be a non-empty string; meta.description must be a non-empty string"
    );
}

#[test]
fn renders_results_like_json_stringify() {
    assert_eq!(
        tool::render_result("audit", 1, &json!({"a": [1, {}], "b": [], "c": 1.5}), 1000),
        "workflow \"audit\" completed (1 agent).\nReturn value:\n{\n  \"a\": [\n    1,\n    {}\n  ],\n  \"b\": [],\n  \"c\": 1.5\n}"
    );
    assert_eq!(tool::render_result("x", 2, &json!("abcdef"), 4), "workflow \"x\" completed (2 agents).\nReturn value:\n\"abc\n… [truncated: 4 more characters]");
    let definition = tool::definition(&tool::Config::parse(&json!({"toolName": "wf", "enableRunInBackground": false})).unwrap());
    assert_eq!(definition.name, "wf");
    assert!(definition.parameters["properties"].get("run_in_background").is_none());
    assert_eq!(definition.parameters["required"], json!(["script", "meta"]));
}

// ------------------------------------------------------------ engine cases

struct ParentAgent {
    ctx: crate::plugin_host::Context,
    events: Mutex<Vec<(String, Value)>>,
}

impl AgentHandle for ParentAgent {
    fn id(&self) -> String {
        "workflow-parent".into()
    }
    fn header(&self) -> Value {
        json!({})
    }
    fn cwd(&self) -> String {
        "/".into()
    }
    fn context(&self) -> crate::plugin_host::Context {
        self.ctx.clone()
    }
    fn append(&self, kind: &str, data: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        let mut events = self.events.lock().unwrap();
        events.push((kind.into(), data));
        Ok(events.len() as u64)
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(vec![])
    }
    fn inject(&self, _: Value) -> Result<(), String> {
        Ok(())
    }
    fn event_at(&self, _: u64) -> Option<Arc<Value>> {
        None
    }
    fn snapshot_events(&self, _: u64, _: Option<u64>) -> Vec<Arc<Value>> {
        vec![]
    }
    fn status(&self) -> AgentStatusKind {
        AgentStatusKind::Idle
    }
}

/// One stub child (`StubProvider` run).
struct StubRun {
    request: (String, Option<String>, Option<String>, Option<Value>, String),
    disposed: Mutex<u32>,
    settle: Mutex<Option<tokio::sync::oneshot::Sender<Result<Value, String>>>>,
    result: Arc<tokio::sync::Mutex<Option<tokio::sync::oneshot::Receiver<Result<Value, String>>>>>,
}

#[derive(Default)]
struct Stub {
    manual: bool,
    reply: Option<Box<dyn Fn(usize) -> Value + Send + Sync>>,
    runs: Mutex<Vec<Arc<StubRun>>>,
}

impl Children for Stub {
    fn has_provider(&self, name: &str) -> bool {
        name == "stub"
    }
    fn start(&self, request: ChildStart) -> crate::plugin_host::BoxFuture<'static, Result<ChildHandle, String>> {
        let index = self.runs.lock().unwrap().len();
        let (tx, rx) = tokio::sync::oneshot::channel();
        let run = Arc::new(StubRun {
            request: (request.prompt, request.agent_provider, request.agent_model, request.output_schema, request.label),
            disposed: Mutex::new(0),
            settle: Mutex::new(Some(tx)),
            result: Arc::new(tokio::sync::Mutex::new(Some(rx))),
        });
        if !self.manual {
            let reply = self.reply.as_ref().map_or_else(|| json!({"output": [{"type": "text", "text": "stub reply"}], "stopReason": "completed"}), |f| f(index));
            let _ = run.settle.lock().unwrap().take().unwrap().send(Ok(reply));
        }
        self.runs.lock().unwrap().push(run.clone());
        let cached: Arc<Mutex<Option<Result<Value, String>>>> = Arc::default();
        let (r1, r2) = (run.clone(), run.clone());
        Box::pin(async move {
            Ok(ChildHandle {
                child_id: format!("stub-child-{index}"),
                result: Arc::new(move || {
                    let run = r1.clone();
                    let cached = cached.clone();
                    Box::pin(async move {
                        if let Some(done) = cached.lock().unwrap().clone() {
                            return done;
                        }
                        let receiver = run.result.lock().await.take();
                        let outcome = match receiver {
                            Some(rx) => rx.await.unwrap_or_else(|_| Err("dropped".into())),
                            None => std::future::pending().await,
                        };
                        *cached.lock().unwrap() = Some(outcome.clone());
                        outcome
                    })
                }),
                dispose: Arc::new(move || {
                    *r2.disposed.lock().unwrap() += 1;
                    Box::pin(async { Ok(()) })
                }),
            })
        })
    }
}

struct Host {
    runtime: PtcRuntimeHandle,
    children: Arc<Stub>,
    cwd: String,
}

impl EngineHost for Host {
    fn runtime(&self) -> Option<PtcRuntimeHandle> {
        Some(self.runtime.clone())
    }
    fn children(&self) -> Option<Arc<dyn Children>> {
        Some(self.children.clone())
    }
    fn policy(&self, _: &crate::plugin_host::registries::AgentRef) -> Result<SandboxExecutionPolicy, StartError> {
        Ok(SandboxExecutionPolicy { mode: SandboxMode::DangerFullAccess, workspace_root: self.cwd.clone(), additional_writable_roots: None, session_id: None })
    }
    fn ensure_cwd(&self, _: &crate::plugin_host::registries::AgentRef, _: Signal) -> crate::plugin_host::BoxFuture<'static, Result<String, String>> {
        let cwd = self.cwd.clone();
        Box::pin(async move { Ok(cwd) })
    }
}

struct Setup {
    ctx: crate::plugin_host::Context,
    host: Arc<Host>,
    parent: crate::plugin_host::registries::AgentRef,
    config: Config,
    events: Arc<Mutex<Vec<(String, Value)>>>,
    _dir: tempfile::TempDir,
}

fn setup(stub: Stub, config: Value) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let cwd = std::fs::canonicalize(dir.path()).unwrap().to_string_lossy().into_owned();
    let ptc = NodePtcRuntime::new(
        Arc::new(TestHost { root: cwd.clone(), warnings: Mutex::default() }),
        NodeConfig::parse(&json!({"executionMode": "per-call", "graceMs": 50})).unwrap(),
    );
    let ctx = Root::new(RootFacts { home: std::env::temp_dir(), cwd: "/".into(), env: HashMap::new(), platform: "darwin", resolve_package: Box::new(|_| None) });
    let events: Arc<Mutex<Vec<(String, Value)>>> = Arc::default();
    let e = events.clone();
    ctx.on::<WorkflowStartEvent>(Arc::new(move |info: &WorkflowRunInfo| e.lock().unwrap().push(("workflow/start".into(), info.meta.clone())))).unwrap();
    let e = events.clone();
    ctx.on::<WorkflowPhaseEvent>(Arc::new(move |_: &WorkflowRunInfo, t: &str| e.lock().unwrap().push(("workflow/phase".into(), json!(t))))).unwrap();
    let e = events.clone();
    ctx.on::<WorkflowLogEvent>(Arc::new(move |_: &WorkflowRunInfo, t: &str| e.lock().unwrap().push(("workflow/log".into(), json!(t))))).unwrap();
    let e = events.clone();
    ctx.on::<WorkflowAgentStartEvent>(Arc::new(move |_: &WorkflowRunInfo, a: &WorkflowAgentInfo| e.lock().unwrap().push(("workflow/agent-start".into(), a.to_json())))).unwrap();
    let e = events.clone();
    ctx.on::<WorkflowAgentEndEvent>(Arc::new(move |_: &WorkflowRunInfo, a: &WorkflowAgentInfo| e.lock().unwrap().push(("workflow/agent-end".into(), a.to_json())))).unwrap();
    let e = events.clone();
    ctx.on::<WorkflowEndEvent>(Arc::new(move |_: &WorkflowRunInfo, r: &WorkflowResult| e.lock().unwrap().push(("workflow/end".into(), r.info())))).unwrap();
    let parent: crate::plugin_host::registries::AgentRef = Arc::new(ParentAgent { ctx: ctx.clone(), events: Mutex::default() });
    let mut merged = json!({"provider": "stub", "maxConcurrentAgents": 8});
    for (k, v) in config.as_object().unwrap() {
        merged[k] = v.clone();
    }
    Setup {
        ctx,
        host: Arc::new(Host { runtime: Arc::new(ptc), children: Arc::new(stub), cwd }),
        parent,
        config: Config::parse(&merged).unwrap(),
        events,
        _dir: dir,
    }
}

impl Setup {
    async fn start(&self, script: &str, meta: Value, args: Option<Value>, signal: Option<crate::plugins::shell::signal::AbortSignal>) -> Result<Arc<dyn WorkflowRun>, StartError> {
        let request = WorkflowStartRequest { script: script.into(), meta, args, subagent_provider: None, max_total_agents: None, parent: self.parent.clone(), signal };
        PtcWorkflowEngine::start_run(self.ctx.clone(), self.host.clone(), self.config.clone(), request).await
    }
    async fn run(&self, script: &str, args: Option<Value>) -> WorkflowResult {
        let run = self.start(script, meta(), args, None).await.unwrap();
        let result = run.result().await;
        run.dispose().await;
        result
    }
    fn names(&self) -> Vec<String> {
        self.events.lock().unwrap().iter().map(|(n, _)| n.clone()).collect()
    }
}

fn meta() -> Value {
    json!({"name": "test-flow", "description": "a test workflow"})
}

fn text_reply(text: String) -> Value {
    json!({"output": [{"type": "text", "text": text}], "stopReason": "completed"})
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn runs_a_script_end_to_end_with_events() {
    assert!(node_available(), "needs Node.js");
    let s = setup(Stub { reply: Some(Box::new(|i| text_reply(format!("answer-{i}")))), ..Stub::default() }, json!({}));
    let script = "
        phase('Scan')
        log('starting with ' + args.files.length + ' files')
        const answers = await pipeline(args.files, (prev, item) => agent('read ' + item))
        phase('Report')
        return { answers, count: args.files.length }
    ";
    let result = s.run(script, Some(json!({"files": ["a.ts", "b.ts"]}))).await;
    assert_eq!(result.stop_reason, StopReason::Completed, "{:?}", result.error);
    assert_eq!(result.agents_started, 2);
    assert_eq!(result.value, json!({"answers": ["answer-0", "answer-1"], "count": 2}));
    assert!(s.host.children.runs.lock().unwrap().iter().all(|r| *r.disposed.lock().unwrap() == 1));
    let names = s.names();
    assert_eq!(names.first().map(String::as_str), Some("workflow/start"));
    assert!(names.contains(&"workflow/phase".to_owned()) && names.contains(&"workflow/log".to_owned()));
    assert_eq!(names.last().map(String::as_str), Some("workflow/end"));
    assert_eq!(s.events.lock().unwrap().last().unwrap().1, json!({"stopReason": "completed", "agentsStarted": 2}));
    let labels: Vec<String> = s.host.children.runs.lock().unwrap().iter().map(|r| r.request.4.clone()).collect();
    assert_eq!(labels, ["test-flow child 1", "test-flow child 2"]);
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn forwards_schema_and_agent_options_and_captures_args() {
    assert!(node_available(), "needs Node.js");
    let s = setup(Stub { reply: Some(Box::new(|_| json!({"output": [], "structured": {"files": ["x.ts", "y.ts"]}, "stopReason": "completed"}))), ..Stub::default() }, json!({}));
    let result = s
        .run(
            "const found = await agent('list files', { model: 'deepseek-v4-pro', schema: { type: 'object', properties: { files: { type: 'array', items: { type: 'string' } } }, required: ['files'] } })\nreturn { first: found.files[0], count: found.files.length }",
            None,
        )
        .await;
    assert_eq!(result.value, json!({"first": "x.ts", "count": 2}), "{:?}", result.error);
    let request = s.host.children.runs.lock().unwrap()[0].request.clone();
    assert_eq!(request.2.as_deref(), Some("deepseek-v4-pro"));
    assert_eq!(request.1, None);
    assert_eq!(request.3, Some(json!({"type": "object", "properties": {"files": {"type": "array", "items": {"type": "string"}}}, "required": ["files"]})));
    let s = setup(Stub::default(), json!({}));
    let result = s.run("args.values.push(3); return args.values", Some(json!({"values": [1]}))).await;
    assert_eq!(result.value, json!([1, 3]));
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn start_rejects_invalid_requests_before_publishing() {
    assert!(node_available(), "needs Node.js");
    let s = setup(Stub::default(), json!({"maxTotalAgents": 2}));
    let message = |e: StartError| match e {
        StartError::Workflow(e) => (e.code.as_str().to_owned(), e.message),
        StartError::Other { message, .. } => ("".into(), message),
    };
    let err = |r: Result<Arc<dyn WorkflowRun>, StartError>| message(r.err().expect("rejected"));
    let (code, text) = err(s.start("return 1", json!({"name": "", "description": "d"}), None, None).await);
    assert_eq!(code, "META_INVALID");
    assert!(text.contains("meta.name must be a non-empty string"));
    let (code, text) = err(s.start("return (((", meta(), None, None).await);
    assert_eq!(code, "SCRIPT_PARSE");
    assert!(text.starts_with("workflow script does not parse: SyntaxError"), "{text}");
    let (code, text) = err(s.start("export const meta = { name: 'x', description: 'd' }\nreturn 1", meta(), None, None).await);
    assert_eq!(code, "SCRIPT_PARSE");
    assert!(text.contains("meta rides the `meta` request field"));
    for (requested, expected) in [
        (0.0, "workflow maxTotalAgents must be a positive safe integer"),
        (1.5, "workflow maxTotalAgents must be a positive safe integer"),
        (f64::NAN, "workflow maxTotalAgents must be a positive safe integer"),
        (3.0, "workflow maxTotalAgents 3 exceeds the engine ceiling 2"),
    ] {
        let request = WorkflowStartRequest { script: "return 1".into(), meta: meta(), args: None, subagent_provider: None, max_total_agents: Some(requested), parent: s.parent.clone(), signal: None };
        let (code, text) = err(PtcWorkflowEngine::start_run(s.ctx.clone(), s.host.clone(), s.config.clone(), request).await);
        assert_eq!((code.as_str(), text.as_str()), ("INVALID_ARGUMENT", expected));
    }
    for (provider, expected) in [(" stub", "workflow subagentProvider must be a non-empty normalized string"), ("missing", "no subagent provider registered for \"missing\"")] {
        let request = WorkflowStartRequest { script: "return 1".into(), meta: meta(), args: None, subagent_provider: Some(provider.into()), max_total_agents: None, parent: s.parent.clone(), signal: None };
        let (_, text) = err(PtcWorkflowEngine::start_run(s.ctx.clone(), s.host.clone(), s.config.clone(), request).await);
        assert_eq!(text, expected);
    }
    assert!(!s.names().contains(&"workflow/start".to_owned()));
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn reports_fatal_hook_errors_caps_and_child_start_failures() {
    assert!(node_available(), "needs Node.js");
    let s = setup(Stub::default(), json!({}));
    let result = s.run("return await parallel([() => agent('x', { isolation: 'worktree' })])", None).await;
    assert_eq!(result.stop_reason, StopReason::Error);
    assert!(result.error.as_deref().unwrap_or_default().contains("\"isolation\" is deferred"), "{:?}", result.error);
    let request = WorkflowStartRequest {
        script: "await agent('first'); await agent('second'); return 'unreachable'".into(),
        meta: meta(),
        args: None,
        subagent_provider: None,
        max_total_agents: Some(1.0),
        parent: s.parent.clone(),
        signal: None,
    };
    let run = PtcWorkflowEngine::start_run(s.ctx.clone(), s.host.clone(), s.config.clone(), request).await.unwrap();
    let capped = run.result().await;
    assert_eq!((capped.stop_reason, capped.agents_started), (StopReason::Error, 1));
    assert!(capped.error.unwrap().contains("total agent cap (1)"));
    run.dispose().await;
    // A child whose provider rejects its start maps to AGENT_START inside the script.
    let failing = setup(Stub { reply: None, manual: false, ..Stub::default() }, json!({}));
    let mut host = Host { runtime: failing.host.runtime.clone(), children: failing.host.children.clone(), cwd: failing.host.cwd.clone() };
    struct Rejecting;
    impl Children for Rejecting {
        fn has_provider(&self, _: &str) -> bool {
            true
        }
        fn start(&self, _: ChildStart) -> crate::plugin_host::BoxFuture<'static, Result<ChildHandle, String>> {
            Box::pin(async { Err("publication rolled back".to_owned()) })
        }
    }
    let _ = &mut host;
    struct RejectHost(Host);
    impl EngineHost for RejectHost {
        fn runtime(&self) -> Option<PtcRuntimeHandle> {
            self.0.runtime()
        }
        fn children(&self) -> Option<Arc<dyn Children>> {
            Some(Arc::new(Rejecting))
        }
        fn policy(&self, p: &crate::plugin_host::registries::AgentRef) -> Result<SandboxExecutionPolicy, StartError> {
            self.0.policy(p)
        }
        fn ensure_cwd(&self, p: &crate::plugin_host::registries::AgentRef, s: Signal) -> crate::plugin_host::BoxFuture<'static, Result<String, String>> {
            self.0.ensure_cwd(p, s)
        }
    }
    let request = WorkflowStartRequest {
        script: "try { await agent('p'); return 'unreachable' } catch (e) { return { code: e.code, message: e.message } }".into(),
        meta: meta(),
        args: None,
        subagent_provider: None,
        max_total_agents: None,
        parent: failing.parent.clone(),
        signal: None,
    };
    let run = PtcWorkflowEngine::start_run(failing.ctx.clone(), Arc::new(RejectHost(host)), failing.config.clone(), request).await.unwrap();
    let result = run.result().await;
    assert_eq!(result.value["code"], "AGENT_START", "{:?}", result);
    assert!(result.value["message"].as_str().unwrap().contains("publication rolled back"));
    assert!(!failing.names().contains(&"workflow/agent-start".to_owned()));
    run.dispose().await;
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn cancellation_settles_runs_children_and_lifecycle() {
    assert!(node_available(), "needs Node.js");
    let s = setup(Stub { manual: true, ..Stub::default() }, json!({}));
    let run = s.start("return await agent('long job')", meta(), None, None).await.unwrap();
    for _ in 0..400 {
        if s.names().contains(&"workflow/agent-start".to_owned()) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    assert!(s.names().contains(&"workflow/agent-start".to_owned()));
    run.cancel(Some("user stopped it".into()));
    let result = run.result().await;
    assert_eq!(result.stop_reason, StopReason::Cancelled);
    assert_eq!(result.error.as_deref(), Some("workflow run cancelled: user stopped it"));
    run.dispose().await;
    assert_eq!(*s.host.children.runs.lock().unwrap()[0].disposed.lock().unwrap(), 1);
    let events = s.events.lock().unwrap().clone();
    let ends: Vec<&Value> = events.iter().filter(|(n, _)| n == "workflow/agent-end").map(|(_, v)| v).collect();
    assert_eq!(ends.len(), 1);
    assert_eq!((ends[0]["seq"].clone(), ends[0]["outcome"].clone()), (json!(1), json!("cancelled")));
    assert_eq!(events.last().unwrap(), &("workflow/end".to_owned(), json!({"stopReason": "cancelled", "error": "workflow run cancelled: user stopped it", "agentsStarted": 1})));

    // An already-aborted signal prevents execution; dispose() stops a parked script.
    let s = setup(Stub::default(), json!({}));
    let controller = AbortController::new();
    controller.abort(AbortReason::Other("gone".into()));
    let run = s.start("log('ran')\nreturn 123", meta(), None, Some(controller.signal())).await.unwrap();
    let result = run.result().await;
    assert_eq!((result.stop_reason, result.value.clone()), (StopReason::Cancelled, Value::Null));
    assert!(!s.names().contains(&"workflow/log".to_owned()));
    let parked = s.start("await new Promise(() => {})\nreturn 'unreachable'", meta(), None, None).await.unwrap();
    parked.dispose().await;
    assert_eq!(parked.result().await.stop_reason, StopReason::Cancelled);
    let first = s.start("return await agent('never')", meta(), None, None).await.unwrap();
    first.cancel(None);
    assert_eq!(first.result().await.error.as_deref(), Some("workflow run cancelled: workflow cancelled"));
}
