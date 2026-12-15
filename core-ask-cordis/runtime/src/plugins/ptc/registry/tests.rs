//! Ported cases of packages/core/tool-registry-ptc/tests/ptc.spec.ts against
//! an in-repo fake runtime (the original's `FakeRuntime`): the registry is
//! the scope's root, programs call bindings through the staged tools
//! pipeline, and the entry schema texts were recorded from the original
//! (`fixtures/run-code.json`, rust-spine/tmpE/expected/record-run-code.mts).
use super::images::substitute_program_images;
use super::program::{PtcToolRegistry, PtcToolRegistryOptions, RUN_CODE_NAME};
use super::Config;
use crate::plugin_host::context::Scope;
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::system_prompt::{AssembleContext, Rendered, SystemPrompt};
use crate::plugin_host::registries::tools::*;
use crate::plugin_host::registries::{never, AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, FiberState, Root, RootFacts};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::plugins::permissions::sandbox::{SandboxEnforcement, SandboxMode};
use crate::plugins::ptc::seam::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Behavior = Arc<dyn Fn(PtcRunSpec) -> BoxFuture<'static, Result<PtcRunResult, PtcRuntimeError>> + Send + Sync>;

/// A scriptable runtime: each test sets `behavior` to drive the bindings.
struct Fake {
    behavior: Mutex<Behavior>,
    format: PtcProgramFormat,
    instructions: String,
    retains: bool,
    mode: Option<SandboxMode>,
    timeout: Option<(f64, f64)>,
    /// The deadline the resolver applies when the call names none.
    deadline: Option<f64>,
    released: Mutex<Vec<StateOwner>>,
    /// Whether the last run's signal had aborted when each release started.
    aborted_at_release: Mutex<Vec<bool>>,
    release_fails: AtomicBool,
    last: Mutex<Option<PtcRunSpec>>,
}

impl Fake {
    fn new() -> Self {
        Self {
            behavior: Mutex::new(Arc::new(|_| Box::pin(async { Ok(PtcRunResult::default()) }))),
            format: PtcProgramFormat::FunctionBody,
            instructions: String::new(),
            retains: false,
            mode: None,
            timeout: None,
            deadline: Some(120_000.0),
            released: Mutex::default(),
            aborted_at_release: Mutex::default(),
            release_fails: AtomicBool::new(false),
            last: Mutex::default(),
        }
    }
    fn behave(&self, behavior: impl Fn(PtcRunSpec) -> BoxFuture<'static, Result<PtcRunResult, PtcRuntimeError>> + Send + Sync + 'static) {
        *self.behavior.lock().unwrap() = Arc::new(behavior);
    }
}

impl PtcRuntime for Fake {
    fn language(&self) -> &str {
        "typescript"
    }
    fn isolation(&self) -> &str {
        "fake"
    }
    fn program_format(&self) -> PtcProgramFormat {
        self.format
    }
    fn retains_state(&self) -> bool {
        self.retains
    }
    fn execution_instructions(&self) -> String {
        self.instructions.clone()
    }
    fn sandbox_mode(&self) -> Option<SandboxMode> {
        self.mode
    }
    fn timeout(&self) -> Option<(f64, f64)> {
        self.timeout
    }
    fn release(&self, owner: &StateOwner) -> BoxFuture<'static, Result<(), String>> {
        self.released.lock().unwrap().push(owner.clone());
        let aborted = self.last.lock().unwrap().as_ref().and_then(|spec| spec.signal.as_ref()).is_some_and(|signal| signal.aborted());
        self.aborted_at_release.lock().unwrap().push(aborted);
        let fails = self.release_fails.load(Ordering::SeqCst);
        Box::pin(async move { if fails { Err("cleanup failed".into()) } else { Ok(()) } })
    }
    fn resolve(&self, request: PtcRunRequest) -> Result<PtcRunSpec, PtcRuntimeError> {
        Ok(PtcRunSpec {
            program: request.program,
            discard_completion: request.discard_completion,
            state_owner: request.state_owner,
            bindings: request.bindings,
            cwd: request.cwd.unwrap_or_else(|| ".".into()),
            timeout_ms: request.timeout_ms.unwrap_or(self.deadline),
            sandbox_policy: request.sandbox_policy,
            signal: request.signal,
        })
    }
    fn run(&self, spec: PtcRunSpec) -> BoxFuture<'static, Result<PtcRunResult, PtcRuntimeError>> {
        *self.last.lock().unwrap() = Some(spec.clone());
        let behavior = self.behavior.lock().unwrap().clone();
        behavior(spec)
    }
}

fn binding(spec: &PtcRunSpec, name: &str) -> PtcBindingFunction {
    spec.bindings[0].function(name).cloned().unwrap_or_else(|| panic!("no binding {name}"))
}

fn printed(text: &str) -> PtcRunResult {
    PtcRunResult { output: vec![PtcOutput::Text(text.into())], ..PtcRunResult::default() }
}

fn failed(message: String) -> PtcRunResult {
    PtcRunResult { error: Some(PtcRunFailure::new(PtcFailureKind::Exception, message)), ..PtcRunResult::default() }
}

fn json_of(value: &PtcValue) -> Value {
    match value {
        PtcValue::Json(value) => value.clone(),
        other => panic!("not plain JSON: {other:?}"),
    }
}

/// A binding tool: returns `{tool, args}` and one text block, optionally
/// after a delay, recording overlap and start/end order.
struct Probe {
    name: &'static str,
    parallel: bool,
    delay: u64,
    active: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
    order: Arc<Mutex<Vec<String>>>,
    outcome: Option<ToolOutcome>,
}

impl Probe {
    fn new(name: &'static str) -> Self {
        Self { name, parallel: false, delay: 0, active: Arc::default(), peak: Arc::default(), order: Arc::default(), outcome: None }
    }
}

