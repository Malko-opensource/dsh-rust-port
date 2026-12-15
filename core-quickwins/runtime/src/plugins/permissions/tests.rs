//! Ports of the original specs: packages/sandbox/sandbox/tests
//! (escalation, vocabulary, roots, diagnostics),
//! packages/sandbox/sandbox-policy/tests (policy, workspace-root),
//! packages/interaction/user-approval/tests (approval) and
//! packages/interaction/permission-presets/tests (permission-presets,
//! initialization), plus the native path of
//! packages/sdk/server/tests/permission-parity.spec.ts. Each case runs on a
//! real plugin host with real agents and Session logs.
use super::permission_presets::{
    AutoAdmit, CatalogChanged, PermissionPresetService, AUTO_PRESET, CUSTOM_PRESET,
};
use super::sandbox::*;
use super::sandbox_policy::{set_sandbox_mode, SandboxPolicyService};
use super::user_approval::*;
use crate::plugin_host::context::Scope;
use crate::plugin_host::registries::commands::Commands;
use crate::plugin_host::registries::system_prompt::{AssembleContext, SystemPrompt};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{
    Context, Effect, Event, Fiber, FiberState, Plugin, Root, RootFacts, ServiceBridge,
};
use crate::plugins::agent_loop::{Agent, Agents};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

type Answerer = Arc<<ApprovalRequestEvent as Event>::Listener>;

// ------------------------------------------------------------------ harness

/// A scratch directory under the platform temp root (`TMPDIR` / `TEMP`).
fn test_dir(prefix: &str) -> tempfile::TempDir {
    tempfile::Builder::new().prefix(prefix).tempdir().unwrap()
}

struct Harness {
    ctx: Context,
    gates: AtomicUsize,
    _dir: tempfile::TempDir,
}

/// The `shell` stand-in: only the confinement fact presets read.
struct ShellStub(Option<&'static str>);
impl ServiceBridge for ShellStub {
    fn project(&self) -> Option<Value> {
        Some(match self.0 {
            Some(mode) => json!({"sandboxMode": mode}),
            None => json!({}),
        })
    }
}

/// A plugin that runs `body` in its own fiber.
fn scoped(body: impl Fn(&Context) -> Result<(), String> + Send + Sync + 'static) -> Arc<dyn Plugin> {
    struct Scoped<F>(F);
    impl<F: Fn(&Context) -> Result<(), String> + Send + Sync> Plugin for Scoped<F> {
        fn name(&self) -> &str {
            "scoped"
        }
        fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
            (self.0)(ctx)
        }
    }
    Arc::new(Scoped(body))
}

fn package(name: &str) -> Arc<dyn Plugin> {
    super::plugin(name)
        .or_else(|| crate::plugins::core::plugin(name))
        .or_else(|| crate::plugins::agent_loop::plugin(name))
        .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
        .unwrap_or_else(|| panic!("no plugin {name}"))
}

/// The host plus the agent-loop dependencies (`mountAgentLoopTestDependencies`).
fn host() -> Harness {
    let dir = test_dir("perm-test-");
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: "/process/cwd".into(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let root = dir.path().join("sessions").to_string_lossy().into_owned();
    let h = Harness {
        ctx,
        gates: AtomicUsize::new(0),
        _dir: dir,
    };
    h.mount(
        package("@deepseek-ai/dsh-session-persistence-jsonl"),
        json!({"root": root, "compression": "none"}),
    );
    for name in [
        "@deepseek-ai/dsh-llm",
        "@deepseek-ai/dsh-agent",
        "@deepseek-ai/dsh-agent-loop",
        "@deepseek-ai/dsh-system-prompt",
        "@deepseek-ai/dsh-commands",
    ] {
        let fiber = h.mount(package(name), json!({}));
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
    }
    h
}

impl Harness {
    fn mount(&self, plugin: Arc<dyn Plugin>, config: Value) -> Arc<Fiber> {
        self.ctx.plugin(plugin, config, Scope::default()).expect("plugin")
    }
    /// Mount `plugin` behind a fresh gate service: disposing the returned
    /// effect unloads it (the plugin-unload / HMR path).
    fn gated(&self, plugin: Arc<dyn Plugin>, config: Value) -> (Arc<Fiber>, Effect) {
        let gate = format!("test-gate-{}", self.gates.fetch_add(1, Ordering::SeqCst));
        let effect = self.ctx.provide(&gate, Arc::new(()), None).unwrap();
        let scope = Scope {
            inject: vec![gate],
            ..Scope::default()
        };
        (self.ctx.plugin(plugin, config, scope).unwrap(), effect)
    }
    fn sandbox(&self, config: Value) -> Arc<Fiber> {
        self.mount(package("@deepseek-ai/dsh-sandbox-policy"), config)
    }
    fn approval_plugin(&self, config: Value) -> Arc<Fiber> {
        self.mount(package("@deepseek-ai/dsh-user-approval"), config)
    }
    fn shell(&self, mode: Option<&'static str>) {
        self.ctx
            .provide("shell", Arc::new(()), Some(Arc::new(ShellStub(mode))))
            .unwrap();
    }
    fn presets_plugin(&self, config: Value) -> Arc<Fiber> {
        self.mount(package("@deepseek-ai/dsh-permission-presets"), config)
    }
    fn policy(&self) -> Arc<SandboxPolicyService> {
        self.ctx.get("sandboxPolicy").expect("sandboxPolicy")
    }
    fn approval(&self) -> Arc<ApprovalService> {
        self.ctx.get("approval").expect("approval")
    }
    fn presets(&self) -> Arc<PermissionPresetService> {
        self.ctx.get("permissionPresets").expect("permissionPresets")
    }
    async fn agent(&self, id: &str, cwd: &str) -> AgentRef {
        let agents = self.ctx.get::<Agents>("agents").unwrap();
        let agent: Arc<Agent> = agents.create(id, cwd, "mock", "mock").await.unwrap();
        agent
    }
    fn assemble(&self, agent: Option<&AgentRef>, name: &str) -> Option<String> {
        let prompt = self.ctx.get::<SystemPrompt>("systemPrompt").unwrap();
        let assembly = prompt
            .assemble(&AssembleContext {
                agent: agent.cloned(),
                provider: "mock".into(),
                model: "mock".into(),
            })
            .unwrap();
        assembly
            .contexts
            .into_iter()
            .find(|context| context.name == name)
            .map(|context| context.text)
    }
    /// Listen on `approval/request` from its own unloadable fiber.
    fn answer(&self, prepend: bool, listener: Answerer) -> Effect {
        let plugin = scoped(move |ctx| {
            if prepend {
                ctx.on_prepend::<ApprovalRequestEvent>(listener.clone())
            } else {
                ctx.on::<ApprovalRequestEvent>(listener.clone())
            }
            .map(drop)
        });
        self.gated(plugin, json!({})).1
    }
    fn register_auto(&self, admit: AutoAdmit) -> Effect {
        let presets = self.presets();
        let plugin = scoped(move |ctx| presets.register_auto(ctx, admit.clone()).map(drop));
        let (fiber, gate) = self.gated(plugin, json!({}));
        assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
        gate
    }
}

/// A Session handle the live-agent host cannot create (its header refuses
/// a missing, empty or relative directory): the original specs' fake
/// Session object, with a fixed committed log.
struct StubSession {
    ctx: Context,
    cwd: Option<&'static str>,
    events: Vec<Arc<Value>>,
}

impl crate::plugin_host::registries::AgentHandle for StubSession {
    fn id(&self) -> String {
        "stub-session".into()
    }
    fn header(&self) -> Value {
        match self.cwd {
            Some(cwd) => json!({"type": "session", "cwd": cwd}),
            None => json!({"type": "session"}),
        }
    }
    fn cwd(&self) -> String {
        self.cwd.unwrap_or_default().into()
    }
    fn context(&self) -> Context {
        self.ctx.clone()
    }
    fn append(&self, _: &str, _: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        Err("stub session".into())
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(Vec::new())
    }
    fn inject(&self, _: Value) -> Result<(), String> {
        Err("stub session".into())
    }
    fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
        self.events.get(seq as usize).cloned()
    }
    fn snapshot_events(&self, from: u64, to: Option<u64>) -> Vec<Arc<Value>> {
        let end = to.map_or(self.events.len(), |to| (to as usize).min(self.events.len()));
        self.events.get(from as usize..end).unwrap_or_default().to_vec()
    }
    fn status(&self) -> crate::plugin_host::registries::AgentStatusKind {
        crate::plugin_host::registries::AgentStatusKind::Idle
    }
}

fn stub(h: &Harness, cwd: Option<&'static str>) -> AgentRef {
    stub_with(h, cwd, Vec::new())
}

/// A stub whose log holds `events` as given (their `seq` fields included).
fn stub_with(h: &Harness, cwd: Option<&'static str>, events: Vec<Value>) -> AgentRef {
    Arc::new(StubSession {
        ctx: h.ctx.clone(),
        cwd,
        events: events.into_iter().map(Arc::new).collect(),
    })
}

/// The original specs' `freshSession(id)` (`Session.create`): an appendable
/// Session that no live agent owns, so neither `agent/created` nor the
/// mount-time pass (`Agents::list()`) ever pins it.
struct FreshSession {
    ctx: Context,
    id: String,
    log: Mutex<Vec<Arc<Value>>>,
}

impl crate::plugin_host::registries::AgentHandle for FreshSession {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn header(&self) -> Value {
        json!({"type": "session", "id": self.id})
    }
    fn cwd(&self) -> String {
        String::new()
    }
    fn context(&self) -> Context {
        self.ctx.clone()
    }
    fn append(&self, kind: &str, data: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        let mut log = self.log.lock().unwrap();
        let seq = log.len() as u64;
        log.push(Arc::new(json!({"seq": seq, "type": kind, "data": data})));
        Ok(seq)
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(Vec::new())
    }
    fn inject(&self, _: Value) -> Result<(), String> {
        Err("fresh session".into())
    }
    fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
        self.log.lock().unwrap().get(seq as usize).cloned()
    }
    fn snapshot_events(&self, from: u64, to: Option<u64>) -> Vec<Arc<Value>> {
        let log = self.log.lock().unwrap();
        let end = to.map_or(log.len(), |to| (to as usize).min(log.len()));
        log.get(from as usize..end).unwrap_or_default().to_vec()
    }
    fn status(&self) -> crate::plugin_host::registries::AgentStatusKind {
        crate::plugin_host::registries::AgentStatusKind::Idle
    }
}

fn fresh_session(h: &Harness, id: &str) -> AgentRef {
    Arc::new(FreshSession { ctx: h.ctx.clone(), id: id.to_owned(), log: Mutex::default() })
}

fn fixed(outcome: ApprovalOutcome) -> Answerer {
    Arc::new(move |_request, _next| Box::pin(async move { Ok(outcome) }))
}

fn counting(count: &Arc<AtomicUsize>, outcome: ApprovalOutcome) -> Answerer {
    let count = count.clone();
    Arc::new(move |_request, _next| {
        count.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move { Ok(outcome) })
    })
}

fn events(agent: &AgentRef) -> Vec<Value> {
    agent
        .snapshot_events(0, None)
        .iter()
        .map(|event| (**event).clone())
        .collect()
}

fn types(events: &[Value]) -> Vec<String> {
    events
        .iter()
        .map(|event| event["type"].as_str().unwrap().to_owned())
        .collect()
}

fn pairs(events: &[Value]) -> Vec<Value> {
    events.iter().map(|e| json!([e["type"], e["data"]])).collect()
}

fn of_type(agent: &AgentRef, kind: &str) -> Vec<Value> {
    events(agent)
        .into_iter()
        .filter(|event| event["type"] == kind)
        .map(|event| event["data"].clone())
        .collect()
}

fn turn_start(agent: &AgentRef) {
    agent.append("turn/start", json!({"turn": 1}), None, false).unwrap();
}

fn request(agent: &AgentRef) -> ApprovalRequest {
    ApprovalRequest {
        agent: agent.clone(),
        tool_name: "echo".into(),
        call_id: None,
        reason: None,
        display_reason: None,
        signal: None,
    }
}

fn signal() -> (watch::Sender<bool>, watch::Receiver<bool>) {
    watch::channel(false)
}

// ------------------------------------------------- dsh-sandbox: escalation

#[test]
fn wider_ladder_and_targets() {
    use SandboxMode::*;
    assert_eq!(wider_modes(ReadOnly), [WorkspaceWrite, DangerFullAccess]);
    assert_eq!(wider_modes(WorkspaceWrite), [DangerFullAccess]);
    assert!(wider_modes(DangerFullAccess).is_empty());
    assert_eq!(ESCALATION_TARGETS, [WorkspaceWrite, DangerFullAccess]);
    assert_eq!(
        SANDBOX_MODES.map(SandboxMode::as_str),
        ["read-only", "workspace-write", "danger-full-access"]
    );
}

#[test]
fn validate_escalation_args_pairs_fields() {
    assert!(validate_escalation_args(None, None).is_ok());
    assert!(validate_escalation_args(Some("workspace-write"), Some("because the workspace needs it")).is_ok());
    let cases = [
        (Some("workspace-write"), None, "invalid escalation: sandbox_permissions requires a justification"),
        (None, Some("orphan reason"), "invalid escalation: justification is only valid together with sandbox_permissions"),
        (Some("workspace-write"), Some("   "), "invalid justification: expected a non-empty sentence"),
    ];
    for (mode, justification, message) in cases {
        let error = validate_escalation_args(mode, justification).unwrap_err();
        assert_eq!(error.message, message);
        assert_eq!(error.name, "SandboxEscalationError");
        assert_eq!(error.code, "SANDBOX_ESCALATION_INVALID_ARGUMENT");
    }
}

#[test]
fn model_facing_markers() {
    assert_eq!(sandbox_denial_marker(SandboxMode::ReadOnly), "[sandbox: file access denied under read-only mode]");
    assert_eq!(sandbox_denial_marker(SandboxMode::WorkspaceWrite), "[sandbox: file access denied under workspace-write mode]");
    assert_eq!(sandbox_permissions_description("command"), "The narrowest wider sandbox mode for a one-shot retry of the exact command the sandbox just denied; the retry asks the user for approval.");
    assert_eq!(sandbox_permissions_description("operation"), "The narrowest wider sandbox mode for a one-shot retry of the exact operation the sandbox just denied; the retry asks the user for approval.");
    assert!(escalation_hint_marker("command").contains("retry this exact command once with sandbox_permissions"));
    assert!(escalation_hint_marker("operation").contains("retry this exact operation once with sandbox_permissions"));
}

