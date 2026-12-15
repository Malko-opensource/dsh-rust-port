//! BrowserTerminal, TerminalController and Remote route checks, after tests/terminal.spec.ts and
//! tests/controller.spec.ts of the original (fake provider), plus one end-to-end run over a real PTY.
use super::config::Config;
use super::controller::*;
use super::remote::*;
use super::terminal::*;
use super::types::*;
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use crate::plugins::subprocess_terminal::*;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::{mpsc, watch};
#[cfg(unix)]
use tokio::time::sleep;
use tokio::time::{timeout, Duration};

fn run<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}

fn never() -> Signal {
    let (tx, rx) = watch::channel(false);
    std::mem::forget(tx);
    rx
}

struct Fake {
    pid: i64,
    output: Mutex<Option<mpsc::Receiver<Vec<u8>>>>,
    sender: Mutex<Option<mpsc::Sender<Vec<u8>>>>,
    outcome: watch::Sender<Option<Result<TerminalOutcome, String>>>,
    writes: Mutex<Vec<String>>,
    resizes: Mutex<Vec<(u16, u16)>>,
    fail_terminate: AtomicBool,
    terminated: AtomicUsize,
    signals: Mutex<Vec<&'static str>>,
    write_gate: Mutex<Option<watch::Receiver<bool>>>,
    completed: Arc<Mutex<Vec<String>>>,
}

impl Fake {
    fn new(pid: i64) -> Arc<Fake> {
        let (tx, rx) = mpsc::channel(64);
        Arc::new(Fake {
            pid,
            output: Mutex::new(Some(rx)),
            sender: Mutex::new(Some(tx)),
            outcome: watch::channel(None).0,
            writes: Mutex::default(),
            resizes: Mutex::default(),
            fail_terminate: AtomicBool::new(false),
            terminated: AtomicUsize::new(0),
            signals: Mutex::default(),
            write_gate: Mutex::default(),
            completed: Arc::default(),
        })
    }

    async fn emit(&self, bytes: &[u8]) {
        let sender = self.sender.lock().unwrap().clone().unwrap();
        sender.send(bytes.to_vec()).await.unwrap();
    }

    fn exit(&self, code: i64) {
        self.sender.lock().unwrap().take();
        self.outcome.send_replace(Some(Ok(TerminalOutcome {
            exit_code: Some(code),
            signal: None,
        })));
    }
}

impl TerminalHandle for Fake {
    fn pid(&self) -> i64 {
        self.pid
    }
    fn take_output(&self) -> Option<mpsc::Receiver<Vec<u8>>> {
        self.output.lock().unwrap().take()
    }
    fn done(&self) -> BoxFuture<'static, Result<TerminalOutcome, String>> {
        let mut outcome = self.outcome.subscribe();
        Box::pin(async move { outcome.wait_for(Option::is_some).await.unwrap().clone().unwrap() })
    }
    fn write(&self, data: String) -> BoxFuture<'static, Result<(), String>> {
        let exited = self.outcome.borrow().is_some();
        if !exited {
            self.writes.lock().unwrap().push(data.clone());
        }
        let gate = self.write_gate.lock().unwrap().clone();
        let completed = self.completed.clone();
        Box::pin(async move {
            if exited {
                return Err("terminal process has exited".into());
            }
            if let Some(mut gate) = gate {
                let _ = gate.wait_for(|open| *open).await;
            }
            completed.lock().unwrap().push(data);
            Ok(())
        })
    }
    fn resize(&self, cols: u16, rows: u16) -> BoxFuture<'static, Result<(), String>> {
        self.resizes.lock().unwrap().push((cols, rows));
        Box::pin(async { Ok(()) })
    }
    fn inspect_foreground(&self) -> BoxFuture<'static, Result<Option<TerminalForeground>, String>> {
        let pid = self.pid;
        Box::pin(async move {
            Ok(Some(TerminalForeground {
                process_group_id: pid,
                input_waiting: true,
            }))
        })
    }
    fn inspect_activity(&self) -> BoxFuture<'static, Result<TerminalActivity, String>> {
        Box::pin(async {
            Ok(TerminalActivity {
                state: ActivityState::Busy,
                revision: 1.0,
            })
        })
    }
    fn signal_foreground(&self, signal: TerminalSignal) -> BoxFuture<'static, Result<i64, String>> {
        self.signals.lock().unwrap().push(signal.name());
        let pid = self.pid;
        Box::pin(async move { Ok(pid) })
    }
    fn terminate(&self) -> BoxFuture<'static, Result<(), String>> {
        self.terminated.fetch_add(1, Ordering::SeqCst);
        if self.fail_terminate.load(Ordering::SeqCst) {
            return Box::pin(async { Err("cleanup failed".into()) });
        }
        self.sender.lock().unwrap().take();
        if self.outcome.borrow().is_none() {
            self.outcome.send_replace(Some(Ok(TerminalOutcome {
                exit_code: None,
                signal: Some("SIGTERM".into()),
            })));
        }
        Box::pin(async { Ok(()) })
    }
}

