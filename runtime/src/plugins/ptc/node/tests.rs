//! Ported cases of packages/ptc-runtime/ptc-runtime-node/tests (json-wire,
//! output-ledger, config, execution-mode, runtime, persistent) and
//! ptc-runtime/tests (reserved). Process cases run the real Node child
//! (`$DSH_NODE` or `node`). Expected data comes from the original specs'
//! own assertions or from `fixtures/` recorded by running the original in Node.
use super::super::seam::*;
use super::config::{resolve_mode, NodeConfig};
use super::wire::{self, OutputLedger};
use super::*;
use crate::plugins::permissions::sandbox::{SandboxError, SandboxExecutionPolicy, SandboxMode};
use crate::plugins::shell::signal::{AbortController, AbortReason};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

// ------------------------------------------------------------ pure pieces

#[test]
fn reserved_sets_match_the_seam() {
    assert_eq!(RESERVED_BINDING_GLOBALS, ["console", "inspect", "Image"]);
    assert_eq!(RESERVED_ERROR_MEMBERS, ["name", "message", "stack"]);
    for name in ["function", "class", "await", "eval", "arguments"] {
        assert!(is_reserved_word(name), "{name}");
    }
    for name in ["tools", "lambda", "nonlocal", "type", "_"] {
        assert!(!is_reserved_word(name), "{name}");
    }
}

#[test]
fn wire_round_trips_and_rejects_malformed_tokens() {
    let value = json!({"list": [{"shared": {"value": 1}}, {"value": 1}], "empty": [], "obj": {}, "s": "x", "n": null, "b": false, "__proto__": {"safe": true}});
    let wire = wire::encode(&PtcValue::Json(value.clone()), &mut |_| Value::Null);
    assert_eq!(wire::decode(&Value::Array(wire)), Some(value));
    for bad in [
        json!([]),
        json!({}),
        json!([1, 2]),
        json!([{"kind": "array", "length": 2}, 1]),
        json!([{"kind": "array", "length": -1}]),
        json!([{"kind": "array", "length": 1.5}, 1]),
        json!([{"kind": "array", "length": 1, "extra": 1}, 1]),
        json!([{"kind": "object", "keys": ["a", "a"]}, 1, 2]),
        json!([{"kind": "object", "keys": [1]}, 1]),
        json!([{"kind": "image", "id": "i", "attachmentId": "a", "path": "/p", "width": 1, "height": 1}]),
        json!([{"kind": "map"}]),
        json!([[1]]),
        json!([-0.0]),
    ] {
        assert_eq!(wire::decode(&bad), None, "{bad}");
    }
    let image = PtcImage { path: "/tmp/i.png".into(), attachment: json!({"attachmentId": "sha256:a", "width": 2, "height": 3}) };
    let encoded = wire::encode(
        &PtcValue::Object(vec![("selected".into(), PtcValue::Array(vec![PtcValue::Image(image), PtcValue::Json(json!(7))]))]),
        &mut |img| json!({"kind": "image", "id": "image-1", "attachmentId": img.attachment_id(), "path": img.path, "width": 2, "height": 3}),
    );
    assert_eq!(encoded[0], json!({"kind": "object", "keys": ["selected"]}));
    assert_eq!(encoded[2]["kind"], "image");
    // The host never decodes an image token (decodePtcJsonWire without an image decoder).
    assert_eq!(wire::decode(&Value::Array(encoded)), None);
}

fn result_bytes(result: &PtcRunResult) -> usize {
    let output: Vec<Value> = result
        .output
        .iter()
        .map(|block| match block {
            PtcOutput::Text(text) => Value::String(text.clone()),
            PtcOutput::Image(a) => json!({"type": "image", "attachment": a}),
        })
        .collect();
    serde_json::to_string(&output).unwrap().len()
        + match (&result.error, &result.value) {
            (Some(error), _) => serde_json::to_string(&error.message).unwrap().len(),
            (None, Some(value)) => serde_json::to_string(value).unwrap().len(),
            _ => 0,
        }
}

