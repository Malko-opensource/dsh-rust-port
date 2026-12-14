//! After tests/{session,backend,tools}.spec.ts of terminal-panel, over a scripted panel terminal.
use super::session::*;
use super::*;
use crate::plugin_host::registries::{AgentHandle, AgentStatusKind};
use crate::plugin_host::Context;
use crate::plugins::subprocess_terminal::{TerminalForeground, TerminalSignal};
use crate::plugins::terminal::{ReadRequest, SendRequest, SessionStatus, WaitReason};
use crate::plugins::terminal_controller::agent::AgentTerminalError;
use crate::plugins::terminal_controller::terminal::MarkedLines;
use crate::plugins::terminal_controller::types::{TerminalSandboxMode, TerminalShell};
use std::sync::Mutex;
use tokio::sync::watch;

struct Owner(&'static str);
impl AgentHandle for Owner {
    fn id(&self) -> String {
        "s1".into()
    }
    fn header(&self) -> Value {
        json!({ "origin": self.0 })
    }
    fn cwd(&self) -> String {
        "/".into()
    }
    fn context(&self) -> Context {
        unreachable!()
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

/// A scripted terminal: screen lines, a revision counter, a foreground answer and a write log.
struct Scripted {
    lines: Mutex<Vec<String>>,
    revision: watch::Sender<u64>,
    foreground: Mutex<Option<TerminalForeground>>,
    info: Mutex<WebTerminalInfo>,
    writes: Mutex<Vec<String>>,
    signals: Mutex<Vec<&'static str>>,
    /// Output a write produces.
    echo: Mutex<Vec<String>>,
}

impl Scripted {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            lines: Mutex::new(vec!["$ ".into()]),
            revision: watch::channel(0).0,
            foreground: Mutex::new(Some(TerminalForeground { process_group_id: 7, input_waiting: false })),
            info: Mutex::new(WebTerminalInfo {
                id: "t".into(),
                shell: TerminalShell { path: "/bin/bash".into(), name: "bash".into(), args: vec![] },
                title: "t".into(),
                cwd: "/w".into(),
                cols: 80,
                rows: 24,
                state: TerminalState::Running,
                exit_code: None,
                origin: TerminalParty::Agent,
                control: TerminalParty::Agent,
                sandbox_mode: Some(TerminalSandboxMode::WorkspaceWrite),
                error: None,
            }),
            writes: Mutex::default(),
            signals: Mutex::default(),
            echo: Mutex::default(),
        })
    }

    fn output(&self, lines: &[&str]) {
        let mut screen = self.lines.lock().unwrap();
        screen.pop();
        screen.extend(lines.iter().map(|line| line.to_string()));
        self.revision.send_modify(|revision| *revision += 1);
    }
}

struct Mark(Arc<Scripted>, usize);
impl PanelMark for Mark {
    fn lines(&self) -> Result<MarkedLines, AgentTerminalError> {
        let screen = self.0.lines.lock().unwrap();
        // renderLines trims each logical line's trailing cell padding.
        Ok(MarkedLines { lines: screen[self.1.min(screen.len())..].iter().map(|line| line.trim_end().to_string()).collect(), truncated: false })
    }
    fn dispose(&self) {}
}

struct Terminal(Arc<Scripted>);
impl PanelTerminal for Terminal {
    fn pid(&self) -> i64 {
        7
    }
    fn info(&self) -> WebTerminalInfo {
        self.0.info.lock().unwrap().clone()
    }
    fn revision(&self) -> u64 {
        *self.0.revision.borrow()
    }
    fn changed(&self, after: u64, mut signal: Signal) -> BoxFuture<'static, Result<u64, String>> {
        let mut revision = self.0.revision.subscribe();
        Box::pin(async move {
            tokio::select! {
                value = revision.wait_for(|value| *value > after) => Ok(*value.unwrap()),
                _ = abort_wait(&mut signal) => Err("aborted".into()),
            }
        })
    }
    fn drain(&self) -> BoxFuture<'static, ()> {
        Box::pin(async {})
    }
    fn write(&self, data: String) -> BoxFuture<'static, Result<(), TerminalFailure>> {
        if self.0.info.lock().unwrap().control != TerminalParty::Agent {
            return Box::pin(async { Err(TerminalFailure::Agent(AgentTerminalError::user_control())) });
        }
        self.0.writes.lock().unwrap().push(data);
        let echo: Vec<String> = self.0.echo.lock().unwrap().clone();
        if !echo.is_empty() {
            let lines: Vec<&str> = echo.iter().map(String::as_str).collect();
            self.0.output(&lines);
        }
        Box::pin(async { Ok(()) })
    }
    fn read(&self, request: TerminalScreenRequest) -> Result<TerminalScreenPage, AgentTerminalError> {
        let screen = self.0.lines.lock().unwrap();
        let text = screen.join("\n").trim_end().to_string();
        let _ = request;
        Ok(TerminalScreenPage { text, total_lines: screen.len() as f64, line_begin: 0.0, line_end: screen.len() as f64, truncated: false })
    }
    fn mark(&self) -> Result<Box<dyn PanelMark>, AgentTerminalError> {
        let at = self.0.lines.lock().unwrap().len().saturating_sub(1);
        Ok(Box::new(Mark(self.0.clone(), at)))
    }
    fn inspect_foreground(&self) -> BoxFuture<'static, Result<Option<TerminalForeground>, String>> {
        let foreground = *self.0.foreground.lock().unwrap();
        Box::pin(async move { Ok(foreground) })
    }
    fn signal(&self, signal: TerminalSignal) -> BoxFuture<'static, Result<i64, TerminalFailure>> {
        self.0.signals.lock().unwrap().push(signal.name());
        Box::pin(async { Ok(7) })
    }
    fn close(&self) -> BoxFuture<'static, Result<(), TerminalFailure>> {
        self.0.info.lock().unwrap().state = TerminalState::Exited;
        Box::pin(async { Ok(()) })
    }
}