#[test]
fn sandbox_error_vocabulary() {
    let error = SandboxError::unavailable(SandboxMode::ReadOnly, None);
    assert_eq!((error.name, error.code), ("SandboxUnavailableError", SANDBOX_UNAVAILABLE));
    let error = SandboxError::unavailable(SandboxMode::WorkspaceWrite, None);
    assert!(error.message.contains("\"workspace-write\""));
    assert!(error.message.contains("danger-full-access"));
    assert!(!error.message.contains("Runner failure"));
    let error = SandboxError::unavailable(SandboxMode::ReadOnly, Some("landlock-run: landlock is not enforced by this kernel"));
    assert!(error.message.contains("Runner failure: landlock-run: landlock is not enforced by this kernel"));
    let error = SandboxError::preparation("cannot grant the workspace", "SANDBOX_PREPARATION_FAILED");
    assert_eq!((error.name, error.code), ("SandboxPreparationError", "SANDBOX_PREPARATION_FAILED"));
    assert_eq!(SANDBOX_PREPARATION_ERROR_CODES, ["SANDBOX_PREPARATION_FAILED", "SANDBOX_INVALID_TEMP_ROOT"]);
}

fn escalation(requested: &str, effective: SandboxMode) -> EscalationRequest {
    EscalationRequest {
        requested_mode: requested.into(),
        justification: "the user asked to write in the workspace".into(),
        effective_mode: effective,
        subject: "command".into(),
    }
}

fn ingredients(approver: Option<Arc<ApprovalService>>, agent: Option<AgentRef>) -> EscalationApproval {
    EscalationApproval {
        approver,
        agent,
        call_id: "call-1".into(),
        tool_name: "bash".into(),
        signal: None,
    }
}

fn refused(result: Result<SandboxMode, EscalationFailure>) -> SandboxError {
    match result {
        Err(EscalationFailure::Refused(error)) => error,
        Ok(mode) => panic!("expected a refusal, got {mode:?}"),
        Err(_) => panic!("expected a refusal"),
    }
}

/// An approval service answering `outcome`, with a live agent in an open
/// turn, recording what the answerer saw.
async fn approver_with(
    outcome: ApprovalOutcome,
) -> (Harness, AgentRef, Arc<Mutex<Vec<Arc<ApprovalRequest>>>>) {
    let h = host();
    h.approval_plugin(json!({}));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = seen.clone();
    h.answer(
        false,
        Arc::new(move |request, _next| {
            sink.lock().unwrap().push(request);
            Box::pin(async move { Ok(outcome) })
        }),
    );
    let agent = h.agent("escalation", "/ws").await;
    turn_start(&agent);
    (h, agent, seen)
}

#[tokio::test]
async fn approve_escalation_grants_with_the_audit_reason() {
    let (h, agent, seen) = approver_with(ApprovalOutcome::AllowedOnce).await;
    let granted = approve_escalation(
        escalation("workspace-write", SandboxMode::ReadOnly),
        ingredients(Some(h.approval()), Some(agent.clone())),
    )
    .await;
    assert!(matches!(granted, Ok(SandboxMode::WorkspaceWrite)));
    let seen = seen.lock().unwrap();
    assert_eq!(seen[0].reason.as_deref(), Some("escalate sandbox to workspace-write: the user asked to write in the workspace"));
    assert_eq!(seen[0].call_id.as_deref(), Some("call-1"));
    assert_eq!(seen[0].tool_name, "bash");
    let display: HashMap<_, _> = seen[0].display_reason.clone().unwrap().into_iter().collect();
    assert_eq!(display["en"], "Allow this operation with workspace-write permissions: the user asked to write in the workspace");
    assert_eq!(display.len(), 8);
    // displayReason is presentation only: never persisted in the audit event.
    let asked = of_type(&agent, "approval/asked");
    assert_eq!(asked[0]["reason"], "escalate sandbox to workspace-write: the user asked to write in the workspace");
    assert_eq!(asked[0]["callId"], "call-1");
    assert!(asked[0].get("displayReason").is_none());
}

#[tokio::test]
async fn approve_escalation_no_ops_and_unknown_modes() {
    let (h, agent, seen) = approver_with(ApprovalOutcome::Rejected).await;
    for mode in ESCALATION_TARGETS {
        let request = escalation(mode.as_str(), mode);
        assert!(matches!(approve_escalation(request.clone(), ingredients(Some(h.approval()), Some(agent.clone()))).await, Ok(m) if m == mode));
        assert!(matches!(approve_escalation(request, ingredients(None, None)).await, Ok(m) if m == mode));
    }
    use SandboxMode::*;
    for (requested, effective) in [(ReadOnly, WorkspaceWrite), (ReadOnly, DangerFullAccess), (WorkspaceWrite, DangerFullAccess)] {
        let request = escalation(requested.as_str(), effective);
        assert!(matches!(approve_escalation(request.clone(), ingredients(Some(h.approval()), Some(agent.clone()))).await, Ok(m) if m == effective));
        assert!(matches!(approve_escalation(request, ingredients(None, None)).await, Ok(m) if m == effective));
    }
    let error = refused(approve_escalation(escalation("unknown-mode", ReadOnly), ingredients(Some(h.approval()), Some(agent.clone()))).await);
    assert_eq!(error.message, "unsupported sandbox escalation from \"read-only\" to \"unknown-mode\"");
    assert_eq!(error.code, "SANDBOX_ESCALATION_INVALID_ARGUMENT");
    assert!(seen.lock().unwrap().is_empty());
    assert!(of_type(&agent, "approval/asked").is_empty());
}

#[tokio::test]
async fn approve_escalation_fails_closed_without_approver_or_agent() {
    let (h, agent, _seen) = approver_with(ApprovalOutcome::AllowedOnce).await;
    let error = refused(approve_escalation(escalation("workspace-write", SandboxMode::ReadOnly), ingredients(None, Some(agent))).await);
    assert!(error.message.contains("no approval service is composed"), "{}", error.message);
    assert_eq!(error.code, "SANDBOX_ESCALATION_UNAVAILABLE");
    let error = refused(approve_escalation(escalation("workspace-write", SandboxMode::ReadOnly), ingredients(Some(h.approval()), None)).await);
    assert!(error.message.contains("no agent to route it through"), "{}", error.message);
    assert_eq!(error.code, "SANDBOX_ESCALATION_UNAVAILABLE");
}

#[tokio::test]
async fn approve_escalation_maps_each_non_grant_outcome() {
    for (outcome, message, code) in [
        (ApprovalOutcome::Rejected, "the user rejected escalating this operation to \"workspace-write\"; it stays denied, so stop and explain instead of working around it", "SANDBOX_ESCALATION_REJECTED"),
        (ApprovalOutcome::Cancelled, "approval for escalating to \"workspace-write\" was cancelled", "SANDBOX_ESCALATION_CANCELLED"),
        (ApprovalOutcome::Unavailable, "sandbox escalation to \"workspace-write\" requires approval, but no approval channel is available", "SANDBOX_ESCALATION_UNAVAILABLE"),
    ] {
        let (h, agent, _seen) = approver_with(outcome).await;
        let mut request = escalation("workspace-write", SandboxMode::ReadOnly);
        request.subject = "operation".into();
        let error = refused(approve_escalation(request, ingredients(Some(h.approval()), Some(agent))).await);
        assert_eq!((error.message.as_str(), error.code), (message, code));
    }
}

#[tokio::test]
async fn approve_escalation_keeps_the_calls_own_cancellation() {
    let (h, agent, _seen) = approver_with(ApprovalOutcome::AllowedOnce).await;
    let (abort, receiver) = signal();
    abort.send_replace(true);
    let mut approval = ingredients(Some(h.approval()), Some(agent));
    approval.signal = Some(receiver);
    let result = approve_escalation(escalation("workspace-write", SandboxMode::ReadOnly), approval).await;
    assert!(matches!(result, Err(EscalationFailure::Aborted)));
}

// ------------------------------------------------------ dsh-sandbox: roots

fn policy(mode: SandboxMode, root: &str, extra: Option<Vec<String>>) -> SandboxExecutionPolicy {
    SandboxExecutionPolicy {
        mode,
        workspace_root: root.into(),
        additional_writable_roots: extra,
        session_id: None,
    }
}

/// The real path as Node's `realpath` spells it: no `\\?\` prefix on Windows
/// (the scratch directories are short local paths, which `dunce` unprefixes).
fn real(path: &std::path::Path) -> String {
    dunce::canonicalize(path).unwrap().to_string_lossy().into_owned()
}

fn scratch() -> tempfile::TempDir {
    test_dir("perm-roots-")
}

#[test]
fn canonical_path_resolves_or_keeps_the_spelling() {
    let dir = scratch();
    let path = dir.path().to_string_lossy().into_owned();
    assert_eq!(canonical_path(&path), real(dir.path()));
    assert_eq!(canonical_path("/does/not/exist/anywhere-xyz"), "/does/not/exist/anywhere-xyz");
}

#[test]
fn workspace_writable_roots_grants_dedupes_and_rejects_aliases() {
    let ws = scratch();
    let extra = scratch();
    let ws_path = ws.path().to_string_lossy().into_owned();
    assert_eq!(workspace_writable_roots(&policy(SandboxMode::WorkspaceWrite, &ws_path, None)).unwrap(), [real(ws.path())]);
    let extra_real = real(extra.path());
    let grants = workspace_writable_roots(&policy(SandboxMode::WorkspaceWrite, &ws_path, Some(vec![extra_real.clone(), extra_real.clone()]))).unwrap();
    assert_eq!(grants, [real(ws.path()), extra_real.clone()]);
    let alias = ws.path().join("alias");
    // A genuine alias: a symlink to the extra directory.
    #[cfg(unix)]
    std::os::unix::fs::symlink(&extra_real, &alias).unwrap();
    #[cfg(windows)]
    if std::os::windows::fs::symlink_dir(&extra_real, &alias).is_err() {
        return; // creating symlinks needs Developer Mode or the privilege
    }
    let error = workspace_writable_roots(&policy(SandboxMode::WorkspaceWrite, &ws_path, Some(vec![alias.to_string_lossy().into_owned()]))).unwrap_err();
    assert!(error.message.contains("use the physical directory path"), "{}", error.message);
    assert_eq!(error.code, "SANDBOX_INVALID_ROOT");
}

#[test]
fn workspace_writable_roots_checks_extra_roots_on_each_call() {
    let ws = scratch();
    let ws_real = real(ws.path());
    // Joined natively: the grant is the `realpath` answer, which on Windows is
    // spelled with `\` separators.
    let file = std::path::Path::new(&ws_real).join("file.txt").to_string_lossy().into_owned();
    std::fs::write(&file, "file").unwrap();
    let extra = std::path::Path::new(&ws_real).join("extra").to_string_lossy().into_owned();
    for path in [file.clone(), format!("{file}/child"), extra.clone()] {
        let error = workspace_writable_roots(&policy(SandboxMode::WorkspaceWrite, &ws_real, Some(vec![path]))).unwrap_err();
        assert!(error.message.starts_with("Invalid additional writable directory"), "{}", error.message);
    }
    let with_extra = policy(SandboxMode::WorkspaceWrite, &ws_real, Some(vec![extra.clone()]));
    std::fs::create_dir(&extra).unwrap();
    assert_eq!(workspace_writable_roots(&with_extra).unwrap(), [ws_real.clone(), extra.clone()]);
    std::fs::remove_dir(&extra).unwrap();
    assert!(workspace_writable_roots(&with_extra).is_err());
}

#[test]
fn read_only_grants_nothing() {
    let carried = policy(SandboxMode::ReadOnly, "/ws", Some(vec!["/extra".into()]));
    assert!(workspace_writable_roots(&carried).unwrap().is_empty());
    assert!(writable_roots(&carried).unwrap().is_empty());
}

#[test]
fn writable_roots_adds_platform_temp_areas() {
    let ws = scratch();
    let ws_path = ws.path().to_string_lossy().into_owned();
    let writable = writable_roots(&policy(SandboxMode::WorkspaceWrite, &ws_path, None)).unwrap();
    assert!(writable.contains(&real(ws.path())));
    assert!(writable.contains(&canonical_path("/tmp")));
    let unique: std::collections::HashSet<_> = writable.iter().collect();
    assert_eq!(unique.len(), writable.len());
}

// ------------------------------------------------ dsh-sandbox: diagnostics

fn rule(codes: Option<Vec<i32>>, fatal: &[&str], info: Option<&[&str]>) -> RunnerFailureRule {
    RunnerFailureRule {
        allowed_exit_codes: codes,
        fatal_signatures: fatal.iter().map(|s| (*s).to_owned()).collect(),
        informational_lines: info.map(|lines| lines.iter().map(|s| (*s).to_owned()).collect()),
    }
}

fn detail(line: &str) -> Option<RunnerFailureMatch> {
    Some(RunnerFailureMatch { detail: line.into() })
}

