//! terminal-bash checks: the sanitizer replayed against the original (record/sanitize.mjs, Node 24.22.3), the
//! bounded buffers, config validation (tests/config.spec.ts), and a real bash session (tests/local.spec.ts).
use super::sanitize::{normalize_terminal_text, TerminalSanitizer};
use super::session::{utf8_tail, BoundedTextBuffer};
use super::*;
use crate::plugin_host::registries::{AgentHandle, AgentStatusKind};
use crate::plugin_host::Context;
use crate::plugins::subprocess_terminal::LocalTerminals;
#[cfg(unix)]
use crate::plugins::terminal::{ReadRequest, SessionStatus};
use serde_json::json;

#[test]
fn the_sanitizer_replays_the_original_exactly() {
    let corpus: Value = serde_json::from_str(include_str!("sanitize_corpus.json")).unwrap();
    for (index, case) in corpus["cases"].as_array().unwrap().iter().enumerate() {
        let mut sanitizer = TerminalSanitizer::new(case["max"].as_u64().unwrap() as usize);
        for (chunk, expected) in case["chunks"].as_array().unwrap().iter().zip(case["outputs"].as_array().unwrap()) {
            let got = sanitizer.push(chunk.as_str().unwrap());
            assert_eq!(got.text, expected["text"].as_str().unwrap(), "case {index} chunk {chunk:?}");
            assert_eq!(got.prompt, expected["prompt"].as_bool().unwrap(), "case {index} chunk {chunk:?}");
            assert_eq!(got.prompt_tail.as_deref(), expected["promptTail"].as_str(), "case {index} chunk {chunk:?}");
        }
        assert_eq!(sanitizer.flush(), case["flush"].as_str().unwrap(), "case {index} flush");
    }
    for pair in corpus["normal"].as_array().unwrap() {
        assert_eq!(normalize_terminal_text(pair[0].as_str().unwrap()), pair[1].as_str().unwrap());
    }
}

#[test]
fn bounded_buffers_keep_the_newest_whole_characters() {
    let mut buffer = BoundedTextBuffer::new(8, None);
    buffer.append("ab한글😀");
    assert_eq!(buffer.snapshot(), ("글😀".to_string(), true));
    assert_eq!(buffer.consume(), ("글😀".to_string(), true));
    assert!(buffer.is_empty() && !buffer.truncated());
    let mut lines = BoundedTextBuffer::new(1000, Some(3));
    lines.append("1\n2\n");
    assert!(!lines.truncated());
    lines.append("3\n4");
    // Reaching the line cap drops through the oldest newline.
    assert_eq!(lines.snapshot(), ("2\n3\n4".to_string(), true));
    assert_eq!(utf8_tail("abc", 3), ("abc".to_string(), false));
    assert_eq!(utf8_tail("a한b", 4), ("한b".to_string(), true));
    assert_eq!(utf8_tail("😀", 3), (String::new(), true));
}

#[test]
fn config_defaults_and_validation_follow_the_original() {
    let config = resolve_config(&json!({})).unwrap();
    assert_eq!((config.backend_type.as_str(), config.shell_path.as_str()), ("shell", "/bin/bash"));
    assert_eq!(config.shell_args, vec!["--noprofile", "--norc", "-i"]);
    assert_eq!((config.rows, config.cols, config.timeout_ms, config.max_read_bytes), (40.0, 160.0, 30_000.0, 262_144.0));
    let pwsh = resolve_config(&json!({"shellDialect": "pwsh", "shellArgs": []})).unwrap();
    assert_eq!((pwsh.shell_path.as_str(), pwsh.shell_args.clone()), ("pwsh", vec!["-NoLogo".to_string(), "-NoProfile".into()]));
    let cases = [
        (json!({"backendType": ""}), "terminal-bash: backendType must be non-empty"),
        (json!({"rows": 0}), "terminal-bash: rows must be a positive safe integer"),
        (json!({"cols": 1.5}), "terminal-bash: cols must be a positive safe integer"),
        (json!({"promptTailGraceMs": -1}), "terminal-bash: promptTailGraceMs must be a non-negative safe integer"),
        (json!({"maxReadBytes": 10, "scrollbackMaxBytes": 5}), "terminal-bash: maxReadBytes must not exceed scrollbackMaxBytes"),
        (json!({"handoffGraceMs": 10}), "terminal-bash: handoffGraceMs must be at least pollIntervalMs so one readiness poll runs inside the grace window"),
        (json!({"promptTailGraceMs": 10}), "terminal-bash: promptTailGraceMs must be zero or at least pollIntervalMs so a nonzero tolerance contains one readiness poll"),
    ];
    for (value, message) in cases {
        assert_eq!(resolve_config(&value).unwrap_err(), message, "{value}");
    }
    assert!(pwsh_prompt_setup().ends_with("[char]7); 'dsh> ' }"));
}

