//! packages/shell/tool-{bash,pwsh}-persistent/tests/tools.spec.ts against the
//! port of `@deepseek-ai/dsh-terminal` (`TerminalSessionService`), with the
//! spec's scripted PTY backend, real agents and their scopes.
use super::*;
use serde_json::json;
use crate::plugin_host::context::Scope;
use crate::plugin_host::fiber::Fiber;
use crate::plugin_host::{FiberState, Root, RootFacts};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::plugins::terminal::{Backend, BackendSession, BackendSpawnSpec, OwnerHooks, SendOperation, SendResult};

const CHECKS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const MOTD: &str = "stub> ";

fn package(name: &str) -> Arc<dyn Plugin> {
    super::super::plugin(name)
        .or_else(|| crate::plugins::core::plugin(name))
        .or_else(|| crate::plugins::agent_loop::plugin(name))
        .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
        .or_else(|| crate::plugins::interim::plugin(name))
        .unwrap_or_else(|| panic!("no plugin {name}"))
}

// ---------------------------------------------------------------------------
// The scripted backend (`StubPtySession` / `StubTerminalSession`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Normal,
    PromptOnly,
    PromptCrlf,
    EmptyRead,
    StalledRead,
    Exit,
    SignalExit,
    UnknownExit,
    WaitForAbort,
    EndOnAbort,
    IdleThenNormal,
    Large,
    Nonzero,
    TornStatus,
    FinishTornStatus,
    StatusTail,
    ContinueStatusTail,
    EndOnly,
    InitExit,
    InitTimeout,
    SendError,
    PromptAfterIdle,
    IncrementalFallback,
    EmptyPageAfterLatest,
    PagedScrollback,
    WithEcho,
    ExitAfterSend,
}

struct StubState {
    word: &'static str,
    status: SessionStatus,
    scrollback: String,
    closed: Vec<String>,
    mode: Mode,
    sends: usize,
    sent: Vec<(String, bool)>,
    pending_text: String,
    history_truncated: bool,
    throw_on_send: bool,
    large_output: String,
    status_chunks: Vec<String>,
    /// Abort this call signal, then throw (the spec's `startSend` mock).
    abort_then_throw: Option<(watch::Sender<bool>, String)>,
    /// Fail the next close with this message (the spec's `kill` mock).
    fail_close: Option<String>,
    /// Hold close until released: (started, release).
    close_gate: Option<(watch::Sender<bool>, watch::Receiver<bool>)>,
}

#[derive(Clone)]
struct Stub(Arc<Mutex<StubState>>);

fn marker_in(text: &str, prefix: &str, terminator: &str, inclusive: usize) -> Option<String> {
    let start = text.find(prefix)?;
    let rest = &text[start + prefix.len()..];
    let end = rest.find(terminator)?;
    Some(text[start..start + prefix.len() + end + inclusive].to_owned())
}

impl Stub {
    fn new(word: &'static str, mode: Mode) -> Self {
        Self(Arc::new(Mutex::new(StubState {
            word,
            status: SessionStatus::Running,
            scrollback: MOTD.into(),
            closed: Vec::new(),
            mode,
            sends: 0,
            sent: Vec::new(),
            pending_text: String::new(),
            history_truncated: false,
            throw_on_send: false,
            large_output: "x".repeat(100),
            status_chunks: Vec::new(),
            abort_then_throw: None,
            fail_close: None,
            close_gate: None,
        })))
    }

    fn state(&self) -> std::sync::MutexGuard<'_, StubState> {
        self.0.lock().unwrap()
    }

    fn set_mode(&self, mode: Mode) {
        self.state().mode = mode;
    }

    fn sends(&self) -> usize {
        self.state().sends
    }

    fn closed(&self) -> Vec<String> {
        self.state().closed.clone()
    }
}

struct Op {
    result: watch::Receiver<Option<SendResult>>,
    delta: String,
}

impl SendOperation for Op {
    fn done(&self) -> BoxFuture<'static, Result<SendResult, TerminalError>> {
        let mut result = self.result.clone();
        Box::pin(async move {
            match result.wait_for(Option::is_some).await {
                Ok(result) => Ok(result.clone().unwrap()),
                Err(_) => Err(TerminalError::error("stub send dropped")),
            }
        })
    }
    fn read_output(&self) -> (String, bool) {
        (self.delta.clone(), false)
    }
    fn cancel(&self) -> bool {
        false
    }
}

fn settled(state: &StubState, viewport: String, wait_reason: WaitReason) -> SendResult {
    SendResult {
        viewport,
        wait_reason,
        session_status: state.status.clone(),
        truncated: false,
    }
}

fn op(result: SendResult, delta: &str) -> Arc<dyn SendOperation> {
    Arc::new(Op {
        result: watch::channel(Some(result)).1,
        delta: delta.into(),
    })
}

impl BackendSession for Stub {
    fn motd(&self) -> String {
        MOTD.into()
    }
    fn pid(&self) -> Option<i64> {
        Some(123)
    }