#[test]
fn classify_runner_failure_cases() {
    let notice = "landlock-run: partial enforcement (older Landlock ABI)";
    let empty = [rule(Some(vec![125]), &["", " ", "\t"], None)];
    assert_eq!(classify_runner_failure(Some(125), "", &empty), None);
    assert_eq!(classify_runner_failure(Some(125), notice, &empty), None);
    let fatal = "landlock-run: ruleset creation failed";
    let mixed = [rule(Some(vec![125]), &["", " ", "landlock-run: "], Some(&[notice]))];
    assert_eq!(classify_runner_failure(Some(125), &format!("{notice}\nchild diagnostic\n{fatal}"), &mixed), detail(fatal));
    let rules = [rule(Some(vec![125]), &["landlock-run: "], Some(&[notice]))];
    assert_eq!(classify_runner_failure(Some(1), notice, &rules), None);
    assert_eq!(classify_runner_failure(Some(125), notice, &rules), None);
    assert_eq!(classify_runner_failure(Some(125), &notice.to_uppercase(), &rules), None);
    assert_eq!(classify_runner_failure(Some(125), &format!("{notice}: extra detail"), &rules), detail(&format!("{notice}: extra detail")));
    assert_eq!(classify_runner_failure(Some(125), &format!("{notice}\r\nlandlock-run: exec failed: No such file or directory"), &rules), detail("landlock-run: exec failed: No such file or directory"));
    for fatal in [
        "landlock-run: usage error: missing `-- <argv>...` command",
        "landlock-run: landlock is not enforced by this kernel (ABI unsupported or disabled)",
        "landlock-run: future fatal diagnostic",
    ] {
        assert_eq!(classify_runner_failure(Some(125), fatal, &rules), detail(fatal));
    }
    let ungated = [rule(None, &["runner failed"], None)];
    assert_eq!(classify_runner_failure(Some(0), "runner failed", &ungated), None);
    assert_eq!(classify_runner_failure(None, "runner failed", &ungated), None);
    assert_eq!(classify_runner_failure(Some(1), "ordinary text", &ungated), None);
    assert_eq!(classify_runner_failure(Some(1), "RUNNER FAILED: detail", &ungated), detail("RUNNER FAILED: detail"));
}

#[test]
fn matches_signature_only_on_failed_exits() {
    let signatures = vec!["permission denied".to_owned()];
    assert!(!matches_signature(None, "Permission denied", &signatures));
    assert!(!matches_signature(Some(0), "Permission denied", &signatures));
    assert!(matches_signature(Some(1), "PERMISSION DENIED", &signatures));
    assert!(!matches_signature(Some(1), "ordinary output", &signatures));
}

#[test]
fn runner_spawn_failure_needs_a_usable_workdir_an_executable_code_and_runner_provenance() {
    let cwd = std::env::current_dir().unwrap().to_string_lossy().into_owned();
    let failure = |code: &str, syscall: Option<&str>, path: Option<&str>| SpawnFailure {
        code: Some(code.into()),
        syscall: syscall.map(str::to_owned),
        path: path.map(str::to_owned),
    };
    // diagnostics.spec: the path names the runner, or (without one) the syscall does.
    for code in ["ENOENT", "EACCES"] {
        assert!(is_runner_spawn_failure(&failure(code, Some("spawn /runner"), Some("/runner")), Some("/runner"), &cwd));
        assert!(is_runner_spawn_failure(&failure(code, Some("spawn"), Some("/runner")), Some("/runner"), &cwd));
        assert!(is_runner_spawn_failure(&failure(code, Some("spawn /runner"), None), Some("/runner"), &cwd));
    }
    for code in ["ENOEXEC", "ENOTDIR", "EPERM", "EMFILE", "ENOMEM"] {
        assert!(!is_runner_spawn_failure(&failure(code, Some("spawn /runner"), Some("/runner")), Some("/runner"), &cwd));
    }
    // Evidence about another file, or none at all, is never attributed.
    assert!(!is_runner_spawn_failure(&failure("ENOENT", Some("spawn /runner"), Some("/other")), Some("/runner"), &cwd));
    assert!(!is_runner_spawn_failure(&failure("ENOENT", Some("spawn"), None), Some("/runner"), &cwd));
    assert!(!is_runner_spawn_failure(&failure("ENOENT", Some("spawn /other"), None), Some("/runner"), &cwd));
    assert!(!is_runner_spawn_failure(&failure("ENOENT", None, Some("/runner")), Some("/runner"), &cwd));
    assert!(!is_runner_spawn_failure(&failure("ENOENT", Some("spawn"), Some("")), Some(""), &cwd));
    assert!(!is_runner_spawn_failure(&SpawnFailure { code: None, syscall: Some("spawn /runner".into()), path: Some("/runner".into()) }, Some("/runner"), &cwd));
    assert!(!is_runner_spawn_failure(&failure("ENOENT", Some("spawn /runner"), Some("/runner")), None, &cwd));
    assert!(!is_runner_spawn_failure(&failure("ENOENT", Some("spawn /runner"), Some("/runner")), Some("/runner"), "/definitely/missing/workdir"));
    // A real spawn of a missing program carries its own provenance.
    let missing = "/definitely/missing/sandbox-runner";
    let error = std::process::Command::new(missing).spawn().unwrap_err();
    assert!(is_runner_spawn_failure(&SpawnFailure::of_spawn(missing, &error), Some(missing), &cwd));
    assert!(!is_runner_spawn_failure(&SpawnFailure::of_spawn(missing, &error), Some("/runner"), &cwd));
}

// ---------------------------------------------------------- sandbox-policy

#[test]
fn policy_defaults_to_read_only_under_the_process_cwd() {
    let h = host();
    h.sandbox(json!({}));
    assert_eq!(h.policy().default_mode, SandboxMode::ReadOnly);
    assert_eq!(h.policy().workspace_root, "/process/cwd");
    assert_eq!(h.policy().additional_writable_roots, None);
    let h = host();
    h.sandbox(json!({"mode": "workspace-write", "workspaceRoot": "/ws/../ws/./sub"}));
    assert_eq!(h.policy().default_mode, SandboxMode::WorkspaceWrite);
    assert_eq!(h.policy().workspace_root, "/ws/../ws/./sub");
    assert_eq!(h.ctx.bridge("sandboxPolicy").unwrap().project().unwrap(), json!({"defaultMode": "workspace-write", "workspaceRoot": "/ws/../ws/./sub"}));
}

#[test]
fn policy_rejects_invalid_configuration_at_load() {
    for (config, message) in [
        (json!({"workspaceRoot": "relative/workspace"}), "sandbox-policy: workspace root must be an absolute execution-world path without NUL bytes"),
        (json!({"workspaceRoot": "/invalid\u{0}root"}), "sandbox-policy: workspace root must be an absolute execution-world path without NUL bytes"),
        (json!({"additionalWritableRoots": ["relative/extra"]}), "sandbox-policy: writable directories must be absolute execution-world paths without NUL bytes"),
        (json!({"mode": "yolo"}), "at mode"),
    ] {
        let h = host();
        let fiber = h.sandbox(config);
        assert_eq!(fiber.state(), FiberState::Failed);
        assert!(fiber.error().unwrap().contains(message), "{:?}", fiber.error());
        assert!(h.ctx.get::<SandboxPolicyService>("sandboxPolicy").is_none());
    }
}

#[tokio::test]
async fn policy_resolves_sessions_and_the_agentless_fallback() {
    let h = host();
    h.sandbox(json!({"mode": "workspace-write", "workspaceRoot": "/fallback"}));
    assert_eq!(h.policy().resolve(None, None).unwrap(), policy(SandboxMode::WorkspaceWrite, "/fallback", None));
    let first = h.agent("sess-first", "/projects/first").await;
    let second = h.agent("sess-second", "/projects/second").await;
    set_sandbox_mode(&second, SandboxMode::ReadOnly).unwrap();
    assert_eq!(h.policy().resolve(Some(&first), None).unwrap().to_json(), json!({"mode": "workspace-write", "workspaceRoot": "/projects/first", "sessionId": "sess-first"}));
    assert_eq!(h.policy().resolve(Some(&second), None).unwrap().to_json(), json!({"mode": "read-only", "workspaceRoot": "/projects/second", "sessionId": "sess-second"}));
    assert_eq!(h.policy().override_of(&first), Ok(None));
    assert_eq!(h.policy().override_of(&second), Ok(Some(SandboxMode::ReadOnly)));
    assert_eq!(h.policy().resolve(None, None).unwrap().to_json(), json!({"mode": "workspace-write", "workspaceRoot": "/fallback"}));
    // An approved mode outranks the session mode while retaining its root.
    assert_eq!(h.policy().resolve(Some(&second), Some(SandboxMode::DangerFullAccess)).unwrap().to_json(), json!({"mode": "danger-full-access", "workspaceRoot": "/projects/second", "sessionId": "sess-second"}));
    // A session without a directory uses the configured root; an empty
    // directory is a directory, and fails validation.
    let bare = stub(&h, None);
    assert_eq!(h.policy().resolve(Some(&bare), None).unwrap().workspace_root, "/fallback");
    let empty = h.policy().resolve(Some(&stub(&h, Some(""))), None).unwrap_err();
    assert_eq!(empty.message, "Invalid sandbox workspace root \"\": the Session working directory must be an absolute execution-world path without NUL bytes");
    // The fold reads the last switch.
    set_sandbox_mode(&first, SandboxMode::WorkspaceWrite).unwrap();
    set_sandbox_mode(&first, SandboxMode::ReadOnly).unwrap();
    assert_eq!(h.policy().override_of(&first), Ok(Some(SandboxMode::ReadOnly)));
    assert_eq!(of_type(&first, "sandbox/mode"), [json!({"mode": "workspace-write"}), json!({"mode": "read-only"})]);
}

#[tokio::test]
async fn policy_rejects_a_relative_session_directory() {
    let h = host();
    h.sandbox(json!({"mode": "workspace-write", "workspaceRoot": "/ws"}));
    let agent = stub(&h, Some("relative/session"));
    let error = h.policy().resolve(Some(&agent), None).unwrap_err();
    assert_eq!((error.name, error.code), ("SandboxInvalidRootError", "SANDBOX_INVALID_ROOT"));
    assert_eq!(error.message, "Invalid sandbox workspace root \"relative/session\": the Session working directory must be an absolute execution-world path without NUL bytes");
    // The prompt context throws with it, failing the assembly (the step).
    let prompt = h.ctx.get::<SystemPrompt>("systemPrompt").unwrap();
    let context = AssembleContext { agent: Some(agent.clone()), provider: "mock".into(), model: "mock".into() };
    let failed = prompt.assemble(&context).err().expect("an unresolvable policy fails the assembly");
    assert!(failed.contains(&error.message), "{failed}");
}

#[tokio::test]
async fn policy_carries_configured_extra_roots() {
    let h = host();
    h.sandbox(json!({"mode": "workspace-write", "workspaceRoot": "/fallback", "additionalWritableRoots": ["/projects/shared/.git", "/projects/shared/../shared/worktrees", "/projects/shared/.git"]}));
    assert_eq!(h.policy().resolve(None, None).unwrap().additional_writable_roots, Some(vec!["/projects/shared/.git".to_owned(), "/projects/shared/../shared/worktrees".to_owned()]));
}

#[tokio::test]
async fn writable_root_registrations_are_session_scoped_and_owned() {
    let h = host();
    h.sandbox(json!({"mode": "workspace-write", "additionalWritableRoots": ["/shared"]}));
    let first = h.agent("first", "/workspace").await;
    let second = h.agent("second", "/workspace").await;
    let roots = |agent: Option<&AgentRef>| h.policy().resolve(agent, None).unwrap().additional_writable_roots;
    let shared = Some(vec!["/shared".to_owned()]);
    let remove = h.policy().register_writable_root(&h.ctx, &first, "/memory").unwrap();
    assert_eq!(roots(Some(&first)), Some(vec!["/shared".into(), "/memory".into()]));
    assert_eq!(roots(Some(&second)), shared);
    assert_eq!(roots(None), shared);
    remove.dispose();
    assert_eq!(roots(Some(&first)), shared);

    // Duplicate grants stay independently owned across plugin unload.
    let service = h.policy();
    let target = first.clone();
    let (_fiber, gate) = h.gated(scoped(move |ctx| {
        for directory in ["/memory", "/plugin-only", "/shared"] {
            service.register_writable_root(ctx, &target, directory)?;
        }
        Ok(())
    }), json!({}));
    let remove = h.policy().register_writable_root(&h.ctx, &first, "/memory").unwrap();
    assert_eq!(roots(Some(&first)), Some(vec!["/shared".into(), "/memory".into(), "/plugin-only".into()]));
    gate.dispose();
    assert_eq!(roots(Some(&first)), Some(vec!["/shared".into(), "/memory".into()]));
    remove.dispose();
    let replacement = h.policy().register_writable_root(&h.ctx, &first, "/replacement").unwrap();
    assert_eq!(roots(Some(&first)), Some(vec!["/shared".into(), "/replacement".into()]));
    replacement.dispose();
    assert_eq!(roots(Some(&first)), shared);

    for directory in ["relative/memory", "/memory\u{0}invalid"] {
        let error = h.policy().register_writable_root(&h.ctx, &second, directory).err().unwrap();
        assert_eq!(error, "sandbox-policy: writable directories must be absolute execution-world paths without NUL bytes");
    }
    assert_eq!(roots(Some(&second)), shared);
}

const READ_ONLY_TEXT: &str = "Current DSH file policy: read-only. Any available operation enforced by the DSH file sandbox cannot modify files in the standing mode. Do not refuse a required modification from this policy alone: try an available tool normally and follow any denial and escalation guidance it returns.";
const FULL_ACCESS_TEXT: &str = "Current DSH file policy: danger-full-access. The DSH file sandbox does not restrict file modifications by available operations.";

#[tokio::test]
async fn policy_context_renders_each_mode_without_an_inventory() {
    let expected = [
        ("read-only", READ_ONLY_TEXT.to_owned()),
        ("workspace-write", "Current DSH file policy: workspace-write. Any available operation enforced by the DSH file sandbox may modify files under the session workspace: \"/projects/../projects/current\". Some platform temporary areas may also be writable.".to_owned()),
        ("danger-full-access", FULL_ACCESS_TEXT.to_owned()),
    ];
    for (mode, text) in expected {
        let h = host();
        h.sandbox(json!({"mode": mode, "workspaceRoot": "/fallback"}));
        let agent = h.agent(&format!("sess-{mode}"), "/projects/../projects/current").await;
        assert_eq!(h.assemble(Some(&agent), "sandbox:policy").as_deref(), Some(text.as_str()));
    }
    let h = host();
    h.sandbox(json!({"mode": "workspace-write", "workspaceRoot": "/fallback", "additionalWritableRoots": ["/projects/shared/.git", "/projects/shared/worktrees"]}));
    let agent = h.agent("sess-extra", "/projects/current").await;
    assert_eq!(h.assemble(Some(&agent), "sandbox:policy").unwrap(), "Current DSH file policy: workspace-write. Any available operation enforced by the DSH file sandbox may modify files under the session workspace: \"/projects/current\". Additional writable directories: [\"/projects/shared/.git\",\"/projects/shared/worktrees\"]. On Windows, these additional grants apply to file tools only, not sandboxed processes. Some platform temporary areas may also be writable.");
    let h = host();
    h.sandbox(json!({"mode": "read-only", "workspaceRoot": "/fallback", "additionalWritableRoots": ["/projects/shared/.git"]}));
    let agent = h.agent("sess-readonly-extra", "/projects/current").await;
    assert_eq!(h.assemble(Some(&agent), "sandbox:policy").as_deref(), Some(READ_ONLY_TEXT));
    // Without an agent the context is empty (and therefore omitted).
    assert_eq!(h.assemble(None, "sandbox:policy"), None);
}