struct Owner;
impl AgentHandle for Owner {
    fn id(&self) -> String {
        "agent-1".into()
    }
    fn header(&self) -> Value {
        json!({})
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

struct Execution(TerminalSandboxMode);
impl BashExecution for Execution {
    fn policy(&self, _: &AgentRef) -> SandboxPolicy {
        SandboxPolicy {
            mode: self.0,
            value: json!({"mode": self.0.as_str()}),
        }
    }
    fn sandbox(&self) -> Option<Arc<dyn TerminalSandbox>> {
        None
    }
    fn ensure_working_directory(&self, _: &AgentRef, _: Signal) -> BoxFuture<'static, Result<String, String>> {
        Box::pin(async { Ok(std::env::temp_dir().to_string_lossy().into_owned()) })
    }
}

fn never() -> Signal {
    let (tx, rx) = tokio::sync::watch::channel(false);
    std::mem::forget(tx);
    rx
}

fn spec(owner: &AgentRef) -> BackendSpawnSpec {
    BackendSpawnSpec {
        session_id: "pty-1".into(),
        owner: owner.clone(),
        r#type: "shell".into(),
        name: None,
        cwd: None,
        signal: never(),
    }
}

#[test]
fn the_child_environment_carries_the_controlled_prompt() {
    let owner: AgentRef = Arc::new(Owner);
    let env = child_environment(&spec(&owner), ShellDialect::Bash);
    let keys: Vec<&str> = env.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys, ["TERM", "PAGER", "GIT_PAGER", "DSH_SHELL", "DSH_SESSION_ID", "DSH_PTY_SESSION_ID", "PS1", "PROMPT_COMMAND", "BASH_SILENCE_DEPRECATION_WARNING"]);
    assert_eq!(env[7].1, "printf \"\\033]133;D;%s\\007\" \"$?\"; PS1='dsh> '");
    assert_eq!(env[4].1, "agent-1");
    let pwsh = child_environment(&spec(&owner), ShellDialect::Pwsh);
    assert_eq!(pwsh.last().unwrap(), &("NO_COLOR".to_string(), "1".to_string()));
}

fn run<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(future)
}

#[test]
fn a_confined_mode_without_a_sandbox_fails_before_spawning() {
    run(async {
        let owner: AgentRef = Arc::new(Owner);
        let backend = BashTerminalBackend::new(resolve_config(&json!({})).unwrap(), Arc::new(LocalTerminals), Arc::new(Execution(TerminalSandboxMode::ReadOnly)));
        let error = backend.spawn(spec(&owner)).await.err().unwrap();
        assert_eq!(error.code.as_deref(), Some("NO_SANDBOX"));
        assert_eq!(error.message, "terminal-bash: sandbox mode \"read-only\" requires a ctx.sandbox provider in the execution world");
    });
}

