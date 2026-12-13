// packages/shell/bash-sandbox/tests/{sandbox,foreground-timeout,partial-landlock}.spec.ts
// A recording fake `sandbox` provider makes wrapping, policy hand-off, fail-closed
// propagation, classification and fact stamping deterministic; a recording
// subprocess runtime stands in for the spec's `vi.spyOn(ctx.subprocess, 'spawn')`.
use super::*;
use crate::plugin_host::context::Scope;
use crate::plugin_host::registries::Signal;
use crate::plugin_host::{FiberState, Root, RootFacts};
use crate::plugins::permissions::sandbox::{RunnerFailureRule, SandboxProvider, SANDBOX_UNAVAILABLE};
use crate::plugins::shell::collector::{OutputRead, OutputReader};
use crate::plugins::shell::shell::{Expiry, ProcessStatus};
use crate::plugins::shell::signal::{AbortController, AbortReason, AbortSignal};
use crate::plugins::shell::subprocess::{
    DoneState, LocalSubprocess, SpawnSpec, SubprocessHandle, SubprocessRuntime,
};
use serde_json::json;
use std::time::Duration;
use tokio::sync::{oneshot, watch};

type Behavior = Arc<
    dyn Fn(&[String], &SandboxExecutionPolicy, Option<Signal>) -> BoxFuture<'static, Result<ConfinedArgv, SandboxError>>
        + Send
        + Sync,
>;

/// The Linux file-denial dialects the fake wraps carry.
const UNIX_SIGNATURES: [&str; 2] = ["read-only file system", "permission denied"];

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

fn fake_rules() -> Vec<RunnerFailureRule> {
    vec![RunnerFailureRule {
        fatal_signatures: strings(&["fake-runner: "]),
        ..Default::default()
    }]
}

fn wrap(argv: Vec<String>, enforcement: SandboxEnforcement) -> ConfinedArgv {
    ConfinedArgv {
        argv,
        enforcement,
        denial_signatures: strings(&UNIX_SIGNATURES),
        runner_failure_rules: fake_rules(),
    }
}

fn behavior(f: impl Fn(&[String]) -> Result<ConfinedArgv, SandboxError> + Send + Sync + 'static) -> Behavior {
    Arc::new(move |argv, _policy, _signal| {
        let result = f(argv);
        Box::pin(async move { result })
    })
}

/// A passthrough wrap: the caller's argv unchanged, asserted full.
fn passthrough() -> Behavior {
    behavior(|argv| Ok(wrap(argv.to_vec(), SandboxEnforcement::Full)))
}

fn runner_form(runner: &'static str) -> Behavior {
    behavior(move |argv| {
        let mut wrapped = vec![runner.to_owned()];
        wrapped.extend(argv.iter().cloned());
        Ok(wrap(wrapped, SandboxEnforcement::Full))
    })
}

struct FakeProvider {
    calls: Mutex<Vec<(Vec<String>, SandboxExecutionPolicy)>>,
    behavior: Behavior,
}