#[tokio::test]
async fn policy_context_follows_switches_and_registrations() {
    let h = host();
    h.sandbox(json!({}));
    let active = h.agent("sess-switch", "/projects/current").await;
    assert_eq!(h.assemble(Some(&active), "sandbox:policy").as_deref(), Some(READ_ONLY_TEXT));
    set_sandbox_mode(&active, SandboxMode::DangerFullAccess).unwrap();
    assert_eq!(h.assemble(Some(&active), "sandbox:policy").as_deref(), Some(FULL_ACCESS_TEXT));
    set_sandbox_mode(&active, SandboxMode::WorkspaceWrite).unwrap();
    assert_eq!(h.assemble(Some(&active), "sandbox:policy").unwrap(), "Current DSH file policy: workspace-write. Any available operation enforced by the DSH file sandbox may modify files under the session workspace: \"/projects/current\". Some platform temporary areas may also be writable.");
    let remove = h.policy().register_writable_root(&h.ctx, &active, "/memory").unwrap();
    assert!(h.assemble(Some(&active), "sandbox:policy").unwrap().contains("Additional writable directories: [\"/memory\"]."));
    set_sandbox_mode(&active, SandboxMode::ReadOnly).unwrap();
    assert_eq!(h.assemble(Some(&active), "sandbox:policy").as_deref(), Some(READ_ONLY_TEXT));
    remove.dispose();
}

#[tokio::test]
async fn policy_service_and_context_unload_with_the_fiber() {
    let h = host();
    let (_fiber, gate) = h.gated(package("@deepseek-ai/dsh-sandbox-policy"), json!({}));
    let agent = h.agent("sess-hmr", "/ws").await;
    assert_eq!(h.assemble(Some(&agent), "sandbox:policy").as_deref(), Some(READ_ONLY_TEXT));
    gate.dispose();
    assert!(h.ctx.get::<SandboxPolicyService>("sandboxPolicy").is_none());
    assert_eq!(h.assemble(Some(&agent), "sandbox:policy"), None);
}

// ------------------------------------------------------------ user-approval

#[tokio::test]
async fn request_outside_an_open_turn_appends_nothing() {
    let h = host();
    h.approval_plugin(json!({}));
    let idle = h.agent("idle", "/ws").await;
    let error = h.approval().request(request(&idle)).await.unwrap_err();
    assert!(error.starts_with("approval.request() outside an open turn"), "{error}");
    assert!(of_type(&idle, "approval/asked").is_empty());
    let closed = h.agent("closed", "/ws").await;
    turn_start(&closed);
    closed.append("turn/end", json!({"turn": 1, "reason": {"kind": "completed"}}), None, false).unwrap();
    assert!(h.approval().request(request(&closed)).await.unwrap_err().contains("outside an open turn"));
    assert!(of_type(&closed, "approval/asked").is_empty());
}

#[tokio::test]
async fn request_fails_closed_without_answerers_and_audits_the_pair() {
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("audit", "/ws").await;
    turn_start(&agent);
    let mut ask = request(&agent);
    ask.call_id = Some("call-1".into());
    ask.reason = Some("hook says ask".into());
    assert_eq!(h.approval().request(ask).await, Ok(ApprovalOutcome::Unavailable));
    let audit: Vec<Value> = events(&agent).into_iter().filter(|e| e["type"].as_str().unwrap().starts_with("approval/")).collect();
    assert_eq!(types(&audit), ["approval/asked", "approval/decided"]);
    let (asked, decided) = (&audit[0]["data"], &audit[1]["data"]);
    assert_eq!((&asked["toolName"], &asked["callId"], &asked["reason"]), (&json!("echo"), &json!("call-1"), &json!("hook says ask")));
    assert_eq!(decided["outcome"], "unavailable");
    assert_eq!(decided["id"], asked["id"]);
    // Absent optional fields are omitted.
    h.approval().request(request(&agent)).await.unwrap();
    let asked = of_type(&agent, "approval/asked");
    let keys: Vec<&String> = asked[1].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["id", "toolName"]);
    assert_ne!(asked[0]["id"], asked[1]["id"]);
}

#[tokio::test]
async fn the_first_answering_listener_decides() {
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("first-answer", "/ws").await;
    turn_start(&agent);
    let second = Arc::new(AtomicUsize::new(0));
    h.answer(false, fixed(ApprovalOutcome::AllowedOnce));
    h.answer(false, counting(&second, ApprovalOutcome::Rejected));
    assert_eq!(h.approval().request(request(&agent)).await, Ok(ApprovalOutcome::AllowedOnce));
    assert_eq!(second.load(Ordering::SeqCst), 0);
    // A delegating listener reaches the next one.
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("delegate", "/ws").await;
    turn_start(&agent);
    h.answer(false, Arc::new(|_r, next: ApprovalNext| next()));
    h.answer(false, fixed(ApprovalOutcome::Rejected));
    assert_eq!(h.approval().request(request(&agent)).await, Ok(ApprovalOutcome::Rejected));
}

#[tokio::test]
async fn delegation_errors_and_panics_fail_closed() {
    let listeners: Vec<Answerer> = vec![
        Arc::new(|_r, next: ApprovalNext| next()),
        Arc::new(|_r, _n| Box::pin(async { Err("transport died".to_owned()) })),
        Arc::new(|_r, _n| panic!("sync bug")),
        Arc::new(|_r, _n| Box::pin(async { panic!("async bug") })),
    ];
    for listener in listeners {
        let h = host();
        h.approval_plugin(json!({}));
        let agent = h.agent("contained", "/ws").await;
        turn_start(&agent);
        h.answer(false, listener);
        assert_eq!(h.approval().request(request(&agent)).await, Ok(ApprovalOutcome::Unavailable));
        assert_eq!(of_type(&agent, "approval/decided")[0]["outcome"], "unavailable");
    }
}

#[test]
fn untrusted_answers_normalize_to_the_vocabulary() {
    for (value, outcome) in [
        (json!("allowed-once"), ApprovalOutcome::AllowedOnce),
        (json!("rejected"), ApprovalOutcome::Rejected),
        (json!("cancelled"), ApprovalOutcome::Cancelled),
        (json!("unavailable"), ApprovalOutcome::Unavailable),
        (json!("allowed"), ApprovalOutcome::Unavailable),
        (json!("allowed-always"), ApprovalOutcome::Unavailable),
        (json!(true), ApprovalOutcome::Unavailable),
        (Value::Null, ApprovalOutcome::Unavailable),
    ] {
        assert_eq!(ApprovalOutcome::normalize(&value), outcome);
    }
    assert_eq!(APPROVAL_POLICIES.map(ApprovalPolicy::as_str), ["ask", "never"]);
}

#[tokio::test]
async fn an_aborted_signal_cancels_without_asking() {
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("pre-aborted", "/ws").await;
    turn_start(&agent);
    let asked = Arc::new(AtomicUsize::new(0));
    h.answer(false, counting(&asked, ApprovalOutcome::AllowedOnce));
    let (abort, receiver) = signal();
    abort.send_replace(true);
    let mut ask = request(&agent);
    ask.signal = Some(receiver);
    assert_eq!(h.approval().request(ask).await, Ok(ApprovalOutcome::Cancelled));
    assert_eq!(asked.load(Ordering::SeqCst), 0);
    assert_eq!(types(&events(&agent))[1..], ["approval/asked", "approval/decided"]);
    assert_eq!(of_type(&agent, "approval/decided")[0]["outcome"], "cancelled");
}

#[tokio::test]
async fn aborting_mid_question_discards_the_late_answer() {
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("mid-abort", "/ws").await;
    turn_start(&agent);
    let (late_tx, late_rx) = tokio::sync::oneshot::channel::<ApprovalOutcome>();
    let late_rx = Mutex::new(Some(late_rx));
    let started = Arc::new(tokio::sync::Notify::new());
    let notify = started.clone();
    h.answer(false, Arc::new(move |_r, _n| {
        let receiver = late_rx.lock().unwrap().take().unwrap();
        notify.notify_one();
        Box::pin(async move { receiver.await.map_err(|e| e.to_string()) })
    }));
    let (abort, receiver) = signal();
    let mut ask = request(&agent);
    ask.signal = Some(receiver);
    let approval = h.approval();
    let pending = tokio::spawn(async move { approval.request(ask).await });
    started.notified().await;
    abort.send_replace(true);
    assert_eq!(pending.await.unwrap(), Ok(ApprovalOutcome::Cancelled));
    let _ = late_tx.send(ApprovalOutcome::AllowedOnce);
    tokio::task::yield_now().await;
    let decided = of_type(&agent, "approval/decided");
    assert_eq!(decided.len(), 1);
    assert_eq!(decided[0]["outcome"], "cancelled");
    // A signal that never aborts resolves the answer.
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("never-aborts", "/ws").await;
    turn_start(&agent);
    h.answer(false, fixed(ApprovalOutcome::Rejected));
    let (_keep, receiver) = signal();
    let mut ask = request(&agent);
    ask.signal = Some(receiver);
    assert_eq!(h.approval().request(ask).await, Ok(ApprovalOutcome::Rejected));
}

#[tokio::test]
async fn a_disposed_listener_leaves_the_chain() {
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("hmr-listener", "/ws").await;
    turn_start(&agent);
    let gate = h.answer(false, fixed(ApprovalOutcome::AllowedOnce));
    assert_eq!(h.approval().request(request(&agent)).await, Ok(ApprovalOutcome::AllowedOnce));
    gate.dispose();
    assert_eq!(h.approval().request(request(&agent)).await, Ok(ApprovalOutcome::Unavailable));
}

#[tokio::test]
async fn never_rejects_before_any_answerer_regardless_of_order() {
    let h = host();
    // An answerer registered before the service and one prepended after it.
    let consulted = Arc::new(AtomicUsize::new(0));
    h.answer(false, counting(&consulted, ApprovalOutcome::AllowedOnce));
    h.approval_plugin(json!({"policy": "never"}));
    h.answer(true, counting(&consulted, ApprovalOutcome::AllowedOnce));
    let agent = h.agent("gate", "/ws").await;
    turn_start(&agent);
    assert_eq!(h.approval().request(request(&agent)).await, Ok(ApprovalOutcome::Rejected));
    assert_eq!(consulted.load(Ordering::SeqCst), 0);
    assert_eq!(of_type(&agent, "approval/asked").len(), 1);
    assert_eq!(of_type(&agent, "approval/decided")[0]["outcome"], "rejected");
}

#[tokio::test]
async fn a_session_override_outranks_the_default_both_ways() {
    let h = host();
    h.approval_plugin(json!({"policy": "never"}));
    h.answer(false, fixed(ApprovalOutcome::AllowedOnce));
    let agent = h.agent("override", "/ws").await;
    turn_start(&agent);
    assert_eq!(h.approval().override_of(&agent), Ok(None));
    set_approval_policy(&agent, ApprovalPolicy::Ask).unwrap();
    assert_eq!(h.approval().override_of(&agent), Ok(Some(ApprovalPolicy::Ask)));
    assert_eq!(h.approval().request(request(&agent)).await, Ok(ApprovalOutcome::AllowedOnce));
    set_approval_policy(&agent, ApprovalPolicy::Never).unwrap();
    assert_eq!(h.approval().request(request(&agent)).await, Ok(ApprovalOutcome::Rejected));
    // A long history keeps only the current policy and turn flag.
    for turn in 1..=50 {
        set_approval_policy(&agent, ApprovalPolicy::Never).unwrap();
        agent.append("turn/end", json!({"turn": turn, "reason": {"kind": "completed"}}), None, false).unwrap();
        agent.append("turn/start", json!({"turn": turn + 1}), None, false).unwrap();
        set_approval_policy(&agent, ApprovalPolicy::Ask).unwrap();
    }
    assert_eq!(h.approval().override_of(&agent), Ok(Some(ApprovalPolicy::Ask)));
    assert_eq!(h.approval().request(request(&agent)).await, Ok(ApprovalOutcome::AllowedOnce));
}

fn notices(agent: &AgentRef) -> Vec<Value> {
    of_type(agent, "agent/inbox/spliced")
        .into_iter()
        .flat_map(|data| data["inserted"].as_array().cloned().unwrap_or_default())
        .collect()
}

#[tokio::test]
async fn set_policy_queues_one_notice_per_change() {
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("notice", "/ws").await;
    h.approval().set_policy(&agent, ApprovalPolicy::Never).unwrap();
    h.approval().set_policy(&agent, ApprovalPolicy::Never).unwrap();
    assert_eq!(h.approval().override_of(&agent), Ok(Some(ApprovalPolicy::Never)));
    h.approval().set_policy(&agent, ApprovalPolicy::Ask).unwrap();
    let notices = notices(&agent);
    assert_eq!(notices.len(), 2, "{notices:?}");
    assert_eq!(notices[0]["content"], json!([{"type": "text", "text": "The user changed the approval policy from \"ask the user for approval\" to \"never ask the user for approval\"."}]));
    assert_eq!(notices[0]["source"], json!({"kind": "user-approval"}));
    assert_eq!(notices[0]["role"], "user");
    assert_eq!(notices[1]["content"][0]["text"], "The user changed the approval policy from \"never ask the user for approval\" to \"ask the user for approval\".");
    assert_eq!(of_type(&agent, "approval/policy"), [json!({"policy": "never"}), json!({"policy": "ask"})]);
}

const ASK_TEXT: &str = "Approval prompts are enabled in this session: operations that require approval may ask through the configured answerers; without an available answerer, the request fails closed.";
const NEVER_TEXT: &str = "Approval prompts are disabled in this session: actions that require approval are rejected automatically — do not request sandbox escalation (do not set `sandbox_permissions`).";