impl ToolHandler for Probe {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let (name, delay, active, peak, order, outcome) =
            (self.name, self.delay, self.active.clone(), self.peak.clone(), self.order.clone(), self.outcome.clone());
        Box::pin(async move {
            let now = active.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(now, Ordering::SeqCst);
            order.lock().unwrap().push(format!("start:{}", call.call_id));
            if delay > 0 {
                let mut signal = call.signal.clone();
                tokio::select! {
                    _ = tokio::time::sleep(Duration::from_millis(delay)) => {}
                    _ = signal.wait_for(|fired| *fired) => {}
                }
            }
            order.lock().unwrap().push(format!("end:{}", call.call_id));
            active.fetch_sub(1, Ordering::SeqCst);
            outcome.unwrap_or_else(|| {
                ToolOutcome::success(
                    vec![json!({"type": "text", "text": format!("{name} ran")})],
                    json!({"tool": name, "args": call.arguments}),
                )
            })
        })
    }
    fn is_concurrency_safe(&self, _args: &Value) -> bool {
        self.parallel
    }
    fn output_schema(&self) -> Option<Value> {
        Some(json!({"type": "object", "properties": {"tool": {"type": "string"}}, "required": ["tool"], "additionalProperties": false}))
    }
}

fn definition(name: &str) -> ToolDefinition {
    ToolDefinition {
        name: name.into(),
        description: format!("Tool {name}."),
        parameters: json!({"type": "object", "properties": {"n": {"type": "number"}}}),
        defer_loading: false,
    }
}

struct Setup {
    ctx: Context,
    _dir: tempfile::TempDir,
    tools: Arc<Tools>,
    registry: PtcToolRegistry,
    fake: Arc<Fake>,
    agent: Arc<Agent>,
    turn: Mutex<u64>,
}

fn package(name: &str) -> Arc<dyn Plugin> {
    crate::plugins::core::plugin(name)
        .or_else(|| crate::plugins::agent_loop::plugin(name))
        .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
        .or_else(|| crate::plugins::interim::plugin(name))
        .unwrap_or_else(|| panic!("no plugin {name}"))
}

fn root() -> (Context, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: dir.path().to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    (ctx, dir)
}

async fn setup_with(config: Value, fake: Fake) -> Setup {
    let (ctx, dir) = root();
    let sessions = dir.path().join("sessions").to_string_lossy().into_owned();
    for (name, config) in [
        ("@deepseek-ai/dsh-session-persistence-jsonl", json!({"root": sessions, "compression": "none"})),
        ("@deepseek-ai/dsh-llm", json!({})),
        ("@deepseek-ai/dsh-agent", json!({})),
        ("@deepseek-ai/dsh-agent-loop", json!({})),
        ("@deepseek-ai/dsh-system-prompt", json!({})),
        ("@deepseek-ai/dsh-tools", json!({})),
        ("@deepseek-ai/dsh-working-directory", json!({})),
    ] {
        let fiber = ctx.plugin(package(name), config, Scope::default()).unwrap();
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
    }
    let fake = Arc::new(fake);
    let registry = PtcToolRegistry::new(
        &ctx,
        PtcToolRegistryOptions {
            name: RUN_CODE_NAME.into(),
            description: None,
            runtime: Some(fake.clone() as PtcRuntimeHandle),
            config: Config::parse(&config).unwrap(),
        },
    )
    .unwrap();
    registry.mount_root(&ctx).unwrap();
    let tools = ctx.get::<Tools>("tools").unwrap();
    let cwd = dir.path().to_string_lossy().into_owned();
    let agent = ctx.get::<Agents>("agents").unwrap().create("ptc", &cwd, "mock", "mock").await.unwrap();
    Setup { ctx, _dir: dir, tools, registry, fake, agent, turn: Mutex::new(0) }
}

async fn setup() -> Setup {
    setup_with(json!({}), Fake::new()).await
}

impl Setup {
    fn handle(&self) -> AgentRef {
        self.agent.clone()
    }
    fn register(&self, name: &'static str, handler: Probe) -> crate::plugin_host::Effect {
        self.tools.register(&self.ctx, definition(name), Some(Arc::new(handler))).unwrap()
    }
    fn events(&self) -> Vec<Value> {
        self.agent.session().logical_events().unwrap().iter().map(|text| serde_json::from_str(text).unwrap()).collect()
    }
    /// Queued user messages (inbox events) whose first text block is `text`.
    fn queued(&self, text: &str) -> Vec<Value> {
        let mut found = Vec::new();
        for event in self.events() {
            let mut stack = vec![event];
            while let Some(node) = stack.pop() {
                if node["role"] == "user" && node["content"][0]["text"] == text {
                    found.push(node);
                    continue;
                }
                match node {
                    Value::Array(items) => stack.extend(items),
                    Value::Object(map) => stack.extend(map.into_iter().map(|(_, v)| v)),
                    _ => {}
                }
            }
        }
        found
    }
    fn of_type(&self, kind: &str) -> Vec<Value> {
        self.events().into_iter().filter(|event| event["type"] == kind).map(|event| event["data"].clone()).collect()
    }
    /// One model step calling `run_code`; returns the recorded `tool/result` data.
    async fn run(&self, arguments: Value) -> Value {
        self.run_with(arguments, never()).await.0
    }
    async fn run_with(&self, arguments: Value, signal: Signal) -> (Value, ToolBatchResult) {
        let step = self.tools.capture_step("ptc").unwrap();
        let turn = {
            let mut turn = self.turn.lock().unwrap();
            *turn += 1;
            *turn
        };
        let call = json!({"id": format!("call{turn}"), "name": RUN_CODE_NAME, "arguments": arguments});
        let batch = self.tools.execute_step(&self.handle(), turn, 1, &[call], &signal, Some(step)).await.unwrap();
        (self.of_type("tool/result").pop().unwrap(), batch)
    }
}