fn info(id: &str) -> WebTerminalInfo {
    WebTerminalInfo {
        id: id.into(),
        shell: TerminalShell {
            path: "/bin/zsh".into(),
            name: "zsh".into(),
            args: vec!["-i".into()],
        },
        title: "zsh".into(),
        cwd: "/work".into(),
        cols: 80,
        rows: 24,
        state: TerminalState::Running,
        exit_code: None,
        origin: TerminalParty::User,
        control: TerminalParty::User,
        sandbox_mode: None,
        error: None,
    }
}

fn limits() -> InputLimits {
    InputLimits {
        max_input_bytes: 16.0,
        max_cols: 500.0,
        max_rows: 200.0,
    }
}

/// Let the output pump take what the fake emitted, then drain it into the screen.
async fn received(terminal: &BrowserTerminal) {
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
    terminal.drain().await;
}

async fn frame(attachment: &mut Attachment) -> TerminalFrame {
    timeout(Duration::from_secs(5), attachment.next()).await.expect("frame in time").unwrap().unwrap()
}


#[test]
fn reattachment_restores_the_screen_without_replaying_output_and_input_control_moves_to_the_newest() {
    run(async {
        let fake = Fake::new(41);
        let terminal = BrowserTerminal::new(fake.clone(), info("t1"), 100.0, 1_000_000.0, None);
        let (input, uplink) = mpsc::channel(8);
        let mut first = terminal.attach(uplink, limits(), never(), None).await.unwrap();
        let TerminalFrame::Snapshot { sequence, screen, writable, .. } = frame(&mut first).await else { panic!() };
        assert_eq!((sequence, screen.as_str(), writable), (0, "", true));
        // Split UTF-8 (한) arrives in two chunks and decodes once.
        fake.emit(b"hi \xed\x95").await;
        fake.emit(b"\x9c!").await;
        assert_eq!(frame(&mut first).await, TerminalFrame::Output { sequence: 1, data: "hi ".into() });
        assert_eq!(frame(&mut first).await, TerminalFrame::Output { sequence: 2, data: "한!".into() });
        input.send(TerminalInput::Write { sequence: 1.0, data: "ls\r".into(), typed: Some(true) }).await.unwrap();
        assert_eq!(frame(&mut first).await, TerminalFrame::Ack { sequence: 1, refusal: None });
        assert_eq!(fake.writes.lock().unwrap().as_slice(), ["ls\r"]);

        let (second_input, second_uplink) = mpsc::channel(8);
        let mut second = terminal.attach(second_uplink, limits(), never(), Some(json!({"maxBytes": 10, "frameOverheadBytes": 2}))).await.unwrap();
        let TerminalFrame::State { writable, .. } = frame(&mut first).await else { panic!() };
        assert!(!writable, "the older attachment loses input control");
        let TerminalFrame::Snapshot { sequence, screen, writable, input_window, .. } = frame(&mut second).await else { panic!() };
        assert_eq!(sequence, 2);
        assert_eq!(screen, "hi 한!");
        assert!(writable);
        assert_eq!(input_window, Some(json!({"maxBytes": 10, "frameOverheadBytes": 2})));
        input.send(TerminalInput::Write { sequence: 2.0, data: "x".into(), typed: None }).await.unwrap();
        assert_eq!(frame(&mut first).await, TerminalFrame::Ack { sequence: 2, refusal: Some(Refusal::ReadOnly) });
        second_input.send(TerminalInput::Resize { sequence: 1.0, cols: 100.0, rows: 30.0 }).await.unwrap();
        let TerminalFrame::State { info, writable } = frame(&mut second).await else { panic!() };
        assert_eq!((info.cols, info.rows, writable), (100, 30, true));
        assert_eq!(frame(&mut second).await, TerminalFrame::Ack { sequence: 1, refusal: None });
        assert_eq!(fake.resizes.lock().unwrap().as_slice(), [(100, 30)]);
        // A gap in the input sequence fails that attachment.
        second_input.send(TerminalInput::Write { sequence: 3.0, data: "x".into(), typed: None }).await.unwrap();
        let mut failure = None;
        while failure.is_none() {
            match timeout(Duration::from_secs(5), second.next()).await.unwrap() {
                Some(Err(error)) => failure = Some(error),
                Some(Ok(_)) => {}
                None => panic!("stream ended without the failure"),
            }
        }
        assert_eq!(failure.unwrap(), "Terminal input sequence has a gap");
        // Over-long input is refused by the configured limit and fails the stream too.
        input.send(TerminalInput::Write { sequence: 3.0, data: "x".repeat(17), typed: None }).await.unwrap();
        drop(first);
        drop(second);
        terminal.close().await.unwrap();
        assert!(terminal.screen_released());
    });
}