#[tokio::test]
async fn approval_context_states_the_current_policy() {
    let h = host();
    let (_fiber, gate) = h.gated(package("@deepseek-ai/dsh-user-approval"), json!({}));
    let agent = h.agent("context", "/ws").await;
    assert_eq!(h.assemble(Some(&agent), "approval:policy").as_deref(), Some(ASK_TEXT));
    set_approval_policy(&agent, ApprovalPolicy::Never).unwrap();
    set_approval_policy(&agent, ApprovalPolicy::Ask).unwrap();
    set_approval_policy(&agent, ApprovalPolicy::Never).unwrap();
    assert_eq!(h.assemble(Some(&agent), "approval:policy").as_deref(), Some(NEVER_TEXT));
    assert_eq!(h.assemble(None, "approval:policy"), None);
    assert_eq!(h.ctx.bridge("approval").unwrap().project().unwrap(), json!({"config": {"policy": "ask"}}));
    gate.dispose();
    assert_eq!(h.assemble(Some(&agent), "approval:policy"), None);
    assert!(h.ctx.get::<ApprovalService>("approval").is_none());
    let h = host();
    h.approval_plugin(json!({"policy": "never"}));
    let agent = h.agent("context-never", "/ws").await;
    assert_eq!(h.assemble(Some(&agent), "approval:policy").as_deref(), Some(NEVER_TEXT));
}

#[test]
fn approval_rejects_an_unknown_configured_policy() {
    let h = host();
    assert_eq!(h.approval_plugin(json!({"policy": "sometimes"})).state(), FiberState::Failed);
}

// ------------------------------------------------------- permission-presets

fn parity_table() -> Value {
    json!({"presets": {
        "read-only": {"sandbox": "read-only", "approval": "ask"},
        "workspace-write": {"sandbox": "workspace-write", "approval": "ask"},
        "danger-full-access": {"sandbox": "danger-full-access", "approval": "never"}}})
}

/// Host + shell + approval + presets (`mounted()` of the presets spec).
fn presets_host(shell: Option<&'static str>, approval: Value, presets: Value) -> (Harness, Arc<Fiber>) {
    let h = host();
    h.shell(shell);
    h.approval_plugin(approval);
    let fiber = h.presets_plugin(presets);
    (h, fiber)
}