    fn start_send(&self, request: SendRequest) -> Result<Arc<dyn SendOperation>, TerminalError> {
        let mut state = self.state();
        state.sends += 1;
        state.sent.push((request.text.clone(), request.submit));
        if let Some((abort, message)) = state.abort_then_throw.take() {
            abort.send_replace(true);
            return Err(TerminalError::error(message));
        }
        let word = state.word;
        if request.text.starts_with("stty -echo") {
            return Ok(match state.mode {
                Mode::InitExit => {
                    state.status = SessionStatus::Exited {
                        exit_code: Some(1),
                        signal: None,
                    };
                    op(settled(&state, String::new(), WaitReason::SessionExit), "")
                }
                Mode::InitTimeout => op(settled(&state, String::new(), WaitReason::Timeout), ""),
                _ => op(settled(&state, MOTD.into(), WaitReason::StdinRead), ""),
            });
        }
        if state.mode == Mode::SendError {
            return Err(TerminalError::error("stub send failed"));
        }
        if state.throw_on_send {
            return Err(TerminalError::error("PTY session has exited"));
        }
        let start_prefix = format!("__DSH_PERSISTENT_{word}_START_");
        let end_prefix = format!("__DSH_PERSISTENT_{word}_END_");
        if matches!(state.mode, Mode::WaitForAbort | Mode::EndOnAbort) {
            let (sender, receiver) = watch::channel(None);
            let mut signal = request.signal.clone().expect("a send signal");
            let stub = self.clone();
            let text = request.text.clone();
            tokio::spawn(async move {
                if signal.wait_for(|aborted| *aborted).await.is_err() {
                    return;
                }
                let mut state = stub.state();
                let start = marker_in(&text, &start_prefix, "__", 2).unwrap_or_default();
                let end = marker_in(&text, &end_prefix, ":", 1).unwrap_or_default();
                let output = if state.mode == Mode::EndOnAbort {
                    format!("{start}\ninterrupted\n{end}130\n{MOTD}")
                } else {
                    "partial output".to_owned()
                };
                state.scrollback.push_str(&output);
                sender.send_replace(Some(settled(&state, output, WaitReason::StdinRead)));
            });
            return Ok(Arc::new(Op {
                result: receiver,
                delta: String::new(),
            }));
        }
        if state.mode == Mode::IdleThenNormal {
            state.mode = Mode::Normal;
            state.pending_text = request.text.clone();
            return Ok(op(settled(&state, String::new(), WaitReason::InferredIdle), ""));
        }
        if state.mode == Mode::PromptAfterIdle {
            if !request.text.is_empty() {
                let start = marker_in(&request.text, &start_prefix, "__", 2).unwrap_or_default();
                let output = format!("{start}\npartial syntax output\n");
                state.scrollback.push_str(&output);
                return Ok(op(settled(&state, output, WaitReason::InferredIdle), ""));
            }
            let output = format!("{}: syntax error\n{MOTD}", word.to_lowercase());
            state.scrollback.push_str(&output);
            return Ok(op(settled(&state, output, WaitReason::StdinRead), ""));
        }
        if matches!(state.mode, Mode::PromptOnly | Mode::PromptCrlf) {
            let newline = if state.mode == Mode::PromptCrlf { "\r\n" } else { "\n" };
            let output = format!("{}: syntax error{newline}{MOTD}{newline}", word.to_lowercase());
            state.scrollback.push_str(&output);
            return Ok(op(settled(&state, output, WaitReason::StdinRead), ""));
        }
        let sent = if request.text.is_empty() {
            std::mem::take(&mut state.pending_text)
        } else {
            state.pending_text.clear();
            request.text.clone()
        };
        let start = marker_in(&sent, &start_prefix, "__", 2).unwrap_or_default();
        let end = marker_in(&sent, &end_prefix, ":", 1).unwrap_or_default();
        if state.mode == Mode::WithEcho {
            let output = format!("{sent}\n{start}\nhello from stub\n{end}0\n{MOTD}");
            state.scrollback.push_str(&output);
            return Ok(op(settled(&state, output, WaitReason::StdinRead), ""));
        }
        if state.mode == Mode::IncrementalFallback {
            let incremental = format!("{start}\nincrement\n{MOTD}");
            return Ok(op(settled(&state, MOTD.into(), WaitReason::StdinRead), &incremental));
        }
        if state.mode == Mode::ExitAfterSend {
            // A fast `exit` settles the send while the exit event is in
            // flight; the shell flips to exited before the next poll (pwsh:
            // with its echoed wrapper, a marker end without status digits).
            let output = if word == "PWSH" { format!("{sent}\n{start}\n") } else { format!("{start}\n") };
            state.scrollback.push_str(&output);
            let result = settled(&state, output, WaitReason::InferredIdle);
            state.status = SessionStatus::Exited {
                exit_code: Some(9),
                signal: None,
            };
            state.throw_on_send = true;
            return Ok(op(result, ""));
        }
        if matches!(state.mode, Mode::StatusTail | Mode::ContinueStatusTail) {
            let prefix = if state.mode == Mode::StatusTail {
                format!("{start}\nkept  \ndsh> \n{end}")
            } else {
                String::new()
            };
            if state.status_chunks.is_empty() {
                return Err(TerminalError::error("missing scripted completion fragment"));
            }
            let fragment = state.status_chunks.remove(0);
            let output = prefix + &fragment;
            state.mode = if state.status_chunks.is_empty() { Mode::SendError } else { Mode::ContinueStatusTail };
            state.scrollback.push_str(&output);
            return Ok(op(settled(&state, output, WaitReason::InferredIdle), ""));
        }
        if state.mode == Mode::TornStatus {
            let output = format!("{start}\nhello from stub\n{end}");
            state.scrollback.push_str(&output);
            state.mode = Mode::FinishTornStatus;
            return Ok(op(settled(&state, output, WaitReason::InferredIdle), ""));
        }
        if state.mode == Mode::FinishTornStatus {
            let output = format!("7\n{MOTD}");
            state.scrollback.push_str(&output);
            return Ok(op(settled(&state, output, WaitReason::StdinRead), ""));
        }
        if state.mode == Mode::EndOnly {
            let output = format!("recovered output\n{end}0\n{MOTD}");
            state.scrollback.push_str(&output);
            return Ok(op(settled(&state, output, WaitReason::StdinRead), ""));
        }
        let command_output = match state.mode {
            Mode::Large => state.large_output.clone(),
            Mode::Nonzero => String::new(),
            _ => "hello from stub".to_owned(),
        };
        let exit_code = if state.mode == Mode::Nonzero { 7 } else { 0 };
        let output = format!("{start}\n{command_output}\n{end}{exit_code}\n{MOTD}");
        state.scrollback.push_str(&output);
        if matches!(state.mode, Mode::Exit | Mode::SignalExit | Mode::UnknownExit) {
            let exited = format!("{start}\nhello from stub\n");
            let keep = state.scrollback.len() - output.len();
            state.scrollback.truncate(keep);
            state.scrollback.push_str(&exited);
            state.status = match state.mode {
                Mode::SignalExit => SessionStatus::Exited {
                    exit_code: None,
                    signal: Some("SIGTERM".into()),
                },
                Mode::Exit => SessionStatus::Exited {
                    exit_code: Some(9),
                    signal: None,
                },
                _ => SessionStatus::Exited {
                    exit_code: None,
                    signal: None,
                },
            };
            return Ok(op(settled(&state, exited, WaitReason::SessionExit), ""));
        }
        Ok(op(settled(&state, output, WaitReason::StdinRead), ""))
    }