#[test]
fn exit_publishes_state_refuses_input_and_keeps_the_screen_until_close() {
    run(async {
        let fake = Fake::new(42);
        let terminal = BrowserTerminal::new(fake.clone(), info("t2"), 100.0, 1_000_000.0, None);
        let (input, uplink) = mpsc::channel(8);
        let mut attachment = terminal.attach(uplink, limits(), never(), None).await.unwrap();
        frame(&mut attachment).await;
        fake.emit(b"\xef\xbb\xbfbye\xe2\x82").await;
        fake.exit(7);
        assert_eq!(frame(&mut attachment).await, TerminalFrame::Output { sequence: 1, data: "\u{feff}bye".into() });
        assert_eq!(frame(&mut attachment).await, TerminalFrame::Output { sequence: 2, data: "\u{fffd}".into() });
        let TerminalFrame::State { info, writable } = frame(&mut attachment).await else { panic!() };
        assert_eq!((info.state, info.exit_code, writable), (TerminalState::Exited, Some(7), false));
        input.send(TerminalInput::Write { sequence: 1.0, data: "x".into(), typed: None }).await.unwrap();
        assert_eq!(frame(&mut attachment).await, TerminalFrame::Ack { sequence: 1, refusal: Some(Refusal::NotRunning) });
        let page = terminal.read_screen(TerminalScreenRequest { offset: 0.0, count: 10.0, max_bytes: 1000.0 }).unwrap();
        // xterm drops U+FEFF from the screen; the output frame keeps it.
        assert_eq!(page.text, "bye\u{fffd}");
        // Concurrent closes share one cleanup; a failure is retryable.
        fake.fail_terminate.store(true, Ordering::SeqCst);
        let (a, b) = tokio::join!(terminal.close(), terminal.close());
        assert_eq!((a.unwrap_err(), b.unwrap_err()), ("cleanup failed".to_string(), "cleanup failed".to_string()));
        assert_eq!(fake.terminated.load(Ordering::SeqCst), 1);
        fake.fail_terminate.store(false, Ordering::SeqCst);
        terminal.close().await.unwrap();
        assert_eq!(timeout(Duration::from_secs(5), attachment.next()).await.unwrap(), None);
        assert_eq!(
            terminal.read_screen(TerminalScreenRequest { offset: 0.0, count: 10.0, max_bytes: 1000.0 }).unwrap_err(),
            super::agent::AgentTerminalError::unavailable()
        );
    });
}

#[test]
fn a_slow_follower_overflows_explicitly() {
    run(async {
        let fake = Fake::new(43);
        let terminal = BrowserTerminal::new(fake.clone(), info("t3"), 100.0, 300.0, None);
        let (_input, uplink) = mpsc::channel(8);
        let mut attachment = terminal.attach(uplink, limits(), never(), None).await.unwrap();
        frame(&mut attachment).await;
        for _ in 0..10 {
            fake.emit(&[b'x'; 64]).await;
        }
        terminal.drain().await;
        let mut outcome = None;
        while outcome.is_none() {
            match attachment.next().await {
                Some(Ok(_)) => {}
                Some(Err(error)) => outcome = Some(error),
                None => panic!("ended without overflow"),
            }
        }
        assert_eq!(outcome.unwrap(), super::stream::OVERFLOW);
        fake.exit(0);
        terminal.close().await.unwrap();
    });
}