#[tokio::test]
async fn presets_advertise_the_table_and_resolve_bundles() {
    let (h, fiber) = presets_host(Some("workspace-write"), json!({}), json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let presets = h.presets();
    assert_eq!(presets.names(), ["workspace-write", "danger-full-access"]);
    let spec = presets.resolve("danger-full-access").unwrap();
    assert_eq!((spec.sandbox, spec.approval), (SandboxMode::DangerFullAccess, ApprovalPolicy::Never));
    assert_eq!(presets.resolve("plan").unwrap_err(), "permission: unknown preset \"plan\" (known: workspace-write, danger-full-access)");
    assert_eq!(presets.option_of("danger-full-access").unwrap(), json!({"value": "danger-full-access", "name": "danger-full-access", "description": "Full file access without approval prompts."}));
    assert_eq!(presets.option_of("custom").unwrap(), json!({"value": "custom", "name": "Custom", "description": "Current sandbox and approval settings do not match a preset."}));
    assert!(presets.resolve(CUSTOM_PRESET).unwrap_err().contains("unknown preset"));
    assert_eq!(presets.catalog().unwrap()["defaultPreset"], "workspace-write");
    let (bare, _) = presets_host(Some("workspace-write"), json!({}), json!({"presets": {"plain": {"sandbox": "workspace-write", "approval": "ask"}}}));
    assert_eq!(bare.presets().option_of("plain").unwrap(), json!({"value": "plain", "name": "plain"}));
}

#[test]
fn presets_reject_invalid_compositions_at_load() {
    for (shell, approval, config, message) in [
        (None, json!({}), json!({}), "permission: the mounted bash executor does not confine (no sandboxMode)"),
        (Some("read-only"), json!({}), json!({"presets": {"custom": {"sandbox": "read-only", "approval": "ask"}}}), "permission: \"custom\" is reserved for the derived not-a-preset state and cannot name a table entry"),
        (Some("workspace-write"), json!({}), json!({"presets": {"auto": {"sandbox": "danger-full-access", "approval": "never"}}}), "permission: \"auto\" is reserved and cannot name a configured preset"),
        (Some("workspace-write"), json!({"policy": "never"}), json!({}), "permission: composed sandbox and approval defaults match no preset; configure defaultPreset explicitly"),
        (Some("workspace-write"), json!({}), json!({"defaultPreset": "plan"}), "permission: unknown preset \"plan\""),
    ] {
        let (h, fiber) = presets_host(shell, approval, config);
        assert_eq!(fiber.state(), FiberState::Failed);
        assert!(fiber.error().unwrap().starts_with(message), "{:?}", fiber.error());
        assert!(h.ctx.get::<PermissionPresetService>("permissionPresets").is_none());
    }
}

#[test]
fn presets_wait_for_shell_and_approval() {
    let h = host();
    let fiber = h.presets_plugin(json!({}));
    assert_eq!(fiber.state(), FiberState::Pending);
    h.shell(Some("workspace-write"));
    assert_eq!(fiber.state(), FiberState::Pending);
    h.approval_plugin(json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
}

#[tokio::test]
async fn auto_is_effect_scoped_and_admitted_before_writes() {
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    h.presets_plugin(json!({}));
    let session = fresh_session(&h, "sess-auto-admit");
    let changes = Arc::new(AtomicUsize::new(0));
    let counter = changes.clone();
    h.mount(scoped(move |ctx| {
        let counter = counter.clone();
        ctx.on::<CatalogChanged>(Arc::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            Box::pin(async { Ok(()) })
        }))?;
        // Contained listener failures: synchronous, panicking, asynchronous.
        ctx.on::<CatalogChanged>(Arc::new(|| Box::pin(async { Err("sync observer failed".into()) })))?;
        ctx.on::<CatalogChanged>(Arc::new(|| panic!("panicking observer")))?;
        ctx.on::<CatalogChanged>(Arc::new(|| {
            Box::pin(async {
                tokio::task::yield_now().await;
                Err("async observer failed".into())
            })
        }))?;
        Ok(())
    }), json!({}));
    let admissions = Arc::new(AtomicUsize::new(0));
    let count = admissions.clone();
    let gate = h.register_auto(Arc::new(move || {
        count.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }));
    assert_eq!(changes.load(Ordering::SeqCst), 1);
    let presets = h.presets();
    assert_eq!(presets.names(), ["workspace-write", "danger-full-access", AUTO_PRESET]);
    assert_eq!(presets.resolve(AUTO_PRESET).unwrap().to_json(), json!({"sandbox": "danger-full-access", "approval": "ask"}));
    assert_eq!(presets.option_of(AUTO_PRESET).unwrap(), json!({"value": "auto", "name": "auto"}));
    let catalog = presets.catalog().unwrap();
    assert_eq!(catalog["options"].as_array().unwrap().len(), 3);
    assert_eq!(catalog["defaultOptions"].as_array().unwrap().len(), 2);
    assert_eq!(presets.register_auto(&h.ctx, Arc::new(|| Ok(()))).err().unwrap(), "permission: preset \"auto\" is already registered");

    presets.set(&session, AUTO_PRESET).unwrap();
    assert_eq!(admissions.load(Ordering::SeqCst), 1);
    assert_eq!(pairs(&events(&session)), [json!(["permission/preset", {"preset": "auto"}]), json!(["sandbox/mode", {"mode": "danger-full-access"}])]);
    assert_eq!(presets.current(&session).unwrap(), AUTO_PRESET);
    presets.set(&session, AUTO_PRESET).unwrap();
    assert_eq!(admissions.load(Ordering::SeqCst), 2);
    assert_eq!(events(&session).len(), 2);

    gate.dispose();
    assert_eq!(presets.names(), ["workspace-write", "danger-full-access"]);
    assert!(presets.resolve(AUTO_PRESET).unwrap_err().contains("unknown preset \"auto\""));
    assert_eq!(changes.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn an_admission_that_switches_its_own_session_nests_synchronously() {
    // The original's switch reads the knobs after the admission, so a
    // switch the admission makes on the same Session lands first and the
    // Auto selection follows it.
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    let session = h.agent("sess-auto-nested", "/ws").await;
    h.presets_plugin(json!({}));
    let presets = h.presets();
    let nested = (Arc::downgrade(&presets), session.clone());
    let _gate = h.register_auto(Arc::new(move || match nested.0.upgrade() {
        Some(presets) => presets.set(&nested.1, "danger-full-access"),
        None => Ok(()),
    }));
    assert_eq!(presets.set(&session, AUTO_PRESET), Ok(()));
    let selected = of_type(&session, "permission/preset");
    assert_eq!(selected[selected.len() - 2..], [json!({"preset": "danger-full-access"}), json!({"preset": AUTO_PRESET})]);
    assert_eq!(presets.current(&session).unwrap(), AUTO_PRESET);
    // The outer switch saw the nested write: the sandbox already matched,
    // so only the nested switch wrote it.
    let full = of_type(&session, "sandbox/mode").into_iter().filter(|mode| mode["mode"] == "danger-full-access").count();
    assert_eq!(full, 1);
}

#[tokio::test]
async fn an_unload_inside_the_admission_completes_that_switch_only() {
    // The original calls the live callback once, then writes; an unload the
    // callback performs leaves this switch's Auto selection in place, and
    // the next Auto switch is refused before anything is written.
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    let first = h.agent("sess-auto-unload-a", "/ws").await;
    let second = h.agent("sess-auto-unload-b", "/ws").await;
    h.presets_plugin(json!({}));
    let presets = h.presets();
    let registration: Arc<Mutex<Option<Effect>>> = Arc::default();
    let calls = Arc::new(AtomicUsize::new(0));
    let admit: AutoAdmit = {
        let (registration, calls) = (registration.clone(), calls.clone());
        Arc::new(move || {
            calls.fetch_add(1, Ordering::SeqCst);
            if let Some(registration) = registration.lock().unwrap().take() {
                registration.dispose();
            }
            Ok(())
        })
    };
    *registration.lock().unwrap() = Some(h.register_auto(admit));
    assert_eq!(presets.set(&first, AUTO_PRESET), Ok(()));
    assert_eq!(of_type(&first, "permission/preset").last(), Some(&json!({"preset": AUTO_PRESET})));
    assert!(!presets.names().contains(&AUTO_PRESET.to_owned()));
    let before = events(&second).len();
    let error = presets.set(&second, AUTO_PRESET).unwrap_err();
    assert!(error.contains("unknown preset \"auto\""), "{error}");
    assert_eq!(calls.load(Ordering::SeqCst), 1, "a retired Auto callback ran again");
    assert_eq!(events(&second).len(), before);
}

#[tokio::test]
async fn a_competing_switch_from_a_session_listener_cannot_land_inside_the_set_remote() {
    // A `session/event` observer reacting to the Remote's own sandbox write
    // tries to switch the same Session back (a switch that must append).
    // Appends cannot re-enter while an event is being published (the
    // original Session throws the same way), so the competitor is refused
    // and the Remote reports its own selection.
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    let session = h.agent("set-preset-listener", "/ws").await;
    h.presets_plugin(json!({}));
    let presets = h.presets();
    let competitor: Arc<Mutex<Vec<Result<(), String>>>> = Arc::default();
    h.mount(
        scoped({
            let (presets, competitor) = (Arc::downgrade(&presets), competitor.clone());
            move |ctx| {
                let (presets, competitor) = (presets.clone(), competitor.clone());
                ctx.on::<crate::plugin_host::registries::agents::SessionEvent>(Arc::new(move |agent, event| {
                    if event["type"] == "sandbox/mode" && event["data"]["mode"] == "danger-full-access" {
                        if let Some(presets) = presets.upgrade() {
                            competitor.lock().unwrap().push(presets.set(agent, "workspace-write"));
                        }
                    }
                }))
                .map(drop)
            }
        }),
        json!({}),
    );
    let reported = presets.set_preset("set-preset-listener", "danger-full-access");
    assert_eq!(reported, Ok(json!({"currentValue": "danger-full-access"})));
    let attempts = competitor.lock().unwrap().clone();
    assert_eq!(attempts.len(), 1, "{attempts:?}");
    assert!(attempts[0].as_ref().unwrap_err().contains("cannot reenter"), "{attempts:?}");
    assert_eq!(presets.current(&session).unwrap(), "danger-full-access");
}

#[tokio::test]
async fn a_rejected_auto_admission_writes_nothing() {
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    h.presets_plugin(json!({}));
    let session = fresh_session(&h, "sess-auto-closed");
    let _gate = h.register_auto(Arc::new(|| Err("auto review is closing".into())));
    assert_eq!(h.presets().set(&session, AUTO_PRESET).unwrap_err(), "auto review is closing");
    assert!(events(&session).is_empty());
}

#[tokio::test]
async fn auto_and_full_access_switch_through_identity_and_policy() {
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    h.presets_plugin(parity_table());
    let session = fresh_session(&h, "shared-bundle-switch");
    let _gate = h.register_auto(Arc::new(|| Ok(())));
    let presets = h.presets();
    presets.set(&session, AUTO_PRESET).unwrap();
    let baseline = events(&session).len();
    presets.set(&session, "danger-full-access").unwrap();
    assert_eq!(pairs(&events(&session)[baseline..]), [json!(["permission/preset", {"preset": "danger-full-access"}]), json!(["approval/policy", {"policy": "never"}])]);
    assert_eq!(presets.current(&session).unwrap(), "danger-full-access");
    presets.set(&session, AUTO_PRESET).unwrap();
    assert_eq!(pairs(&events(&session)[baseline + 2..]), [json!(["permission/preset", {"preset": "auto"}]), json!(["approval/policy", {"policy": "ask"}])]);
    assert_eq!(presets.current(&session).unwrap(), AUTO_PRESET);
    // A selected Auto also matches the `never` policy.
    set_approval_policy(&session, ApprovalPolicy::Never).unwrap();
    assert_eq!(presets.current(&session).unwrap(), AUTO_PRESET);
}

#[tokio::test]
async fn current_derives_from_the_effective_knobs() {
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    h.presets_plugin(json!({}));
    let fresh = fresh_session(&h, "sess-current");
    let custom = fresh_session(&h, "sess-custom");
    let set = fresh_session(&h, "sess-set");
    let noop = fresh_session(&h, "sess-noop");
    let drift = fresh_session(&h, "sess-drift");
    let presets = h.presets();
    assert_eq!(presets.current(&fresh).unwrap(), "workspace-write");
    presets.set(&fresh, "danger-full-access").unwrap();
    assert_eq!(presets.current(&fresh).unwrap(), "danger-full-access");

    set_sandbox_mode(&custom, SandboxMode::ReadOnly).unwrap();
    assert_eq!(presets.current(&custom).unwrap(), CUSTOM_PRESET);
    presets.set(&custom, "danger-full-access").unwrap();
    assert_eq!(presets.current(&custom).unwrap(), "danger-full-access");

    presets.set(&set, "danger-full-access").unwrap();
    assert_eq!(pairs(&events(&set)), [json!(["permission/preset", {"preset": "danger-full-access"}]), json!(["sandbox/mode", {"mode": "danger-full-access"}]), json!(["approval/policy", {"policy": "never"}])]);

    presets.set(&noop, "workspace-write").unwrap();
    assert!(events(&noop).is_empty());

    presets.set(&drift, "danger-full-access").unwrap();
    set_sandbox_mode(&drift, SandboxMode::ReadOnly).unwrap();
    presets.set(&drift, "danger-full-access").unwrap();
    assert_eq!(pairs(&events(&drift)[4..]), [json!(["permission/preset", {"preset": "danger-full-access"}]), json!(["sandbox/mode", {"mode": "danger-full-access"}])]);
}

#[tokio::test]
async fn bundle_ties_and_explicit_defaults() {
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    h.presets_plugin(json!({"presets": {
        "workspace-write": {"sandbox": "workspace-write", "approval": "ask"},
        "agentish": {"sandbox": "workspace-write", "approval": "ask"},
        "danger-full-access": {"sandbox": "danger-full-access", "approval": "never"}}}));
    let session = fresh_session(&h, "sess-tie");
    let presets = h.presets();
    assert_eq!(presets.current(&session).unwrap(), "workspace-write");
    presets.set(&session, "agentish").unwrap();
    assert_eq!(presets.current(&session).unwrap(), "agentish");
    set_approval_policy(&session, ApprovalPolicy::Never).unwrap();
    set_sandbox_mode(&session, SandboxMode::DangerFullAccess).unwrap();
    assert_eq!(presets.current(&session).unwrap(), "danger-full-access");

    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({"policy": "never"}));
    let fiber = h.presets_plugin(json!({"defaultPreset": "workspace-write"}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let session = fresh_session(&h, "sess-defaults-custom");
    assert_eq!(h.presets().current(&session).unwrap(), CUSTOM_PRESET);
}

#[tokio::test]
async fn new_agents_are_pinned_to_the_default() {
    let (h, _) = presets_host(Some("workspace-write"), json!({}), json!({}));
    let first = h.agent("first", "/ws").await;
    assert_eq!(pairs(&events(&first)), [json!(["permission/preset", {"preset": "workspace-write"}]), json!(["sandbox/mode", {"mode": "workspace-write"}]), json!(["approval/policy", {"policy": "ask"}])]);
    let (h, _) = presets_host(Some("workspace-write"), json!({}), json!({"defaultPreset": "danger-full-access"}));
    let second = h.agent("second", "/ws").await;
    assert_eq!(pairs(&events(&second)), [json!(["permission/preset", {"preset": "danger-full-access"}]), json!(["sandbox/mode", {"mode": "danger-full-access"}]), json!(["approval/policy", {"policy": "never"}])]);
    assert_eq!(h.presets().current(&second).unwrap(), "danger-full-access");
    assert_eq!(h.presets().default_preset().unwrap(), "danger-full-access");
}

#[tokio::test]
async fn pinning_fills_only_missing_facts() {
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    let legacy = h.agent("legacy", "/ws").await;
    set_sandbox_mode(&legacy, SandboxMode::WorkspaceWrite).unwrap();
    set_approval_policy(&legacy, ApprovalPolicy::Ask).unwrap();
    let custom = h.agent("custom-legacy", "/ws").await;
    set_sandbox_mode(&custom, SandboxMode::ReadOnly).unwrap();
    set_approval_policy(&custom, ApprovalPolicy::Never).unwrap();
    let sandbox_only = h.agent("sandbox-only", "/ws").await;
    set_sandbox_mode(&sandbox_only, SandboxMode::DangerFullAccess).unwrap();
    let preset_only = h.agent("preset-only", "/ws").await;
    preset_only.append("permission/preset", json!({"preset": "danger-full-access"}), None, false).unwrap();
    let seeded = h.agent("seeded", "/ws").await;
    seeded.append("session/end-seed", json!({}), None, false).unwrap();
    h.presets_plugin(json!({"defaultPreset": "danger-full-access"}));
    let presets = h.presets();

    // A legacy log names its matching preset; nothing else changes.
    presets.pin_initial_permission(&legacy).unwrap();
    assert_eq!(pairs(&events(&legacy)[2..]), [json!(["permission/preset", {"preset": "workspace-write"}])]);
    // A custom log stays custom without a recorded preset.
    presets.pin_initial_permission(&custom).unwrap();
    assert_eq!(types(&events(&custom)), ["sandbox/mode", "approval/policy"]);
    assert_eq!(presets.current(&custom).unwrap(), CUSTOM_PRESET);
    // Missing knobs come from the composed defaults, not the default preset.
    presets.pin_initial_permission(&sandbox_only).unwrap();
    assert_eq!(pairs(&events(&sandbox_only)[1..]), [json!(["approval/policy", {"policy": "ask"}])]);
    presets.pin_initial_permission(&preset_only).unwrap();
    assert_eq!(pairs(&events(&preset_only)[1..]), [json!(["sandbox/mode", {"mode": "workspace-write"}]), json!(["approval/policy", {"policy": "ask"}])]);
    assert_eq!(presets.current(&preset_only).unwrap(), "workspace-write");
    // A seeded (forked) log is not fresh: it gets the derived facts.
    presets.pin_initial_permission(&seeded).unwrap();
    assert_eq!(pairs(&events(&seeded)[1..]), [json!(["permission/preset", {"preset": "workspace-write"}]), json!(["sandbox/mode", {"mode": "workspace-write"}]), json!(["approval/policy", {"policy": "ask"}])]);
    // Pinning is idempotent.
    let before = events(&seeded).len();
    presets.pin_initial_permission(&seeded).unwrap();
    assert_eq!(events(&seeded).len(), before);
}

#[tokio::test]
async fn persisted_auto_needs_its_integration() {
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    h.presets_plugin(json!({}));
    let source = fresh_session(&h, "auto-source");
    source.append("permission/preset", json!({"preset": "auto"}), None, false).unwrap();
    set_sandbox_mode(&source, SandboxMode::DangerFullAccess).unwrap();
    set_approval_policy(&source, ApprovalPolicy::Never).unwrap();
    let error = h.presets().pin_initial_permission(&source).unwrap_err();
    assert_eq!(error, "permission: cannot restore preset \"auto\" without its active integration");
    let admissions = Arc::new(AtomicUsize::new(0));
    let count = admissions.clone();
    let _gate = h.register_auto(Arc::new(move || {
        count.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }));
    h.presets().pin_initial_permission(&source).unwrap();
    assert_eq!(admissions.load(Ordering::SeqCst), 1);
    assert_eq!(h.presets().current(&source).unwrap(), AUTO_PRESET);
    assert_eq!(of_type(&source, "permission/preset").len(), 1);
}

#[tokio::test]
async fn set_preset_remote_switches_live_sessions_only() {
    let (h, _) = presets_host(Some("workspace-write"), json!({}), json!({}));
    let presets = h.presets();
    let session = h.agent("set-preset-live", "/ws").await;
    assert_eq!(presets.current(&session).unwrap(), "workspace-write");
    assert_eq!(presets.set_preset("set-preset-live", "danger-full-access"), Ok(json!({"currentValue": "danger-full-access"})));
    assert_eq!(events(&session).last().unwrap()["data"], json!({"policy": "never"}));
    // A wire call names only the Session: no model notice is queued.
    assert!(notices(&session).is_empty());
    let before = events(&session).len();
    assert_eq!(presets.set_preset("set-preset-live", "danger-full-access"), Ok(json!({"currentValue": "danger-full-access"})));
    assert_eq!(events(&session).len(), before);
    let error = presets.set_preset("set-preset-live", "plan").unwrap_err();
    assert_eq!((error.code, error.message.as_str()), ("gateway/bad-request", "permission: unknown preset \"plan\" (known: workspace-write, danger-full-access)"));
    assert_eq!(events(&session).len(), before);
    let error = presets.set_preset("set-preset-absent", "workspace-write").unwrap_err();
    assert_eq!((error.code, error.message.as_str()), ("gateway/bad-request", "permission: no live session \"set-preset-absent\""));
}

async fn run(h: &Harness, agent: &AgentRef, line: &str, attachments: Vec<Value>) -> (Value, Vec<String>) {
    let before = events(agent).len();
    let commands = h.ctx.get::<Commands>("commands").unwrap();
    let execution = commands
        .execute(agent, line, attachments, crate::plugin_host::registries::never())
        .await
        .unwrap()
        .unwrap();
    (execution.result.to_json(), types(&events(agent)[before..]))
}

#[tokio::test]
async fn the_permission_command_matches_the_parity_recording() {
    let h = host();
    h.sandbox(json!({"mode": "danger-full-access", "workspaceRoot": "/ws"}));
    h.shell(Some("danger-full-access"));
    h.approval_plugin(json!({"policy": "never"}));
    h.presets_plugin(parity_table());
    let agent = h.agent("permission-parity", "/ws").await;
    assert_eq!(types(&events(&agent)), ["permission/preset", "sandbox/mode", "approval/policy"]);
    assert_eq!(h.presets().current(&agent).unwrap(), "danger-full-access");

    let (result, switched) = run(&h, &agent, "/permission read-only", Vec::new()).await;
    assert_eq!(result, json!({"kind": "success", "text": "preset read-only"}));
    assert_eq!(switched, ["command/run", "permission/preset", "sandbox/mode", "approval/policy", "agent/inbox/spliced", "command/done"]);
    let (result, unchanged) = run(&h, &agent, "/permission read-only", Vec::new()).await;
    assert_eq!(result, json!({"kind": "success", "text": "preset read-only"}));
    assert_eq!(unchanged, ["command/run", "command/done"]);
    let (result, invalid) = run(&h, &agent, "/permission missing-preset", Vec::new()).await;
    assert_eq!(result, json!({"kind": "error", "text": "unknown preset \"missing-preset\" (available: read-only, workspace-write, danger-full-access)"}));
    assert_eq!(invalid, ["command/run", "command/done"]);
    assert_eq!(h.presets().current(&agent).unwrap(), "read-only");
    assert_eq!(h.policy().resolve(Some(&agent), None).unwrap().mode, SandboxMode::ReadOnly);
    assert_eq!(h.approval().effective_policy(&agent).unwrap(), ApprovalPolicy::Ask);
    let notices = notices(&agent);
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0]["content"][0]["text"], "The user changed the approval policy from \"never ask the user for approval\" to \"ask the user for approval\".");
    assert_eq!(h.assemble(Some(&agent), "sandbox:policy").as_deref(), Some(READ_ONLY_TEXT));
    assert_eq!(h.assemble(Some(&agent), "approval:policy").as_deref(), Some(ASK_TEXT));
    // Unchanged defaults for the next session.
    let fresh = h.agent("permission-fresh", "/ws").await;
    assert_eq!(h.presets().current(&fresh).unwrap(), "danger-full-access");
    assert_eq!(h.presets().default_preset().unwrap(), "danger-full-access");
    assert_eq!(h.policy().default_mode, SandboxMode::DangerFullAccess);
    assert_eq!(h.approval().policy, ApprovalPolicy::Never);
}

#[tokio::test]
async fn the_permission_command_lists_and_switches_auto() {
    let (h, _) = presets_host(Some("workspace-write"), json!({}), json!({}));
    let agent = h.agent("perm-projected", "/ws").await;
    let (result, _) = run(&h, &agent, "/permission", Vec::new()).await;
    assert_eq!(result, json!({"kind": "success", "text": "current preset workspace-write (available: workspace-write, danger-full-access)"}));
    let (result, unknown) = run(&h, &agent, "/permission yolo", Vec::new()).await;
    assert_eq!(result, json!({"kind": "error", "text": "unknown preset \"yolo\" (available: workspace-write, danger-full-access)"}));
    assert_eq!(unknown, ["command/run", "command/done"]);
    let _gate = h.register_auto(Arc::new(|| Ok(())));
    let (result, _) = run(&h, &agent, "/permission", Vec::new()).await;
    assert_eq!(result, json!({"kind": "success", "text": "current preset workspace-write (available: workspace-write, danger-full-access, auto)"}));
    let (result, _) = run(&h, &agent, "/permission  auto ", Vec::new()).await;
    assert_eq!(result, json!({"kind": "success", "text": "preset auto"}));
    assert_eq!(h.presets().current(&agent).unwrap(), AUTO_PRESET);
    let (result, _) = run(&h, &agent, "/permission read-only", vec![json!({"attachmentId": "a"})]).await;
    assert_eq!(result, json!({"kind": "error", "text": "/permission does not accept attachments"}));
    let commands = h.ctx.get::<Commands>("commands").unwrap();
    let entry = commands.find("permission").unwrap();
    assert_eq!(entry.definition_id.as_deref(), Some("@deepseek-ai/dsh-permission-presets"));
    assert_eq!(entry.description, "Switch the permission preset (sandbox mode + approval policy)");
}

#[tokio::test]
async fn the_permission_command_leaves_with_the_service() {
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    let (_fiber, gate) = h.gated(package("@deepseek-ai/dsh-permission-presets"), json!({}));
    let commands = h.ctx.get::<Commands>("commands").unwrap();
    assert!(commands.find("permission").is_some());
    gate.dispose();
    assert!(commands.find("permission").is_none());
    assert!(h.ctx.get::<PermissionPresetService>("permissionPresets").is_none());
    // Agents created while presets are unloaded are not pinned.
    let agent = h.agent("unpinned", "/ws").await;
    assert!(events(&agent).is_empty());
}

#[tokio::test]
async fn bridges_resolve_agents_for_javascript_plugins() {
    let h = host();
    h.sandbox(json!({"mode": "workspace-write", "workspaceRoot": "/fallback"}));
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    h.presets_plugin(json!({}));
    let agent = h.agent("bridged", "/projects/bridged").await;
    let policy = h.ctx.bridge("sandboxPolicy").unwrap();
    let resolved = policy.call(h.ctx.clone(), "resolve".into(), vec![json!({"session": {"id": "bridged"}})]).await.unwrap();
    assert_eq!(resolved, json!({"mode": "workspace-write", "workspaceRoot": "/projects/bridged", "sessionId": "bridged"}));
    let approval = h.ctx.bridge("approval").unwrap();
    turn_start(&agent);
    let outcome = approval.call(h.ctx.clone(), "request".into(), vec![json!({"agent": {"id": "bridged"}, "toolName": "fixture-write", "reason": "write approval marker"})]).await.unwrap();
    assert_eq!(outcome, "unavailable");
    assert_eq!(of_type(&agent, "approval/asked").last().unwrap()["reason"], "write approval marker");
    let presets = h.ctx.bridge("permissionPresets").unwrap();
    let set = presets.call(h.ctx.clone(), "set".into(), vec![json!({"sessionId": "bridged", "preset": "danger-full-access"})]).await.unwrap();
    assert_eq!(set, json!({"currentValue": "danger-full-access"}));
    assert_eq!(presets.project().unwrap(), json!({"names": ["workspace-write", "danger-full-access"], "defaultPreset": "workspace-write"}));
}

// ------------------------------------------------------------ perm1 review

/// A log whose second row was unreadable: seq 0, then seq 2.
fn gapped_log() -> Vec<Value> {
    vec![
        json!({"seq": 0, "type": "sandbox/mode", "data": {"mode": "read-only"}}),
        json!({"seq": 2, "type": "approval/policy", "data": {"policy": "ask"}}),
    ]
}

#[tokio::test]
async fn an_unreadable_log_fails_closed_instead_of_widening_to_the_default() {
    let h = host();
    h.sandbox(json!({"mode": "danger-full-access", "workspaceRoot": "/fallback"}));
    h.approval_plugin(json!({"policy": "never"}));
    // A readable read-only override is honoured over the wide default.
    let readable = stub_with(&h, Some("/ws"), vec![json!({"seq": 0, "type": "sandbox/mode", "data": {"mode": "read-only"}})]);
    assert_eq!(h.policy().resolve(Some(&readable), None).unwrap().mode, SandboxMode::ReadOnly);
    // An unreadable one is an error, never the danger-full-access default.
    let gapped = stub_with(&h, Some("/ws"), gapped_log());
    let error = h.policy().resolve(Some(&gapped), None).unwrap_err();
    assert_eq!(error.message, "session \"stub-session\": the event log is unreadable at seq 1");
    assert!(h.policy().override_of(&gapped).is_err());
    assert!(h.approval().override_of(&gapped).is_err());
    assert!(h.approval().effective_policy(&gapped).is_err());
    // An approved explicit mode skips the override fold; the directory
    // comes from the header when no directory service is mounted.
    assert_eq!(h.policy().resolve(Some(&gapped), Some(SandboxMode::WorkspaceWrite)).unwrap().workspace_root, "/ws");
    // A missing override stays distinct: it falls to the default.
    assert_eq!(h.policy().override_of(&stub(&h, Some("/ws"))), Ok(None));
    assert_eq!(h.policy().resolve(Some(&stub(&h, Some("/ws"))), None).unwrap().mode, SandboxMode::DangerFullAccess);
}

/// The session plugin's `workingDirectory` service as the original reads
/// it: the last `workspace-root/change`, else the header's `cwd`, else its
/// `defaultDirectory`; a stored `working-directory/change` moves nothing.
struct LogDirectory {
    default_directory: String,
}

impl crate::plugin_host::registries::working_directory::WorkingDirectoryRead for LogDirectory {
    fn get(&self, agent: &dyn crate::plugin_host::registries::AgentHandle) -> String {
        let moved = agent
            .snapshot_events(0, None)
            .iter()
            .rev()
            .find(|event| event["type"] == "workspace-root/change")
            .and_then(|event| event["data"]["cwd"].as_str().map(str::to_owned));
        moved
            .or_else(|| agent.header()["cwd"].as_str().map(str::to_owned))
            .unwrap_or_else(|| self.default_directory.clone())
    }
    fn ensure<'a>(
        &'a self,
        agent: &'a AgentRef,
        _signal: Option<crate::plugin_host::registries::Signal>,
    ) -> crate::plugin_host::BoxFuture<'a, Result<String, String>> {
        Box::pin(async move { Ok(self.get(agent.as_ref())) })
    }
    fn set<'a>(
        &'a self,
        _agent: &'a AgentRef,
        _path: &'a str,
        _signal: Option<crate::plugin_host::registries::Signal>,
    ) -> crate::plugin_host::BoxFuture<'a, Result<String, String>> {
        Box::pin(async move { Err("not in this test".to_owned()) })
    }
}