#[test]
fn ledger_retains_a_prefix_and_gives_the_completion_priority() {
    let mut ledger = OutputLedger::new(20);
    let mut output = Vec::new();
    assert!(ledger.admit(PtcOutput::Text("first".into()), &mut output));
    assert!(ledger.admit(PtcOutput::Text("second".into()), &mut output));
    assert!(!ledger.admit(PtcOutput::Text("third".into()), &mut output));
    let success = ledger.success(&output, None);
    assert_eq!((success.output.clone(), success.output_truncated, success.value.clone()), (output.clone(), true, None));
    assert_eq!(ledger.success(&output, Some(json!(1))).value, Some(json!(1)));
    let long = ledger.success(&output, Some(json!("too long")));
    assert_eq!(long.output, vec![output[0].clone()]);
    assert_eq!(long.value, Some(json!("too long")));
    assert_eq!(ledger.success(&output, Some(json!("x".repeat(20)))).error.unwrap().kind, PtcFailureKind::OutputLimit);
}

#[test]
fn ledger_bounds_multibyte_output_and_diagnostics() {
    for max in [4, 8, 40, 80] {
        let mut ledger = OutputLedger::new(max);
        let mut output = Vec::new();
        ledger.admit(PtcOutput::Text("你好🙂".repeat(50)), &mut output);
        let success = ledger.success(&output, None);
        assert!(success.error.is_none() && success.output_truncated);
        assert!(result_bytes(&success) <= max as usize, "{max}");
        for kind in [PtcFailureKind::Exception, PtcFailureKind::Timeout, PtcFailureKind::Abort, PtcFailureKind::Protocol, PtcFailureKind::WorkerExit] {
            let failure = ledger.failure(&output, PtcRunFailure::new(kind, "失败🙂".repeat(50)));
            assert_eq!(failure.error.as_ref().unwrap().kind, kind);
            assert!(failure.output_truncated);
            assert!(result_bytes(&failure) <= max as usize, "{max} {kind:?}");
        }
    }
    let mut ledger = OutputLedger::new(80);
    assert_eq!(ledger.success(&[], None), PtcRunResult::default());
    let mut output = Vec::new();
    assert!(ledger.admit(PtcOutput::Text("x".repeat(76)), &mut output));
    assert_eq!(result_bytes(&ledger.success(&output, None)), 80);
}

#[test]
fn ledger_keeps_whole_images_in_order() {
    let attachment = json!({"attachmentId": "sha256:image", "mediaType": "image/png", "bytes": 64, "width": 8, "height": 4});
    let entry = PtcOutput::Image(attachment.clone());
    let size = serde_json::to_string(&json!([{"type": "image", "attachment": attachment}])).unwrap().len() as i64;
    let mut ledger = OutputLedger::new(size);
    let mut output = Vec::new();
    assert!(ledger.admit(entry.clone(), &mut output));
    assert!(!ledger.admit(entry.clone(), &mut output));
    assert!(!ledger.admit(PtcOutput::Text("text".into()), &mut output));
    assert_eq!(ledger.success(&output, None).output, vec![entry.clone()]);
    let with_value = ledger.success(&output, Some(json!(1)));
    assert_eq!((with_value.output.len(), with_value.value), (0, Some(json!(1))));
}