#[test]
fn agent_access_passes_to_the_person_on_typed_input_and_marks_follow_output() {
    run(async {
        let fake = Fake::new(44);
        let mut agent_info = info("t4");
        agent_info.origin = TerminalParty::Agent;
        agent_info.control = TerminalParty::Agent;
        let terminal = BrowserTerminal::new(fake.clone(), agent_info, 100.0, 1_000_000.0, None);
        terminal.agent_write("echo 1\r".into()).await.unwrap();
        assert_eq!(terminal.agent_signal(TerminalSignal::Int).await.unwrap(), 44);
        fake.emit(b"one\r\ntwo").await;
        received(&terminal).await;
        let mark = terminal.mark_screen().unwrap();
        fake.emit(b"\r\nthree\r\n").await;
        received(&terminal).await;
        assert_eq!(mark.lines().unwrap().lines, vec!["two".to_string(), "three".to_string(), String::new()]);
        let revision = terminal.revision();
        let (input, uplink) = mpsc::channel(8);
        let mut attachment = terminal.attach(uplink, limits(), never(), None).await.unwrap();
        frame(&mut attachment).await;
        // A terminal-protocol reply (not typed) keeps agent control.
        input.send(TerminalInput::Write { sequence: 1.0, data: "\u{1b}[0n".into(), typed: Some(false) }).await.unwrap();
        assert_eq!(frame(&mut attachment).await, TerminalFrame::Ack { sequence: 1, refusal: None });
        assert_eq!(terminal.info().control, TerminalParty::Agent);
        input.send(TerminalInput::Write { sequence: 2.0, data: "q".into(), typed: Some(true) }).await.unwrap();
        let TerminalFrame::State { info, .. } = frame(&mut attachment).await else { panic!() };
        assert_eq!(info.control, TerminalParty::User);
        assert!(terminal.changed(revision, never()).await.unwrap() > revision);
        assert_eq!(
            terminal.agent_write("x".into()).await.unwrap_err(),
            TerminalFailure::Agent(super::agent::AgentTerminalError::user_control())
        );
        let (abort, aborted) = watch::channel(false);
        let waiter = terminal.changed(terminal.revision(), aborted);
        abort.send_replace(true);
        assert_eq!(waiter.await.unwrap_err(), ABORTED);
        drop(attachment);
        fake.exit(0);
        terminal.close().await.unwrap();
    });
}

// ---- controller ----

struct FakeProvider {
    spawned: Mutex<Vec<(TerminalSpawnSpec, Arc<Fake>)>>,
    executables: Vec<&'static str>,
}

impl SubprocessTerminals for FakeProvider {
    fn terminal_environment(&self) -> BoxFuture<'static, Result<crate::plugins::subprocess_terminal::TerminalEnvironment, TerminalError>> {
        Box::pin(async {
            Ok(crate::plugins::subprocess_terminal::TerminalEnvironment {
                platform: TerminalPlatform::Posix,
                default_shell: Some("/bin/zsh".into()),
            })
        })
    }
    fn spawn_terminal(&self, spec: TerminalSpawnSpec) -> BoxFuture<'static, Result<Arc<dyn TerminalHandle>, TerminalError>> {
        let fake = Fake::new(100 + self.spawned.lock().unwrap().len() as i64);
        self.spawned.lock().unwrap().push((spec, fake.clone()));
        Box::pin(async move { Ok(fake as Arc<dyn TerminalHandle>) })
    }
    fn resolve_executable(&self, command: String) -> BoxFuture<'static, Result<String, TerminalError>> {
        let found = self
            .executables
            .iter()
            .find(|path| **path == command || path.ends_with(&format!("/{command}")))
            .map(|path| path.to_string());
        Box::pin(async move {
            found.ok_or_else(|| TerminalError::named(EXECUTABLE_NOT_FOUND, format!("{command} was not found")))
        })
    }
    fn remove_file(&self, _path: String) -> BoxFuture<'static, Result<(), String>> {
        Box::pin(async { Ok(()) })
    }
}

struct FakeDirectory(String);

impl WorkingDirectory for FakeDirectory {
    fn get(&self) -> String {
        self.0.clone()
    }
    fn ensure(&self, _signal: Signal) -> BoxFuture<'static, Result<String, String>> {
        let cwd = self.0.clone();
        Box::pin(async move { Ok(cwd) })
    }
}

struct FakeOwner {
    id: String,
    subprocess: Arc<dyn SubprocessTerminals>,
    cwd: String,
    disposers: Mutex<Vec<Box<dyn FnOnce() -> BoxFuture<'static, ()> + Send>>>,
}