// Spawns the default `/bin/bash`; the original skips its real-shell suite on
// win32 (`describe.skipIf(process.platform === 'win32')`).
#[cfg(unix)]
#[test]
fn a_real_bash_session_sends_reads_interrupts_and_closes() {
    run(async {
        let owner: AgentRef = Arc::new(Owner);
        let config = resolve_config(&json!({"idleSilenceMs": 20000, "timeoutMs": 20000})).unwrap();
        let backend = BashTerminalBackend::new(config, Arc::new(LocalTerminals), Arc::new(Execution(TerminalSandboxMode::DangerFullAccess)));
        let session = backend.spawn(spec(&owner)).await.ok().expect("bash reaches its controlled prompt");
        assert!(session.pid().is_some());
        let send = |text: &str| session.start_send(SendRequest { text: text.into(), submit: true, signal: None }).ok().unwrap();
        let operation = send("echo hello-$DSH_PTY_SESSION_ID");
        assert_eq!(session.start_send(SendRequest { text: String::new(), submit: false, signal: None }).err().unwrap().code.as_deref(), Some("SEND_ACTIVE"));
        let result = operation.done().await.unwrap();
        assert_eq!(result.wait_reason, WaitReason::StdinRead, "{result:?}");
        assert!(result.viewport.contains("hello-pty-1\n"), "{:?}", result.viewport);
        assert_eq!(result.session_status, SessionStatus::Running);
        // A cancelled long command is interrupted with SIGINT and returns to the prompt.
        let sleeping = send("sleep 30");
        tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;
        assert!(sleeping.cancel());
        let interrupted = sleeping.done().await.unwrap();
        assert_eq!(interrupted.wait_reason, WaitReason::StdinRead, "{interrupted:?}");
        assert!(!sleeping.cancel(), "a settled send cannot be cancelled");
        // A program that queries the cursor position gets the emulator's reply through the PTY.
        let query = send("printf '\\033[6n'; IFS= read -rs -d R reply; echo \"cpr:${reply#*[}\"");
        let answered = query.done().await.unwrap();
        assert!(answered.viewport.contains("cpr:") && answered.viewport.rsplit("cpr:").next().is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit())), "{:?}", answered.viewport);
        let page = session.read(ReadRequest { offset: None, count: Some(500.0) }).unwrap();
        assert!(page.text.contains("hello-pty-1"), "{page:?}");
        assert!(page.total_lines >= 2.0);
        let exit = send("exit 3").done().await.unwrap();
        assert_eq!(exit.wait_reason, WaitReason::SessionExit);
        assert_eq!(session.status(), SessionStatus::Exited { exit_code: Some(3), signal: None });
        assert_eq!(session.start_send(SendRequest { text: String::new(), submit: false, signal: None }).err().unwrap().code.as_deref(), Some("SESSION_EXITED"));
        session.close("test done").await.unwrap();
    });
}

// Spawns the default `/bin/bash`; the original skips its real-shell suite on
// win32 (`describe.skipIf(process.platform === 'win32')`).
#[cfg(unix)]
#[test]
fn the_sandbox_mode_fence_refuses_changes_while_terminals_exist() {
    run(async {
        let service = TerminalSessionService::new(crate::plugins::terminal::OwnerHooks {
            live: Arc::new(|_: &AgentRef| true),
            on_dispose: Arc::new(|_: &AgentRef, _| {}),
        });
        let owner: AgentRef = Arc::new(Owner);
        assert!(sandbox_mode_fence(&service, &owner, "workspace-write", "read-only").is_ok());
        let backend = BashTerminalBackend::new(resolve_config(&json!({})).unwrap(), Arc::new(LocalTerminals), Arc::new(Execution(TerminalSandboxMode::DangerFullAccess)));
        service.register_backend(backend).unwrap();
        let spawned = service.spawn(&owner, crate::plugins::terminal::SpawnRequest { r#type: "shell".into(), name: None, cwd: None }, None).await.unwrap();
        assert!(spawned.motd.is_some());
        assert!(sandbox_mode_fence(&service, &owner, "workspace-write", "workspace-write").is_ok());
        assert_eq!(
            sandbox_mode_fence(&service, &owner, "workspace-write", "read-only").unwrap_err(),
            "cannot change sandbox mode from \"workspace-write\" to \"read-only\" while persistent terminal sessions are open or being created; wait for creation to settle and close them first"
        );
        service.dispose_all().await.unwrap();
        assert!(sandbox_mode_fence(&service, &owner, "workspace-write", "read-only").is_ok());
    });
}