impl SandboxProvider for FakeProvider {
    fn confine(
        &self,
        argv: Vec<String>,
        policy: SandboxExecutionPolicy,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<ConfinedArgv, SandboxError>> {
        self.calls.lock().unwrap().push((argv.clone(), policy.clone()));
        (self.behavior)(&argv, &policy, signal)
    }
}

type SpawnOverride = Box<dyn Fn(&SpawnSpec) -> Option<Result<SubprocessHandle, ErrorValue>> + Send + Sync>;

/// The real local runtime, recording every spawn and optionally replacing it.
struct Recording {
    local: Arc<LocalSubprocess>,
    spawned: Mutex<Vec<(Vec<String>, Option<AbortSignal>)>>,
    replace: Mutex<Option<SpawnOverride>>,
}

impl SubprocessRuntime for Recording {
    fn spawn(&self, spec: SpawnSpec) -> Result<SubprocessHandle, ErrorValue> {
        self.spawned.lock().unwrap().push((spec.argv.clone(), spec.signal.clone()));
        if let Some(replace) = self.replace.lock().unwrap().as_ref() {
            if let Some(result) = replace(&spec) {
                return result;
            }
        }
        self.local.spawn(spec)
    }
}

impl Recording {
    fn spawns(&self) -> usize {
        self.spawned.lock().unwrap().len()
    }
    fn replace(&self, replace: SpawnOverride) {
        *self.replace.lock().unwrap() = Some(replace);
    }
}

struct Services {
    sandbox: SandboxHandle,
    subprocess: Arc<SubprocessService>,
}

impl Plugin for Services {
    fn name(&self) -> &str {
        "test:services"
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        ctx.provide("sandbox", Arc::new(self.sandbox.clone()), None)?;
        ctx.provide("subprocess", self.subprocess.clone(), None)?;
        Ok(())
    }
}

struct Setup {
    shell: Arc<ShellService>,
    provider: Arc<FakeProvider>,
    subprocess: Arc<Recording>,
    local: Arc<LocalSubprocess>,
    cwd: String,
    _ctx: Context,
}

fn cwd() -> String {
    std::env::current_dir().unwrap().to_string_lossy().into_owned()
}

fn mount(ctx: &Context, plugin: Arc<dyn Plugin>, config: Value) {
    let fiber = ctx.plugin(plugin, config, Scope::default()).expect("plugin");
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
}

/// `setup(config, behavior)`: policy config, executor config, provider behaviour.
fn setup_with(policy: Value, exec: Value, behavior: Behavior, package: &str) -> Setup {
    let ctx = Root::new(RootFacts {
        home: std::env::temp_dir(),
        cwd: cwd(),
        env: Default::default(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let provider = Arc::new(FakeProvider {
        calls: Mutex::default(),
        behavior,
    });
    let local = LocalSubprocess::new();
    let subprocess = Arc::new(Recording {
        local: local.clone(),
        spawned: Mutex::default(),
        replace: Mutex::default(),
    });
    let sandbox: SandboxHandle = provider.clone();
    mount(
        &ctx,
        Arc::new(Services {
            sandbox,
            subprocess: Arc::new(SubprocessService(subprocess.clone())),
        }),
        Value::Null,
    );
    mount(&ctx, crate::plugins::permissions::plugin("@deepseek-ai/dsh-sandbox-policy").unwrap(), policy);
    let mut config = json!({"graceMs": 200});
    if let (Some(config), Some(extra)) = (config.as_object_mut(), exec.as_object()) {
        config.extend(extra.clone());
    }
    mount(&ctx, plugin(package).unwrap(), config);
    let shell = ctx.get::<ShellService>("shell").unwrap();
    Setup {
        shell,
        provider,
        subprocess,
        local,
        cwd: cwd(),
        _ctx: ctx,
    }
}

fn setup(policy: Value, behavior: Behavior) -> Setup {
    setup_with(policy, json!({}), behavior, BASH_PACKAGE)
}

fn request(command: &str) -> ShellExecRequest {
    ShellExecRequest {
        command: command.into(),
        ..ShellExecRequest::default()
    }
}

impl Setup {
    fn resolve(&self, request: ShellExecRequest) -> ShellExecSpec {
        self.shell.0.resolve(request).unwrap()
    }
    async fn run(&self, request: ShellExecRequest) -> Result<ShellRunResult, Rejection> {
        let spec = self.resolve(request);
        self.shell.0.execute(spec).await?.result().await
    }
    async fn start(&self, request: ShellExecRequest) -> Result<ShellExecution, Rejection> {
        let mut spec = self.resolve(request);
        spec.on_expiry = Expiry::None;
        self.shell.0.execute(spec).await
    }
    fn calls(&self) -> Vec<(Vec<String>, SandboxExecutionPolicy)> {
        self.provider.calls.lock().unwrap().clone()
    }
    fn policy(&self, mode: SandboxMode) -> SandboxExecutionPolicy {
        policy(mode, &self.cwd)
    }
}

fn policy(mode: SandboxMode, root: &str) -> SandboxExecutionPolicy {
    SandboxExecutionPolicy {
        mode,
        workspace_root: root.into(),
        additional_writable_roots: None,
        session_id: None,
    }
}

fn facts(mode: SandboxMode, denied: bool, enforcement: Option<&str>, runner_failed: bool) -> Option<ShellSandboxInfo> {
    Some(ShellSandboxInfo {
        mode,
        denied,
        enforcement: enforcement.map(str::to_owned),
        runner_failed: runner_failed.then_some(true),
    })
}

const RO: SandboxMode = SandboxMode::ReadOnly;

fn error_of(result: Result<ShellRunResult, Rejection>) -> ErrorValue {
    match result {
        Err(Rejection::Error(error)) => error,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn reason_of<T: std::fmt::Debug>(result: Result<T, Rejection>) -> String {
    match result {
        Err(Rejection::Aborted(AbortReason::Other(reason))) => reason,
        other => panic!("expected the caller's abort reason, got {other:?}"),
    }
}

fn missing_workdir() -> (tempfile::TempDir, String) {
    let parent = tempfile::Builder::new()
        .prefix("dsh-sandbox-missing-cwd-")
        .tempdir_in(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .unwrap();
    let missing = parent.path().join("missing").to_string_lossy().into_owned();
    (parent, missing)
}

struct Empty;
impl OutputReader for Empty {
    fn read_from(&self, _from: u64) -> OutputRead {
        OutputRead {
            text: String::new(),
            next_offset: 0,
            lossy: false,
            spill_path: None,
        }
    }
}

/// A provider handle whose `done` the test settles.
fn pending_handle() -> (SubprocessHandle, watch::Sender<DoneState>) {
    let (settle, done) = watch::channel(None);
    let handle = SubprocessHandle::new(Arc::new(Empty), Arc::new(Empty), done, Arc::new(|| {}));
    (handle, settle)
}

fn spawn_enoent(program: &str) -> ErrorValue {
    ErrorValue {
        syscall: Some(format!("spawn {program}")),
        path: Some(program.into()),
        ..ErrorValue::coded("Error", "launch refused", "ENOENT")
    }
}

// ------------------------------------------------------------ the provider hand-off

#[tokio::test]
async fn reports_caller_cancellation_when_a_failed_launch_result_is_read_after_abort() {
    let s = setup(json!({}), behavior(|_| Ok(wrap(vec!["node".into()], SandboxEnforcement::Full))));
    s.subprocess.replace(Box::new(|_| Some(Err(spawn_enoent("node")))));
    let controller = AbortController::new();
    let mut call = request("true");
    call.signal = Some(controller.signal());
    let execution = s.shell.0.execute(s.resolve(call)).await.unwrap();
    execution.done().await;
    controller.abort(AbortReason::Other("caller abandoned the failed launch".into()));
    assert_eq!(reason_of(execution.result().await), "caller abandoned the failed launch");
}

#[tokio::test]
async fn preserves_cancellation_when_a_pending_subprocess_launch_later_rejects() {
    let s = setup(json!({}), behavior(|_| Ok(wrap(vec!["node".into()], SandboxEnforcement::Full))));
    let (handle, settle) = pending_handle();
    let handle = Mutex::new(Some(handle));
    s.subprocess.replace(Box::new(move |_| handle.lock().unwrap().take().map(Ok)));
    let controller = AbortController::new();
    let mut call = request("true");
    call.signal = Some(controller.signal());
    let execution = s.shell.0.execute(s.resolve(call)).await.unwrap();
    controller.abort(AbortReason::Other("caller cancelled pending launch".into()));
    settle.send_replace(Some(Err(Rejection::Error(spawn_enoent("node")))));
    let result = execution.result().await.unwrap();
    assert!(result.aborted && !result.timed_out);
}

#[tokio::test]
async fn cancels_while_confinement_is_pending_without_spawning() {
    for expiry in [Expiry::Kill, Expiry::None] {
        let (entered, entered_rx) = oneshot::channel::<()>();
        let entered = Mutex::new(Some(entered));
        let s = setup(
            json!({}),
            Arc::new(move |_argv, _policy, signal| {
                if let Some(entered) = entered.lock().unwrap().take() {
                    let _ = entered.send(());
                }
                let mut signal = signal.expect("a preparation signal");
                Box::pin(async move {
                    let _ = signal.wait_for(|aborted| *aborted).await;
                    Ok(wrap(strings(&["bash", "-c", "true"]), SandboxEnforcement::Full))
                })
            }),
        );
        let controller = AbortController::new();
        let mut call = request("true");
        call.signal = Some(controller.signal());
        call.on_expiry = Some(expiry);
        let spec = s.resolve(call);
        let pending = tokio::spawn({
            let shell = s.shell.clone();
            async move { shell.0.execute(spec).await.map(|_| ()) }
        });
        entered_rx.await.unwrap();
        assert_eq!(s.subprocess.spawns(), 0);
        controller.abort(AbortReason::Other("cancel pending confinement".into()));
        assert_eq!(reason_of(pending.await.unwrap()), "cancel pending confinement");
        assert_eq!(s.subprocess.spawns(), 0, "{expiry:?}");
    }
}

#[tokio::test]
async fn publishes_a_background_process_only_after_confinement_completes() {
    let (release, released) = watch::channel(false);
    let s = setup(
        json!({}),
        Arc::new(move |argv, _policy, _signal| {
            let mut released = released.clone();
            let argv = argv.to_vec();
            Box::pin(async move {
                let _ = released.wait_for(|go| *go).await;
                Ok(wrap(argv, SandboxEnforcement::Full))
            })
        }),
    );
    let mut spec = s.resolve(request("printf ready"));
    spec.on_expiry = Expiry::None;
    let pending = tokio::spawn({
        let shell = s.shell.clone();
        async move { shell.0.execute(spec).await }
    });
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!pending.is_finished(), "not published while confining");
    assert_eq!(s.subprocess.spawns(), 0);
    release.send_replace(true);
    let process = pending.await.unwrap().unwrap();
    process.done().await;
    assert_eq!(process.read_output().delta, "ready");
    assert_eq!(s.subprocess.spawns(), 1);
}

#[tokio::test]
async fn hands_the_provider_the_exact_bash_argv_and_the_per_call_policy() {
    let s = setup(json!({}), passthrough());
    let result = s.run(request("echo 'a b' \"c'd\"")).await.unwrap();
    assert_eq!(result.stdout.text, "a b c'd\n");
    assert_eq!(result.sandbox, facts(RO, false, Some("full"), false));
    assert_eq!(s.calls(), [(strings(&["bash", "-c", "echo 'a b' \"c'd\""]), s.policy(RO))]);
}

#[tokio::test]
async fn hands_the_returned_argv_directly_to_the_subprocess_runtime() {
    let returned = strings(&["env", "DSH_WRAP=1", "bash", "-c", "printf \"%s\" \"$DSH_WRAP\""]);
    let s = setup(json!({}), {
        let returned = returned.clone();
        behavior(move |_| Ok(wrap(returned.clone(), SandboxEnforcement::Full)))
    });
    let result = s.run(request("printf \"%s\" \"$DSH_WRAP\"")).await.unwrap();
    assert_eq!(result.stdout.text, "1");
    let spawned = s.subprocess.spawned.lock().unwrap().clone();
    assert_eq!(spawned.len(), 1);
    assert_eq!(spawned[0].0, returned);
    assert_eq!(result.sandbox, facts(RO, false, Some("full"), false));
}

#[tokio::test]
async fn workspace_write_rides_the_policy_with_the_root_falling_back_to_the_cwd() {
    let s = setup(json!({"mode": "workspace-write"}), passthrough());
    let result = s.run(request("true")).await.unwrap();
    assert_eq!(result.sandbox, facts(SandboxMode::WorkspaceWrite, false, Some("full"), false));
    assert_eq!(s.calls()[0].1, s.policy(SandboxMode::WorkspaceWrite));
}

#[tokio::test]
async fn an_explicit_workspace_root_wins() {
    let s = setup_with(
        json!({"mode": "workspace-write", "workspaceRoot": "/ws"}),
        json!({"cwd": std::env::temp_dir().to_string_lossy()}),
        passthrough(),
        BASH_PACKAGE,
    );
    s.run(request("true")).await.unwrap();
    assert_eq!(s.calls()[0].1.workspace_root, "/ws");
}

#[tokio::test]
async fn the_provider_is_consulted_per_wrap() {
    let s = setup(json!({}), passthrough());
    s.run(request("true")).await.unwrap();
    s.start(request("true")).await.unwrap().done().await;
    assert_eq!(s.calls().len(), 2);
}

// ------------------------------------------------------------ fail closed

#[tokio::test]
async fn propagates_the_providers_structured_sandbox_unavailable() {
    let s = setup(json!({}), behavior(|_| Err(SandboxError::unavailable(RO, None))));
    let error = error_of(s.run(request("echo hi")).await);
    assert_eq!((error.name.as_str(), error.code.as_deref()), ("SandboxUnavailableError", Some(SANDBOX_UNAVAILABLE)));
    let Err(Rejection::Error(error)) = s.start(request("echo hi")).await else {
        panic!("start() rejects")
    };
    assert_eq!(error.name, "SandboxUnavailableError");
}

#[tokio::test]
async fn preserves_an_already_aborted_foreground_call_as_cancellation() {
    let s = setup(json!({}), passthrough());
    let controller = AbortController::new();
    controller.abort(AbortReason::Other("caller cancelled before spawn".into()));
    let mut call = request("true");
    call.signal = Some(controller.signal());
    assert_eq!(reason_of(s.run(call).await), "caller cancelled before spawn");
    assert!(s.calls().is_empty(), "no preparation after a pre-existing cancellation");
}

#[tokio::test]
async fn keeps_an_invalid_workdir_ordinary_for_every_runner_form() {
    for runner in ["/bin/sh", "node", "./sandbox-runner"] {
        let s = setup(json!({}), runner_form(runner));
        let (_parent, missing) = missing_workdir();
        let mut call = request("true");
        call.workdir = Some(missing.clone());
        let error = error_of(s.run(call.clone()).await);
        assert_eq!(error.code.as_deref(), Some("ENOENT"), "{runner}");
        assert_ne!(error.name, "SandboxUnavailableError", "{runner}");
        // The background view: killed, ordinary facts, no runner attribution.
        let task = s.start(call).await.unwrap();
        task.done().await;
        assert_eq!(task.status(), ProcessStatus::Killed);
        assert!(task.read_output().delta.contains("subprocess failed before reporting an outcome:"));
        assert_eq!(task.sandbox(), facts(RO, false, Some("full"), false), "{runner}");
    }
}

#[tokio::test]
async fn keeps_an_invalid_workdir_ordinary_under_danger_full_access() {
    let s = setup(json!({"mode": "danger-full-access"}), passthrough());
    let (_parent, missing) = missing_workdir();
    let mut call = request("true");
    call.workdir = Some(missing);
    let error = error_of(s.run(call).await);
    assert_eq!(error.code.as_deref(), Some("ENOENT"));
    assert_ne!(error.name, "SandboxUnavailableError");
}

#[tokio::test]
async fn keeps_a_synchronous_enoexec_ordinary() {
    let s = setup(json!({}), runner_form("/definitely/malformed-runner"));
    s.subprocess.replace(Box::new(|_| {
        Some(Err(ErrorValue {
            syscall: Some("spawn".into()),
            ..ErrorValue::coded("Error", "spawn ENOEXEC", "ENOEXEC")
        }))
    }));
    let error = error_of(s.run(request("true")).await);
    assert_eq!((error.code.as_deref(), error.syscall.as_deref()), (Some("ENOEXEC"), Some("spawn")));
    let background = s.start(request("true")).await.unwrap();
    background.done().await;
    assert_eq!(background.status(), ProcessStatus::Killed);
    let error = error_of(background.result().await);
    assert_eq!(error.code.as_deref(), Some("ENOEXEC"));
    assert!(background.read_output().delta.contains("subprocess failed before reporting an outcome:"));
}

#[tokio::test]
async fn classifies_a_synchronous_eacces_with_the_exact_runner_path() {
    let runner = "/definitely/unexecutable-runner";
    let s = setup(json!({}), runner_form(runner));
    s.subprocess.replace(Box::new(move |_| {
        Some(Err(ErrorValue {
            syscall: Some("spawn".into()),
            path: Some(runner.into()),
            ..ErrorValue::coded("Error", "spawn EACCES", "EACCES")
        }))
    }));
    let error = error_of(s.run(request("true")).await);
    assert_eq!((error.name.as_str(), error.code.as_deref()), ("SandboxUnavailableError", Some(SANDBOX_UNAVAILABLE)));
    let background = s.start(request("true")).await.unwrap();
    background.done().await;
    assert_eq!(background.status(), ProcessStatus::Killed);
    assert_eq!(background.sandbox(), facts(RO, false, Some("full"), true));
}

#[tokio::test]
async fn keeps_a_synchronous_cwd_owned_enoent_as_the_original_error() {
    let runner = "./sandbox-runner";
    let s = setup(json!({}), runner_form(runner));
    let failure = ErrorValue {
        syscall: Some(format!("spawn {runner}")),
        path: Some(runner.into()),
        ..ErrorValue::coded("Error", "spawn ENOENT", "ENOENT")
    };
    let thrown = failure.clone();
    s.subprocess.replace(Box::new(move |_| Some(Err(thrown.clone()))));
    let (_parent, missing) = missing_workdir();
    let mut call = request("true");
    call.workdir = Some(missing);
    let background = s.start(call).await.unwrap();
    background.done().await;
    assert_eq!(background.status(), ProcessStatus::Killed);
    assert_eq!(error_of(background.result().await), failure);
}

// ------------------------------------------------------------ danger-full-access

#[tokio::test]
async fn danger_full_access_runs_unwrapped_and_stamps_nothing_at_settle() {
    let s = setup(json!({"mode": "danger-full-access"}), passthrough());
    let result = s.run(request("echo free")).await.unwrap();
    assert_eq!(result.stdout.text, "free\n");
    assert_eq!(result.sandbox, facts(SandboxMode::DangerFullAccess, false, None, false));
    let task = s.start(request("echo free-bg")).await.unwrap();
    task.done().await;
    assert_eq!(task.sandbox(), None);
    assert!(task.read_output().delta.contains("free-bg"));
    assert!(s.calls().is_empty());
}

// ------------------------------------------------------------ per-call sandbox policy

#[tokio::test]
async fn exposes_the_default_as_the_capability_fact_and_resolve_stamps_it() {
    let s = setup(json!({}), passthrough());
    assert_eq!(s.shell.0.sandbox_mode(), Some(RO));
    assert_eq!(s.resolve(request("true")).sandbox_policy, Some(s.policy(RO)));
}

#[tokio::test]
async fn an_explicit_policy_outranks_the_default_and_the_wrap_follows_it() {
    let s = setup(json!({}), passthrough());
    let explicit = policy(SandboxMode::WorkspaceWrite, "/session/project");
    let mut call = request("true");
    call.sandbox_policy = Some(explicit.clone());
    assert_eq!(s.resolve(call.clone()).sandbox_policy, Some(explicit.clone()));
    s.run(call).await.unwrap();
    s.run(request("true")).await.unwrap();
    let policies: Vec<_> = s.calls().into_iter().map(|(_, policy)| policy).collect();
    assert_eq!(policies, [explicit, s.policy(RO)]);
}

#[tokio::test]
async fn an_escalated_run_reports_the_mode_it_actually_ran_under() {
    let s = setup(json!({}), passthrough());
    let mut call = request("true");
    call.sandbox_policy = Some(s.policy(SandboxMode::WorkspaceWrite));
    let result = s.run(call).await.unwrap();
    assert_eq!(result.sandbox, facts(SandboxMode::WorkspaceWrite, false, Some("full"), false));
}

#[tokio::test]
async fn escalating_to_danger_full_access_bypasses_the_provider() {
    let s = setup(json!({}), passthrough());
    let mut call = request("echo free");
    call.sandbox_policy = Some(s.policy(SandboxMode::DangerFullAccess));
    let result = s.run(call).await.unwrap();
    assert_eq!(result.stdout.text, "free\n");
    assert_eq!(result.sandbox, facts(SandboxMode::DangerFullAccess, false, None, false));
    let mut background = request("echo bg-free");
    background.sandbox_policy = Some(s.policy(SandboxMode::DangerFullAccess));
    let task = s.start(background).await.unwrap();
    task.done().await;
    assert_eq!(task.sandbox(), None);
    assert!(s.calls().is_empty());
}

#[tokio::test]
async fn overlapping_background_jobs_settle_with_their_own_modes() {
    let s = setup(json!({}), passthrough());
    let mut escalated = request("sleep 0.3; echo \"x: Permission denied\" >&2; exit 1");
    escalated.sandbox_policy = Some(s.policy(SandboxMode::WorkspaceWrite));
    let escalated = s.start(escalated).await.unwrap();
    let plain = s.start(request("true")).await.unwrap();
    plain.done().await;
    escalated.done().await;
    assert_eq!(escalated.sandbox(), facts(SandboxMode::WorkspaceWrite, true, Some("full"), false));
    assert_eq!(plain.sandbox(), facts(RO, false, Some("full"), false));
}

// ------------------------------------------------------------ classifyDenial

fn run_result(exit_code: Option<i64>, stderr: &str) -> ShellRunResult {
    ShellRunResult {
        exit_code,
        signal: None,
        timed_out: false,
        aborted: false,
        timeout_ms: 1000.0,
        stdout: Default::default(),
        stderr: super::super::collector::CollectedOutput {
            text: stderr.into(),
            ..Default::default()
        },
        sandbox: None,
    }
}

#[test]
fn classify_denial_follows_the_active_dialect_conservatively() {
    let unix = strings(&UNIX_SIGNATURES);
    assert!(!classify_denial(&run_result(Some(0), "Permission denied"), &unix));
    assert!(!classify_denial(&run_result(None, "Permission denied"), &unix));
    assert!(classify_denial(&run_result(Some(1), "touch: cannot touch /x: Read-only file system"), &unix));
    assert!(classify_denial(&run_result(Some(1), "sh: /x: Permission denied"), &unix));
    assert!(!classify_denial(&run_result(Some(1), "mount: Operation not permitted"), &unix));
    assert!(!classify_denial(&run_result(Some(1), "No such file or directory"), &unix));
    assert!(classify_denial(
        &run_result(Some(1), "bash: /etc/x: Operation not permitted"),
        &strings(&["operation not permitted"])
    ));
    assert!(!classify_denial(&run_result(Some(1), "sh: /x: Permission denied"), &strings(&["read-only file system"])));
}

// ------------------------------------------------------------ result facts

#[tokio::test]
async fn keeps_a_launched_wrapped_child_exit_126_or_127_ordinary() {
    for code in [126, 127] {
        let s = setup(json!({}), runner_form("env"));
        let result = s.run(request(&format!("exit {code}"))).await.unwrap();
        assert_eq!(result.exit_code, Some(i64::from(code)));
        assert_eq!(result.sandbox, facts(RO, false, Some("full"), false));
    }
}

#[tokio::test]
async fn reports_a_real_permission_failure_as_a_denial() {
    use std::os::unix::fs::PermissionsExt;
    let s = setup(json!({}), passthrough());
    let root = tempfile::Builder::new()
        .prefix("dsh-sandbox-denied-")
        .tempdir_in(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .unwrap();
    let locked = root.path().join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    let result = s.run(request(&format!("echo x > {}/f", locked.display()))).await.unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_ne!(result.exit_code, Some(0));
    assert_eq!(result.sandbox, facts(RO, true, Some("full"), false));
}

#[tokio::test]
async fn carries_partial_enforcement_through() {
    let s = setup(json!({}), behavior(|argv| Ok(wrap(argv.to_vec(), SandboxEnforcement::Partial))));
    let result = s.run(request("true")).await.unwrap();
    assert_eq!(result.sandbox, facts(RO, false, Some("partial"), false));
}

// ------------------------------------------------------------ background sandbox facts

#[tokio::test]
async fn does_not_invent_runner_evidence_for_an_unstructured_provider_rejection() {
    let s = setup(json!({}), passthrough());
    let (handle, settle) = pending_handle();
    settle.send_replace(Some(Err(Rejection::Error(ErrorValue {
        name: "undefined".into(),
        ..ErrorValue::default()
    }))));
    let handle = Mutex::new(Some(handle));
    s.subprocess.replace(Box::new(move |_| handle.lock().unwrap().take().map(Ok)));
    let task = s.start(request("true")).await.unwrap();
    task.done().await;
    assert!(task.read_output().delta.contains("subprocess failed before reporting an outcome: undefined"));
    assert_eq!(task.sandbox(), facts(RO, false, Some("full"), false));
}

#[tokio::test]
async fn stamps_a_settled_background_denial() {
    let s = setup(json!({}), passthrough());
    let task = s.start(request("echo \"x: Permission denied\" >&2; exit 1")).await.unwrap();
    task.done().await;
    assert_eq!(task.sandbox(), facts(RO, true, Some("full"), false));
}

#[tokio::test]
async fn a_foreground_runner_failure_fails_closed_and_outranks_denial() {
    let s = setup(json!({}), passthrough());
    let error = error_of(s.run(request("echo \"fake-runner: ruleset rejected\" >&2; exit 125")).await);
    assert_eq!(error.code.as_deref(), Some(SANDBOX_UNAVAILABLE));
    assert!(error.message.contains("fake-runner: ruleset rejected"), "{}", error.message);
    let error = error_of(
        s.run(request("echo \"fake-runner: cannot open rule path: /x: Permission denied\" >&2; exit 125"))
            .await,
    );
    assert_eq!(error.code.as_deref(), Some(SANDBOX_UNAVAILABLE));
}

#[tokio::test]
async fn a_settled_background_runner_failure_stamps_runner_failed_not_denied() {
    let s = setup(json!({}), passthrough());
    let task = s
        .start(request("echo \"fake-runner: cannot open rule path: /x: Permission denied\" >&2; exit 125"))
        .await
        .unwrap();
    task.done().await;
    assert_eq!(task.sandbox(), facts(RO, false, Some("full"), true));
}

#[tokio::test]
async fn overlapping_background_jobs_keep_their_own_wrap_facts() {
    let call = Arc::new(Mutex::new(0usize));
    let s = setup(
        json!({}),
        behavior(move |argv| {
            let mut call = call.lock().unwrap();
            let (enforcement, signature) = if *call == 0 {
                (SandboxEnforcement::Partial, "permission denied")
            } else {
                (SandboxEnforcement::Full, "read-only file system")
            };
            *call += 1;
            Ok(ConfinedArgv {
                argv: argv.to_vec(),
                enforcement,
                denial_signatures: strings(&[signature]),
                runner_failure_rules: fake_rules(),
            })
        }),
    );
    let slow = s.start(request("sleep 0.4; echo \"x: Permission denied\" >&2; exit 1")).await.unwrap();
    let quick = s.start(request("true")).await.unwrap();
    quick.done().await;
    slow.done().await;
    assert_eq!(slow.sandbox(), facts(RO, true, Some("partial"), false));
    assert_eq!(quick.sandbox(), facts(RO, false, Some("full"), false));
}

#[tokio::test]
async fn a_signal_killed_task_is_never_a_denial() {
    let s = setup(json!({}), passthrough());
    let task = s.start(request("echo \"Permission denied\" >&2; sleep 30")).await.unwrap();
    let mut seen = String::new();
    for _ in 0..250 {
        seen += &task.read_output().delta;
        if seen.contains("Permission denied") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    task.kill();
    task.done().await;
    assert_eq!(task.sandbox(), facts(RO, false, Some("full"), false));
}

#[tokio::test]
async fn disposal_kills_wrapped_background_jobs() {
    let s = setup(json!({}), passthrough());
    let task = s.start(request("sleep 30")).await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), s.local.dispose()).await.unwrap();
    task.done().await;
    assert_eq!(task.status(), ProcessStatus::Killed);
}

// ------------------------------------------------------------ preparation deadline (foreground-timeout.spec)

fn gated() -> (Behavior, watch::Sender<Option<Result<(), String>>>, Arc<Mutex<Option<Signal>>>) {
    let (release, released) = watch::channel(None::<Result<(), String>>);
    let seen: Arc<Mutex<Option<Signal>>> = Arc::default();
    let behavior: Behavior = {
        let seen = seen.clone();
        Arc::new(move |argv, _policy, signal| {
            *seen.lock().unwrap() = signal;
            let mut released = released.clone();
            let argv = argv.to_vec();
            Box::pin(async move {
                let outcome = released.wait_for(Option::is_some).await.unwrap().clone().unwrap();
                outcome
                    .map(|()| wrap(argv, SandboxEnforcement::Full))
                    .map_err(|message| SandboxError::preparation(message, "SANDBOX_PREPARATION_FAILED"))
            })
        })
    };
    (behavior, release, seen)
}

#[tokio::test]
async fn times_out_preparation_and_prevents_a_late_wrap_from_spawning() {
    for late in [Ok(()), Err("late preparation rejection".to_owned())] {
        let (behavior, release, seen) = gated();
        let s = setup(json!({}), behavior);
        let mut call = request("fixture command");
        call.timeout_ms = Some(30.0);
        let result = s.run(call).await.unwrap();
        assert!(seen.lock().unwrap().as_ref().is_some_and(|signal| *signal.borrow()), "the preparation signal aborted");
        assert_eq!((result.exit_code, result.signal.clone()), (None, None));
        assert!(result.timed_out && !result.aborted);
        assert_eq!(result.timeout_ms, 30.0);
        assert_eq!((result.stdout.text.as_str(), result.stderr.text.as_str()), ("", ""));
        assert_eq!(result.sandbox, facts(RO, false, None, false));
        release.send_replace(Some(late));
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert_eq!(s.subprocess.spawns(), 0);
    }
}

#[tokio::test]
async fn passes_the_remaining_deadline_to_native_execution() {
    let (behavior, release, _seen) = gated();
    let s = setup(json!({}), behavior);
    let mut call = request("sleep 5");
    call.timeout_ms = Some(400.0);
    let started = std::time::Instant::now();
    let spec = s.resolve(call);
    let pending = tokio::spawn({
        let shell = s.shell.clone();
        async move { shell.0.execute(spec).await?.result().await }
    });
    tokio::time::sleep(Duration::from_millis(250)).await;
    release.send_replace(Some(Ok(())));
    let result = pending.await.unwrap().unwrap();
    let elapsed = started.elapsed();
    assert!(result.timed_out && !result.aborted);
    assert_eq!(result.signal.as_deref(), Some("SIGTERM"));
    assert_eq!(result.sandbox.unwrap().enforcement.as_deref(), Some("full"));
    assert!(elapsed < Duration::from_millis(1_000), "one deadline across preparation and run: {elapsed:?}");
    let spawned = s.subprocess.spawned.lock().unwrap().clone();
    assert!(spawned[0].1.as_ref().is_some_and(|signal| !signal.aborted() || signal.reason().is_some()));
}

#[tokio::test]
async fn preserves_upstream_cancellation_when_it_wins_during_preparation() {
    let (behavior, release, _seen) = gated();
    let s = setup(json!({}), behavior);
    let controller = AbortController::new();
    let mut call = request("fixture command");
    call.timeout_ms = Some(10_000.0);
    call.signal = Some(controller.signal());
    let spec = s.resolve(call);
    let pending = tokio::spawn({
        let shell = s.shell.clone();
        async move { shell.0.execute(spec).await.map(|_| ()) }
    });
    tokio::time::sleep(Duration::from_millis(30)).await;
    controller.abort(AbortReason::Other("caller stopped preparation".into()));
    assert_eq!(reason_of(pending.await.unwrap()), "caller stopped preparation");
    release.send_replace(Some(Ok(())));
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(s.subprocess.spawns(), 0);
}

#[tokio::test]
async fn preserves_preparation_failures() {
    let (behavior, release, _seen) = gated();
    let s = setup(json!({}), behavior);
    release.send_replace(Some(Err("confinement unavailable".into())));
    let error = error_of(s.run(request("fixture command")).await);
    assert_eq!((error.name.as_str(), error.message.as_str()), ("SandboxPreparationError", "confinement unavailable"));
    assert_eq!(s.subprocess.spawns(), 0);
}

// ------------------------------------------------------------ runner classification (partial-landlock.spec)

const NOTICE: &str = "landlock-run: partial enforcement (older Landlock ABI)";
const FATAL: &str = "landlock-run: landlock ruleset error: Invalid argument";
const LAUNCHER_FAILURE_EXIT: i32 = 125;

/// A fake launcher printing the partial-enforcement notice before exec (or failing).
fn fake_launcher(dir: &std::path::Path, fatal_exit: Option<i32>) -> String {
    use std::os::unix::fs::PermissionsExt;
    let launcher = dir.join("landlock-run");
    let fatal = fatal_exit.map_or(String::new(), |code| format!("printf '%s\\n' '{FATAL}' >&2\nexit {code}\n"));
    std::fs::write(
        &launcher,
        format!("#!/bin/sh\nwhile [ \"$#\" -gt 0 ]; do\n  case \"$1\" in\n    --) shift; break ;;\n    *) exit {LAUNCHER_FAILURE_EXIT} ;;\n  esac\ndone\nprintf '%s\\n' '{NOTICE}' >&2\n{fatal}exec \"$@\"\n"),
    )
    .unwrap();
    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o755)).unwrap();
    launcher.to_string_lossy().into_owned()
}

/// The local provider's Landlock rung, as `sandbox-local` reports it.
fn landlock(launcher: String) -> Behavior {
    behavior(move |argv| {
        let mut wrapped = vec![launcher.clone(), "--".into()];
        wrapped.extend(argv.iter().cloned());
        Ok(ConfinedArgv {
            argv: wrapped,
            enforcement: SandboxEnforcement::Partial,
            denial_signatures: strings(&["permission denied"]),
            runner_failure_rules: vec![RunnerFailureRule {
                allowed_exit_codes: Some(vec![LAUNCHER_FAILURE_EXIT]),
                fatal_signatures: strings(&["landlock-run: "]),
                informational_lines: Some(strings(&[NOTICE])),
            }],
        })
    })
}

/// The local provider's configured `runnerCommand` wrap.
fn configured(runner: String) -> Behavior {
    behavior(move |argv| {
        let mut wrapped = vec![runner.clone(), "--".into()];
        wrapped.extend(argv.iter().cloned());
        Ok(ConfinedArgv {
            argv: wrapped,
            enforcement: SandboxEnforcement::Full,
            denial_signatures: strings(&UNIX_SIGNATURES),
            runner_failure_rules: vec![RunnerFailureRule {
                fatal_signatures: strings(&["configured-runner: fatal"]),
                ..Default::default()
            }],
        })
    })
}

fn temp_dir(prefix: &str) -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .unwrap()
}

#[tokio::test]
async fn classifies_an_unusable_configured_runner_through_the_spawn_error() {
    use std::os::unix::fs::PermissionsExt;
    for kind in ["missing", "unexecutable", "missing-interpreter"] {
        let dir = temp_dir("dsh-unusable-sandbox-runner-");
        let runner = dir.path().join(format!("{kind}-runner"));
        if kind == "unexecutable" {
            std::fs::write(&runner, "#!/bin/sh\nexit 0\n").unwrap();
            std::fs::set_permissions(&runner, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        if kind == "missing-interpreter" {
            std::fs::write(&runner, "#!/dsh-definitely-missing-sandbox-interpreter\nexit 0\n").unwrap();
            std::fs::set_permissions(&runner, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let runner = runner.to_string_lossy().into_owned();
        let s = setup(json!({}), configured(runner.clone()));
        let error = error_of(s.run(request("true")).await);
        assert_eq!((error.name.as_str(), error.code.as_deref()), ("SandboxUnavailableError", Some(SANDBOX_UNAVAILABLE)), "{kind}");
        assert!(error.message.contains(&runner), "{kind}: {}", error.message);
        let task = s.start(request("true")).await.unwrap();
        task.done().await;
        assert_eq!(task.status(), ProcessStatus::Killed);
        assert!(task
            .read_output()
            .delta
            .contains(&format!("subprocess failed before reporting an outcome: Error: spawn {runner}")));
        assert_eq!(task.sandbox(), facts(RO, false, Some("full"), true), "{kind}");
    }
}

#[tokio::test]
async fn classifies_a_bare_or_relative_runner_whose_interpreter_is_missing() {
    use std::os::unix::fs::PermissionsExt;
    for form in ["bare-name", "relative"] {
        let dir = temp_dir("dsh-argv-form-sandbox-runner-");
        let file = "missing-interpreter-runner";
        let path = dir.path().join(file);
        std::fs::write(&path, "#!/dsh-definitely-missing-sandbox-interpreter\nexit 0\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        let runner = if form == "bare-name" { file.to_owned() } else { format!("./{file}") };
        let s = setup(json!({}), configured(runner.clone()));
        let dir_text = dir.path().to_string_lossy().into_owned();
        let call = || {
            let mut call = request("true");
            if form == "bare-name" {
                call.env = Some(vec![("PATH".into(), dir_text.clone())]);
            } else {
                call.workdir = Some(dir_text.clone());
            }
            call
        };
        let error = error_of(s.run(call()).await);
        assert_eq!(error.name, "SandboxUnavailableError", "{form}");
        assert!(error.message.contains(&format!("spawn {runner} ENOENT")), "{form}: {}", error.message);
        let task = s.start(call()).await.unwrap();
        task.done().await;
        assert_eq!(task.status(), ProcessStatus::Killed);
        assert_eq!(task.sandbox(), facts(RO, false, Some("full"), true), "{form}");
    }
}

#[tokio::test]
async fn landlock_notice_only_exits_and_insufficient_fatal_lines_stay_ordinary() {
    let dir = temp_dir("dsh-partial-landlock-");
    let s = setup(json!({}), landlock(fake_launcher(dir.path(), None)));
    for code in [0, 1, 2, LAUNCHER_FAILURE_EXIT, 126, 127] {
        let result = s.run(request(&format!("exit {code}"))).await.unwrap();
        assert_eq!(result.exit_code, Some(i64::from(code)));
        assert_eq!(result.stderr.text, format!("{NOTICE}\n"));
        assert_eq!(result.sandbox, facts(RO, false, Some("partial"), false), "exit {code}");
    }
    for code in [1, 2] {
        let dir = temp_dir("dsh-partial-landlock-");
        let s = setup(json!({}), landlock(fake_launcher(dir.path(), Some(code))));
        let result = s.run(request("true")).await.unwrap();
        assert_eq!(result.exit_code, Some(i64::from(code)));
        assert_eq!(result.stderr.text, format!("{NOTICE}\n{FATAL}\n"));
        assert_eq!(result.sandbox, facts(RO, false, Some("partial"), false));
    }
}

#[tokio::test]
async fn a_landlock_fatal_line_at_the_launcher_exit_fails_closed_with_that_line() {
    let dir = temp_dir("dsh-partial-landlock-");
    let s = setup(json!({}), landlock(fake_launcher(dir.path(), Some(LAUNCHER_FAILURE_EXIT))));
    let error = error_of(s.run(request("true")).await);
    assert_eq!((error.name.as_str(), error.code.as_deref()), ("SandboxUnavailableError", Some(SANDBOX_UNAVAILABLE)));
    assert!(error.message.contains(&format!("Runner failure: {FATAL}")));
    assert!(!error.message.contains(NOTICE));
    let task = s.start(request("true")).await.unwrap();
    task.done().await;
    assert_eq!(task.sandbox(), facts(RO, false, Some("partial"), true));
    let output = task.read_output().delta;
    assert!(output.contains(NOTICE) && output.contains(FATAL));
}

#[tokio::test]
async fn a_landlock_notice_plus_child_permission_denied_is_a_denial() {
    let dir = temp_dir("dsh-partial-landlock-");
    let s = setup(json!({}), landlock(fake_launcher(dir.path(), None)));
    let command = "printf \"%s\\n\" \"child: Permission denied\" >&2; exit 1";
    let result = s.run(request(command)).await.unwrap();
    assert_eq!(result.stderr.text, format!("{NOTICE}\nchild: Permission denied\n"));
    assert_eq!(result.sandbox, facts(RO, true, Some("partial"), false));
    let task = s.start(request(command)).await.unwrap();
    task.done().await;
    assert_eq!(task.sandbox(), facts(RO, true, Some("partial"), false));
    for command in ["exit 1", "exit 2", "exit 125"] {
        let task = s.start(request(command)).await.unwrap();
        task.done().await;
        assert_eq!(task.sandbox(), facts(RO, false, Some("partial"), false), "{command}");
        assert!(task.read_output().delta.contains(NOTICE));
    }
}

// ------------------------------------------------------------ the pwsh twin (pwsh-sandbox/tests/sandbox.spec.ts)

/// A stand-in `pwsh` that runs the -Command text with sh (`pwshPath`).
fn fake_pwsh() -> (tempfile::TempDir, String) {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir("dsh-pwsh-sandbox-");
    let fake = dir.path().join("pwsh");
    // Drops ENCODING_PREAMBLE (both statements end in `]::new($false); `).
    std::fs::write(&fake, "#!/bin/sh\nfor last; do :; done\nexec sh -c \"${last#*\\$OutputEncoding = *]::new(\\$false); }\"\n").unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let fake = fake.to_string_lossy().into_owned();
    (dir, fake)
}

#[tokio::test]
async fn the_pwsh_executor_hands_its_own_argv_and_shares_the_classification() {
    let (_dir, fake) = fake_pwsh();
    let s = setup_with(json!({}), json!({"pwshPath": fake}), passthrough(), PWSH_PACKAGE);
    assert_eq!(s.shell.0.sandbox_mode(), Some(RO));
    let task = s.start(request("echo \"x: Permission denied\" >&2; exit 1")).await.unwrap();
    task.done().await;
    assert_eq!(task.sandbox(), facts(RO, true, Some("full"), false));
    let (argv, policy) = s.calls()[0].clone();
    assert_eq!(&argv[..5], [fake.as_str(), "-NoLogo", "-NoProfile", "-NonInteractive", "-Command"]);
    assert!(argv[5].ends_with("echo \"x: Permission denied\" >&2; exit 1"));
    assert_eq!(policy, s.policy(RO));
}

/// pwsh-sandbox: danger-full-access bypasses confine entirely and stamps
/// full-access facts on a foreground result; background runs carry none.
#[tokio::test]
async fn the_pwsh_twin_bypasses_confinement_under_danger_full_access() {
    let (_dir, fake) = fake_pwsh();
    let s = setup_with(json!({"mode": "danger-full-access"}), json!({"pwshPath": fake}), passthrough(), PWSH_PACKAGE);
    let result = s.run(request("echo free")).await.unwrap();
    assert_eq!(result.stdout.text, "free\n");
    assert_eq!(result.sandbox, facts(SandboxMode::DangerFullAccess, false, None, false));
    let task = s.start(request("echo free-bg")).await.unwrap();
    task.done().await;
    assert_eq!(task.sandbox(), None);
    assert!(s.calls().is_empty());
}

/// pwsh-sandbox: a runner that refuses at runtime (fatal signature, nonzero
/// exit) fails closed in the foreground and settles as runnerFailed in the
/// background, never as a denial.
#[tokio::test]
async fn the_pwsh_twin_fails_closed_on_a_runner_refusal() {
    let (_dir, fake) = fake_pwsh();
    let s = setup_with(json!({}), json!({"pwshPath": fake}), passthrough(), PWSH_PACKAGE);
    let refusal = "echo \"fake-runner: cannot open rule path: /x: Permission denied\" >&2; exit 125";
    let error = error_of(s.run(request(refusal)).await);
    assert_eq!(error.code.as_deref(), Some(SANDBOX_UNAVAILABLE));
    assert!(error.message.contains("fake-runner: cannot open rule path"), "{}", error.message);
    let task = s.start(request(refusal)).await.unwrap();
    task.done().await;
    assert_eq!(task.sandbox(), facts(RO, false, Some("full"), true));
}