fn run<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().enable_all().start_paused(true).build().unwrap().block_on(future)
}

fn policy(mode: TerminalSandboxMode, roots: &[&str]) -> SandboxPolicy {
    SandboxPolicy { mode, value: json!({ "mode": mode.as_str(), "workspaceRoot": "/w", "additionalWritableRoots": roots }) }
}

fn session(script: &Arc<Scripted>, current: Arc<Mutex<SandboxPolicy>>) -> PanelTerminalSession {
    let config = Config::from_value(&json!({})).unwrap();
    PanelTerminalSession::new(
        Arc::new(Terminal(script.clone())),
        "$".into(),
        PanelSendOptions {
            prompt_silence_ms: config.prompt_silence_ms,
            probe_interval_ms: config.probe_interval_ms,
            idle_silence_ms: config.idle_silence_ms,
            timeout_ms: config.timeout_ms,
            max_read_bytes: config.max_read_bytes,
        },
        PanelTerminalPolicy {
            launched: policy(TerminalSandboxMode::WorkspaceWrite, &["/a", "/b"]),
            current: Arc::new(move || current.lock().unwrap().clone()),
        },
    )
}

fn request(text: &str) -> SendRequest {
    SendRequest { text: text.into(), submit: true, signal: None }
}

#[test]
fn a_send_settles_on_the_shell_prompt_and_returns_its_output() {
    run(async {
        let script = Scripted::new();
        *script.echo.lock().unwrap() = vec!["$ ls".into(), "a.txt".into(), "$ ".into()];
        let current = Arc::new(Mutex::new(policy(TerminalSandboxMode::WorkspaceWrite, &["/b", "/a"])));
        let session = session(&script, current.clone());
        let send = session.start_send(request("ls")).ok().unwrap();
        assert_eq!(session.start_send(request("x")).err().unwrap().code.as_deref(), Some("SEND_ACTIVE"));
        let result = send.done().await.unwrap();
        assert_eq!(result.wait_reason, WaitReason::StdinRead);
        assert_eq!(result.viewport, "$ ls\na.txt\n$");
        assert_eq!(result.session_status, SessionStatus::Running);
        assert_eq!(script.writes.lock().unwrap().as_slice(), ["ls\r"]);
        // A foreground program that never waits for input ends by silence.
        *script.foreground.lock().unwrap() = Some(TerminalForeground { process_group_id: 99, input_waiting: false });
        script.echo.lock().unwrap().clear();
        let result = session.start_send(request("make")).ok().unwrap().done().await.unwrap();
        assert_eq!(result.wait_reason, WaitReason::InferredIdle);
        // A sandbox change refuses input; a takeover refuses it with the takeover text.
        *current.lock().unwrap() = policy(TerminalSandboxMode::ReadOnly, &["/a", "/b"]);
        assert_eq!(session.start_send(request("x")).err().unwrap().message, POLICY_CHANGED);
        *current.lock().unwrap() = policy(TerminalSandboxMode::WorkspaceWrite, &["/a", "/b"]);
        script.info.lock().unwrap().control = TerminalParty::User;
        assert_eq!(session.start_send(request("x")).err().unwrap().message, TAKEN_OVER);
        assert_eq!(session.signal("SIGINT").await.unwrap(), 7);
        assert_eq!(session.read(ReadRequest { offset: Some(-1.0), count: None }).unwrap_err().message, "PTY read offset must be a non-negative safe integer");
        session.close("done").await.unwrap();
        assert_eq!(session.start_send(request("x")).err().unwrap().message, "PTY session is closing");
    });
}