    fn read(&self, request: ReadRequest) -> Result<ReadResult, TerminalError> {
        let state = self.state();
        let result = |text: &str, total: f64, begin: f64, end: f64, truncated: bool| ReadResult {
            text: text.into(),
            total_lines: total,
            line_begin: begin,
            line_end: end,
            truncated,
        };
        let offset = request.offset.unwrap_or(0.0);
        match state.mode {
            Mode::EmptyRead => return Ok(result("", 0.0, 0.0, 0.0, false)),
            Mode::StalledRead => return Ok(result("stalled", 1.0, 0.0, 0.0, false)),
            Mode::EmptyPageAfterLatest if offset > 0.0 => return Ok(result("", 2.0, 1.0, 1.0, false)),
            _ => {}
        }
        let lines: Vec<&str> = state.scrollback.split('\n').collect();
        let count = lines.len() as f64;
        if state.mode == Mode::PagedScrollback {
            let end = (count - offset).max(0.0) as usize;
            let start = end.saturating_sub(3);
            return Ok(result(
                &lines[start..end].join("\n"),
                count,
                offset,
                offset + (end - start) as f64,
                state.history_truncated,
            ));
        }
        let paged = state.mode == Mode::EmptyPageAfterLatest;
        Ok(result(
            &state.scrollback,
            if paged { count + 1.0 } else { count },
            0.0,
            if paged { 1.0 } else { count },
            state.history_truncated,
        ))
    }

    fn signal(&self, _signal: &str) -> BoxFuture<'static, Result<i64, TerminalError>> {
        Box::pin(async { Ok(123) })
    }

    fn status(&self) -> SessionStatus {
        self.state().status.clone()
    }

    fn close(&self, reason: &str) -> BoxFuture<'static, Result<(), TerminalError>> {
        let stub = self.clone();
        let reason = reason.to_owned();
        Box::pin(async move {
            let gate = stub.state().close_gate.take();
            if let Some((started, mut release)) = gate {
                started.send_replace(true);
                let _ = release.wait_for(|released| *released).await;
            }
            let mut state = stub.state();
            if let Some(message) = state.fail_close.take() {
                return Err(TerminalError::error(message));
            }
            state.closed.push(reason);
            state.status = SessionStatus::Exited {
                exit_code: Some(0),
                signal: None,
            };
            Ok(())
        })
    }
}

/// What the next spawn does.
enum SpawnScript {
    /// Wait for the release, then honour an abort of the spawn signal.
    Gated(watch::Sender<bool>, watch::Receiver<bool>),
    /// Hand back this session once released (aborted or not).
    Returns(Stub, watch::Sender<bool>, watch::Receiver<bool>),
    /// Settle only when the spawn signal aborts, with an abort error.
    UntilAbort(Option<watch::Sender<bool>>),
}

struct StubBackend {
    kind: String,
    word: &'static str,
    initial: Mutex<Mode>,
    spawn_error: bool,
    sessions: Arc<Mutex<Vec<Stub>>>,
    scripts: Mutex<Vec<SpawnScript>>,
    /// Copied into the next spawned session.
    next_abort_then_throw: Mutex<Option<(watch::Sender<bool>, String)>>,
    next_fail_close: Mutex<Option<String>>,
    /// The signal of the latest spawn: the tests wait on it before releasing a gated spawn,
    /// because a caller abort reaches it through the host's bridge tasks, not synchronously.
    last_signal: Mutex<Option<watch::Receiver<bool>>>,
}

impl StubBackend {
    fn new(kind: &str, word: &'static str, initial: Mode, spawn_error: bool) -> Arc<Self> {
        Arc::new(Self {
            kind: kind.into(),
            word,
            initial: Mutex::new(initial),
            spawn_error,
            sessions: Arc::default(),
            scripts: Mutex::default(),
            next_abort_then_throw: Mutex::default(),
            next_fail_close: Mutex::default(),
            last_signal: Mutex::default(),
        })
    }

    fn session(&self, index: usize) -> Stub {
        self.sessions.lock().unwrap()[index].clone()
    }

    fn count(&self) -> usize {
        self.sessions.lock().unwrap().len()
    }

    /// Wait until the latest spawn's signal reports the caller's abort (the original's
    /// AbortSignal propagates synchronously; here it crosses spawned bridge tasks).
    async fn spawn_signal_aborted(&self) {
        let mut signal = self.last_signal.lock().unwrap().clone().expect("a spawn ran");
        tokio::time::timeout(Duration::from_secs(2), signal.wait_for(|aborted| *aborted))
            .await
            .expect("the caller's abort never reached the spawn signal")
            .expect("the spawn signal closed");
    }
}

impl Backend for StubBackend {
    fn r#type(&self) -> String {
        self.kind.clone()
    }

    fn spawn(&self, spec: BackendSpawnSpec) -> BoxFuture<'static, Result<Arc<dyn BackendSession>, TerminalError>> {
        let script = {
            let mut scripts = self.scripts.lock().unwrap();
            (!scripts.is_empty()).then(|| scripts.remove(0))
        };
        let fresh = (!self.spawn_error).then(|| {
            let stub = Stub::new(self.word, *self.initial.lock().unwrap());
            stub.state().abort_then_throw = self.next_abort_then_throw.lock().unwrap().take();
            stub.state().fail_close = self.next_fail_close.lock().unwrap().take();
            stub
        });
        let sessions = self.sessions.clone();
        *self.last_signal.lock().unwrap() = Some(spec.signal.clone());
        Box::pin(async move {
            let mut signal = spec.signal.clone();
            let abort = || TerminalError::named_error("AbortError", "This operation was aborted");
            match script {
                Some(SpawnScript::Gated(started, mut release)) => {
                    started.send_replace(true);
                    let _ = release.wait_for(|released| *released).await;
                    if *signal.borrow() {
                        return Err(abort());
                    }
                }
                Some(SpawnScript::Returns(stub, started, mut release)) => {
                    started.send_replace(true);
                    let _ = release.wait_for(|released| *released).await;
                    return Ok(Arc::new(stub) as Arc<dyn BackendSession>);
                }
                Some(SpawnScript::UntilAbort(started)) => {
                    if let Some(started) = started {
                        started.send_replace(true);
                    }
                    let _ = signal.wait_for(|aborted| *aborted).await;
                    return Err(abort());
                }
                None => {}
            }
            let Some(stub) = fresh else {
                return Err(TerminalError::error("stub spawn failed"));
            };
            sessions.lock().unwrap().push(stub.clone());
            Ok(Arc::new(stub) as Arc<dyn BackendSession>)
        })
    }
}


// ---------------------------------------------------------------------------
// The host: real agents, `terminals` with the agents service as its owner hooks.

struct TerminalsHost;