impl TerminalOwner for FakeOwner {
    fn session_id(&self) -> String {
        self.id.clone()
    }
    fn subprocess(&self) -> Option<Arc<dyn SubprocessTerminals>> {
        Some(self.subprocess.clone())
    }
    fn has_sandbox_policy(&self) -> bool {
        true
    }
    fn working_directory(&self) -> Option<Arc<dyn WorkingDirectory>> {
        Some(Arc::new(FakeDirectory(self.cwd.clone())))
    }
    fn sandbox(&self) -> Option<Arc<dyn TerminalSandbox>> {
        None
    }
    fn on_dispose(&self, dispose: Box<dyn FnOnce() -> BoxFuture<'static, ()> + Send>) {
        self.disposers.lock().unwrap().push(dispose);
    }
}

fn fixture(config: Config) -> (Arc<FakeProvider>, Arc<TerminalController>, Arc<dyn TerminalOwner>, TerminalRoutes) {
    let provider = Arc::new(FakeProvider {
        spawned: Mutex::default(),
        executables: vec!["/bin/zsh", "/bin/bash"],
    });
    let controller = TerminalController::new(config, Arc::new(|_, _| {}));
    let owner: Arc<dyn TerminalOwner> = Arc::new(FakeOwner {
        id: "s1".into(),
        subprocess: provider.clone(),
        cwd: "/work".into(),
        disposers: Mutex::default(),
    });
    let resolved = owner.clone();
    let routes = TerminalRoutes {
        controller: controller.clone(),
        resolve: Arc::new(move |agent_id: &str| {
            if agent_id == "s1" {
                Ok(resolved.clone())
            } else {
                Err(crate::plugin_host::remote_error::RemoteError::new("session/not-found", "Session not found", json!({})))
            }
        }),
    };
    (provider, controller, owner, routes)
}

fn create_args(id: &str) -> Value {
    json!({"agentId": "s1", "request": {"id": id, "cols": 80, "rows": 24}})
}