#[test]
fn cancel_after_the_write_interrupts_the_foreground() {
    run(async {
        let script = Scripted::new();
        *script.foreground.lock().unwrap() = Some(TerminalForeground { process_group_id: 99, input_waiting: false });
        let session = session(&script, Arc::new(Mutex::new(policy(TerminalSandboxMode::WorkspaceWrite, &["/a", "/b"]))));
        let send = session.start_send(request("sleep 9")).ok().unwrap();
        tokio::time::sleep(Duration::from_millis(10)).await;
        assert!(send.cancel());
        tokio::task::yield_now().await;
        assert_eq!(script.signals.lock().unwrap().as_slice(), ["SIGINT"]);
        script.info.lock().unwrap().state = TerminalState::Exited;
        script.output(&["^C", ""]);
        let result = send.done().await.unwrap();
        assert_eq!(result.wait_reason, WaitReason::SessionExit);
        assert!(!send.cancel());
    });
}

#[test]
fn startup_waits_for_the_prompt_and_refuses_subagents() {
    run(async {
        let script = Scripted::new();
        let config = Config::from_value(&json!({})).unwrap();
        let (_keep, signal) = watch::channel(false);
        let motd = startup(&Terminal(script.clone()), &config, &signal).await.unwrap();
        assert_eq!(motd, "$");
        let opened = script.clone();
        let backend = PanelTerminalBackend::new(
            config,
            Arc::new(move |_, request: AgentTerminalRequest, _| {
                assert_eq!(request.title, "pty-1");
                assert_eq!(request.env, vec![("PAGER".to_string(), "cat".to_string()), ("GIT_PAGER".into(), "cat".into())]);
                let terminal: Arc<dyn PanelTerminal> = Arc::new(Terminal(opened.clone()));
                Box::pin(async move { Ok(terminal) })
            }),
            Arc::new(|_| policy(TerminalSandboxMode::WorkspaceWrite, &[])),
        );
        let spec = |origin: &'static str| BackendSpawnSpec {
            session_id: "pty-1".into(),
            owner: Arc::new(Owner(origin)),
            r#type: "shell".into(),
            name: None,
            cwd: None,
            signal: signal.clone(),
        };
        assert_eq!(backend.spawn(spec("subagent")).await.err().unwrap().message, SUBAGENT_REFUSAL);
        let session = backend.spawn(spec("user")).await.ok().unwrap();
        assert_eq!((session.motd().as_str(), session.pid()), ("$", Some(7)));
        // A shell that exits during startup fails the spawn and is closed.
        script.info.lock().unwrap().state = TerminalState::Exited;
        assert_eq!(backend.spawn(spec("user")).await.err().unwrap().message, "The terminal shell exited during startup");
    });
}

#[test]
fn config_and_rendering_follow_the_original() {
    assert_eq!(Config::from_value(&json!({"promptSilenceMs": 5000})).unwrap_err(), "terminal-panel: promptSilenceMs must not exceed idleSilenceMs");
    assert_eq!(Config::from_value(&json!({"idleSilenceMs": 40000})).unwrap_err(), "terminal-panel: idleSilenceMs must not exceed timeoutMs");
    assert_eq!(Config::from_value(&json!({"startupSilenceMs": 20000})).unwrap_err(), "terminal-panel: startupSilenceMs must not exceed startupTimeoutMs");
    assert!(Config::from_value(&json!({"maxReadBytes": 63})).is_err());
    assert!(Config::from_value(&json!({})).unwrap().read_user_terminals);
    assert_eq!(render_user_terminals(&[]), "(no user terminals)");
    assert_eq!(
        render_user_terminals(&[UserTerminal { id: "a".into(), title: "zsh".into(), cwd: "/w".into(), running: "yes" }]),
        "a · zsh · /w · command running: yes"
    );
    let page = TerminalScreenPage { text: String::new(), total_lines: 0.0, line_begin: 0.0, line_end: 0.0, truncated: false };
    assert_eq!(render_user_screen(&page, 1000.0), "(empty screen)\n[lines: 0-0 of 0]");
    let short = TerminalScreenPage { text: "ab".into(), total_lines: 1.0, line_begin: 0.0, line_end: 1.0, truncated: true };
    assert_eq!(render_user_screen(&short, 1000.0), "ab\n[lines: 0-1 of 1]\n[output truncated]");
    let long = TerminalScreenPage { text: "x".repeat(100), total_lines: 1.0, line_begin: 0.0, line_end: 1.0, truncated: true };
    let rendered = render_user_screen(&long, 64.0);
    assert!(rendered.ends_with("\n[lines: 0-1 of 1]\n[output truncated]") && rendered.len() <= 64, "{rendered:?}");
    assert!(same_policy(&policy(TerminalSandboxMode::ReadOnly, &["/b", "/a"]), &policy(TerminalSandboxMode::ReadOnly, &["/a", "/b"])));
    assert!(!same_policy(&policy(TerminalSandboxMode::ReadOnly, &["/a"]), &policy(TerminalSandboxMode::ReadOnly, &["/a", "/b"])));
}