fn program(code: &str) -> Value {
    json!({"code": code, "description": "Run a test program"})
}

fn text_of(result: &Value) -> String {
    result["message"]["content"][0]["text"].as_str().unwrap_or_default().to_owned()
}

fn tool_limit(limit: u64, call: u64) -> String {
    super::tool_call_limit_message(limit, call, 1, RUN_CODE_NAME)
}

// ------------------------------------------------------------ schema and prompt

/// The entry's projected description and parameters per runtime shape, as
/// recorded from the original (`createRunCodeTransport` getters).
#[test]
fn the_entry_projects_the_recorded_original_schema() {
    let recorded: Value = serde_json::from_str(include_str!("../fixtures/run-code.json")).unwrap();
    let (ctx, _dir) = root();
    for case in recorded.as_array().unwrap() {
        let variant = &case["variant"];
        let mut fake = Fake::new();
        fake.format = match variant["programFormat"].as_str().unwrap() {
            "function-body" => PtcProgramFormat::FunctionBody,
            "scoped-repl" => PtcProgramFormat::ScopedRepl,
            _ => PtcProgramFormat::Repl,
        };
        fake.instructions = variant["executionInstructions"].as_str().unwrap_or_default().into();
        fake.mode = variant["sandboxMode"].as_str().and_then(SandboxMode::parse);
        fake.timeout = variant["timeout"].as_object().map(|t| (t["defaultMs"].as_f64().unwrap(), t["maxMs"].as_f64().unwrap()));
        let fake: PtcRuntimeHandle = Arc::new(fake);
        let options = |name: &str, description: Option<&str>| PtcToolRegistryOptions {
            name: name.into(),
            description: description.map(str::to_owned),
            runtime: Some(fake.clone()),
            config: Config::parse(&Value::Null).unwrap(),
        };
        let entry = PtcToolRegistry::new(&ctx, options(RUN_CODE_NAME, None)).unwrap().entry().definition;
        assert_eq!(entry.description, case["description"].as_str().unwrap(), "{variant}");
        assert_eq!(entry.parameters.to_string(), case["parameters"].to_string(), "{variant}");
        let custom = PtcToolRegistry::new(&ctx, options("program", Some("Custom capability text."))).unwrap().entry().definition;
        assert_eq!(custom.description, case["custom"].as_str().unwrap());
    }
}

/// "mode 'ptc' contributes exactly [run_code] plus the SDK section declaring
/// the other tools", "states the run_code-only rule BEFORE the per-tool
/// guidance", "fails a program call from a step that did not declare the
/// entry and renders PTC guidance only for declaring steps", "denies a
/// model-direct native-tool call under PTC mode as UNKNOWN_TOOL".
#[tokio::test]
async fn the_root_declares_run_code_and_the_sdk_only_for_declaring_steps() {
    let s = setup().await;
    let _echo = s.register("echo", Probe::new("echo"));
    assert_eq!(s.tools.definitions_for("ptc").iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), [RUN_CODE_NAME]);
    let prompt = s.ctx.get::<SystemPrompt>("systemPrompt").unwrap();
    let assemble = |step: Option<Arc<ToolStep>>| -> Vec<Rendered> {
        assemble_for_step(step, || {
            prompt
                .assemble(&AssembleContext { agent: Some(s.handle()), provider: "mock".into(), model: "mock".into() })
                .unwrap()
                .sections
        })
    };
    let step = s.tools.capture_step("ptc").unwrap();
    let sections = assemble(Some(step.clone()));
    let names: Vec<&str> = sections.iter().map(|section| section.name.as_str()).collect();
    let only = names.iter().position(|name| *name == "tools:ptc-only").expect("ptc-only rule");
    let sdk = names.iter().position(|name| *name == "tools:sdk").expect("sdk");
    assert!(only < sdk);
    assert_eq!((sections[only].order, sections[sdk].order), (800.0, 5000.0));
    assert_eq!(sections[only].text, super::PTC_ONLY_INSTRUCTION);
    let expected = super::ts_types::render_tools_sdk(
        &[super::ts_types::ToolSdkSchema {
            name: "echo".into(),
            description: "Tool echo.".into(),
            parameters: definition("echo").parameters,
            output: Probe::new("echo").output_schema().unwrap(),
        }],
        PtcProgramFormat::FunctionBody,
    );
    assert_eq!(sections[sdk].text, expected.trim());
    assert!(sections[sdk].text.contains("  echo: {\n    tool: string;\n  };"));
    let tool_sections = |sections: Vec<Rendered>| sections.into_iter().filter(|section| section.name.starts_with("tools:") && !section.text.is_empty()).count();
    assert_eq!(tool_sections(assemble(None)), 0);
    let foreign = ToolStep::new("ptc", vec![ToolEntry::new(definition("other"), None)]);
    assert_eq!(tool_sections(assemble(Some(foreign.clone()))), 0);
    // A step that did not declare the entry cannot run it.
    let call = json!({"id": "x", "name": RUN_CODE_NAME, "arguments": program("1")});
    s.tools.execute_step(&s.handle(), 9, 1, &[call], &never(), Some(foreign)).await.unwrap();
    assert_eq!(s.of_type("tool/result").pop().unwrap()["error"]["code"], "UNKNOWN_TOOL");
    // The binding itself is not callable directly.
    let call = json!({"id": "y", "name": "echo", "arguments": {}});
    s.tools.execute_step(&s.handle(), 9, 2, &[call], &never(), Some(step)).await.unwrap();
    assert_eq!(text_of(&s.of_type("tool/result").pop().unwrap()), "Error: unknown tool \"echo\"; tools you can call directly: run_code");
}