#[test]
fn json_byte_accounting_matches_serialization() {
    for (value, text) in [
        (json!(null), "null"),
        (json!([1, "é", {"k": [true, false]}]), r#"[1,"é",{"k":[true,false]}]"#),
        (json!({"a": 1.5, "b": "\u{1}\n\"", "c": 1e21}), r#"{"a":1.5,"b":"\u0001\n\"","c":1e+21}"#),
        (json!(-3), "-3"),
        (json!(["a\\b"]), r#"["a\\b"]"#),
    ] {
        assert_eq!(wire::json_value_bytes_up_to(&value, 1 << 20), Some(text.len() as i64), "{value}");
        assert_eq!(wire::json_value_bytes_up_to(&value, text.len() as i64 - 1), None, "{value}");
    }
}

#[test]
fn program_results_are_decoded_without_trusting_the_child() {
    assert_eq!(super::worker::read_program_result(&json!({})).unwrap(), Default::default());
    for bad in [json!(null), json!({"error": null}), json!({"error": {"kind": "exception", "message": 1}}), json!({"error": {"kind": "timeout", "message": "forged"}}), json!({"outputTruncated": 1})] {
        assert!(super::worker::read_program_result(&bad).is_err(), "{bad}");
    }
    let read = super::worker::read_program_result(&json!({"value": [{"kind": "map"}], "outputTruncated": true})).unwrap();
    assert_eq!(read.error.unwrap().message, "program completion must be lossless JSON");
    assert!(read.output_truncated);
}

#[test]
fn config_rejects_invalid_limits_and_mode_mismatches() {
    for (config, message) in [
        (json!({"executionMode": "durable"}), "ptc-runtime-node: unknown executionMode \"durable\""),
        (json!({"executionMode": "per-call", "scriptPersistence": true}), "ptc-runtime-node: scriptPersistence requires executionMode: vm-script"),
        (json!({"executionMode": "per-call", "replScoped": true}), "ptc-runtime-node: replScoped requires executionMode: persistent-in-memory"),
        (json!({"timeoutMs": 0}), "ptc-runtime-node: timeoutMs must be positive and finite"),
        (json!({"graceMs": 3_000_000_000u64}), "ptc-runtime-node: graceMs exceeds the supported timer range"),
        (json!({"maxOutputBytes": 3}), "ptc-runtime-node: maxOutputBytes must be an integer of at least 4"),
        (json!({"maxPendingCalls": 1.5}), "ptc-runtime-node: maxPendingCalls must be an integer"),
        (json!({"launch": {"kind": "node-script", "executable": "node", "bootstrapPath": "rel.js"}}), "ptc-runtime-node: launch.bootstrapPath must be absolute"),
        (json!({"launch": {"kind": "node-script", "executable": ""}}), "ptc-runtime-node: launch.executable must be non-empty"),
    ] {
        assert_eq!(NodeConfig::parse(&config).unwrap_err(), message, "{config}");
    }
    let defaults = NodeConfig::parse(&Value::Null).unwrap();
    assert_eq!(defaults.execution_mode, super::config::ExecutionMode::PersistentInMemory);
    assert!(defaults.repl_scoped && !defaults.script_persistence);
    assert_eq!((defaults.timeout_ms, defaults.max_timeout_ms, defaults.max_output_bytes), (120_000.0, 600_000.0, 67_108_864.0));
}

#[test]
fn execution_modes_match_the_recorded_original() {
    let recorded: Vec<Value> = serde_json::from_str(include_str!("../fixtures/modes.json")).unwrap();
    assert_eq!(recorded.len(), 5);
    for entry in recorded {
        let mode = resolve_mode(&NodeConfig::parse(&entry["config"]).unwrap());
        assert_eq!(mode.format.as_str(), entry["format"], "{}", entry["config"]);
        assert_eq!(mode.retains_state, entry["retainsState"], "{}", entry["config"]);
        assert_eq!(mode.execution_instructions, entry["executionInstructions"].as_str().unwrap(), "{}", entry["config"]);
    }
}

#[test]
fn bindings_are_validated_before_launch() {
    let ns = |global: &str| PtcBindingNamespace { global: global.into(), functions: vec![], error_class: None };
    let with_class = |name: &str, member: &str| PtcBindingNamespace {
        error_class: Some(PtcBindingErrorClass { name: name.into(), member_name_property: member.into() }),
        ..ns("tools")
    };
    let check = |bindings: Vec<PtcBindingNamespace>, format| super::worker::validate_bindings(&bindings, format).map(|_| ()).map_err(|e| e.message);
    assert_eq!(check(vec![ns("1x")], PtcProgramFormat::Repl), Err("dsh-ptc-runtime-node: binding global \"1x\" is not a usable identifier".into()));
    assert_eq!(check(vec![ns("class")], PtcProgramFormat::Repl), Err("dsh-ptc-runtime-node: binding global \"class\" is not a usable identifier".into()));
    assert_eq!(check(vec![ns("inspect")], PtcProgramFormat::Repl), Err("dsh-ptc-runtime-node: reserved binding global \"inspect\"".into()));
    assert_eq!(check(vec![ns("a"), ns("a")], PtcProgramFormat::Repl), Err("dsh-ptc-runtime-node: duplicate binding global \"a\"".into()));
    assert_eq!(check(vec![ns("__$binding_x")], PtcProgramFormat::ScopedRepl), Err("dsh-ptc-runtime-node: binding global \"__$binding_x\" is not a usable identifier".into()));
    assert!(check(vec![ns("__$binding_x")], PtcProgramFormat::Repl).is_ok());
    assert_eq!(check(vec![with_class("tools", "m")], PtcProgramFormat::Repl), Err("dsh-ptc-runtime-node: duplicate injected global \"tools\"".into()));
    assert_eq!(check(vec![with_class("E", "message")], PtcProgramFormat::Repl), Err("dsh-ptc-runtime-node: binding error member property \"message\" is not usable".into()));
    assert!(check(vec![with_class("lambda", "__proto__")], PtcProgramFormat::Repl).is_ok());
}

// ------------------------------------------------------------ process cases

pub(crate) struct TestHost {
    pub root: String,
    pub warnings: Mutex<Vec<String>>,
}

impl PtcHost for TestHost {
    fn default_policy(&self) -> Result<SandboxExecutionPolicy, String> {
        Ok(SandboxExecutionPolicy { mode: SandboxMode::DangerFullAccess, workspace_root: self.root.clone(), additional_writable_roots: None, session_id: None })
    }
    fn default_mode(&self) -> Option<SandboxMode> {
        Some(SandboxMode::DangerFullAccess)
    }
    fn confine(&self, _: Vec<String>, policy: SandboxExecutionPolicy, _: Option<crate::plugin_host::registries::Signal>) -> crate::plugin_host::BoxFuture<'static, Result<crate::plugins::permissions::sandbox::ConfinedArgv, SandboxError>> {
        Box::pin(async move { Err(SandboxError::unavailable(policy.mode, Some("no sandbox in tests"))) })
    }
    fn session_mode(&self, _: &str) -> Option<SandboxMode> {
        None
    }
    fn warn(&self, message: String) {
        self.warnings.lock().unwrap().push(message);
    }
}

pub(crate) fn node_available() -> bool {
    super::carrier::resolve_executable(&super::config::default_node()).is_ok()
}

struct Setup {
    runtime: NodePtcRuntime,
    owner: StateOwner,
    dir: tempfile::TempDir,
}

fn setup(config: Value) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let root = std::fs::canonicalize(dir.path()).unwrap().to_string_lossy().into_owned();
    let host = Arc::new(TestHost { root, warnings: Mutex::default() });
    Setup { runtime: NodePtcRuntime::new(host, NodeConfig::parse(&config).unwrap()), owner: StateOwner::new(), dir }
}

impl Setup {
    fn cwd(&self) -> String {
        std::fs::canonicalize(self.dir.path()).unwrap().to_string_lossy().into_owned()
    }
    async fn run_with(&self, program: &str, request: PtcRunRequest) -> PtcRunResult {
        let owner = request.state_owner.clone().unwrap_or_else(|| self.owner.clone());
        let request = PtcRunRequest { program: program.into(), state_owner: Some(owner), ..request };
        let spec = self.runtime.resolve(request).unwrap();
        self.runtime.run(spec).await.unwrap()
    }
    async fn run(&self, program: &str) -> PtcRunResult {
        self.run_with(program, PtcRunRequest::default()).await
    }
}

fn binding(f: impl Fn(Value) -> crate::plugin_host::BoxFuture<'static, Result<PtcResolution, String>> + Send + Sync + 'static) -> PtcBindingFunction {
    Arc::new(f)
}

fn tools(functions: Vec<(&str, PtcBindingFunction)>) -> Vec<PtcBindingNamespace> {
    vec![PtcBindingNamespace {
        global: "tools".into(),
        functions: functions.into_iter().map(|(n, f)| (n.to_owned(), f)).collect(),
        error_class: Some(PtcBindingErrorClass { name: "ToolCallError".into(), member_name_property: "toolName".into() }),
    }]
}

fn text(result: &PtcRunResult) -> String {
    result.output.iter().filter_map(|b| if let PtcOutput::Text(t) = b { Some(t.as_str()) } else { None }).collect()
}

fn ret(e: &str) -> String {
    format!("return {e}")
}
fn expr(e: &str) -> String {
    format!("({e})")
}

/// The two runtime.spec.ts modes: per-call, and the retained scoped REPL.
fn modes() -> [(Value, fn(&str) -> String); 2] {
    [(json!({"executionMode": "per-call"}), ret), (json!({"executionMode": "persistent-in-memory", "replScoped": true}), expr)]
}

macro_rules! need_node {
    () => {
        assert!(node_available(), "these cases need Node.js: set DSH_NODE or put node on PATH");
    };
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn runs_erasable_typescript_in_the_resolved_directory_with_an_empty_environment() {
    need_node!();
    for (config, completion) in modes() {
        let s = setup(config);
        let r = s.run(&format!("const n: number = 6; inspect(\"ready\"); {};", completion("{ n: n * 7, cwd: process.cwd(), env: { ...process.env } }"))).await;
        assert_eq!(r.error, None);
        assert_eq!(r.value, Some(json!({"n": 42, "cwd": s.cwd(), "env": {}})));
        assert_eq!(text(&r), "ready\n");
        assert_eq!(r.sandbox, Some(PtcRunSandbox { mode: SandboxMode::DangerFullAccess, denied: false, enforcement: None }));
        s.runtime.dispose().await.unwrap();
    }
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn returns_binding_values_and_preserves_typed_binding_rejection() {
    need_node!();
    for (config, completion) in modes() {
        let s = setup(config);
        let bindings = tools(vec![
            ("echo", binding(|args| Box::pin(async move { Ok(PtcResolution::json(args)) }))),
            ("fail", binding(|_| Box::pin(async { Err("denied".to_owned()) }))),
        ]);
        let program = format!("const value = await tools.echo({{ n: 42 }}); let rejected; try {{ await tools.fail({{}}) }} catch (e) {{ rejected = [e instanceof ToolCallError,e.name,e.toolName,e.message]; }} {};", completion("{value,rejected}"));
        let r = s.run_with(&program, PtcRunRequest { bindings, ..Default::default() }).await;
        assert_eq!(r.error, None);
        assert_eq!(r.value, Some(json!({"value": {"n": 42}, "rejected": [true, "ToolCallError", "fail", "denied"]})));
        s.runtime.dispose().await.unwrap();
    }
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn returns_cleanly_while_an_unawaited_binding_call_is_still_running() {
    need_node!();
    for (config, completion) in modes() {
        let s = setup(config);
        let bindings = tools(vec![("slow", binding(|_| Box::pin(std::future::pending())))]);
        let r = s.run_with(&format!("void tools.slow({{}}); {}", completion("1")), PtcRunRequest { bindings, ..Default::default() }).await;
        assert_eq!((r.error, r.value, r.output), (None, Some(json!(1)), vec![]));
        s.runtime.dispose().await.unwrap();
    }
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn retains_raw_native_stdout_and_stderr() {
    need_node!();
    for (config, completion) in modes() {
        let s = setup(config);
        let r = s.run(&format!("const fs = await import(\"node:fs\"); fs.writeSync(1,\"native-out你好\"); fs.writeSync(2,\"native-err🙂\"); {};", completion("42"))).await;
        assert_eq!((r.error.clone(), r.value.clone()), (None, Some(json!(42))));
        assert!(text(&r).contains("native-out你好") && text(&r).contains("native-err🙂"), "{}", text(&r));
        s.runtime.dispose().await.unwrap();
    }
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn reports_program_failures_lossy_output_and_the_output_cap() {
    need_node!();
    for (config, completion) in modes() {
        let s = setup(config.clone());
        for program in ["throw new Error(\"broken\")", "enum E { A }"] {
            assert_eq!(s.run(program).await.error.map(|e| e.kind), Some(PtcFailureKind::Exception), "{program}");
        }
        assert_eq!(s.run(&completion("{ value: undefined }")).await.error.map(|e| e.kind), Some(PtcFailureKind::InvalidOutput));
        s.runtime.dispose().await.unwrap();
        let mut capped = config.clone();
        capped["maxOutputBytes"] = json!(80);
        let s = setup(capped);
        let r = s.run(&format!("inspect(\"x\".repeat(500)); {};", completion("42"))).await;
        assert_eq!((r.error.clone(), r.value.clone(), r.output_truncated), (None, Some(json!(42)), true));
        let texts: Vec<&str> = r.output.iter().filter_map(|b| if let PtcOutput::Text(t) = b { Some(t.as_str()) } else { None }).collect();
        assert!(serde_json::to_string(&texts).unwrap().len() + 2 <= 80);
        s.runtime.dispose().await.unwrap();
    }
}

#[tokio::test]
async fn uses_the_default_deadline_and_caps_explicit_requests() {
    let s = setup(json!({"executionMode": "per-call"}));
    assert_eq!(s.runtime.timeout(), Some((120_000.0, 600_000.0)));
    let resolve = |t: Option<Option<f64>>| s.runtime.resolve(PtcRunRequest { timeout_ms: t, ..Default::default() });
    assert_eq!(resolve(None).unwrap().timeout_ms, Some(120_000.0));
    assert_eq!(resolve(Some(Some(900_000.0))).unwrap().timeout_ms, Some(600_000.0));
    assert_eq!(resolve(Some(None)).unwrap().timeout_ms, None);
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(resolve(Some(Some(bad))).unwrap_err().message, "ptc-runtime-node: timeoutMs must be a positive finite number");
    }
    let spec = PtcRunSpec { program: String::new(), discard_completion: false, state_owner: None, bindings: vec![], cwd: s.cwd(), timeout_ms: Some(1000.0), sandbox_policy: None, signal: None };
    assert!(s.runtime.run(spec).await.unwrap_err().message.contains("sandbox policy"));
    let low = setup(json!({"executionMode": "per-call", "timeoutMs": 2000, "maxTimeoutMs": 1000}));
    assert_eq!(low.runtime.timeout(), Some((1000.0, 1000.0)));
    assert_eq!(low.runtime.resolve(PtcRunRequest::default()).unwrap().timeout_ms, Some(1000.0));
    let relative = s.runtime.resolve(PtcRunRequest { cwd: Some("rel".into()), ..Default::default() }).unwrap_err();
    assert_eq!((relative.code, relative.message.as_str()), (Some(PtcRuntimeErrorCode::InvalidArgument), "ptc-runtime-node: cwd must be absolute"));
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn ends_an_unfinished_program_at_its_elapsed_deadline() {
    need_node!();
    for (mut config, _) in modes() {
        config["timeoutMs"] = json!(600);
        config["graceMs"] = json!(50);
        let s = setup(config);
        for program in ["for (;;) {}", "await new Promise(() => {})"] {
            let r = s.run(program).await;
            assert_eq!(r.error.as_ref().map(|e| e.kind), Some(PtcFailureKind::Timeout), "{program}");
            assert!(r.error.unwrap().message.starts_with("execution timed out during execution (600ms)"));
        }
        s.runtime.dispose().await.unwrap();
    }
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn cancels_a_live_program_and_disposal_rejects_later_runs() {
    need_node!();
    for (config, _) in modes() {
        let s = setup(config.clone());
        let retained = config["executionMode"] == "persistent-in-memory";
        // The binding aborts the run before it resolves. The original's abort
        // listener settles the evaluation at once, so the binding answers
        // "ended" instead of its value, the program settles while it still
        // awaits, and a retained process is kept (recorded against the
        // original: per-call "stop now", retained "...preserved", every run).
        for _ in 0..3 {
            let controller = AbortController::new();
            let signal = controller.signal();
            let entered = binding(move |_| {
                let controller = controller.clone();
                Box::pin(async move {
                    controller.abort(AbortReason::Other("stop now".into()));
                    Ok(PtcResolution::json(Value::Null))
                })
            });
            let r = s
                .run_with("await tools.enter({}); for (;;) {}", PtcRunRequest { bindings: tools(vec![("enter", entered)]), signal: Some(signal), timeout_ms: Some(None), ..Default::default() })
                .await;
            let error = r.error.unwrap();
            assert_eq!(error.kind, PtcFailureKind::Abort);
            assert_eq!(error.message, if retained { "execution canceled; retained variables were preserved" } else { "stop now" });
        }
        // runtime.spec.ts "cancels a live program and closes its managed
        // process": a program in a hot loop cannot settle, so a retained
        // process is cleared.
        let controller = AbortController::new();
        let ready = std::path::Path::new(&s.cwd()).join("entered-loop");
        let active = s.run_with(
            "const fs = await import(\"node:fs\"); fs.writeFileSync(\"entered-loop\", \"ready\"); for (;;) {}",
            PtcRunRequest { signal: Some(controller.signal()), timeout_ms: Some(None), ..Default::default() },
        );
        let stop = async {
            while std::fs::read_to_string(&ready).ok().as_deref() != Some("ready") {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
            controller.abort(AbortReason::Other("stop".into()));
        };
        let (r, ()) = tokio::join!(active, stop);
        let error = r.error.unwrap();
        assert_eq!((error.kind, error.message.as_str()), (PtcFailureKind::Abort, if retained { "execution canceled; retained variables were cleared" } else { "stop" }));
        s.runtime.dispose().await.unwrap();
        let after = s.runtime.resolve(PtcRunRequest::default()).unwrap_err();
        assert_eq!(after.code, Some(PtcRuntimeErrorCode::Unavailable));
    }
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn retained_owners_keep_state_isolate_owners_and_release() {
    need_node!();
    for config in [
        json!({"executionMode": "persistent-in-memory", "replScoped": false}),
        json!({"executionMode": "persistent-in-memory", "replScoped": true}),
        json!({"executionMode": "vm-script", "scriptPersistence": true}),
    ] {
        let s = setup(config.clone());
        assert_eq!(s.run("let privateValue = 7;").await.error, None, "{config}");
        assert_eq!(s.run_with("typeof privateValue", PtcRunRequest { state_owner: Some(StateOwner::new()), ..Default::default() }).await.value, Some(json!("undefined")));
        assert_eq!(s.run("privateValue").await.value, Some(json!(7)), "{config}");
        s.run("let count = 0;").await;
        let failed = s.run("count++; throw new Error(\"expected failure\")").await;
        assert!(failed.error.unwrap().message.contains("expected failure"));
        assert_eq!(s.run("count").await.value, Some(json!(1)));
        assert_eq!(s.run("const =").await.error.map(|e| e.kind), Some(PtcFailureKind::Exception));
        assert_eq!(s.run("() => count").await.error.map(|e| e.kind), Some(PtcFailureKind::InvalidOutput));
        s.runtime.release(&s.owner).await.unwrap();
        let missing = s.run("privateValue").await.error.unwrap();
        assert_eq!(missing.kind, PtcFailureKind::Exception);
        assert!(missing.message.contains("privateValue is not defined"), "{}", missing.message);
        s.runtime.release(&s.owner).await.unwrap();
        s.runtime.dispose().await.unwrap();
    }
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn preserves_state_after_a_cooperative_timeout_during_a_tool_wait() {
    need_node!();
    let s = setup(json!({"executionMode": "persistent-in-memory", "replScoped": false}));
    s.run("var kept = { count: 1 };").await;
    let bindings = tools(vec![("value", binding(|_| Box::pin(std::future::pending())))]);
    let r = s
        .run_with("kept.count++; inspect(\"before stop\"); await tools.value({})", PtcRunRequest { bindings, timeout_ms: Some(Some(300.0)), ..Default::default() })
        .await;
    let error = r.error.clone().unwrap();
    assert_eq!(error.kind, PtcFailureKind::Timeout);
    assert_eq!(error.message, "execution timed out during execution (300ms); retained variables were preserved");
    assert_eq!(text(&r), "before stop\n");
    assert_eq!(s.run("kept.count").await.value, Some(json!(2)));
    s.runtime.dispose().await.unwrap();
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn rejects_overlapping_runs_for_one_owner() {
    need_node!();
    let s = Arc::new(setup(json!({"executionMode": "persistent-in-memory"})));
    let (entered_tx, entered_rx) = tokio::sync::oneshot::channel::<()>();
    let entered_tx = Arc::new(Mutex::new(Some(entered_tx)));
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let release_rx = Arc::new(tokio::sync::Mutex::new(Some(release_rx)));
    let wait = binding(move |_| {
        let entered = entered_tx.lock().unwrap().take();
        let release = release_rx.clone();
        Box::pin(async move {
            if let Some(entered) = entered {
                let _ = entered.send(());
            }
            if let Some(rx) = release.lock().await.take() {
                let _ = rx.await;
            }
            Ok(PtcResolution::json(json!("done")))
        })
    });
    let first = {
        let s = s.clone();
        tokio::spawn(async move { s.run_with("await tools.wait({})", PtcRunRequest { bindings: tools(vec![("wait", wait)]), ..Default::default() }).await })
    };
    entered_rx.await.unwrap();
    let spec = s.runtime.resolve(PtcRunRequest { program: "1".into(), state_owner: Some(s.owner.clone()), ..Default::default() }).unwrap();
    let overlap = s.runtime.run(spec).await.unwrap_err();
    assert_eq!(overlap.code, Some(PtcRuntimeErrorCode::Conflict));
    assert_eq!(overlap.message, "persistent PTC does not accept concurrent runs for one state owner");
    let other = s.run_with("2", PtcRunRequest { state_owner: Some(StateOwner::new()), ..Default::default() }).await;
    assert_eq!(other.value, Some(json!(2)));
    release_tx.send(()).unwrap();
    assert_eq!(first.await.unwrap().value, Some(json!("done")));
    s.runtime.dispose().await.unwrap();
}

#[cfg_attr(not(unix), ignore = "PTC Node processes need a Unix host (fd-7 control socket, process groups)")]
#[tokio::test]
async fn reports_a_missing_node_loudly() {
    need_node!();
    let dir = tempfile::tempdir().unwrap();
    let root = std::fs::canonicalize(dir.path()).unwrap().to_string_lossy().into_owned();
    let host = Arc::new(TestHost { root, warnings: Mutex::default() });
    let config = json!({"executionMode": "per-call", "launch": {"kind": "node-script", "executable": "/nonexistent/node"}});
    let runtime = NodePtcRuntime::new(host, NodeConfig::parse(&config).unwrap());
    let spec = runtime.resolve(PtcRunRequest { program: "return 1".into(), ..Default::default() }).unwrap();
    let error = runtime.run(spec).await.unwrap().error.unwrap();
    assert_eq!(error.kind, PtcFailureKind::WorkerExit);
    assert!(error.message.starts_with("PTC programs need Node.js (/nonexistent/node)"), "{}", error.message);
}

/// Off Unix the launch has no fd-7 control socket or process group, so a
/// run fails loudly as `worker-exit` instead of running anything.
#[cfg(not(unix))]
#[tokio::test]
async fn runs_fail_as_worker_exit_off_unix() {
    let (config, completion) = &modes()[0];
    let s = setup(config.clone());
    let r = s.run(&completion("1")).await;
    let error = r.error.expect("a run must fail off Unix");
    assert_eq!(error.kind, PtcFailureKind::WorkerExit, "{}", error.message);
    assert!(error.message.contains("PTC Node processes need a Unix host in this build"), "{}", error.message);
    assert_eq!(r.value, None);
    s.runtime.dispose().await.unwrap();
}

/// A test that fails (panics) or gives up (times out) while its program
/// spins in the Node child must not leave the child running: dropping the
/// runtime's tasks drops the worker, whose group guard kills the child.
/// Each case runs on its own runtime, as a failing `#[tokio::test]` does,
/// and shuts it down with a deadline so a regression fails instead of hanging.
#[cfg(unix)]
#[test]
fn a_failing_or_timed_out_test_leaves_no_node_child() {
    need_node!();
    for panics in [true, false] {
        let s = setup(json!({"executionMode": "per-call"}));
        let watched = std::path::Path::new(&s.cwd()).join("pid");
        let child = Arc::new(std::sync::atomic::AtomicI32::new(0));
        let seen = child.clone();
        let outcome = std::thread::Builder::new()
            .name(format!("ptc-orphan-{panics}"))
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    runtime.block_on(async move {
                        let run = s.run_with(
                            "const fs = await import(\"node:fs\"); fs.writeFileSync(\"pid\", String((await import(\"node:process\")).pid)); for (;;) {}",
                            PtcRunRequest { timeout_ms: Some(None), ..Default::default() },
                        );
                        tokio::pin!(run);
                        let started = async {
                            loop {
                                if let Some(pid) = std::fs::read_to_string(&watched).ok().and_then(|pid| pid.trim().parse().ok()) {
                                    seen.store(pid, std::sync::atomic::Ordering::SeqCst);
                                    break;
                                }
                                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                            }
                        };
                        tokio::select! {
                            _ = &mut run => panic!("a hot loop cannot settle"),
                            () = started => {}
                        }
                        if panics {
                            panic!("deliberate failure while the program runs");
                        }
                        let late = tokio::time::timeout(std::time::Duration::from_millis(200), &mut run).await;
                        assert!(late.is_err(), "the hot loop timed out");
                    })
                }));
                runtime.shutdown_timeout(std::time::Duration::from_secs(5));
                result.is_err()
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(outcome, panics);
        let pid = child.load(std::sync::atomic::Ordering::SeqCst);
        assert!(pid > 0, "the program reported its pid");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let gone = loop {
            // SAFETY: signal 0 only checks whether the process exists.
            if unsafe { libc::kill(pid, 0) } != 0 {
                break true;
            }
            if std::time::Instant::now() > deadline {
                break false;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        if !gone {
            // Do not leave the orphan this test exists to catch.
            unsafe { libc::kill(-pid, libc::SIGKILL) };
        }
        assert!(gone, "the Node child {pid} outlived its test (panics: {panics})");
    }
}