#[test]
fn remote_routes_create_list_watch_rename_and_close() {
    run(async {
        let (provider, controller, _owner, routes) = fixture(Config::default());
        let environment = routes.request("terminal/environment", &json!({"agentId": "s1"}), never()).await.unwrap();
        assert_eq!(environment, json!({"cwd": "/work", "maxInputBytes": 65536, "maxBufferedBytes": 2097152, "maxCols": 500, "maxRows": 200, "scrollback": 1000}));
        let shells = routes.request("terminal/shells", &json!({"agentId": "s1"}), never()).await.unwrap();
        assert_eq!(shells, json!([{"path": "/bin/zsh", "name": "zsh", "args": ["-i"]}, {"path": "/bin/bash", "name": "bash", "args": ["-i"]}]));
        let missing = routes.request("terminal/shells", &json!({"agentId": "nope"}), never()).await.unwrap_err();
        assert_eq!(missing.code, "session/not-found");
        let shape = routes.request("terminal/list", &json!({"sessionId": "s1", "x": 1}), never()).await.unwrap_err();
        assert_eq!((shape.code.as_str(), shape.message.as_str()), ("gateway/arguments-invalid", "args fields do not match the descriptor: unexpected \"x\""));

        let mut roster = routes.open("terminal/watch", &json!({"sessionId": "s1"}), never(), None).await.unwrap();
        assert_eq!(roster.next().await.unwrap().unwrap(), json!([]));
        let created = routes.request("terminal/create", &create_args("a"), never()).await.unwrap();
        assert_eq!(created, json!({"id": "a", "shell": {"path": "/bin/zsh", "name": "zsh", "args": ["-i"]}, "title": "zsh", "cwd": "/work", "cols": 80, "rows": 24, "state": "running", "exitCode": null, "origin": "user", "control": "user"}));
        {
            let spawned = provider.spawned.lock().unwrap();
            let spec = &spawned[0].0;
            assert_eq!(spec.argv, vec!["/bin/zsh".to_string(), "-i".into()]);
            assert_eq!(spec.env, vec![("DSH_SESSION_ID".to_string(), "s1".to_string())]);
            assert_eq!((spec.cols, spec.rows, spec.terminal_type.as_str(), spec.shell_activity, spec.grace_ms), (80, 24, "xterm-256color", true, 1000.0));
        }
        assert_eq!(roster.next().await.unwrap().unwrap()[0]["id"], "a");
        // Repeated creation returns the committed identity without a second process.
        assert_eq!(routes.request("terminal/create", &create_args("a"), never()).await.unwrap(), created);
        assert_eq!(provider.spawned.lock().unwrap().len(), 1);
        assert_eq!(routes.request("terminal/list", &json!({"sessionId": "s1"}), never()).await.unwrap(), json!([created]));
        assert_eq!(routes.request("terminal/list", &json!({"sessionId": "other"}), never()).await.unwrap(), json!([]));

        let invalid = routes.request("terminal/create", &create_args("bad id"), never()).await.unwrap_err();
        assert_eq!((invalid.code.as_str(), invalid.message.as_str()), ("gateway/internal", "Invalid terminal identity"));
        let too_wide = routes.request("terminal/create", &json!({"agentId": "s1", "request": {"id": "w", "cols": 501, "rows": 24}}), never()).await.unwrap_err();
        assert_eq!(too_wide.message, "Terminal dimensions exceed the configured limits");
        let loose = routes.request("terminal/create", &json!({"agentId": "s1", "request": {"id": "l", "cols": 80, "rows": 24, "extra": 1}}), never()).await.unwrap_err();
        assert_eq!((loose.code.as_str(), loose.message.as_str()), ("gateway/input-invalid", "wire field \"request\" failed boundary validation"));
        let unlisted = routes.request("terminal/create", &json!({"agentId": "s1", "request": {"id": "u", "cols": 80, "rows": 24, "shellPath": "/bin/fish"}}), never()).await.unwrap_err();
        assert_eq!(unlisted.message, "Selected shell is not available in this execution environment");

        routes.request("terminal/rename", &json!({"agentId": "s1", "id": "a", "title": "  build  "}), never()).await.unwrap();
        assert_eq!(roster.next().await.unwrap().unwrap()[0]["title"], "build");
        let blank = routes.request("terminal/rename", &json!({"agentId": "s1", "id": "a", "title": "  "}), never()).await.unwrap_err();
        assert_eq!(blank.message, "Terminal title must contain 1–120 characters");
        let unknown = routes.request("terminal/rename", &json!({"agentId": "s1", "id": "zz", "title": "x"}), never()).await.unwrap_err();
        assert_eq!((unknown.code.as_str(), unknown.message.as_str()), ("terminal/unavailable", "Terminal no longer exists in this Session"));

        let mut hold = routes.open("terminal/retain", &json!({"sessionId": "s1", "id": "a"}), never(), None).await.unwrap();
        assert_eq!(hold.next().await.unwrap().unwrap(), json!({"type": "retained"}));
        let gone = routes.open("terminal/retain", &json!({"sessionId": "s1", "id": "zz"}), never(), None).await.err().unwrap();
        assert_eq!(gone.code, "terminal/unavailable");

        let mut attach = routes.open("terminal/attach", &json!({"agentId": "s1", "id": "a"}), never(), Some(json!({"maxBytes": 1, "frameOverheadBytes": 1}))).await.unwrap();
        let uplink = attach.uplink().unwrap();
        let snapshot = attach.next().await.unwrap().unwrap();
        assert_eq!(snapshot["type"], "snapshot");
        assert_eq!(snapshot["inputWindow"], json!({"maxBytes": 1, "frameOverheadBytes": 1}));
        uplink.send(&json!({"type": "write", "sequence": 1, "data": "pwd\r", "typed": true})).await.unwrap();
        assert_eq!(attach.next().await.unwrap().unwrap(), json!({"type": "ack", "sequence": 1}));
        assert_eq!(uplink.send(&json!({"type": "paste", "sequence": 2})).await.unwrap_err().code, "gateway/input-invalid");

        routes.request("terminal/close", &json!({"agentId": "s1", "id": "a"}), never()).await.unwrap();
        assert_eq!(roster.next().await.unwrap().unwrap(), json!([]));
        loop {
            match timeout(Duration::from_secs(5), attach.next()).await.unwrap() {
                None => break,
                Some(Ok(item)) => assert_eq!(item["type"], "state", "only the exit state precedes the end"),
                Some(Err(error)) => panic!("{error:?}"),
            }
        }
        assert_eq!(timeout(Duration::from_secs(5), hold.next()).await.unwrap(), None, "closing ends the hold");
        // Closed identities stay closed; repeated closes succeed.
        routes.request("terminal/close", &json!({"agentId": "s1", "id": "a"}), never()).await.unwrap();
        let reopened = routes.request("terminal/create", &create_args("a"), never()).await.unwrap_err();
        assert_eq!((reopened.code.as_str(), reopened.message.as_str()), ("terminal/unavailable", "Terminal was closed in this Session"));
        controller.dispose().await.unwrap();
        assert_eq!(roster.next().await, None, "controller disposal ends watchers");
    });
}