impl Plugin for TerminalsHost {
    fn name(&self) -> &str {
        "test-terminals"
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let agents_ctx = ctx.clone();
        let service = TerminalSessionService::new(OwnerHooks {
            live: Arc::new(move |owner: &AgentRef| {
                agents_ctx
                    .get::<Agents>("agents")
                    .and_then(|agents| agents.get(&owner.id()))
                    .is_some_and(|agent| Arc::as_ptr(&agent) as *const () == Arc::as_ptr(owner) as *const ())
            }),
            on_dispose: Arc::new(|owner: &AgentRef, dispose| {
                let _ = owner.context().effect_async(dispose);
            }),
        });
        ctx.provide("terminals", service, None)?;
        Ok(())
    }
}

fn base() -> (Context, tempfile::TempDir) {
    let dir = tempfile::Builder::new().prefix("shell-persistent-").tempdir_in(CHECKS).unwrap();
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: dir.path().to_string_lossy().into_owned(),
        env: Default::default(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let mount = |plugin: Arc<dyn Plugin>, config: Value| {
        let fiber = ctx.plugin(plugin, config, Scope::default()).expect("plugin");
        assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    };
    let root = dir.path().join("sessions").to_string_lossy().into_owned();
    mount(package("@deepseek-ai/dsh-session-persistence-jsonl"), json!({"root": root, "compression": "none"}));
    for name in [
        "@deepseek-ai/dsh-llm",
        "@deepseek-ai/dsh-agent",
        "@deepseek-ai/dsh-agent-loop",
        "@deepseek-ai/dsh-system-prompt",
        "@deepseek-ai/dsh-tools",
        "@deepseek-ai/dsh-working-directory",
    ] {
        mount(package(name), json!({}));
    }
    mount(Arc::new(TerminalsHost), json!({}));
    (ctx, dir)
}

static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

struct Rig {
    /// Held for the rig's lifetime (the host and its working directory).
    _ctx: Context,
    _dir: tempfile::TempDir,
    dialect: Dialect,
    terminals: Arc<TerminalSessionService>,
    backend: Arc<StubBackend>,
    shells: Arc<Shells>,
    tool: Arc<PersistentTool>,
    owner: AgentRef,
}

fn word(dialect: Dialect) -> &'static str {
    match dialect {
        Dialect::Bash => "BASH",
        Dialect::Pwsh => "PWSH",
    }
}

async fn rig_with(dialect: Dialect, config: Value, initial: Mode, spawn_error: bool) -> Rig {
    let (ctx, dir) = base();
    let terminals = ctx.get::<TerminalSessionService>("terminals").unwrap();
    let backend = StubBackend::new("stub", word(dialect), initial, spawn_error);
    let _registration = terminals.register_backend(backend.clone()).unwrap();
    let mut config = config;
    if config.get("backendType").is_none() {
        config["backendType"] = json!("stub");
    }
    let resolved = resolve_config(dialect, &config).unwrap();
    let shells = Shells::new(dialect, resolved, terminals.clone(), working_directory(&ctx).unwrap());
    let tool = Arc::new(PersistentTool::new(shells.clone()));
    let owner = agent_in(&ctx, dir.path()).await;
    Rig {
        _ctx: ctx,
        _dir: dir,
        dialect,
        terminals,
        backend,
        shells,
        tool,
        owner,
    }
}

async fn agent_in(ctx: &Context, dir: &std::path::Path) -> AgentRef {
    let agents = ctx.get::<Agents>("agents").unwrap();
    let cwd = dunce::canonicalize(dir).unwrap().to_string_lossy().into_owned();
    let id = format!("persistent-owner-{}", CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
    let agent: Arc<Agent> = agents.create(&id, &cwd, "mock", "mock").await.unwrap();
    agent
}

async fn rig(dialect: Dialect, config: Value) -> Rig {
    rig_with(dialect, config, Mode::Normal, false).await
}

fn never() -> watch::Receiver<bool> {
    crate::plugin_host::registries::never()
}

fn text(outcome: &ToolOutcome) -> String {
    outcome.content.iter().filter_map(|block| block["text"].as_str()).collect()
}

fn info(outcome: &ToolOutcome) -> Option<(String, String)> {
    outcome.error.clone().and_then(|failure| failure.info).map(|info| (info.name, info.code))
}

impl Rig {
    fn invocation(&self, owner: &AgentRef, command: &str, signal: watch::Receiver<bool>) -> ToolInvocation {
        ToolInvocation {
            agent: owner.clone(),
            turn: 1,
            step: 1,
            call_id: format!("persistent-call-{}", CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst)),
            name: self.dialect.tool().into(),
            arguments: Value::String(json!({ "command": command }).to_string()),
            call_seq: 0,
            signal,
        }
    }

    async fn call_with(&self, owner: &AgentRef, command: &str, signal: watch::Receiver<bool>) -> ToolOutcome {
        self.tool.execute(self.invocation(owner, command, signal)).await
    }

    async fn call(&self, command: &str) -> ToolOutcome {
        self.call_with(&self.owner.clone(), command, never()).await
    }

    async fn text(&self, command: &str) -> String {
        text(&self.call(command).await)
    }

    /// A call running in its own task.
    fn spawn_call(&self, command: &str, signal: watch::Receiver<bool>) -> tokio::task::JoinHandle<ToolOutcome> {
        tokio::spawn(self.tool.execute(self.invocation(&self.owner, command, signal)))
    }

    fn session(&self, index: usize) -> Stub {
        self.backend.session(index)
    }
}