fn provide_directory(h: &Harness, default_directory: &str) {
    crate::plugin_host::registries::working_directory::provide(
        &h.ctx,
        Arc::new(LogDirectory { default_directory: default_directory.into() }),
        None,
    )
    .unwrap();
}

#[tokio::test]
async fn the_boundary_follows_a_host_move_but_not_a_stored_directory_change() {
    let h = host();
    provide_directory(&h, "/default");
    h.sandbox(json!({"mode": "workspace-write", "workspaceRoot": "/fallback"}));
    let agent = h.agent("sess-moves", "/repo").await;
    assert_eq!(h.policy().resolve(Some(&agent), None).unwrap().workspace_root, "/repo");
    // A working-directory/change, as earlier logs hold, moves nothing.
    agent.append("working-directory/change", json!({"cwd": "/repo/.agents"}), None, false).unwrap();
    assert_eq!(h.policy().resolve(Some(&agent), None).unwrap().workspace_root, "/repo");
    // A Host move (workspace-root/change) moves the boundary, and back.
    agent.append("workspace-root/change", json!({"cwd": "/repo/.agents/worktrees/topic"}), None, false).unwrap();
    assert_eq!(h.policy().resolve(Some(&agent), None).unwrap().to_json(), json!({"mode": "workspace-write", "workspaceRoot": "/repo/.agents/worktrees/topic", "sessionId": "sess-moves"}));
    agent.append("workspace-root/change", json!({"cwd": "/repo"}), None, false).unwrap();
    assert_eq!(h.policy().resolve(Some(&agent), None).unwrap().workspace_root, "/repo");
}

#[tokio::test]
async fn a_session_without_a_directory_is_bounded_by_the_directory_services_default() {
    // workspace-root.spec.ts:78
    let h = host();
    h.sandbox(json!({"mode": "workspace-write", "workspaceRoot": "/base"}));
    let bare = stub(&h, None);
    // No service: the header has no cwd, so the policy's own root bounds it.
    assert_eq!(h.policy().resolve(Some(&bare), None).unwrap().workspace_root, "/base");
    provide_directory(&h, "/repo");
    assert_eq!(h.policy().resolve(Some(&bare), None).unwrap().workspace_root, "/repo");
    assert_eq!(h.policy().resolve(None, None).unwrap().workspace_root, "/base");
}

#[tokio::test]
async fn a_dropped_request_still_settles_its_audit_pair() {
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("sess-dropped", "/ws").await;
    turn_start(&agent);
    let release = Arc::new(tokio::sync::Notify::new());
    let gate = release.clone();
    let _answerer = h.answer(false, Arc::new(move |_request, _next| {
        let gate = gate.clone();
        Box::pin(async move {
            gate.notified().await;
            Ok(ApprovalOutcome::AllowedOnce)
        })
    }));
    let approval = h.approval();
    let asking = approval.request(request(&agent));
    // Poll until `approval/asked` commits, then drop the caller's future.
    let mut asking = Box::pin(asking);
    for _ in 0..100 {
        if tokio::time::timeout(std::time::Duration::from_millis(5), &mut asking).await.is_ok() {
            panic!("the request settled before its answer");
        }
        if !of_type(&agent, "approval/asked").is_empty() {
            break;
        }
    }
    assert_eq!(of_type(&agent, "approval/asked").len(), 1);
    drop(asking);
    release.notify_one();
    for _ in 0..200 {
        if !of_type(&agent, "approval/decided").is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    let asked = of_type(&agent, "approval/asked");
    let decided = of_type(&agent, "approval/decided");
    assert_eq!(decided, [json!({"id": asked[0]["id"], "outcome": "allowed-once"})]);
}

/// A `session/event` observer that panics on events of `kind`.
fn panicking_observer(h: &Harness, kind: &'static str) {
    h.mount(scoped(move |ctx| {
        ctx.on::<crate::plugin_host::registries::agents::SessionEvent>(Arc::new(move |_agent, event| {
            if event["type"] == kind {
                panic!("observer failed on {kind}");
            }
        }))
        .map(drop)
    }), json!({}));
}

#[tokio::test]
async fn an_observer_panic_on_asked_does_not_break_the_audit_pair() {
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("sess-panic-asked", "/ws").await;
    turn_start(&agent);
    let _answerer = h.answer(false, fixed(ApprovalOutcome::AllowedOnce));
    panicking_observer(&h, "approval/asked");
    assert_eq!(h.approval().request(request(&agent)).await, Ok(ApprovalOutcome::AllowedOnce));
    assert_eq!(of_type(&agent, "approval/decided").len(), 1);
}

#[tokio::test]
async fn an_observer_panic_on_decided_still_returns_the_committed_outcome() {
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("sess-panic-decided", "/ws").await;
    turn_start(&agent);
    let _answerer = h.answer(false, fixed(ApprovalOutcome::Rejected));
    panicking_observer(&h, "approval/decided");
    assert_eq!(h.approval().request(request(&agent)).await, Ok(ApprovalOutcome::Rejected));
}

#[tokio::test]
async fn the_display_reason_survives_the_javascript_bridge() {
    let h = host();
    h.approval_plugin(json!({}));
    let agent = h.agent("sess-bridge-display", "/ws").await;
    turn_start(&agent);
    let seen: Arc<Mutex<Vec<Arc<ApprovalRequest>>>> = Arc::default();
    let sink = seen.clone();
    let _answerer = h.answer(false, Arc::new(move |request, _next| {
        sink.lock().unwrap().push(request);
        Box::pin(async { Ok(ApprovalOutcome::Rejected) })
    }));
    let bridge = h.ctx.bridge("approval").unwrap();
    let outcome = bridge
        .call(h.ctx.clone(), "request".into(), vec![json!({"agent": {"id": "sess-bridge-display"}, "toolName": "bash", "displayReason": {"en": "Allow it", "ko": "허용"}})])
        .await
        .unwrap();
    assert_eq!(outcome, "rejected");
    let display: HashMap<String, String> = seen.lock().unwrap()[0].display_reason.clone().unwrap().into_iter().collect();
    assert_eq!(display, HashMap::from([("en".to_owned(), "Allow it".to_owned()), ("ko".to_owned(), "허용".to_owned())]));
}

#[tokio::test]
async fn set_preset_switches_a_live_session_without_an_agent() {
    let (h, _) = presets_host(Some("workspace-write"), json!({}), json!({}));
    let persistence = h
        .ctx
        .get::<crate::plugins::session_persistence_jsonl::SessionPersistence>("sessionPersistence")
        .unwrap();
    let header = crate::session_files::Header {
        version: crate::session_files::CURRENT,
        stored_version: crate::session_files::CURRENT,
        id: "set-preset-bound".into(),
        created_at: 1,
        cwd: Some("/ws".into()),
        parent: None,
        seeded: false,
        origin: None,
        delegation_depth: 0,
        agent_preset: None,
    };
    let _bound = persistence.create(&header).unwrap();
    let presets = h.presets();
    assert_eq!(presets.set_preset("set-preset-bound", "danger-full-access"), Ok(json!({"currentValue": "danger-full-access"})));
    let written: Vec<String> = _bound
        .logical_events()
        .unwrap()
        .iter()
        .map(|text| serde_json::from_str::<Value>(text).unwrap()["type"].as_str().unwrap().to_owned())
        .filter(|kind| kind != "session")
        .collect();
    assert_eq!(written, ["permission/preset", "sandbox/mode", "approval/policy"]);
}

#[tokio::test]
async fn presets_pin_agents_that_were_live_before_they_mounted() {
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    let early = h.agent("sess-before-mount", "/ws").await;
    h.presets_plugin(json!({}));
    assert_eq!(of_type(&early, "permission/preset"), [json!({"preset": "workspace-write"})]);
}

#[tokio::test]
async fn a_resumed_auto_session_is_admitted_or_refused() {
    let (h, _) = presets_host(Some("workspace-write"), json!({}), json!({}));
    let agents = h.ctx.get::<Agents>("agents").unwrap();
    let agent: AgentRef = agents.create("sess-resume-auto", "/ws", "mock", "mock").await.unwrap();
    let gate = h.register_auto(Arc::new(|| Ok(())));
    h.presets().set(&agent, AUTO_PRESET).unwrap();
    let stored = of_type(&agent, "permission/preset");
    assert_eq!(stored.last(), Some(&json!({"preset": AUTO_PRESET})));
    agents.dispose_all().await.unwrap();
    gate.dispose();
    // Without its integration the restore is refused and nothing stays live.
    assert!(agents.resume("sess-resume-auto", "mock", "mock").await.is_err());
    assert!(agents.get("sess-resume-auto").is_none());
    // With a live integration the restore passes its admission once and
    // keeps the stored Auto selection without rewriting it.
    let admissions = Arc::new(AtomicUsize::new(0));
    let count = admissions.clone();
    let _gate = h.register_auto(Arc::new(move || {
        count.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }));
    let resumed: AgentRef = agents.resume("sess-resume-auto", "mock", "mock").await.unwrap();
    assert_eq!(admissions.load(Ordering::SeqCst), 1);
    assert_eq!(h.presets().current(&resumed).unwrap(), AUTO_PRESET);
    assert_eq!(of_type(&resumed, "permission/preset"), stored);
}

#[test]
fn win32_paths_resolve_like_node() {
    // Recorded with node:path win32 (record-win-paths.mjs).
    for (input, resolved) in [
        ("C:\\a\\..\\b", "C:\\b"),
        ("c:/x/", "c:\\x"),
        ("C:\\", "C:\\"),
        ("C:/", "C:\\"),
        ("C:\\work\\.\\proj\\\\sub\\", "C:\\work\\proj\\sub"),
        ("\\\\server\\share\\a\\..\\b", "\\\\server\\share\\b"),
        ("\\\\server\\share", "\\\\server\\share\\"),
        ("\\\\server\\share\\", "\\\\server\\share\\"),
        ("//server/share/dir/", "\\\\server\\share\\dir"),
        ("\\\\?\\C:\\long\\path", "\\\\?\\C:\\long\\path"),
        ("C:\\a\\..\\..\\..", "C:\\"),
        ("\\\\server\\share\\..\\x", "\\\\server\\share\\x"),
    ] {
        assert!(super::is_absolute_for(input, true), "{input}");
        assert_eq!(super::lexical_resolve_for(input, true), resolved, "{input}");
    }
    for (input, resolved) in [("/a/../b", "/b"), ("//x//y/", "/x/y"), ("/", "/"), ("/a/./b/..", "/a")] {
        assert_eq!(super::lexical_resolve_for(input, false), resolved, "{input}");
    }
    assert!(!super::is_absolute_for("C:relative", true));
    assert!(!super::is_absolute_for("relative\\x", true));
    // Ordinary drive and UNC spellings of one physical directory are not aliases.
    assert!(!lexically_differs_for("c:/Work/proj/", "C:\\work\\proj", true));
    assert!(!lexically_differs_for("//server/share/dir/", "\\\\server\\share\\dir", true));
    assert!(!lexically_differs_for("\\\\Server\\Share\\dir", "\\\\server\\share\\DIR", true));
    // Genuine aliases differ.
    assert!(lexically_differs_for("C:\\link", "C:\\target", true));
    assert!(lexically_differs_for("\\\\server\\share\\link", "\\\\server\\other\\link", true));
    assert!(lexically_differs_for("/link", "/target", false));
    assert!(lexically_differs_for("/Work", "/work", false));
}

#[test]
fn real_paths_take_libuvs_ordinary_windows_spelling_at_any_length() {
    // fs__realpath_handle: `\\?\UNC\` -> `\\`, `\\?\` dropped, regardless of
    // length (dunce kept UNC and long paths verbatim).
    let long = format!("C:\\{}", "segment\\".repeat(40));
    for (verbatim, ordinary) in [
        ("\\\\?\\C:\\ws".to_owned(), "C:\\ws".to_owned()),
        ("\\\\?\\UNC\\server\\share\\ws".to_owned(), "\\\\server\\share\\ws".to_owned()),
        (format!("\\\\?\\{long}"), long.clone()),
        ("C:\\already".to_owned(), "C:\\already".to_owned()),
    ] {
        assert_eq!(node_realpath_spelling(&verbatim), ordinary);
    }
    // An ordinary UNC extra root is no longer an alias of its own real path.
    let real = node_realpath_spelling("\\\\?\\UNC\\server\\share\\ws");
    assert!(!lexically_differs_for("\\\\server\\share\\ws", &real, true));
    assert!(lexically_differs_for("\\\\server\\share\\ws", "\\\\?\\UNC\\server\\share\\ws", true));
}

#[test]
fn tmpdir_follows_nodes_environment_order() {
    let env = |pairs: &'static [(&'static str, &'static str)]| {
        move |name: &str| pairs.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned())
    };
    assert_eq!(node_tmpdir(false, env(&[("TMPDIR", "/var/folders/x/T/"), ("TMP", "/tmp2")])), "/var/folders/x/T");
    assert_eq!(node_tmpdir(false, env(&[("TMP", "/tmp2"), ("TEMP", "/tmp3")])), "/tmp2");
    assert_eq!(node_tmpdir(false, env(&[("TEMP", "/tmp3/")])), "/tmp3");
    assert_eq!(node_tmpdir(false, env(&[])), "/tmp");
    assert_eq!(node_tmpdir(false, env(&[("TMPDIR", "/")])), "/");
    assert_eq!(node_tmpdir(true, env(&[("TEMP", "C:\\Users\\me\\AppData\\Local\\Temp\\"), ("TMP", "D:\\t")])), "C:\\Users\\me\\AppData\\Local\\Temp");
    assert_eq!(node_tmpdir(true, env(&[("TMP", "D:\\t")])), "D:\\t");
    assert_eq!(node_tmpdir(true, env(&[("TEMP", "C:\\")])), "C:\\");
    assert_eq!(node_tmpdir(true, env(&[("SystemRoot", "C:\\Windows")])), "C:\\Windows\\temp");
    assert_eq!(node_tmpdir(true, env(&[("windir", "C:\\WINNT")])), "C:\\WINNT\\temp");
}