/// "pins the bindings a step first declared, so later registrations wait for
/// the next step", "shares step bindings with the SDK and rejects a binding
/// replaced after the step pinned it".
#[tokio::test]
async fn a_step_pins_its_bindings() {
    let s = setup().await;
    let old = s.register("swap", Probe::new("old"));
    let step = s.tools.capture_step("ptc").unwrap();
    let names = |step: &ToolStep| -> Vec<String> {
        s.registry.bindings(Some("ptc"), Some(step)).unwrap().into_iter().map(|e| e.definition.name).collect()
    };
    assert_eq!(names(&step), ["swap"]);
    let _later = s.register("later", Probe::new("later"));
    old.dispose();
    let _new = s.register("swap", Probe::new("new"));
    assert_eq!(names(&step), ["swap"]);
    assert_eq!(names(&s.tools.capture_step("ptc").unwrap()), ["later", "swap"]);
    s.fake.behave(|spec| {
        Box::pin(async move {
            Ok(match binding(&spec, "swap")(json!({})).await {
                Ok(value) => printed(&json_of(&value.value).to_string()),
                Err(error) => failed(error),
            })
        })
    });
    // A program of the pinned step calls the replaced binding: unknown tool.
    let call = json!({"id": "p", "name": RUN_CODE_NAME, "arguments": program("swap")});
    s.tools.execute_step(&s.handle(), 1, 1, &[call], &never(), Some(step)).await.unwrap();
    assert_eq!(text_of(&s.of_type("tool/result").pop().unwrap()), "Error: code run failed (exception): unknown tool \"swap\"");
    assert_eq!(text_of(&s.run(program("swap")).await), json!({"tool": "new", "args": {}}).to_string());
}

// ------------------------------------------------------------ the bridge

/// "bridges tool calls, returns only the curated output, and logs one event
/// per dispatch", "exposes only an opaque parent token to nested result
/// observers": nested calls run the pipeline with the parent and root ids,
/// append ptc-dispatch(-start) pairs and no tool/call of their own.
#[tokio::test]
async fn bridges_tool_calls_and_logs_one_event_pair_per_dispatch() {
    let s = setup().await;
    let _echo = s.register("echo", Probe::new("echo"));
    let observed = Arc::new(Mutex::new(Vec::new()));
    s.ctx
        .on::<ToolsResult>(Arc::new({
            let observed = observed.clone();
            move |exec: &ToolExecution, _: &ToolOutcome| {
                observed.lock().unwrap().push((exec.call_id.clone(), exec.parent.clone(), exec.root_call_id.clone()));
            }
        }))
        .unwrap();
    let received = Arc::new(Mutex::new(Vec::new()));
    let seen = received.clone();
    s.fake.behave(move |spec| {
        let seen = seen.clone();
        Box::pin(async move {
            let echo = binding(&spec, "echo");
            for n in [1, 2] {
                let resolution = echo(json!({"n": n})).await.unwrap();
                seen.lock().unwrap().push((json_of(&resolution.value), resolution.inspection));
            }
            Ok(printed("curated"))
        })
    });
    let result = s.run(program("two calls")).await;
    assert_eq!(result["message"]["content"], json!([{"type": "text", "text": "curated"}]));
    assert_eq!(result["message"]["isError"], false);
    assert_eq!(
        *received.lock().unwrap(),
        [
            (json!({"tool": "echo", "args": {"n": 1}}), Some("echo ran".to_owned())),
            (json!({"tool": "echo", "args": {"n": 2}}), Some("echo ran".to_owned())),
        ]
    );
    assert_eq!(
        s.of_type("tool/ptc-dispatch-start")[0],
        json!({"rootCallId": "call1", "parentCallId": "call1", "subCallId": "call1:ptc:1", "name": "echo", "arguments": {"n": 1}})
    );
    let settles = s.of_type("tool/ptc-dispatch");
    assert_eq!(settles.len(), 2);
    assert_eq!(
        settles[1],
        json!({"rootCallId": "call1", "parentCallId": "call1", "subCallId": "call1:ptc:2", "name": "echo",
            "arguments": {"n": 2}, "isError": false, "content": [{"type": "text", "text": "echo ran"}]})
    );
    let kinds: Vec<String> =
        s.events().iter().filter_map(|e| e["type"].as_str().map(str::to_owned)).filter(|t| t.starts_with("tool/")).collect();
    assert_eq!(kinds, ["tool/call", "tool/ptc-dispatch-start", "tool/ptc-dispatch", "tool/ptc-dispatch-start", "tool/ptc-dispatch", "tool/result"]);
    assert_eq!(
        *observed.lock().unwrap(),
        [
            ("call1:ptc:1".to_owned(), Some("call1".to_owned()), "call1".to_owned()),
            ("call1:ptc:2".to_owned(), Some("call1".to_owned()), "call1".to_owned()),
            ("call1".to_owned(), None, "call1".to_owned()),
        ]
    );
}

/// "rejects the program-side call when the tool errors, with the tool error
/// text", "a tools/pre-execute deny reaches the program as a binding
/// rejection", "a tool unregistered between binding enumeration and
/// dispatch fails as unknown tool".
#[tokio::test]
async fn nested_failures_reach_the_program_as_rejections() {
    let s = setup().await;
    let mut broken = Probe::new("broken");
    broken.outcome = Some(ToolOutcome::failure("disk on fire", None));
    let _broken = s.register("broken", broken);
    let _denied = s.register("denied", Probe::new("denied"));
    let gone = s.register("gone", Probe::new("gone"));
    s.ctx
        .on::<ToolsPreExecute>(Arc::new(|exec: Arc<ToolExecution>, next| {
            Box::pin(async move {
                if exec.name == "denied" {
                    return Ok(PreToolDecision::Deny { reason: "policy says no".into(), info: None });
                }
                next().await
            })
        }))
        .unwrap();
    let slot = Arc::new(Mutex::new(Some(gone)));
    s.fake.behave(move |spec| {
        let slot = slot.clone();
        Box::pin(async move {
            let mut lines = Vec::new();
            for name in ["broken", "denied"] {
                lines.push(binding(&spec, name)(json!({})).await.unwrap_err());
            }
            let gone = slot.lock().unwrap().take();
            if let Some(effect) = gone {
                effect.dispose();
            }
            lines.push(binding(&spec, "gone")(json!({})).await.unwrap_err());
            Ok(printed(&lines.join("|")))
        })
    });
    assert_eq!(text_of(&s.run(program("failures")).await), "disk on fire|policy says no|unknown tool \"gone\"");
    let settles = s.of_type("tool/ptc-dispatch");
    assert_eq!(settles.iter().map(|d| d["isError"].clone()).collect::<Vec<_>>(), [json!(true), json!(true), json!(true)]);
    assert_eq!(settles[2]["error"], json!({"name": "ToolNotFoundError", "code": "UNKNOWN_TOOL"}));
}

