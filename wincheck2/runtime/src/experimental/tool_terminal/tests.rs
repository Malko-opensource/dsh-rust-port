use super::render::*;
use super::{execute, render, TerminalTool};
use crate::plugin_host::registries::tools::ToolOutcome;
use serde_json::Value;

fn status(value: &Value) -> SessionStatus {
    match value["kind"].as_str() {
        Some("running") => SessionStatus::Running,
        _ => SessionStatus::Exited {
            exit_code: value["exitCode"].as_i64(),
            signal: value["signal"].as_str().map(str::to_string),
        },
    }
}

fn snapshot(value: &Value) -> SessionSnapshot {
    SessionSnapshot {
        session_id: value["sessionId"].as_str().unwrap().into(),
        name: value["name"].as_str().map(str::to_string),
        r#type: value["type"].as_str().unwrap().into(),
        pid: value["pid"].as_i64(),
        status: status(&value["status"]),
    }
}

// render.ts recorded with Node 24.22.3 over a grid of texts (ASCII, Hangul, emoji and ZWJ sequences, combining
// marks), caps from 1 byte up, every status and truncation flag (`exp-scripts`: expC-term/record/render.mjs).
#[test]
fn rendering_matches_the_recorded_original() {
    let corpus: Value = serde_json::from_str(include_str!("render_corpus.json")).unwrap();
    let rows = corpus["rows"].as_array().unwrap();
    assert!(rows.len() > 4000);
    let mut failures = Vec::new();
    for row in rows {
        let input = &row["input"];
        let max = || input["maxBytes"].as_u64().unwrap() as usize;
        let got = match row["fn"].as_str().unwrap() {
            "boundTerminalText" => bound_terminal_text(input["text"].as_str().unwrap(), max()),
            "renderSpawn" => {
                let result = &input["result"];
                render_spawn(&snapshot(result), result["motd"].as_str().unwrap(), max())
            }
            "renderSend" => {
                let result = &input["result"];
                render_send(
                    &SendResult {
                        viewport: result["viewport"].as_str().unwrap().into(),
                        wait_reason: WaitReason::parse(result["waitReason"].as_str().unwrap())
                            .unwrap(),
                        session_status: status(&result["sessionStatus"]),
                        truncated: result["truncated"].as_bool().unwrap(),
                    },
                    max(),
                )
            }
            "renderSendRead" => render_send_read(
                input["read"]["delta"].as_str().unwrap(),
                input["read"]["truncated"].as_bool().unwrap(),
            ),
            "renderRead" => {
                let result = &input["result"];
                render_read(
                    &ReadResult {
                        text: result["text"].as_str().unwrap().into(),
                        total_lines: result["totalLines"].as_i64().unwrap(),
                        line_begin: result["lineBegin"].as_i64().unwrap(),
                        line_end: result["lineEnd"].as_i64().unwrap(),
                        truncated: result["truncated"].as_bool().unwrap(),
                    },
                    max(),
                )
            }
            "renderList" => {
                let sessions: Vec<_> = input["sessions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(snapshot)
                    .collect();
                render_list(&sessions, max())
            }
            other => panic!("unknown function {other}"),
        };
        if got != row["out"].as_str().unwrap() {
            failures.push(format!("{row}\n  got: {got:?}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} rows differ:\n{}",
        failures.len(),
        rows.len(),
        failures[..failures.len().min(5)].join("\n")
    );
}

// --- index.ts: the six tools through the original's real pipeline (expC-term/record/tools.mjs) ---

use super::{
    definitions, run, BackgroundJobs, Call, Config, Failure, JobSpec, ReadRequest, SendOperation,
    SendRequest, Services, SpawnRequest, SpawnResult, Terminals, WorkingDirectory,
    PROMPT_RETIREMENT, PROMPT_TEXT,
};
use crate::plugin_host::registries::{AgentHandle, AgentRef, AgentStatusKind, Signal};
use crate::plugin_host::{BoxFuture, Context};
use std::sync::{Arc, Mutex};

struct Owner(String);
impl AgentHandle for Owner {
    fn id(&self) -> String {
        self.0.clone()
    }
    fn header(&self) -> Value {
        serde_json::json!({ "id": self.0 })
    }
    fn cwd(&self) -> String {
        "/work/space".into()
    }
    fn context(&self) -> Context {
        unreachable!("the tools read no agent context")
    }
    fn append(&self, _: &str, _: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        unreachable!()
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(Vec::new())
    }
    fn inject(&self, _: Value) -> Result<(), String> {
        Ok(())
    }
    fn event_at(&self, _: u64) -> Option<Arc<Value>> {
        None
    }
    fn snapshot_events(&self, _: u64, _: Option<u64>) -> Vec<Arc<Value>> {
        Vec::new()
    }
    fn status(&self) -> AgentStatusKind {
        AgentStatusKind::Idle
    }
}

fn failure(value: &Value) -> Option<Failure> {
    value.get("error").map(|message| {
        Failure::new(
            value["name"].as_str().unwrap_or("Error"),
            message.as_str().unwrap(),
        )
    })
}

fn send_result(value: &Value) -> SendResult {
    SendResult {
        viewport: value["viewport"].as_str().unwrap().into(),
        wait_reason: WaitReason::parse(value["waitReason"].as_str().unwrap()).unwrap(),
        session_status: status(&value["sessionStatus"]),
        truncated: value["truncated"].as_bool().unwrap(),
    }
}

/// The recorder's scripted `terminals` service, logging every call in the recorder's shape.
struct Script {
    script: Value,
    log: Arc<Mutex<Vec<Value>>>,
    abort: Option<tokio::sync::watch::Sender<bool>>,
}

struct Operation {
    script: Value,
    reads: Mutex<Vec<Value>>,
    log: Arc<Mutex<Vec<Value>>>,
    abort: Option<tokio::sync::watch::Sender<bool>>,
}

impl SendOperation for Operation {
    fn done(&self) -> BoxFuture<'static, Result<SendResult, Failure>> {
        let script = self.script.clone();
        let abort = self.abort.clone();
        Box::pin(async move {
            tokio::task::yield_now().await;
            if let Some(abort) = abort {
                abort.send_replace(true);
            }
            if let Some(error) = script.get("doneError").and_then(failure) {
                return Err(error);
            }
            Ok(send_result(&script["send"]))
        })
    }
    fn read_output(&self) -> (String, bool) {
        let mut reads = self.reads.lock().unwrap();
        if reads.is_empty() {
            return (String::new(), false);
        }
        let read = reads.remove(0);
        (
            read["delta"].as_str().unwrap().into(),
            read["truncated"].as_bool().unwrap(),
        )
    }
    fn cancel(&self) -> bool {
        self.log
            .lock()
            .unwrap()
            .push(serde_json::json!({ "op": "cancel" }));
        true
    }
}

impl Terminals for Script {
    fn spawn(
        &self,
        owner: &AgentRef,
        request: SpawnRequest,
        _signal: Signal,
    ) -> BoxFuture<'static, Result<SpawnResult, Failure>> {
        let mut logged = serde_json::json!({ "type": request.r#type });
        if let Some(name) = &request.name {
            logged["name"] = name.clone().into();
        }
        logged["cwd"] = request.cwd.clone().into();
        self.log
            .lock()
            .unwrap()
            .push(serde_json::json!({ "op": "spawn", "owner": owner.id(), "request": logged, "signal": true }));
        let script = self.script.clone();
        Box::pin(async move {
            if let Some(error) = script.get("spawnError").and_then(failure) {
                return Err(error);
            }
            let spawned = &script["spawn"];
            Ok(SpawnResult {
                snapshot: snapshot(spawned),
                motd: spawned["motd"].as_str().unwrap().into(),
            })
        })
    }
    fn start_send(
        &self,
        owner: &AgentRef,
        id: &str,
        request: SendRequest,
    ) -> Result<Arc<dyn SendOperation>, Failure> {
        self.log.lock().unwrap().push(serde_json::json!({
            "op": "startSend", "owner": owner.id(), "id": id,
            "request": { "text": request.text, "submit": request.submit }, "signal": request.signal.is_some(),
        }));
        if let Some(error) = self.script.get("startError").and_then(failure) {
            return Err(error);
        }
        Ok(Arc::new(Operation {
            script: self.script.clone(),
            reads: Mutex::new(
                self.script
                    .get("reads")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default(),
            ),
            log: self.log.clone(),
            abort: self.abort.clone(),
        }))
    }
    fn read(
        &self,
        owner: &AgentRef,
        id: &str,
        request: ReadRequest,
    ) -> Result<ReadResult, Failure> {
        let mut logged = serde_json::json!({});
        if let Some(offset) = request.offset {
            logged["offset"] = offset.into();
        }
        if let Some(count) = request.count {
            logged["count"] = count.into();
        }
        self.log.lock().unwrap().push(
            serde_json::json!({ "op": "read", "owner": owner.id(), "id": id, "request": logged }),
        );
        if let Some(error) = self.script.get("readError").and_then(failure) {
            return Err(error);
        }
        let page = &self.script["read"];
        Ok(ReadResult {
            text: page["text"].as_str().unwrap().into(),
            total_lines: page["totalLines"].as_i64().unwrap(),
            line_begin: page["lineBegin"].as_i64().unwrap(),
            line_end: page["lineEnd"].as_i64().unwrap(),
            truncated: page["truncated"].as_bool().unwrap(),
        })
    }
    fn signal(
        &self,
        owner: &AgentRef,
        id: &str,
        signal: &str,
    ) -> BoxFuture<'static, Result<i64, Failure>> {
        self.log.lock().unwrap().push(
            serde_json::json!({ "op": "signal", "owner": owner.id(), "id": id, "signal": signal }),
        );
        let error = self.script.get("signalError").and_then(failure);
        Box::pin(async move { error.map_or(Ok(4321), Err) })
    }
    fn kill(&self, owner: &AgentRef, id: &str) -> BoxFuture<'static, Result<bool, Failure>> {
        self.log
            .lock()
            .unwrap()
            .push(serde_json::json!({ "op": "kill", "owner": owner.id(), "id": id }));
        let error = self.script.get("killError").and_then(failure);
        let closed = self.script["kill"].as_bool().unwrap_or(false);
        Box::pin(async move { error.map_or(Ok(closed), Err) })
    }
    fn list(&self, owner: &AgentRef) -> Vec<SessionSnapshot> {
        self.log
            .lock()
            .unwrap()
            .push(serde_json::json!({ "op": "list", "owner": owner.id() }));
        self.script["list"]
            .as_array()
            .unwrap()
            .iter()
            .map(snapshot)
            .collect()
    }
}

struct Directory;
impl WorkingDirectory for Directory {
    fn ensure(
        &self,
        _owner: &AgentRef,
        _signal: Signal,
    ) -> BoxFuture<'static, Result<String, Failure>> {
        Box::pin(async { Ok("/work/space".to_string()) })
    }
}

/// The recorder's `jobs` service: numbered ids, one read before `run`, reads after it, cancel on request, and the
/// outcome once `done` settles.
struct Jobs {
    script: Value,
    log: Arc<Mutex<Vec<Value>>>,
    seq: Mutex<u32>,
    pending: Mutex<Vec<(usize, BoxFuture<'static, super::JobOutcome>)>>,
}

impl BackgroundJobs for Jobs {
    fn start(&self, spec: JobSpec) -> Result<String, String> {
        let id = {
            let mut seq = self.seq.lock().unwrap();
            *seq += 1;
            format!("job-{}", *seq)
        };
        let index = {
            let mut log = self.log.lock().unwrap();
            log.push(serde_json::json!({
                "op": "jobs.start", "kind": spec.kind, "label": spec.label,
                "toolCall": { "callId": spec.call_id, "rootCallId": spec.root_call_id },
                "owner": spec.owner, "outputLimitBytes": spec.output_limit_bytes, "sources": 1,
            }));
            log.len() - 1
        };
        if let Some(error) = self.script.get("jobsError").and_then(failure) {
            return Err(error.message);
        }
        let read = |from: u64| {
            let (text, next) = spec.source.read(from);
            serde_json::json!({ "text": text, "nextOffset": next, "lossy": false })
        };
        let before = read(0);
        self.log.lock().unwrap()[index]["readBefore"] = before;
        let hooks = (spec.run)().map_err(|failure| failure.message)?;
        let mut reads = Vec::new();
        let mut offset = 0;
        let count = self
            .script
            .get("reads")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
            + 1;
        for _ in 0..count {
            let entry = read(offset);
            offset = entry["nextOffset"].as_u64().unwrap();
            reads.push(entry);
        }
        self.log.lock().unwrap()[index]["reads"] = Value::Array(reads);
        if self.script.get("cancelJob") == Some(&Value::Bool(true)) {
            (hooks.cancel)();
        }
        self.pending.lock().unwrap().push((index, hooks.done));
        Ok(id)
    }
}

/// Numbers compare by value (`2` and `2.0` alike).
fn normalized(value: &Value) -> Value {
    match value {
        Value::Number(number) => serde_json::json!(number.as_f64().unwrap()),
        Value::Array(items) => Value::Array(items.iter().map(normalized).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| (key.clone(), normalized(value)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// The recorded log as this platform's original writes it. The corpus was
/// recorded on POSIX, where a requested `cwd` is `path.posix.resolve`d against
/// the workspace; on Windows `path.win32.resolve` gives the same rooted path on
/// the current drive with `\` separators. (Without a requested `cwd` the
/// workspace directory passes through as it is.)
fn platform_log(args: &Value, log: &Value) -> Value {
    let mut log = log.clone();
    if cfg!(windows) && args.get("cwd").is_some() {
        let cwd = std::env::current_dir().unwrap();
        let drive = cwd.to_str().unwrap().get(..2).unwrap().to_owned();
        for entry in log.as_array_mut().into_iter().flatten() {
            if let Some(Value::String(path)) = entry.pointer_mut("/request/cwd") {
                if path.starts_with('/') {
                    *path = format!("{drive}{}", path.replace('/', "\\"));
                }
            }
        }
    }
    log
}

#[tokio::test]
async fn tools_match_the_recorded_original() {
    let corpus: Value = serde_json::from_str(include_str!("tools_corpus.json")).unwrap();
    let calls = corpus["calls"].as_array().unwrap();
    assert!(calls.len() >= 70);
    let mut failures = Vec::new();
    // The recorder numbers jobs across the whole run.
    let mut next_job = 0u32;
    for case in calls {
        let config = Config::from_value(&case["config"]).unwrap();
        let log = Arc::new(Mutex::new(Vec::new()));
        let (abort, signal) = tokio::sync::watch::channel(false);
        let script = case["script"].clone();
        let terminals = Script {
            script: script.clone(),
            log: log.clone(),
            abort: (script.get("abortDuring") == Some(&Value::Bool(true))).then_some(abort),
        };
        let jobs = Arc::new(Jobs {
            script: script.clone(),
            log: log.clone(),
            seq: Mutex::new(next_job),
            pending: Mutex::new(Vec::new()),
        });
        let services = Services {
            terminals: Arc::new(terminals),
            working_directory: Arc::new(Directory),
            jobs: case["jobs"]
                .as_bool()
                .unwrap()
                .then(|| jobs.clone() as Arc<dyn BackgroundJobs>),
        };
        let agent: Option<AgentRef> = (!case["noAgent"].as_bool().unwrap())
            .then(|| Arc::new(Owner("agent-1".into())) as AgentRef);
        let call_id = case["callId"].as_str().unwrap().to_string();
        let executed = execute(
            &services,
            &config,
            Call {
                name: case["name"].as_str().unwrap().into(),
                arguments: case["args"].clone(),
                agent,
                root_call_id: call_id.clone(),
                call_id,
                signal,
            },
        )
        .await;
        // The handler's outcome: canonical value or error identity, then finalizeContent.
        let outcome = match executed {
            Ok((text, value)) => ToolOutcome::success(vec![serde_json::json!({ "type": "text", "text": text })], value),
            Err(error) => ToolOutcome::failure(
                error.message,
                error.info.map(|(name, code)| crate::plugin_host::registries::tools::ToolErrorInfo { name, code, ..Default::default() }),
            ),
        };
        let tool = TerminalTool { services: services.clone(), config };
        let finalized = finalize_for_test(&tool, &outcome);
        let text = finalized[0]["text"].as_str().unwrap().to_string();
        let is_error = outcome.is_error;
        let got_value = outcome.value.clone().unwrap_or(Value::Null);
        let got_info = outcome
            .error
            .as_ref()
            .and_then(|failure| failure.info.as_ref())
            .map_or(Value::Null, |info| serde_json::json!({ "name": info.name, "code": info.code }));
        if normalized(&got_value) != normalized(&case["value"]) || got_info != case["info"] {
            failures.push(format!("{} {}: value/info\n  want {} {}\n  got  {} {}", case["name"], case["args"], case["value"], case["info"], got_value, got_info));
        }
        next_job = *jobs.seq.lock().unwrap();
        let pending = std::mem::take(&mut *jobs.pending.lock().unwrap());
        for (index, done) in pending {
            let outcome = done.await;
            log.lock().unwrap()[index]["outcome"] =
                serde_json::json!({ "status": outcome.status, "detail": outcome.detail });
        }
        let want_text = case["content"][0]["text"].as_str().unwrap();
        let got_log = Value::Array(log.lock().unwrap().clone());
        let want_log = platform_log(&case["args"], &case["log"]);
        if text != want_text
            || is_error != case["isError"].as_bool().unwrap()
            || normalized(&got_log) != normalized(&want_log)
        {
            failures.push(format!("{} {}\n  want {want_text:?} {}\n  got  {text:?} {is_error}\n  want log {}\n  got log  {}", case["name"], case["args"], case["isError"], want_log, got_log));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} calls differ:\n{}",
        failures.len(),
        calls.len(),
        failures.join("\n")
    );
}

#[test]
fn definitions_and_guidance_match_the_recorded_original() {
    let corpus: Value = serde_json::from_str(include_str!("tools_corpus.json")).unwrap();
    for background in [true, false] {
        let config = Config {
            enable_run_in_background: background,
            ..Config::default()
        };
        let recorded = corpus["definitions"][background.to_string()]
            .as_array()
            .unwrap();
        let ported = definitions(&config);
        assert_eq!(ported.len(), recorded.len());
        for (ported, recorded) in ported.iter().zip(recorded) {
            assert_eq!(ported.name, recorded["name"].as_str().unwrap());
            assert_eq!(
                ported.description,
                recorded["description"].as_str().unwrap(),
                "{}",
                ported.name
            );
            assert_eq!(ported.parameters, recorded["parameters"], "{}", ported.name);
        }
    }
    let prompt = &corpus["prompt"];
    assert_eq!(prompt["name"], super::PROMPT_SECTION);
    assert_eq!(prompt["text"], PROMPT_TEXT);
    assert_eq!(prompt["retirement"], PROMPT_RETIREMENT);
    assert_eq!(
        prompt["order"].as_f64(),
        crate::plugins::core::section_order("TOOL_PTY").ok()
    );
}

#[test]
fn configuration_is_checked_as_the_original_checks_it() {
    let reject = "tool-terminal: maxResultBytes must be a safe integer of at least 64";
    for value in [
        serde_json::json!(0),
        serde_json::json!(63),
        serde_json::json!(64.5),
        serde_json::json!(-1),
        serde_json::json!(9007199254740992.0),
        serde_json::json!("100"),
    ] {
        assert_eq!(
            Config::from_value(&serde_json::json!({ "maxResultBytes": value })),
            Err(reject.into()),
            "{value}"
        );
    }
    assert_eq!(
        Config::from_value(&serde_json::json!({ "maxResultBytes": 64 }))
            .unwrap()
            .max_result_bytes,
        64
    );
    assert_eq!(
        Config::from_value(&serde_json::json!({})).unwrap(),
        Config::default()
    );
    assert!(
        !Config::from_value(&serde_json::json!({ "enableRunInBackground": false }))
            .unwrap()
            .enable_run_in_background
    );
}

/// `finalize_content` needs a `ToolExecution`; the terminal tools ignore it.
#[allow(clippy::useless_vec)]
fn finalize_for_test(tool: &TerminalTool, outcome: &ToolOutcome) -> Vec<Value> {
    let raw = super::raw_content_text_for_test(&outcome.content).unwrap();
    let _ = tool;
    vec![serde_json::json!({ "type": "text", "text": render::bound_terminal_text(&raw, tool.config.max_result_bytes) })]
}

/// A send refused as aborted before its write keeps `{ AbortError, ABORTED }` once the call is cancelled
/// (`isUnclassifiedCancellation`), and stays identity-less while the call is live.
#[tokio::test]
async fn an_aborted_send_keeps_its_cancellation_identity() {
    let make = || {
        let script = serde_json::json!({ "startError": { "error": "PTY send aborted before write", "name": "AbortError" } });
        TerminalTool {
            services: Services {
                terminals: Arc::new(Script { script, log: Arc::default(), abort: None }),
                working_directory: Arc::new(Directory),
                jobs: None,
            },
            config: Config::from_value(&Value::Null).unwrap(),
        }
    };
    for (cancelled, want) in [(true, Some(("AbortError", "ABORTED"))), (false, None)] {
        let (_abort, signal) = tokio::sync::watch::channel(cancelled);
        let outcome = crate::plugin_host::registries::tools::ToolHandler::execute(
            &make(),
            crate::plugin_host::registries::tools::ToolInvocation {
                agent: Arc::new(Owner("agent-1".into())),
                turn: 1,
                step: 1,
                call_id: "call-1".into(),
                name: "terminal_send".into(),
                arguments: serde_json::json!({ "sessionId": "pty-1", "text": "ls" }),
                call_seq: 1,
                signal,
            },
        )
        .await;
        assert!(outcome.is_error);
        let failure = outcome.error.unwrap();
        assert_eq!(failure.message, "PTY send aborted before write");
        assert_eq!(failure.info.map(|info| (info.name, info.code)), want.map(|(n, c)| (n.to_string(), c.to_string())));
    }
}