#[test]
fn stderr_lines_keep_a_final_lone_carriage_return() {
    assert_eq!(split_lines("a\r\nb\r"), ["a", "b\r"]);
    assert_eq!(split_lines("a\nb\r\n"), ["a", "b", ""]);
}

#[tokio::test]
async fn an_agent_scoped_answerer_hears_only_its_own_agent() {
    // approval.spec.ts "borrows the exact readonly request for scoped
    // dispatch": the waterfall targets the request's agent.
    let h = host();
    h.approval_plugin(json!({}));
    let mine = h.agent("sess-scoped-mine", "/ws").await;
    let other = h.agent("sess-scoped-other", "/ws").await;
    turn_start(&mine);
    turn_start(&other);
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let record = seen.clone();
    let listener: Answerer = Arc::new(move |request, _next| {
        record.lock().unwrap().push(request.agent.id());
        Box::pin(async { Ok(ApprovalOutcome::AllowedOnce) })
    });
    let plugin = scoped(move |ctx| ctx.on::<ApprovalRequestEvent>(listener.clone()).map(drop));
    let fiber = h
        .ctx
        .plugin(plugin, json!({}), Scope { receiver: Some(mine.id()), ..Default::default() })
        .unwrap();
    assert_eq!(fiber.state(), FiberState::Active);
    let approval = h.approval();
    assert_eq!(approval.request(request(&mine)).await.unwrap(), ApprovalOutcome::AllowedOnce);
    // Nobody answers for the other agent: the fail-closed default.
    assert_eq!(approval.request(request(&other)).await.unwrap(), ApprovalOutcome::Unavailable);
    assert_eq!(*seen.lock().unwrap(), vec!["sess-scoped-mine".to_owned()]);
}

#[cfg(unix)]
#[test]
fn an_unrepresentable_path_is_refused_not_respelled() {
    use std::os::unix::ffi::OsStringExt;
    let raw = std::ffi::OsString::from_vec(b"/ws/caf\xe9".to_vec());
    let error = unicode_path(raw, "the real path").unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert!(error.to_string().starts_with("the real path is not valid Unicode: /ws/caf"), "{error}");
    assert_eq!(unicode_path("/ws/cafe".into(), "the real path").unwrap(), "/ws/cafe");
}

/// A tool body that counts its runs.
struct Probe(Arc<AtomicUsize>);
impl crate::plugin_host::registries::tools::ToolHandler for Probe {
    fn execute(
        &self,
        _call: crate::plugin_host::registries::tools::ToolInvocation,
    ) -> crate::plugin_host::BoxFuture<'static, crate::plugin_host::registries::tools::ToolOutcome> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Box::pin(async { crate::plugin_host::registries::tools::ToolOutcome::success(vec![json!({"type": "text", "text": "ran"})], Value::Null) })
    }
}

#[tokio::test]
async fn a_pre_execute_ask_reaches_the_approval_flow() {
    // dsh-tools routes `tools/pre-execute` Ask through `ctx.get('approval')`:
    // only allowed-once runs the call; a rejection denies it as
    // APPROVAL_REJECTED; once the approval package unloads, Ask is denied as
    // APPROVAL_UNAVAILABLE again.
    use crate::plugin_host::registries::tools::{PreToolDecision, ToolDefinition, Tools, ToolsPreExecute};
    let h = host();
    // Approval first: its tools bridge activates when `tools` appears.
    let (_approval, unload) = h.gated(package("@deepseek-ai/dsh-user-approval"), json!({}));
    let fiber = h.mount(package("@deepseek-ai/dsh-tools"), json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let tools = h.ctx.get::<Tools>("tools").unwrap();
    let runs = Arc::new(AtomicUsize::new(0));
    let definition = ToolDefinition { name: "probe".into(), description: "probe".into(), parameters: json!({"type": "object"}), defer_loading: false };
    tools.register(&h.ctx, definition, Some(Arc::new(Probe(runs.clone())))).unwrap();
    h.ctx
        .on::<ToolsPreExecute>(Arc::new(|_exec, _next| {
            Box::pin(async { Ok(PreToolDecision::Ask { reason: Some("probe needs a yes".into()), display_reason: None }) })
        }))
        .unwrap();
    let agent = h.agent("sess-tools-ask", "/ws").await;
    turn_start(&agent);
    let call = |id: &str| json!({"id": id, "name": "probe", "arguments": {}});
    let result_of = |id: &str| {
        of_type(&agent, "tool/result").into_iter().find(|result| result["message"]["toolCallId"] == id).expect("tool/result")
    };
    let allow = h.answer(false, fixed(ApprovalOutcome::AllowedOnce));
    tools.execute(&agent, 1, 1, &[call("c-allowed")], &crate::plugin_host::registries::never()).await.unwrap();
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    assert_eq!(result_of("c-allowed")["message"]["isError"], json!(false));
    let asked = of_type(&agent, "approval/asked");
    assert_eq!(asked.last().unwrap()["toolName"], "probe");
    assert_eq!(asked.last().unwrap()["callId"], "c-allowed");
    allow.dispose();
    let reject = h.answer(false, fixed(ApprovalOutcome::Rejected));
    tools.execute(&agent, 1, 2, &[call("c-rejected")], &crate::plugin_host::registries::never()).await.unwrap();
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    let rejected = result_of("c-rejected");
    assert_eq!(rejected["message"]["isError"], json!(true));
    assert_eq!(rejected["error"]["code"], "APPROVAL_REJECTED", "{rejected}");
    reject.dispose();
    unload.dispose();
    tools.execute(&agent, 1, 3, &[call("c-unavailable")], &crate::plugin_host::registries::never()).await.unwrap();
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    let unavailable = result_of("c-unavailable");
    assert_eq!(unavailable["message"]["isError"], json!(true));
    assert_eq!(unavailable["error"]["code"], "APPROVAL_UNAVAILABLE", "{unavailable}");
    // With no approval service the original denies with the Ask's own
    // reason, not as an absent channel answer.
    assert!(unavailable["message"]["content"].to_string().contains("probe needs a yes"), "{unavailable}");
}

#[tokio::test]
async fn a_throwing_approval_request_fails_the_call() {
    // The original awaits approval.request(); a throw (here: no open turn)
    // fails the call with that error instead of a policy denial.
    use crate::plugin_host::registries::tools::{PreToolDecision, ToolDefinition, Tools, ToolsPreExecute};
    let h = host();
    h.approval_plugin(json!({}));
    let fiber = h.mount(package("@deepseek-ai/dsh-tools"), json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let tools = h.ctx.get::<Tools>("tools").unwrap();
    let runs = Arc::new(AtomicUsize::new(0));
    let definition = ToolDefinition { name: "probe".into(), description: "probe".into(), parameters: json!({"type": "object"}), defer_loading: false };
    tools.register(&h.ctx, definition, Some(Arc::new(Probe(runs.clone())))).unwrap();
    h.ctx
        .on::<ToolsPreExecute>(Arc::new(|_exec, _next| {
            Box::pin(async { Ok(PreToolDecision::Ask { reason: None, display_reason: None }) })
        }))
        .unwrap();
    let agent = h.agent("sess-tools-throw", "/ws").await;
    let _allow = h.answer(false, fixed(ApprovalOutcome::AllowedOnce));
    tools.execute(&agent, 1, 1, &[json!({"id": "c-throw", "name": "probe", "arguments": {}})], &crate::plugin_host::registries::never()).await.unwrap();
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    let result = of_type(&agent, "tool/result").into_iter().find(|result| result["message"]["toolCallId"] == "c-throw").expect("tool/result");
    assert_eq!(result["message"]["isError"], json!(true));
    assert!(result["message"]["content"].to_string().contains("outside an open turn"), "{result}");
    assert_ne!(result["error"]["code"], "APPROVAL_UNAVAILABLE", "{result}");
}

#[tokio::test]
async fn the_tools_adapter_answers_an_agentless_ask_unavailable() {
    // The host denies an agentless Ask before reaching the channel (the
    // original's text); the adapter itself never routes one.
    use crate::plugin_host::registries::tools::{ToolApproval, ToolExecution};
    let h = host();
    h.approval_plugin(json!({}));
    let adapter = super::user_approval::ToolApprovalAdapter(Arc::downgrade(&h.approval()));
    let exec = ToolExecution {
        agent: None,
        parent: None,
        root_call_id: "c-agentless".into(),
        turn: 1,
        step: 1,
        call_id: "c-agentless".into(),
        name: "probe".into(),
        arguments: Value::Null,
        call_seq: 0,
        signal: crate::plugin_host::registries::never(),
    };
    assert_eq!(adapter.request(&exec, None, None).await, Ok("unavailable"));
}

#[tokio::test]
async fn a_preset_call_off_the_host_thread_fails_loudly() {
    // Host-thread policy: the preset service is host state. A call from a
    // foreign thread is an invalid use and panics in debug builds.
    let h = host();
    h.shell(Some("workspace-write"));
    h.approval_plugin(json!({}));
    let session = h.agent("sess-foreign-call", "/ws").await;
    h.presets_plugin(json!({}));
    let presets = h.presets();
    assert_eq!(presets.current(&session).unwrap(), "workspace-write");
    let foreign = tokio::spawn(crate::offthread::blocking(move || presets.set(&session, "danger-full-access")));
    let failure = foreign.await.unwrap_err();
    assert!(failure.is_panic());
    let message = failure.into_panic();
    let message = message.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(message.contains("host state reached off the runtime thread"), "{message}");
}