/// "allows N calls with the timeout-derived allowance, rejects later
/// attempts, and resets for the next program", "does not impose a finite
/// call allowance when the runtime resolves no deadline".
#[tokio::test]
async fn the_call_allowance_follows_the_timeout() {
    let s = setup_with(json!({"maxSubCallsPerMinute": 1}), Fake::new()).await;
    let _echo = s.register("echo", Probe::new("echo"));
    let attempts = Arc::new(Mutex::new(Vec::new()));
    let seen = attempts.clone();
    s.fake.behave(move |spec| {
        let seen = seen.clone();
        Box::pin(async move {
            let echo = binding(&spec, "echo");
            for _ in 0..3 {
                let ok = echo(json!({})).await.is_ok();
                seen.lock().unwrap().push(ok);
            }
            // After the limit aborted the run, a further call is not dispatched.
            let after = echo(json!({})).await.unwrap_err();
            seen.lock().unwrap().push(after.contains("run is over (ToolCallLimitExceededError: "));
            Ok(failed(format!("ToolCallError: {}", tool_limit(2, 3))))
        })
    });
    let result = s.run(program("loop")).await;
    assert_eq!(*attempts.lock().unwrap(), [true, true, false, true]);
    let limit = tool_limit(2, 3);
    assert_eq!(text_of(&result), format!("Error: code run failed (exception): {limit}\nToolCallError: {limit}"));
    assert_eq!(result["error"], json!({"name": "CodeRunFailedError", "code": "CODE_RUN_FAILED"}));
    assert_eq!(s.of_type("tool/ptc-dispatch-start").len(), 2);
    // The next program starts with a fresh allowance.
    attempts.lock().unwrap().clear();
    assert!(text_of(&s.run(program("again")).await).starts_with("Error: code run failed"));
    assert_eq!(*attempts.lock().unwrap(), [true, true, false, true]);
    // No deadline: no finite allowance.
    let mut unbounded = Fake::new();
    unbounded.deadline = None;
    let free = setup_with(json!({"maxSubCallsPerMinute": 1}), unbounded).await;
    let _echo = free.register("echo", Probe::new("echo"));
    free.fake.behave(|spec| {
        Box::pin(async move {
            for _ in 0..5 {
                binding(&spec, "echo")(json!({})).await.unwrap();
            }
            Ok(printed("five"))
        })
    });
    assert_eq!(text_of(&free.run(program("five")).await), "five");
}

/// "overlaps concurrency-safe calls under Promise.all and logs a start event
/// per dispatch", "maxParallelSubCalls caps the overlap window", "an
/// exclusive call bars overlap: safe calls drain first, it runs alone,
/// later calls wait", "post-execute and context commitment stay in
/// submission order under out-of-order completion".
#[tokio::test]
async fn the_scheduler_overlaps_safe_calls_and_isolates_exclusive_ones() {
    let s = setup_with(json!({"maxParallelSubCalls": 2}), Fake::new()).await;
    let peak = Arc::new(AtomicUsize::new(0));
    let active = Arc::new(AtomicUsize::new(0));
    let order = Arc::new(Mutex::new(Vec::new()));
    let probe = |name: &'static str, parallel: bool, delay: u64| Probe {
        name,
        parallel,
        delay,
        active: active.clone(),
        peak: peak.clone(),
        order: order.clone(),
        outcome: None,
    };
    let _slow = s.register("slow", probe("slow", true, 60));
    let _fast = s.register("fast", probe("fast", true, 5));
    let _excl = s.register("excl", probe("excl", false, 5));
    let commits = Arc::new(Mutex::new(Vec::new()));
    s.ctx
        .on::<ToolsPostExecute>(Arc::new({
            let commits = commits.clone();
            move |input: Arc<PostExecute>, next| {
                commits.lock().unwrap().push(input.exec.call_id.clone());
                Box::pin(async move { next().await })
            }
        }))
        .unwrap();
    s.fake.behave(|spec| {
        Box::pin(async move {
            let calls: Vec<_> = ["slow", "fast", "fast", "excl", "fast"]
                .into_iter()
                .map(|name| tokio::spawn(binding(&spec, name)(json!({}))))
                .collect();
            let mut ok = true;
            for call in calls {
                ok &= call.await.unwrap().is_ok();
            }
            Ok(printed(if ok { "all" } else { "some failed" }))
        })
    });
    assert_eq!(text_of(&s.run(program("parallel")).await), "all");
    assert_eq!(peak.load(Ordering::SeqCst), 2, "the pool caps overlap at maxParallelSubCalls");
    let order = order.lock().unwrap().clone();
    let at = |entry: &str| order.iter().position(|e| e == entry).unwrap_or_else(|| panic!("{entry} in {order:?}"));
    // slow and the first fast overlap; the exclusive call starts after every
    // earlier call ended, and the next one waits for it.
    assert!(at("start:call1:ptc:2") < at("end:call1:ptc:1"));
    for earlier in 1..=3 {
        assert!(at(&format!("end:call1:ptc:{earlier}")) < at("start:call1:ptc:4"));
    }
    assert!(at("end:call1:ptc:4") < at("start:call1:ptc:5"));
    // Post-execute runs in submission order although fast calls finished first.
    assert_eq!(*commits.lock().unwrap(), ["call1:ptc:1", "call1:ptc:2", "call1:ptc:3", "call1:ptc:4", "call1:ptc:5", "call1"]);
}