async fn until(what: &str, check: impl Fn() -> bool) {
    for _ in 0..400 {
        if check() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("never: {what}");
}

const DONE_0: &str = "hello from stub\n[Command finished with exit code 0]";

// ---------------------------------------------------------------------------
// tool-bash-persistent/tests/tools.spec.ts

/// Registered through the plugin and called through the tools pipeline; the
/// tool's registration leaves with its fiber.
#[tokio::test]
async fn registers_a_configurable_schema_and_reuses_one_owner_shell() {
    let (ctx, dir) = base();
    let terminals = ctx.get::<TerminalSessionService>("terminals").unwrap();
    let backend = StubBackend::new("stub", "BASH", Mode::Normal, false);
    let _registration = terminals.register_backend(backend.clone()).unwrap();
    let fiber: Arc<Fiber> = ctx
        .plugin(
            package(BASH_PACKAGE),
            json!({"backendType": "stub", "description": "deployment-specific persistent shell"}),
            Scope::default(),
        )
        .unwrap();
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let tools = ctx.get::<Tools>("tools").unwrap();
    let definitions = tools.definitions();
    assert_eq!(definitions.iter().map(|tool| tool.name.as_str()).collect::<Vec<_>>(), ["bash"]);
    assert_eq!(definitions[0].description, "deployment-specific persistent shell");
    assert_eq!(definitions[0].parameters["required"], json!(["command"]));
    assert_eq!(definitions[0].parameters["properties"]["command"]["type"], "string");

    let owner = agent_in(&ctx, dir.path()).await;
    let call = |owner: AgentRef, command: &'static str| {
        let tools = tools.clone();
        let ctx = ctx.clone();
        async move {
            let id = format!("persistent-{}", CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
            let arguments = Value::String(json!({ "command": command }).to_string());
            tools
                .execute(&owner, 1, 1, &[json!({"id": id, "name": "bash", "arguments": arguments})], &never())
                .await
                .unwrap();
            let live = ctx.get::<Agents>("agents").unwrap().get(&owner.id()).unwrap();
            let events = live.session().logical_events().unwrap();
            let result = events
                .iter()
                .rev()
                .map(|line| serde_json::from_str::<Value>(line).unwrap())
                .find(|event| event["type"] == "tool/result")
                .unwrap();
            result["data"]["message"]["content"][0]["text"].as_str().unwrap_or_default().to_owned()
        }
    };
    assert_eq!(call(owner.clone(), "echo one").await, DONE_0);
    assert_eq!(call(owner.clone(), "echo two").await, DONE_0);
    assert_eq!(backend.count(), 1);
    assert_eq!(backend.session(0).sends(), 3, "one initialization and two commands");
    let second = agent_in(&ctx, dir.path()).await;
    assert_eq!(call(second, "pwd").await, DONE_0);
    assert_eq!(backend.count(), 2, "one shell per owner");

    fiber.stop_and_settle(&ctx).await;
    assert!(tools.definitions().is_empty());
    assert!(backend.session(0).closed().contains(&"tool-bash-persistent disposed".to_owned()));
}

#[tokio::test]
async fn handles_inferred_idle_stdin_read_fallback_shell_exit_clipping_and_cleanup() {
    let r = rig(Dialect::Bash, json!({"maxOutputChars": 10})).await;
    r.call("warm up").await;
    let session = r.session(0);

    session.set_mode(Mode::IdleThenNormal);
    assert!(r.text("silent then complete").await.contains("hello from"));

    session.set_mode(Mode::IncrementalFallback);
    session.state().scrollback.clear();
    assert!(r.text("incremental fallback").await.contains("increment"));

    session.set_mode(Mode::PromptOnly);
    assert!(r.text("bad {").await.contains("bash: synt"));

    session.set_mode(Mode::PromptCrlf);
    session.state().scrollback.clear();
    assert!(r.text("bad {").await.contains("bash: synt"));

    session.set_mode(Mode::EndOnly);
    session.state().scrollback.clear();
    let missing_start = r.text("recover marker").await;
    assert!(missing_start.contains("recovered"));
    assert!(missing_start.contains("beginning of this command output was dropped"));
    assert!(missing_start.contains("<response clipped>"));

    session.set_mode(Mode::Large);
    assert!(r.text("large").await.contains("<response clipped>"));

    session.set_mode(Mode::Nonzero);
    assert_eq!(r.text("false").await, "[Command finished with exit code 7]");

    session.set_mode(Mode::Exit);
    let exited = r.text("exit").await;
    assert!(exited.contains("hello from"));
    assert!(exited.contains("[shell exited: code 9]"));
    assert!(!exited.contains("[Command finished with exit code 9]"));
    assert!(exited.contains("next bash call starts from the workspace"));
    assert!(session.closed().contains(&"persistent bash shell exited".to_owned()));

    r.call("new shell").await;
    assert_eq!(r.backend.count(), 2);
    r.session(1).set_mode(Mode::SignalExit);
    assert!(r.text("kill shell").await.contains("[shell killed by signal: SIGTERM]"));

    r.call("another shell").await;
    assert_eq!(r.backend.count(), 3);
    let externally_closed = r.terminals.list(&r.owner)[0].session_id.clone();
    r.terminals.kill(&r.owner, &externally_closed, "external cleanup").await.unwrap();
    r.shells.dispose().await;
    assert_eq!(r.session(2).closed(), ["external cleanup"]);
}

#[tokio::test]
async fn clips_a_split_surrogate_pair_instead_of_leaving_a_lone_half() {
    let r = rig(Dialect::Bash, json!({"maxOutputChars": 10})).await;
    r.call("warm up").await;
    r.session(0).set_mode(Mode::Large);
    // The tenth code unit is the emoji's high surrogate.
    r.session(0).state().large_output = format!("{}😀tail", "x".repeat(9));
    let rendered = r.text("emoji").await;
    assert!(rendered.starts_with(&format!("{}<response clipped>", "x".repeat(9))), "{rendered}");
}

#[tokio::test]
async fn waits_for_status_digits_after_a_torn_completion_marker() {
    let r = rig(Dialect::Bash, json!({"maxOutputChars": 1000})).await;
    r.call("warm up").await;
    r.session(0).set_mode(Mode::TornStatus);
    r.session(0).state().scrollback.clear();
    assert_eq!(r.text("torn status").await, "hello from stub\n[Command finished with exit code 7]");
}

#[tokio::test]
async fn reports_the_exit_path_when_the_shell_exits_between_send_settlement_and_the_next_poll() {
    let r = rig(Dialect::Bash, json!({})).await;
    r.call("warm up").await;
    let session = r.session(0);
    session.set_mode(Mode::ExitAfterSend);
    let result = r.text("exit").await;
    assert!(result.contains("[shell exited: code 9]"), "{result}");
    assert!(result.contains("next bash call starts from the workspace"));
    assert!(session.closed().contains(&"persistent bash shell exited".to_owned()));
    assert_eq!(r.text("echo \"$PWD\"").await, DONE_0);
    assert_eq!(r.backend.count(), 2);
}

#[tokio::test]
async fn reports_a_shell_exit_when_the_backend_has_no_code_or_signal() {
    let r = rig(Dialect::Bash, json!({})).await;
    r.call("warm up").await;
    r.session(0).set_mode(Mode::UnknownExit);
    assert!(r.text("exit without status").await.contains("[shell exited]"));
}

#[tokio::test]
async fn marks_a_short_missing_prefix_result_and_tolerates_exhausted_scrollback_pages() {
    let r = rig(Dialect::Bash, json!({"maxOutputChars": 1000})).await;
    r.call("warm up").await;
    let session = r.session(0);
    session.set_mode(Mode::EndOnly);
    session.state().scrollback.clear();
    assert!(r.text("missing start").await.contains("beginning of this command output was dropped"));
    session.set_mode(Mode::EmptyRead);
    assert!(r.text("empty page").await.contains("hello from stub"));
    session.set_mode(Mode::StalledRead);
    assert!(r.text("stalled page").await.contains("hello from stub"));
    session.set_mode(Mode::EmptyPageAfterLatest);
    assert!(r.text("empty continuation page").await.contains("hello from stub"));
}

#[tokio::test]
async fn assembles_retained_output_across_backward_scrollback_pages() {
    let r = rig(Dialect::Bash, json!({"maxOutputChars": 1000})).await;
    r.call("warm up").await;
    let session = r.session(0);
    session.set_mode(Mode::PagedScrollback);
    session.state().scrollback = "older one\nolder two\nolder three\nolder four\n".into();
    assert_eq!(r.text("paged output").await, DONE_0);
}

#[tokio::test]
async fn returns_a_stdin_read_fallback_reached_after_multiple_polling_rounds() {
    let r = rig(Dialect::Bash, json!({"maxOutputChars": 1000})).await;
    r.call("warm up").await;
    let session = r.session(0);
    session.set_mode(Mode::PromptAfterIdle);
    session.state().scrollback.clear();
    let result = r.text("bad {").await;
    assert!(result.contains("partial syntax output"));
    assert!(result.contains("bash: syntax error"));
    // The backend owns the prompt text, so the fallback retains it verbatim.
    assert!(result.ends_with("stub> "), "{result:?}");
    assert!(!result.contains("DSH_PERSISTENT_BASH_START"));
}

#[tokio::test]
async fn does_not_attribute_old_scrollback_truncation_to_a_complete_current_command() {
    let r = rig(Dialect::Bash, json!({"maxOutputChars": 1000})).await;
    r.call("warm up").await;
    r.session(0).state().history_truncated = true;
    assert_eq!(r.text("short command").await, DONE_0);
}

/// The spec's 10 ms deadline also covers spawning; 200 ms still renders
/// as `0 seconds` (`Math.round`) and leaves this host room to start.
#[tokio::test]
async fn closes_a_timed_out_shell_and_reports_bounded_partial_output() {
    let r = rig(Dialect::Bash, json!({"timeoutMs": 200})).await;
    r.call("warm up").await;
    r.session(0).set_mode(Mode::WaitForAbort);
    let result = r.text("hang").await;
    assert!(result.contains("timed out after 0 seconds or experienced an OOM error"), "{result}");
    assert!(result.contains("partial output"));
    assert!(result.contains("[Command timed out or OOM]"));
    assert!(result.contains("next bash call starts from the workspace"));
    assert!(r.session(0).closed().contains(&"persistent bash command timed out".to_owned()));
}

#[tokio::test]
async fn cancels_work_resets_the_shell_and_releases_a_queued_call() {
    for mode in [Mode::WaitForAbort, Mode::EndOnAbort] {
        let r = rig(Dialect::Bash, json!({"timeoutMs": 5000})).await;
        r.call("warm up").await;
        r.session(0).set_mode(mode);
        let (abort, signal) = watch::channel(false);
        let cancelled = r.spawn_call("hang", signal);
        let queued = r.spawn_call("after cancellation", never());
        let session = r.session(0);
        until("the command was sent", || session.sends() == 3).await;
        abort.send_replace(true);
        let result = cancelled.await.unwrap();
        assert!(result.is_error);
        assert_eq!(text(&result), "Error: tool call aborted");
        assert_eq!(info(&result), Some(("AbortError".into(), "ABORTED".into())), "{mode:?}");
        assert_eq!(text(&queued.await.unwrap()), DONE_0, "{mode:?}");
        assert!(session.closed().contains(&"persistent bash command aborted".to_owned()));
        assert_eq!(r.backend.count(), 2);
    }
}

#[tokio::test]
async fn settles_an_aborted_queued_call_without_sending_it_to_a_replacement_shell() {
    let r = rig(Dialect::Bash, json!({})).await;
    r.call("warm up").await;
    let session = r.session(0);
    session.set_mode(Mode::WaitForAbort);
    let (running_abort, running_signal) = watch::channel(false);
    let (queued_abort, queued_signal) = watch::channel(false);
    let running = r.spawn_call("hang", running_signal);
    let queued = r.spawn_call("never sent", queued_signal);
    until("the command was sent", || session.sends() == 3).await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    queued_abort.send_replace(true);
    running_abort.send_replace(true);
    let result = queued.await.unwrap();
    assert_eq!(text(&result), "Error: tool call aborted");
    assert_eq!(info(&result), Some(("AbortError".into(), "ABORTED".into())));
    running.await.unwrap();
    assert_eq!(session.sends(), 3);
    assert_eq!(r.backend.count(), 1);
    assert!(session.closed().contains(&"persistent bash command aborted".to_owned()));
}

#[tokio::test]
async fn settles_cancellation_during_the_first_spawn_and_releases_queued_work() {
    let r = rig(Dialect::Bash, json!({})).await;
    let (started, mut started_seen) = watch::channel(false);
    let (release, released) = watch::channel(false);
    r.backend.scripts.lock().unwrap().push(SpawnScript::Gated(started, released));
    let (abort, signal) = watch::channel(false);
    let cancelled = r.spawn_call("never started", signal);
    let queued = r.spawn_call("after cancellation", never());
    started_seen.wait_for(|started| *started).await.unwrap();
    abort.send_replace(true);
    r.backend.spawn_signal_aborted().await;
    release.send_replace(true);
    let result = cancelled.await.unwrap();
    assert_eq!(text(&result), "Error: tool call aborted");
    assert_eq!(info(&result), Some(("AbortError".into(), "ABORTED".into())));
    assert_eq!(text(&queued.await.unwrap()), DONE_0);
    assert_eq!(r.backend.count(), 1);
}

#[tokio::test]
async fn waits_for_rollback_when_a_cancelled_spawn_returns_a_shell() {
    let r = rig(Dialect::Bash, json!({})).await;
    let session = Stub::new("BASH", Mode::Normal);
    let (closing, mut closing_seen) = watch::channel(false);
    let (finish_close, close_released) = watch::channel(false);
    session.state().close_gate = Some((closing, close_released));
    let (started, mut started_seen) = watch::channel(false);
    let (finish_spawn, spawn_released) = watch::channel(false);
    r.backend
        .scripts
        .lock()
        .unwrap()
        .push(SpawnScript::Returns(session.clone(), started, spawn_released));
    let (abort, signal) = watch::channel(false);
    let cancelled = r.spawn_call("never initialized", signal);
    started_seen.wait_for(|started| *started).await.unwrap();
    abort.send_replace(true);
    r.backend.spawn_signal_aborted().await;
    finish_spawn.send_replace(true);
    tokio::time::timeout(Duration::from_secs(2), closing_seen.wait_for(|closing| *closing))
        .await
        .expect("the returned shell is rolled back")
        .unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(!cancelled.is_finished(), "the call settles only after the rollback");
    assert_eq!(session.sends(), 0);
    finish_close.send_replace(true);
    let result = cancelled.await.unwrap();
    assert_eq!(text(&result), "Error: tool call aborted");
    assert_eq!(info(&result).map(|(_, code)| code), Some("ABORTED".into()));
    assert!(session.closed().contains(&"PTY spawn rolled back".to_owned()));
    assert!(r.terminals.list(&r.owner).is_empty());
}

#[tokio::test]
async fn preserves_a_distinct_failure_during_cancellation() {
    for phase in ["initialization", "command", "cleanup"] {
        let r = rig(Dialect::Bash, json!({})).await;
        if phase == "command" {
            r.call("warm up").await;
        }
        let (abort, signal) = watch::channel(false);
        let failure = format!("{phase} failed");
        let thrown = if phase == "cleanup" { "initialization failed".to_owned() } else { failure.clone() };
        if phase == "command" {
            r.session(0).state().abort_then_throw = Some((abort.clone(), thrown));
        } else {
            *r.backend.next_abort_then_throw.lock().unwrap() = Some((abort.clone(), thrown));
        }
        if phase == "cleanup" {
            *r.backend.next_fail_close.lock().unwrap() = Some(failure.clone());
        }
        let result = r.call_with(&r.owner.clone(), "fails", signal).await;
        assert!(result.is_error, "{phase}");
        assert_eq!(text(&result), format!("Error: {phase} failed"));
        assert_ne!(info(&result).map(|(_, code)| code), Some("ABORTED".into()), "{phase}");
        drop(abort);
    }
}

#[tokio::test]
async fn keeps_a_spawn_deadline_failure_distinct_from_caller_cancellation() {
    let r = rig(Dialect::Bash, json!({"timeoutMs": 10})).await;
    r.backend.scripts.lock().unwrap().push(SpawnScript::UntilAbort(None));
    let (abort, signal) = watch::channel(false);
    let result = r.call_with(&r.owner.clone(), "never started", signal).await;
    assert!(!*abort.borrow());
    assert!(result.is_error);
    assert!(text(&result).contains("PERSISTENT_BASH_TIMEOUT"), "{}", text(&result));
    assert_ne!(info(&result).map(|(_, code)| code), Some("ABORTED".into()));
    assert_eq!(r.backend.count(), 0);
}

#[tokio::test]
async fn fails_initialization_and_closes_the_unusable_shell() {
    for mode in [Mode::InitExit, Mode::InitTimeout] {
        let r = rig_with(Dialect::Bash, json!({}), mode, false).await;
        let result = r.call("pwd").await;
        assert!(result.is_error);
        assert_eq!(info(&result), Some(("TerminalError".into(), "INIT_REJECTED".into())), "{mode:?}");
        assert!(r.session(0).closed().contains(&"persistent bash initialization failed".to_owned()));
    }
}

#[tokio::test]
async fn clears_a_failed_spawn_without_trying_to_close_an_unpublished_shell() {
    let r = rig_with(Dialect::Bash, json!({}), Mode::Normal, true).await;
    let result = r.call("pwd").await;
    assert!(result.is_error);
    assert_eq!(text(&result), "Error: stub spawn failed");
    assert_eq!(r.backend.count(), 0);
}

#[tokio::test]
async fn resets_a_cached_shell_after_start_send_fails() {
    let r = rig(Dialect::Bash, json!({})).await;
    r.call("warm up").await;
    r.session(0).set_mode(Mode::SendError);
    assert!(r.call("fails").await.is_error);
    assert!(r.session(0).closed().contains(&"persistent bash send failed".to_owned()));
    assert_eq!(r.text("recovers").await, DONE_0);
    assert_eq!(r.backend.count(), 2);
}

#[tokio::test]
async fn cancels_and_awaits_a_pending_shell_spawn_when_the_plugin_is_disposed() {
    let r = rig(Dialect::Bash, json!({})).await;
    let (started, mut started_seen) = watch::channel(false);
    r.backend.scripts.lock().unwrap().push(SpawnScript::UntilAbort(Some(started)));
    let running = r.spawn_call("pwd", never());
    started_seen.wait_for(|started| *started).await.unwrap();
    r.shells.dispose().await;
    assert_eq!(*r.shells.creating.borrow(), 0, "disposal awaited the pending creation");
    let result = running.await.unwrap();
    assert!(result.is_error);
    assert_eq!(text(&result), "Error: tool-bash-persistent disposed during shell creation");
    assert!(r.terminals.list(&r.owner).is_empty());
}

#[tokio::test]
async fn rejects_invalid_config_and_invalid_calls() {
    let r = rig(Dialect::Bash, json!({})).await;
    let blank = r.call(" ").await;
    assert!(text(&blank).contains("command must be a non-empty string"));
    assert_eq!(info(&blank), Some(("ToolArgsError".into(), "INVALID_ARGS".into())));
    let (_abort, signal) = watch::channel(true);
    assert!(r.call_with(&r.owner.clone(), "pwd", signal).await.is_error);
    assert_eq!(r.backend.count(), 0);
    for (config, message) in [
        (json!({"backendType": ""}), "tool-bash-persistent: backendType must be non-empty"),
        (json!({"timeoutMs": 0}), "tool-bash-persistent: timeoutMs must be a positive safe integer"),
        (json!({"timeoutMs": 1.5}), "tool-bash-persistent: timeoutMs must be a positive safe integer"),
        (json!({"maxOutputChars": 0}), "tool-bash-persistent: maxOutputChars must be a positive safe integer"),
        (json!({"description": " "}), "tool-bash-persistent: description must be non-empty"),
    ] {
        assert_eq!(resolve_config(Dialect::Bash, &config).unwrap_err(), message);
    }
    assert_eq!(
        resolve_config(Dialect::Pwsh, &json!({})).unwrap(),
        ResolvedConfig {
            backend_type: "shell".into(),
            timeout_ms: 300_000.0,
            max_output_chars: 16_000,
            description: Dialect::Pwsh.default_description().into(),
        }
    );
}

#[test]
fn wraps_commands_on_one_physical_line() {
    let marker = CommandMarkers {
        start: "__DSH_PERSISTENT_BASH_START_n__".into(),
        end: "__DSH_PERSISTENT_BASH_END_n:".into(),
    };
    assert_eq!(
        wrap_command(Dialect::Bash, "a='x'\\\r\nb", &marker),
        "printf '%s\\n' $'__DSH_PERSISTENT_BASH_START_n__'; eval -- $'a=\\'x\\'\\\\\\r\\nb'; __dsh_persistent_bash_status=$?; printf '%s%s\\n' $'__DSH_PERSISTENT_BASH_END_n:' \"$__dsh_persistent_bash_status\""
    );
    assert_eq!(quote_for_pwsh("a`b\"$c\r\n\u{1b}d"), "a``b`\"`$c`n`ed");
    assert_eq!(
        wrap_command(Dialect::Pwsh, "Write-Output \"$x\"", &marker),
        "Write-Output '__DSH_PERSISTENT_BASH_START_n__'; $LASTEXITCODE = $null; $__s = 1; try { Invoke-Expression \"Write-Output `\"`$x`\"\"; $__ok = $? } catch { $__ok = $false }; if ($null -ne $LASTEXITCODE) { $__s = [int]$LASTEXITCODE } else { $__s = if ($__ok) { 0 } else { 1 } }; Write-Output ('__DSH_PERSISTENT_BASH_END_n:' + $__s)"
    );
}

// ---------------------------------------------------------------------------
// tool-pwsh-persistent/tests/tools.spec.ts: the dialect's differences.

#[tokio::test]
async fn pwsh_registers_and_reuses_one_owner_shell_without_an_initialization_send() {
    let r = rig(Dialect::Pwsh, json!({"description": "deployment-specific persistent shell"})).await;
    assert_eq!(r.tool.definition().name, "pwsh");
    assert_eq!(r.tool.definition().description, "deployment-specific persistent shell");
    assert_eq!(r.text("Write-Output one").await, "hello from stub");
    assert_eq!(r.text("Write-Output two").await, "hello from stub");
    assert_eq!(r.backend.count(), 1);
    assert_eq!(r.session(0).sends(), 2);
    r.session(0).set_mode(Mode::Nonzero);
    assert_eq!(r.text("false").await, "[exit code: 7]");
}

#[tokio::test]
async fn pwsh_strips_the_echoed_wrapper_from_captured_output() {
    let r = rig(Dialect::Pwsh, json!({})).await;
    r.call("warm up").await;
    r.session(0).set_mode(Mode::WithEcho);
    let result = r.text("Write-Output hi").await;
    assert_eq!(result, "hello from stub");
    assert!(!result.contains("Invoke-Expression"));
}

#[tokio::test]
async fn pwsh_accepts_ascii_padded_completion_status() {
    for (tail, code) in [("0  \r\n", 0), ("7  \r\n", 7), ("0 \n", 0), ("7    \n", 7)] {
        let r = rig(Dialect::Pwsh, json!({})).await;
        r.call("warm up").await;
        let session = r.session(0);
        session.set_mode(Mode::StatusTail);
        session.state().status_chunks = vec![tail.into()];
        let result = r.call("padded completion").await;
        assert!(!result.is_error, "{tail:?}");
        let expected = if code == 0 { "kept  \ndsh> ".to_owned() } else { format!("kept  \ndsh> \n[exit code: {code}]") };
        assert_eq!(text(&result), expected, "{tail:?}");
        assert_eq!(session.sends(), 2);
    }
    for split in 0..5 {
        let r = rig(Dialect::Pwsh, json!({})).await;
        r.call("warm up").await;
        let session = r.session(0);
        session.set_mode(Mode::StatusTail);
        let tail = "7  \r\n";
        session.state().status_chunks = vec![tail[..split].into(), tail[split..].into()];
        assert_eq!(r.text("split completion").await, "kept  \ndsh> \n[exit code: 7]", "split {split}");
        let sent = session.state().sent.clone();
        assert_eq!(sent.len(), 3);
        assert_eq!(sent[2], (String::new(), false));
    }
    for tail in ["0\t\n", "0\u{a0}\n", "0\u{b}\n", "0  ", "0  \r", "0junk\n", " 0\n", "-1\n", "+1\n", "' + $__s)\n"] {
        let r = rig(Dialect::Pwsh, json!({})).await;
        r.call("warm up").await;
        let session = r.session(0);
        session.set_mode(Mode::StatusTail);
        session.state().status_chunks = vec![tail.into()];
        let result = r.call("invalid completion").await;
        assert!(result.is_error, "{tail:?}");
        assert!(text(&result).contains("stub send failed"));
        assert_eq!(session.sends(), 3);
    }
}

#[tokio::test]
async fn pwsh_reports_the_exit_path_after_an_echoed_send_and_times_out_without_a_status_marker() {
    let r = rig(Dialect::Pwsh, json!({"timeoutMs": 200})).await;
    r.call("warm up").await;
    let session = r.session(0);
    session.set_mode(Mode::ExitAfterSend);
    let result = r.text("exit").await;
    assert!(result.contains("[shell exited: code 9]"), "{result}");
    assert!(result.contains("next pwsh call starts from the workspace"));
    assert!(session.closed().contains(&"persistent pwsh shell exited".to_owned()));
    assert_eq!(r.text("Write-Output \"$PWD\"").await, "hello from stub");
    assert_eq!(r.backend.count(), 2);

    r.session(1).set_mode(Mode::WaitForAbort);
    let result = r.text("hang").await;
    assert!(result.contains("timed out after 0 seconds or experienced an OOM error"));
    assert!(result.contains("partial output"));
    assert!(!result.contains("[Command timed out or OOM]"));
    assert!(r.session(1).closed().contains(&"persistent pwsh command timed out".to_owned()));
}

#[test]
fn pwsh_status_digits_allow_only_ascii_space_padding() {
    assert_eq!(status_digits(Dialect::Pwsh, "7  \r\nrest"), Some("7"));
    assert_eq!(status_digits(Dialect::Bash, "7  \r\nrest"), None);
    assert_eq!(status_digits(Dialect::Bash, "12\r\n"), Some("12"));
    assert_eq!(status_digits(Dialect::Pwsh, "0\t\n"), None);
}