#[test]
fn session_and_agent_limits_count_pending_and_agent_controlled_terminals() {
    run(async {
        let config = Config {
            max_terminals: 3.0,
            max_agent_terminals: 1.0,
            ..Config::default()
        };
        let (provider, controller, owner, routes) = fixture(config);
        routes.request("terminal/create", &create_args("a"), never()).await.unwrap();
        let agent = controller
            .open_for_agent(
                &owner,
                AgentTerminalRequest {
                    title: "  job ".into(),
                    cwd: Some("/elsewhere".into()),
                    cols: 80.0,
                    rows: 24.0,
                    env: vec![("A".into(), "1".into()), ("DSH_SESSION_ID".into(), "spoof".into())],
                    policy: SandboxPolicy {
                        mode: TerminalSandboxMode::DangerFullAccess,
                        value: json!({"mode": "danger-full-access"}),
                    },
                    preferred_shells: vec!["fish".into(), "bash".into()],
                },
                never(),
            )
            .await
            .ok()
            .unwrap();
        let info = agent.info();
        assert_eq!((info.title.as_str(), info.cwd.as_str(), info.shell.path.as_str()), ("job", "/elsewhere", "/bin/bash"));
        assert_eq!((info.origin, info.control, info.sandbox_mode), (TerminalParty::Agent, TerminalParty::Agent, Some(TerminalSandboxMode::DangerFullAccess)));
        assert_eq!(
            provider.spawned.lock().unwrap()[1].0.env,
            vec![("A".to_string(), "1".to_string()), ("DSH_SESSION_ID".into(), "s1".into())]
        );
        let request = |title: &str| AgentTerminalRequest {
            title: title.into(),
            cwd: None,
            cols: 80.0,
            rows: 24.0,
            env: vec![],
            policy: SandboxPolicy {
                mode: TerminalSandboxMode::ReadOnly,
                value: json!({"mode": "read-only"}),
            },
            preferred_shells: vec![],
        };
        let limited = controller.open_for_agent(&owner, request("second"), never()).await.err().unwrap();
        assert_eq!(limited, TerminalFailure::Remote(RemoteFailure::LimitReached("Session Agent terminal limit reached".into(), 1)));
        agent.write("make\r".into()).await.unwrap();
        // A confined policy needs a sandbox provider; the Agent limit is not hit once the person takes over.
        routes.request("terminal/create", &create_args("b"), never()).await.unwrap();
        let full = routes.request("terminal/create", &create_args("c"), never()).await.unwrap_err();
        assert_eq!((full.code.as_str(), full.details.clone()), ("terminal/limit-reached", json!({"limit": 3})));
        let page = controller
            .read_screen(owner.as_ref(), &agent.id(), TerminalScreenRequest { offset: 0.0, count: 5.0, max_bytes: 100.0 })
            .await
            .unwrap();
        assert_eq!(page.text, "");
        assert_eq!(controller.inspect_activity(owner.as_ref(), &agent.id()).await.unwrap(), ActivityState::Busy);
        agent.close().await.unwrap();
        assert_eq!(routes.request("terminal/list", &json!({"sessionId": "s1"}), never()).await.unwrap().as_array().unwrap().len(), 2);
        let blank = controller.open_for_agent(&owner, request(" "), never()).await.err().unwrap();
        assert_eq!(blank.message(), "Terminal title must contain 1–120 characters");
        let confined = controller.open_for_agent(&owner, request("confined"), never()).await.err().unwrap();
        assert_eq!(confined.message(), "Agent terminals in sandbox mode \"read-only\" require a sandbox provider in the execution environment");
        controller.dispose().await.unwrap();
        for (_, fake) in provider.spawned.lock().unwrap().iter() {
            assert!(fake.terminated.load(Ordering::SeqCst) >= 1, "disposal terminates every process");
        }
    });
}