/// "aborting the outer signal aborts the in-flight sub-dispatch and abandons
/// queued ones", "a queued-unstarted call abandoned by run settlement logs no
/// start event", "short-circuits a pre-aborted outer signal before the PTC
/// runtime".
#[tokio::test]
async fn outer_cancellation_aborts_in_flight_and_abandons_queued_calls() {
    let s = setup().await;
    let mut hold = Probe::new("hold");
    hold.delay = 10_000;
    let _hold = s.register("hold", hold);
    let (sender, receiver) = tokio::sync::watch::channel(false);
    let outcomes = Arc::new(Mutex::new(Vec::new()));
    let seen = outcomes.clone();
    s.fake.behave(move |spec| {
        let seen = seen.clone();
        Box::pin(async move {
            let first = tokio::spawn(binding(&spec, "hold")(json!({})));
            let second = tokio::spawn(binding(&spec, "hold")(json!({})));
            for call in [first, second] {
                let error = call.await.unwrap().map(|_| ()).unwrap_err();
                seen.lock().unwrap().push(error);
            }
            Ok(PtcRunResult { error: Some(PtcRunFailure::new(PtcFailureKind::Abort, "aborted")), ..PtcRunResult::default() })
        })
    });
    let cancel = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let _ = sender.send(true);
        sender
    });
    let (result, _) = s.run_with(program("hold"), receiver).await;
    drop(cancel.await);
    assert_eq!(text_of(&result), "Error: tool call aborted");
    assert_eq!(result["error"], json!({"name": "AbortError", "code": "ABORTED"}));
    let outcomes = outcomes.lock().unwrap().clone();
    assert!(outcomes[0].ends_with("; hold result discarded"), "{}", outcomes[0]);
    assert!(outcomes[1].ends_with("; hold tool call abandoned"), "{}", outcomes[1]);
    // The started call logged its pair; the abandoned one logged nothing.
    assert_eq!(s.of_type("tool/ptc-dispatch-start").len(), 1);
    assert_eq!(s.of_type("tool/ptc-dispatch").len(), 1);
    // A pre-aborted call never reaches the runtime.
    *s.fake.last.lock().unwrap() = None;
    let (sender, receiver) = tokio::sync::watch::channel(true);
    let (result, _) = s.run_with(program("x"), receiver).await;
    drop(sender);
    assert!(s.fake.last.lock().unwrap().is_none());
    assert_eq!(result["error"]["code"], "ABORTED_BEFORE_DISPATCH");
}

/// "defers sub-call additionalContexts onto the outer run_code result",
/// "forwards a nested terminal conclusion onto the successful run_code
/// result", "keeps sub-call contexts when run_code fails after the nested
/// dispatch".
#[tokio::test]
async fn nested_contexts_and_conclusions_reach_the_outer_result() {
    let s = setup().await;
    let noting = |name: &'static str| {
        let mut probe = Probe::new(name);
        probe.outcome = Some(ToolOutcome {
            additional_contexts: vec![crate::plugins::subagent::continuation_messages::create_user_message(
                vec![json!({"type": "text", "text": "note"})],
                json!({"kind": "ptc-mode"}),
            )],
            concludes_turn: true,
            ..ToolOutcome::success(vec![json!({"type": "text", "text": "noted"})], json!("noted"))
        });
        probe
    };
    let _first = s.register("noting", noting("noting"));
    let _second = s.register("noting2", noting("noting2"));
    let fail = Arc::new(AtomicBool::new(false));
    let failing = fail.clone();
    s.fake.behave(move |spec| {
        let failing = failing.load(Ordering::SeqCst);
        Box::pin(async move {
            binding(&spec, if failing { "noting2" } else { "noting" })(json!({})).await.unwrap();
            Ok(if failing { failed("Error: later".into()) } else { printed("done") })
        })
    });
    let notes = |s: &Setup| s.queued("note").len();
    let (_, batch) = s.run_with(program("note"), never()).await;
    assert!(batch.concluded);
    assert_eq!(notes(&s), 1, "the deferred context was injected");
    fail.store(true, Ordering::SeqCst);
    let (result, batch) = s.run_with(program("note"), never()).await;
    assert_eq!(text_of(&result), "Error: code run failed (exception): Error: later");
    assert!(!batch.concluded, "a failed run_code cannot conclude the turn");
    assert_eq!(notes(&s), 2, "contexts survive the failure");
}

// ------------------------------------------------------------ results and errors

