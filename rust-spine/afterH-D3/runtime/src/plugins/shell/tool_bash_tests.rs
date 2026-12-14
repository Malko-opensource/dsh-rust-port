//! Flow cases of packages/shell/tool-bash/tests/{tools,background}.spec.ts
//! against the real local executor, registry and job records.
use super::*;
use crate::local_jobs::{JobConfig, JobOwners, LiveJobOwner, LocalJobs};
use crate::plugin_host::{Root, RootFacts};
use crate::plugins::shell::bash_local::{BashConfig, LocalBashExecutor};
use crate::plugins::shell::jobs::{AgentJournal, JobsService};
use crate::plugins::shell::shell::ShellExecutor;
use crate::plugins::shell::signal::AbortController;
use crate::plugins::shell::subprocess::{LocalSubprocess, SubprocessService};
use std::time::Duration;
use tokio::sync::watch;

pub(crate) struct FakeAgent {
    pub ctx: Context,
    pub cwd: String,
    pub events: Mutex<Vec<(String, Value)>>,
    pub injected: Mutex<Vec<Value>>,
}

impl crate::plugin_host::registries::AgentHandle for FakeAgent {
    fn id(&self) -> String {
        "s-1".into()
    }
    fn header(&self) -> Value {
        json!({"id": "s-1", "cwd": self.cwd})
    }
    fn cwd(&self) -> String {
        self.cwd.clone()
    }
    fn context(&self) -> Context {
        self.ctx.clone()
    }
    fn append(&self, kind: &str, data: Value, _seqs: Option<Vec<u64>>, _surface: bool) -> Result<u64, String> {
        let mut events = self.events.lock().unwrap();
        events.push((kind.to_owned(), data));
        Ok(events.len() as u64)
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(Vec::new())
    }
    fn inject(&self, message: Value) -> Result<(), String> {
        self.injected.lock().unwrap().push(message);
        Ok(())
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

struct Owners(Arc<LiveJobOwner>);
impl JobOwners for Owners {
    fn get(&self, _session: &WireText) -> Option<Arc<LiveJobOwner>> {
        Some(self.0.clone())
    }
}

pub(crate) struct Harness {
    pub agent: Arc<FakeAgent>,
    pub jobs: Arc<JobsService>,
    pub tool: BashTool,
    _controller: crate::local_jobs::Controller,
}

pub(crate) fn root() -> Context {
    Root::new(RootFacts {
        home: std::env::temp_dir(),
        cwd: "/".into(),
        env: Default::default(),
        platform: "linux",
        resolve_package: Box::new(|_| None),
    })
}

pub(crate) fn harness(with_jobs: bool, promote: bool) -> Harness {
    let ctx = root();
    let cwd = std::fs::canonicalize(std::env::temp_dir()).unwrap().to_string_lossy().into_owned();
    let agent = Arc::new(FakeAgent {
        ctx: ctx.clone(),
        cwd,
        events: Mutex::default(),
        injected: Mutex::default(),
    });
    let handle: Arc<dyn crate::plugin_host::registries::AgentHandle> = agent.clone();
    let journal = Arc::new(AgentJournal(Arc::downgrade(&handle)));
    let owner = Arc::new(LiveJobOwner::new(wire("s-1"), None, Some(journal)));
    let registry = Arc::new(LocalJobs::new(Some(Arc::new(Owners(owner))), JobConfig::default()));
    let jobs = Arc::new(JobsService {
        registry,
        owners: None,
        scopes: Default::default(),
    });
    let controller = jobs.attach_controller(&ctx);
    let executor = LocalBashExecutor::new(
        Arc::new(SubprocessService(LocalSubprocess::new())),
        BashConfig {
            timeout_ms: 10_000.0,
            grace_ms: 200.0,
            ..BashConfig::default()
        },
    );
    let shared = Arc::new(Shared {
        flavor: Flavor::Bash,
        ctx,
        shell: Arc::new(ShellService(Arc::new(executor))),
        shell_env: Arc::new(ShellEnvRegistry::new("/home/test/.dsh".into(), None)),
        working_directory: Arc::new(crate::plugins::interim::WorkingDirectory),
        sandbox_policy: None,
        background_enabled: true,
        promote_on_timeout: promote,
        escalation_modes: Vec::new(),
    });
    Harness {
        agent,
        jobs: jobs.clone(),
        tool: BashTool {
            shared,
            jobs: with_jobs.then_some(jobs),
        },
        _controller: controller,
    }
}

impl Harness {
    pub fn call_with(&self, arguments: Value, signal: watch::Receiver<bool>) -> ToolInvocation {
        ToolInvocation {
            agent: self.agent.clone(),
            turn: 1,
            step: 1,
            call_id: "call-1".into(),
            name: "bash".into(),
            arguments: Value::String(arguments.to_string()),
            call_seq: 0,
            signal,
        }
    }

    pub async fn call(&self, arguments: Value) -> ToolOutcome {
        let call = self.call_with(arguments, crate::plugin_host::registries::never());
        self.tool.execute(call).await
    }

    pub fn kinds(&self) -> Vec<String> {
        self.agent.events.lock().unwrap().iter().map(|(kind, _)| kind.clone()).collect()
    }

    pub fn settled(&self) -> Value {
        self.agent
            .events
            .lock()
            .unwrap()
            .iter()
            .find(|(kind, _)| kind == "job/settled")
            .map(|(_, data)| data.clone())
            .unwrap_or(Value::Null)
    }

    pub async fn until_status(&self, id: &str, status: &str) {
        for _ in 0..250 {
            if self.jobs.get(id, Some("s-1")).unwrap()["status"] == status {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("job {id} never reached {status}");
    }
}

fn text_of(outcome: &ToolOutcome) -> String {
    outcome.content[0]["text"].as_str().unwrap_or_default().to_owned()
}

#[tokio::test]
async fn foreground_results_render_like_the_original() {
    let h = harness(true, true);
    let result = h.call(json!({"command": "echo hello", "description": "test command"})).await;
    assert!(!result.is_error);
    assert_eq!(text_of(&result), "hello\n");
    assert_eq!(result.meta, Some(json!({"cwd": h.agent.cwd})));
    assert_eq!(text_of(&h.call(json!({"command": "true", "description": "d"})).await), "(no output)");
    assert_eq!(
        text_of(&h.call(json!({"command": "echo out; echo err >&2", "description": "d"})).await),
        "out\n[stderr]\nerr\n"
    );
    let failing = h.call(json!({"command": "echo failing; exit 3", "description": "d"})).await;
    assert!(!failing.is_error);
    assert_eq!(text_of(&failing), "failing\n[exit code: 3]");
    // The canonical value (`canonicalBashResult`): split streams, not the rendering.
    let split = h.call(json!({"command": "echo out; echo err >&2; exit 4", "description": "d"})).await;
    let mut value = split.value.clone().expect("a canonical value");
    assert!(value["timeoutMs"].is_u64(), "{value}");
    value.as_object_mut().unwrap().remove("timeoutMs");
    assert_eq!(
        value,
        json!({
            "kind": "foreground", "cwd": h.agent.cwd, "exitCode": 4, "signal": null,
            "timedOut": false, "aborted": false,
            "stdout": {"text": "out\n", "truncated": false},
            "stderr": {"text": "err\n", "truncated": false},
        })
    );
    assert!(split.error.is_none());
    // Registered at the start, settled, and removed with the result.
    assert!(h.jobs.list(Some("s-1")).is_empty());
    let settled = h.settled();
    assert_eq!(settled["status"], "completed");
    assert_eq!(settled["detail"], "exit code: 0");
    assert_eq!(settled["kind"], "bash");
    assert_eq!(settled["label"], "echo hello");
    assert_eq!(settled["toolCall"], json!({"callId": "call-1", "rootCallId": "call-1"}));
    assert_eq!(&h.kinds()[..2], ["job/registered", "job/settled"]);
}

/// A nested (program) call reports the model-requested root call on its job
/// (`exec.rootCallId`), not its own id.
#[tokio::test]
async fn nested_calls_report_their_root_call() {
    use crate::plugin_host::registries::tools::{ToolExecution, ToolScope};
    let h = harness(true, true);
    let call = h.call_with(json!({"command": "true", "description": "d"}), crate::plugin_host::registries::never());
    let exec = std::sync::Arc::new(ToolExecution {
        agent: Some(call.agent.clone()),
        parent: Some("outer".into()),
        root_call_id: "outer".into(),
        turn: 1,
        step: 1,
        call_id: call.call_id.clone(),
        name: call.name.clone(),
        arguments: json!({}),
        call_seq: 0,
        signal: call.signal.clone(),
    });
    let result = h.tool.execute_in(call, ToolScope { exec, tool_step: None }).await;
    assert!(!result.is_error);
    assert_eq!(h.settled()["toolCall"], json!({"callId": "call-1", "rootCallId": "outer"}));
}

#[tokio::test]
async fn injects_managed_dsh_facts_and_honors_workdir() {
    let h = harness(true, true);
    let result = h
        .call(json!({"command": "printf '%s %s %s' \"$DSH_SHELL\" \"$DSH_SESSION_ID\" \"$DSH_HOME\"", "description": "d"}))
        .await;
    assert_eq!(text_of(&result), "1 s-1 /home/test/.dsh");
    let result = h.call(json!({"command": "pwd", "description": "d", "workdir": "/"})).await;
    assert_eq!(text_of(&result), "/\n");
    assert_eq!(result.meta, Some(json!({"cwd": "/"})));
}

#[tokio::test]
async fn timeouts_without_jobs_kill_with_both_markers() {
    let h = harness(false, true);
    let result = h
        .call(json!({"command": "sleep 60", "description": "d", "timeoutMs": 100}))
        .await;
    assert!(!result.is_error);
    assert_eq!(text_of(&result), "(no output)\n[timed out after 100ms]\n[killed by signal: SIGTERM]");
    let trapped = h
        .call(json!({"command": "trap \"exit 0\" TERM; sleep 60", "description": "d", "timeoutMs": 100}))
        .await;
    assert!(text_of(&trapped).contains("[timed out after 100ms]"));
    assert!(!text_of(&trapped).contains("[exit code:"));
    assert!(h.kinds().is_empty(), "no job records without jobs");
}

#[tokio::test]
async fn a_timed_out_foreground_command_moves_to_the_background() {
    let h = harness(true, true);
    let result = h
        .call(json!({"command": "printf \"early-output\\n\"; sleep 30", "description": "d", "timeoutMs": 600}))
        .await;
    let body = text_of(&result);
    let job = h.jobs.list(Some("s-1"))[0].clone();
    let id = job["id"].as_str().unwrap().to_owned();
    assert!(id.starts_with("bash-") && id.len() == 21, "{id}");
    assert_eq!(job["status"], "running");
    assert_eq!(body, format!("early-output\n[still running after 600ms; moved to background job {id}]"));
    // The hand-over was one consuming read.
    assert_eq!(h.jobs.read(&id, Some("s-1")).unwrap()["chunks"], json!([]));
    assert_eq!(h.jobs.kill(&id, Some("s-1"), Some("test cleanup")).unwrap(), crate::local_jobs::Kill::Requested);
    h.until_status(&id, "killed").await;
    assert_eq!(h.jobs.get(&id, Some("s-1")).unwrap()["detail"], "signal: SIGTERM; test cleanup");
}

#[tokio::test]
async fn a_foreground_command_stopped_from_outside_reports_the_reason() {
    let h = harness(true, true);
    let jobs = h.jobs.clone();
    let killer = tokio::spawn(async move {
        loop {
            if let Some(job) = jobs.list(Some("s-1")).first() {
                let id = job["id"].as_str().unwrap().to_owned();
                // Stop the running command, not the registration before its spawn.
                tokio::time::sleep(Duration::from_millis(300)).await;
                jobs.kill(&id, Some("s-1"), Some("cancelled by the user")).unwrap();
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    let result = h.call(json!({"command": "sleep 30", "description": "d"})).await;
    killer.await.unwrap();
    assert!(!result.is_error, "{}", text_of(&result));
    assert_eq!(
        text_of(&result),
        "(no output)\n[stopped: cancelled by the user]\n[killed by signal: SIGTERM]"
    );
    assert!(h.jobs.list(Some("s-1")).is_empty());
}

#[tokio::test]
async fn cancelling_the_call_kills_its_job_and_reports_the_abort() {
    let h = harness(true, true);
    let (abort, signal) = watch::channel(false);
    let call = h.call_with(json!({"command": "sleep 30", "description": "d"}), signal);
    let jobs = h.jobs.clone();
    tokio::spawn(async move {
        while jobs.list(Some("s-1")).is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        abort.send_replace(true);
        std::mem::forget(abort);
    });
    let result = h.tool.execute(call).await;
    assert!(result.is_error);
    assert_eq!(text_of(&result), "Error: tool call aborted");
    let settled = h.settled();
    assert_eq!(settled["status"], "killed");
    assert_eq!(settled["detail"], "signal: SIGTERM; tool call aborted");
    assert_eq!(settled["cause"], "kill");
    assert!(h.jobs.list(Some("s-1")).is_empty());
}

#[tokio::test]
async fn a_failed_spawn_is_a_coded_error_and_leaves_no_job() {
    let h = harness(true, true);
    let result = h
        .call(json!({"command": "true", "description": "d", "workdir": "/nonexistent-dsh/missing"}))
        .await;
    assert!(result.is_error);
    assert_eq!(
        text_of(&result),
        "Error: cannot start \"bash\": the program or the working directory does not exist (spawn bash ENOENT)"
    );
    assert!(h.jobs.list(Some("s-1")).is_empty());
    // The failure keeps its harness identity (`error.info`) beside the content.
    let failure = result.error.clone().expect("a failure");
    assert_eq!(failure.info.map(|info| (info.name, info.code)), Some(("SubprocessError".into(), "SUBPROCESS_SPAWN_NOT_FOUND".into())));
    assert!(result.value.is_none());
    let h = harness(false, true);
    let result = h
        .call(json!({"command": "true", "description": "d", "workdir": "/nonexistent-dsh/missing"}))
        .await;
    assert_eq!(
        text_of(&result),
        "Error: cannot start \"bash\": the program or the working directory does not exist (spawn bash ENOENT)"
    );
}

#[tokio::test]
async fn background_runs_stream_into_the_job_and_settle() {
    let h = harness(true, true);
    let ack = h
        .call(json!({"command": "printf \"line-1\\n\"; sleep 0.4; printf \"line-2\\n\"; echo err-line >&2", "description": "d", "run_in_background": true}))
        .await;
    let id = h.jobs.list(Some("s-1"))[0]["id"].as_str().unwrap().to_owned();
    assert_eq!(text_of(&ack), format!("started background job {id}"));
    assert_eq!(ack.value, Some(json!({"kind": "background", "jobId": id, "cwd": h.agent.cwd})));
    h.until_status(&id, "completed").await;
    assert_eq!(h.jobs.get(&id, Some("s-1")).unwrap()["detail"], "exit code: 0");
    let read = h.jobs.read(&id, Some("s-1")).unwrap();
    let chunks = read["chunks"].as_array().unwrap();
    let all: String = chunks.iter().filter_map(|chunk| chunk["text"].as_str()).collect();
    assert!(all.contains("line-1") && all.contains("line-2"));
    let err = chunks.iter().find(|chunk| chunk["text"].as_str().unwrap().contains("err-line")).unwrap();
    assert_eq!(err["channel"], "stderr");
}

#[tokio::test]
async fn a_background_spawn_failure_surfaces_the_provider_note() {
    let h = harness(true, true);
    let ack = h
        .call(json!({"command": "true", "description": "d", "workdir": "/nonexistent-dsh", "run_in_background": true}))
        .await;
    let id = h.jobs.list(Some("s-1"))[0]["id"].as_str().unwrap().to_owned();
    assert_eq!(text_of(&ack), format!("started background job {id}"));
    h.until_status(&id, "killed").await;
    assert_eq!(h.jobs.get(&id, Some("s-1")).unwrap()["detail"], "killed before exit");
    let read = h.jobs.read(&id, Some("s-1")).unwrap();
    let delta = ring_delta(read["chunks"].as_array().unwrap());
    assert_eq!(
        delta,
        "[stderr]\nsubprocess failed before reporting an outcome: Error: spawn bash ENOENT"
    );
}

#[tokio::test]
async fn background_requests_without_jobs_or_with_bad_arguments_fail() {
    let h = harness(false, true);
    let result = h.call(json!({"command": "true", "description": "d", "run_in_background": true})).await;
    assert!(result.is_error);
    assert_eq!(
        text_of(&result),
        "Error: background jobs unavailable: load @deepseek-ai/dsh-jobs and @deepseek-ai/dsh-tool-jobs"
    );
    let missing = h.call(json!({"command": "true"})).await;
    assert_eq!(text_of(&missing), "Error: invalid arguments: missing required property \"description\"");
    let blank = h.call(json!({"command": "  ", "description": "d"})).await;
    assert_eq!(text_of(&blank), "Error: invalid arguments: invalid command: expected a non-empty string");
}

/// A shell whose launch rejects with the call's own abort reason before any
/// spawn, as a sandbox preparation cancelled by the caller does.
struct RejectsOnAbort(LocalBashExecutor);

impl ShellExecutor for RejectsOnAbort {
    fn resolve(&self, request: ShellExecRequest) -> Result<ShellExecSpec, ErrorValue> {
        self.0.resolve(request)
    }
    fn execute(&self, spec: ShellExecSpec) -> BoxFuture<'static, Result<ShellExecution, Rejection>> {
        Box::pin(async move {
            let signal = spec.signal.clone().expect("the call's signal");
            Err(Rejection::Aborted(signal.wait().await))
        })
    }
}

/// Grok shell6 should-fix: a job-less foreground launch rejected with the
/// caller's own abort reason (`launchFailure` returns the reason) is the
/// pipeline's `AbortError` / `ABORTED`, keeping its message; another
/// abort reason or an uncancelled call stays unclassified.
#[tokio::test]
async fn a_launch_rejected_by_the_callers_abort_is_an_abort_error() {
    let h = harness(false, true);
    let executor = LocalBashExecutor::new(
        Arc::new(SubprocessService(LocalSubprocess::new())),
        BashConfig::default(),
    );
    let shared = &h.tool.shared;
    let tool = BashTool {
        shared: Arc::new(Shared {
            flavor: Flavor::Bash,
            ctx: shared.ctx.clone(),
            shell: Arc::new(ShellService(Arc::new(RejectsOnAbort(executor)))),
            shell_env: shared.shell_env.clone(),
            working_directory: shared.working_directory.clone(),
            sandbox_policy: None,
            background_enabled: true,
            promote_on_timeout: true,
            escalation_modes: Vec::new(),
        }),
        jobs: None,
    };
    let (abort, signal) = watch::channel(false);
    let call = h.call_with(json!({"command": "true", "description": "d"}), signal);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        abort.send_replace(true);
        std::mem::forget(abort);
    });
    let result = tool.execute(call).await;
    assert!(result.is_error);
    assert_eq!(text_of(&result), "Error: AbortError: This operation was aborted");
    let info = result.error.clone().and_then(|failure| failure.info).expect("an identity");
    assert_eq!((info.name.as_str(), info.code.as_str()), ("AbortError", "ABORTED"));

    let caller = AbortController::new();
    caller.abort(AbortReason::Other("AbortError: This operation was aborted".into()));
    let own = Rejection::Aborted(AbortReason::Other("AbortError: This operation was aborted".into()));
    let other = Rejection::Aborted(AbortReason::Timeout { code: "BASH_TIMEOUT".into(), timeout_ms: 5.0 });
    assert_eq!(launch_failure(&own, &AbortSignal::never(), "bash").after_body(true).info, None);
    assert_eq!(launch_failure(&other, &caller.signal(), "bash").after_body(true).info, None);
    let named = ErrorValue {
        name: "AbortError".into(),
        message: "aborted".into(),
        ..ErrorValue::default()
    };
    assert_eq!(
        tool_error(&named).after_body(true).info,
        Some(("AbortError".into(), "ABORTED".into()))
    );
    assert_eq!(tool_error(&named).after_body(false).info, None);
}