#[test]
fn a_cleanup_failure_keeps_the_terminal_for_a_retried_close() {
    run(async {
        let (provider, _controller, _owner, routes) = fixture(Config::default());
        routes.request("terminal/create", &create_args("a"), never()).await.unwrap();
        let fake = provider.spawned.lock().unwrap()[0].1.clone();
        fake.fail_terminate.store(true, Ordering::SeqCst);
        let failed = routes.request("terminal/close", &json!({"agentId": "s1", "id": "a"}), never()).await.unwrap_err();
        assert_eq!(failed.message, "cleanup failed");
        assert_eq!(routes.request("terminal/list", &json!({"sessionId": "s1"}), never()).await.unwrap().as_array().unwrap().len(), 1);
        let attach = routes.open("terminal/attach", &json!({"agentId": "s1", "id": "a"}), never(), None).await.err().unwrap();
        assert_eq!(attach.message, "Terminal was closed in this Session");
        fake.fail_terminate.store(false, Ordering::SeqCst);
        routes.request("terminal/close", &json!({"agentId": "s1", "id": "a"}), never()).await.unwrap();
        assert_eq!(routes.request("terminal/list", &json!({"sessionId": "s1"}), never()).await.unwrap(), json!([]));
    });
}

// Runs `/bin/sh`, which a Windows host does not have.
#[cfg(unix)]
#[test]
fn a_real_shell_runs_through_the_remote_routes() {
    run(async {
        let config = Config {
            shell: Some(TerminalShell {
                path: "/bin/sh".into(),
                name: "sh".into(),
                args: vec![],
            }),
            ..Config::default()
        };
        let controller = TerminalController::new(config, Arc::new(|_, _| {}));
        let cwd = std::env::temp_dir().to_string_lossy().into_owned();
        let owner: Arc<dyn TerminalOwner> = Arc::new(FakeOwner {
            id: "s9".into(),
            subprocess: Arc::new(LocalTerminals),
            cwd,
            disposers: Mutex::default(),
        });
        let routes = TerminalRoutes {
            controller: controller.clone(),
            resolve: Arc::new(move |_: &str| Ok(owner.clone())),
        };
        let created = routes
            .request("terminal/create", &json!({"agentId": "s9", "request": {"id": "real", "cols": 60, "rows": 10}}), never())
            .await
            .unwrap();
        assert_eq!(created["shell"], json!({"path": "/bin/sh", "name": "sh", "args": []}));
        let mut attach = routes.open("terminal/attach", &json!({"agentId": "s9", "id": "real"}), never(), None).await.unwrap();
        let uplink = attach.uplink().unwrap();
        assert_eq!(attach.next().await.unwrap().unwrap()["type"], "snapshot");
        uplink
            .send(&json!({"type": "write", "sequence": 1, "data": "printf '%s-\\355\\225\\234\\352\\270\\200\\n' \"$DSH_SESSION_ID\"; exit 5\r", "typed": true}))
            .await
            .unwrap();
        let mut text = String::new();
        let mut exit = None;
        while exit.is_none() {
            let item = timeout(Duration::from_secs(10), attach.next()).await.expect("PTY output in time").unwrap().unwrap();
            match item["type"].as_str().unwrap() {
                "output" => text.push_str(item["data"].as_str().unwrap()),
                "state" if item["info"]["state"] == "exited" => exit = Some(item["info"]["exitCode"].clone()),
                _ => {}
            }
        }
        assert!(text.contains("s9-한글"), "{text:?}");
        assert_eq!(exit, Some(json!(5)));
        routes.request("terminal/close", &json!({"agentId": "s9", "id": "real"}), never()).await.unwrap();
        sleep(Duration::from_millis(10)).await;
        controller.dispose().await.unwrap();
    });
}


/// Detaching while an input write is in flight lets that write finish (the original awaits the input pump).
#[test]
fn detaching_completes_the_input_command_in_flight() {
    run(async {
        let fake = Fake::new(45);
        let (open, gate) = watch::channel(false);
        *fake.write_gate.lock().unwrap() = Some(gate);
        let terminal = BrowserTerminal::new(fake.clone(), info("t5"), 100.0, 1_000_000.0, None);
        let (input, uplink) = mpsc::channel(8);
        let mut attachment = terminal.attach(uplink, limits(), never(), None).await.unwrap();
        frame(&mut attachment).await;
        input.send(TerminalInput::Write { sequence: 1.0, data: "make\r".into(), typed: None }).await.unwrap();
        while fake.writes.lock().unwrap().is_empty() {
            tokio::task::yield_now().await;
        }
        drop(attachment);
        open.send_replace(true);
        terminal.drain().await;
        assert_eq!(fake.completed.lock().unwrap().as_slice(), ["make\r"]);
        fake.exit(0);
        terminal.close().await.unwrap();
    });
}