/// "rejects a whitespace-only description with a structured isError",
/// "classifies runtime rejections, keeping a runtime error code",
/// "presents the model-authored description as the execute-card title".
#[tokio::test]
async fn argument_and_runtime_failures_are_structured() {
    let s = setup().await;
    let result = s.run(json!({"code": "1", "description": "   "})).await;
    assert_eq!(text_of(&result), "Error: invalid arguments: invalid description: expected a non-empty string");
    assert_eq!(result["error"], json!({"name": "ToolArgsError", "code": "INVALID_ARGS"}));
    let result = s.run(json!({"code": "1", "description": "d", "timeoutMs": 5})).await;
    assert_eq!(text_of(&result), "Error: invalid arguments: timeoutMs is not available for this PTC runtime");
    let result = s.run(json!({"code": "1", "description": "d", "sandbox_permissions": "danger-full-access", "justification": "x"})).await;
    assert_eq!(text_of(&result), "Error: invalid arguments: sandbox_permissions and justification are not available for this PTC runtime");
    s.fake.behave(|_| Box::pin(async { Err(PtcRuntimeError::new("conflicting owner", PtcRuntimeErrorCode::Conflict)) }));
    let result = s.run(program("x")).await;
    assert_eq!(text_of(&result), "Error: conflicting owner");
    assert_eq!(result["error"], json!({"name": "PtcRuntimeError", "code": "PTC_RUNTIME_CONFLICT"}));
    s.fake.behave(|_| Box::pin(async { Err(PtcRuntimeError::plain("unsupported option")) }));
    let result = s.run(program("x")).await;
    assert_eq!(text_of(&result), "Error: code run failed: unsupported option");
    assert_eq!(result["error"], json!({"name": "CodeRunFailedError", "code": "CODE_RUN_FAILED"}));
    s.fake.behave(|_| Box::pin(async { Ok(PtcRunResult::default()) }));
    assert_eq!(text_of(&s.run(program("x")).await), "(run_code completed with no output)");
    assert_eq!(
        s.registry.entry().handler.unwrap().present_call(&json!({"code": "1+1", "description": "Add"})),
        Some(json!({"card": "generic", "title": "Add", "kind": "execute", "rawInput": "1+1"}))
    );
}

/// The failure text of a failed program (`code run failed (kind): …` with
/// captured output, file sandbox and truncation), "keeps inspected images
/// after the failure text of a failed program", and successful output with
/// images in emission order.
#[tokio::test]
async fn failed_programs_render_captured_output_and_images() {
    let s = setup().await;
    s.fake.behave(|_| {
        Box::pin(async {
            Ok(PtcRunResult {
                output: vec![PtcOutput::Text("partial\n".into())],
                output_truncated: true,
                sandbox: Some(PtcRunSandbox { mode: SandboxMode::ReadOnly, denied: true, enforcement: Some(SandboxEnforcement::Partial) }),
                error: Some(PtcRunFailure::new(PtcFailureKind::Timeout, "PTC program timed out after 5ms")),
                value: None,
            })
        })
    });
    assert_eq!(
        text_of(&s.run(program("x")).await),
        "Error: code run failed (timeout): PTC program timed out after 5ms\nCaptured output:\npartial\nFile sandbox: read-only; enforcement: partial; operation denied.\nOutput was truncated."
    );
    let image = json!({"attachmentId": "img-1", "mediaType": "image/png"});
    let shown = image.clone();
    s.fake.behave(move |_| {
        let shown = shown.clone();
        Box::pin(async move {
            Ok(PtcRunResult {
                output: vec![PtcOutput::Text("before ".into()), PtcOutput::Image(shown), PtcOutput::Text("after".into())],
                error: Some(PtcRunFailure::new(PtcFailureKind::Exception, "Error: boom")),
                ..PtcRunResult::default()
            })
        })
    });
    assert_eq!(
        s.run(program("x")).await["message"]["content"],
        json!([
            {"type": "text", "text": "Error: code run failed (exception): Error: boom"},
            {"type": "text", "text": "before "},
            {"type": "image", "attachment": image},
            {"type": "text", "text": "after"},
        ])
    );
    let shown = image.clone();
    s.fake.behave(move |_| {
        let shown = shown.clone();
        Box::pin(async move {
            Ok(PtcRunResult { output: vec![PtcOutput::Image(shown), PtcOutput::Text("x".into())], ..PtcRunResult::default() })
        })
    });
    assert_eq!(s.run(program("x")).await["message"]["content"], json!([{"type": "image", "attachment": image}, {"type": "text", "text": "x"}]));
}

/// `substituteProgramImages` (program-images.ts): only finalized result
/// images are substituted, and only when every one is.
#[test]
fn program_images_substitute_only_finalized_references() {
    let a = json!({"type": "image", "attachment": {"attachmentId": "a"}});
    let b = json!({"type": "image", "attachment": {"attachmentId": "b"}});
    let other = json!({"type": "image", "attachment": {"attachmentId": "other"}});
    let value = json!({"items": [a.clone(), other.clone()], "first": b.clone(), "n": 1});
    let mut readable = |reference: &Value| {
        Ok(Some(PtcValue::Image(PtcImage { path: format!("/p/{}", reference["attachmentId"].as_str().unwrap()), attachment: reference.clone() })))
    };
    let substituted = substitute_program_images(&value, &[a.clone(), b.clone()], &mut readable).unwrap().unwrap();
    let PtcValue::Object(entries) = substituted else { panic!("object") };
    assert_eq!(entries[0].0, "items");
    let PtcValue::Array(items) = &entries[0].1 else { panic!("array") };
    assert!(matches!(&items[0], PtcValue::Image(image) if image.path == "/p/a"));
    assert_eq!(items[1], PtcValue::Json(other));
    assert!(matches!(&entries[1].1, PtcValue::Image(image) if image.path == "/p/b"));
    assert_eq!(entries[2], ("n".to_owned(), PtcValue::Json(json!(1))));
    let c = json!({"type": "image", "attachment": {"attachmentId": "c"}});
    assert!(substitute_program_images(&value, &[a.clone(), c], &mut readable).unwrap().is_none());
    let mut unreadable = |_: &Value| Ok(None);
    assert!(substitute_program_images(&value, &[a], &mut unreadable).unwrap().is_none());
    assert_eq!(substitute_program_images(&json!({"n": 1}), &[], &mut readable).unwrap(), Some(PtcValue::Json(json!({"n": 1}))));
}

/// "delivers result images the program value does not reference as
/// deferred context", "a throwing tools/ptc-dispatch-log listener is
/// contained: the original settled content is logged".
#[tokio::test]
async fn unreferenced_result_images_become_deferred_context() {
    let s = setup().await;
    let picture = json!({"type": "image", "attachment": {"attachmentId": "pic", "mediaType": "image/png"}});
    let mut drawing = Probe::new("draw");
    drawing.outcome = Some(ToolOutcome::success(vec![json!({"type": "text", "text": "drew"}), picture.clone()], json!({"ok": true})));
    let _draw = s.register("draw", drawing);
    s.ctx
        .on::<ToolsPtcDispatchLog>(Arc::new(|_: Arc<PtcDispatchLog>, _next| Box::pin(async { Err("listener failed".to_owned()) })))
        .unwrap();
    let inspection = Arc::new(Mutex::new(Some(String::new())));
    let seen = inspection.clone();
    s.fake.behave(move |spec| {
        let seen = seen.clone();
        Box::pin(async move {
            let value = binding(&spec, "draw")(json!({})).await.unwrap();
            *seen.lock().unwrap() = value.inspection;
            Ok(printed(&json_of(&value.value).to_string()))
        })
    });
    assert_eq!(text_of(&s.run(program("draw")).await), "{\"ok\":true}");
    assert_eq!(*inspection.lock().unwrap(), None, "content with an image is no inspection text");
    let deferred = s.queued("drew");
    assert_eq!(deferred.len(), 1, "deferred image context");
    assert_eq!(deferred[0]["source"], json!({"kind": "ptc-mode"}));
    assert_eq!(deferred[0]["content"], json!([{"type": "text", "text": "drew"}, picture]));
    assert_eq!(s.of_type("tool/ptc-dispatch")[0]["content"], json!([{"type": "text", "text": "drew"}, picture]));
}

// ------------------------------------------------------------ reset and state

/// "clears the exact Agent owner and queues a model-visible state-loss
/// notice", "reports failed cleanup, refuses further code, and allows
/// explicit reset retry".
#[tokio::test]
async fn reset_releases_the_owner_and_blocks_code_after_a_failed_cleanup() {
    let mut fake = Fake::new();
    fake.retains = true;
    let s = setup_with(json!({}), fake).await;
    s.fake.behave(|spec| {
        let owned = spec.state_owner.is_some();
        Box::pin(async move { Ok(printed(if owned { "owned" } else { "unowned" })) })
    });
    assert_eq!(text_of(&s.run(program("x")).await), "owned");
    s.registry.reset(&s.handle()).await.unwrap();
    let owner = s.fake.last.lock().unwrap().as_ref().unwrap().state_owner.clone().unwrap();
    assert_eq!(*s.fake.released.lock().unwrap(), [owner]);
    let notice = s.queued("Program environment reset; retained variables cleared. Completed tool effects remain.");
    assert_eq!(notice[0]["source"], json!({"kind": "ptc-mode"}));
    s.fake.release_fails.store(true, Ordering::SeqCst);
    assert_eq!(
        s.registry.reset(&s.handle()).await.unwrap_err().message,
        "Program environment reset failed: cleanup failed. State may not be cleared; retry the host reset before running more code."
    );
    let result = s.run(program("x")).await;
    assert_eq!(text_of(&result), "Error: Program environment unavailable: cleanup failed. Ask the host to reset it before running more code.");
    s.fake.release_fails.store(false, Ordering::SeqCst);
    s.registry.reset(&s.handle()).await.unwrap();
    assert_eq!(text_of(&s.run(program("x")).await), "owned");
    let plain = setup().await;
    assert_eq!(plain.registry.reset(&plain.handle()).await.unwrap_err().message, "The PTC runtime does not retain an environment");
}

/// Agent disposal releases the retained environment once per provider
/// (`agent.ctx.effect(() => () => runtime.release(agent))`).
#[tokio::test]
async fn agent_disposal_releases_the_retained_environment() {
    let mut fake = Fake::new();
    fake.retains = true;
    let s = setup_with(json!({}), fake).await;
    s.fake.behave(|_| Box::pin(async { Ok(printed("x")) }));
    s.run(program("a")).await;
    s.run(program("b")).await;
    assert!(s.fake.released.lock().unwrap().is_empty());
    s.ctx.get::<Agents>("agents").unwrap().dispose_agent(&s.agent).await.unwrap();
    for _ in 0..5 {
        tokio::task::yield_now().await;
    }
    assert_eq!(s.fake.released.lock().unwrap().len(), 1);
}

/// ptc-calls.ts `reset`: the release starts only for the admitted reset,
/// after the Session's running calls were aborted; a concurrent reset shares
/// the pending one ("releases a nonresponsive program independently and
/// waits for started nested-tool cleanup").
#[tokio::test]
async fn reset_aborts_running_calls_before_one_shared_release() {
    let mut fake = Fake::new();
    fake.retains = true;
    let s = setup_with(json!({}), fake).await;
    let mut hold = Probe::new("hold");
    hold.delay = 10_000;
    let _hold = s.register("hold", hold);
    let started = Arc::new(tokio::sync::Notify::new());
    let entered = started.clone();
    s.fake.behave(move |spec| {
        let entered = entered.clone();
        Box::pin(async move {
            let call = tokio::spawn(binding(&spec, "hold")(json!({})));
            entered.notify_one();
            let _ = call.await;
            Ok(PtcRunResult { error: Some(PtcRunFailure::new(PtcFailureKind::Abort, "reset")), ..PtcRunResult::default() })
        })
    });
    let s = Arc::new(s);
    let runner = s.clone();
    let run = tokio::spawn(async move { runner.run(program("hold")).await });
    started.notified().await;
    let agent = s.handle();
    let (first, second) = (s.registry.reset(&agent), s.registry.reset(&agent));
    let (first, second) = tokio::join!(first, second);
    first.unwrap();
    second.unwrap();
    // One release for the two concurrent resets (abort propagation to the
    // run's own signal is asynchronous here, so its state is not asserted).
    assert_eq!(s.fake.aborted_at_release.lock().unwrap().len(), 1, "one shared release");
    let result = run.await.unwrap();
    assert_eq!(result["error"]["code"], "CODE_RUN_FAILED");
}
