//! Cases from `packages/experimental/hooks-codex/tests/config.spec.ts`, plus the Codex dialect of the bridge run
//! (`bridge.spec.ts`: no trailing newline, plain stdout as context, no `ask`) with real `/bin/sh` hooks.

use super::*;
use crate::experimental::hook_protocol::{HookShell, MatcherGroup, ShellRequest, ShellResult};
use crate::experimental::hooks_claude_code::{
    pre_tool_decision, prompt_decision, PointOptions, PreToolDecision, PromptDecision,
};
use std::io::Write;

fn parse(raw: Value) -> ParsedConfig {
    parse_codex_config(&raw).unwrap()
}

fn hook(command: &str, timeout_sec: Option<f64>) -> CommandHook {
    CommandHook {
        command: command.into(),
        timeout_sec,
    }
}

#[test]
fn parses_codex_configs() {
    let parsed = parse(json!({
        "PreToolUse": [{ "hooks": [{ "type": "command", "command": "a.sh" }] }],
        "SubagentStop": [{ "hooks": [{ "type": "command", "command": "b.sh" }] }],
        "Notification": [{ "hooks": [{ "type": "command", "command": "c.sh" }] }],
    }));
    assert_eq!(
        parsed
            .config
            .iter()
            .map(|(e, _)| e.as_str())
            .collect::<Vec<_>>(),
        ["PreToolUse"]
    );
    let parsed = parse(json!({
        "Stop": [{ "hooks": [{ "type": "command", "command": "${NOT_SUBSTITUTED}/s.sh", "timeout": 10 }] }],
        "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "u.sh", "timeoutSec": 20 }] }],
    }));
    assert_eq!(
        parsed.groups("Stop").unwrap()[0].hooks,
        [hook("${NOT_SUBSTITUTED}/s.sh", Some(10.0))]
    );
    assert_eq!(
        parsed.groups("UserPromptSubmit").unwrap()[0].hooks,
        [hook("u.sh", Some(20.0))]
    );
    let parsed = parse(
        json!({ "PreToolUse": [{ "hooks": [{ "type": "prompt" }, { "type": "command", "command": "sync.sh" }, { "type": "command", "command": "bg.sh", "async": true }] }] }),
    );
    assert_eq!(
        parsed.groups("PreToolUse").unwrap()[0].hooks,
        [hook("sync.sh", None)]
    );
    let skipped: Vec<(&str, &str)> = parsed
        .skipped
        .iter()
        .map(|s| (s.event.as_str(), s.detail.as_str()))
        .collect();
    assert_eq!(
        skipped,
        [
            ("PreToolUse", "unsupported \"prompt\" hook"),
            ("PreToolUse", "async hook")
        ]
    );
    let groups = json!({ "Stop": [{ "hooks": [{ "type": "command", "command": "s.sh" }] }] });
    assert_eq!(parse(groups.clone()), parse(json!({ "hooks": groups })));
    assert!(parse(Value::Null).config.is_empty());
    assert!(parse(json!({ "PreToolUse": "no" })).config.is_empty());
    assert!(parse(
        json!({ "Stop": [7, { "hooks": "x" }, { "hooks": [{ "type": "command", "command": 9 }] }] })
    )
    .config
    .is_empty());
    assert_eq!(
        parse(
            json!({ "Stop": [{ "hooks": [null, 7, { "type": "command", "command": "s.sh" }] }] })
        )
        .groups("Stop")
        .unwrap(),
        [MatcherGroup {
            matcher: None,
            hooks: vec![hook("s.sh", None)]
        }]
    );
    assert_eq!(parse(json!({ "PreToolUse": [{ "matcher": "^Bash$", "hooks": [{ "type": "command", "command": "b.sh" }] }] })).groups("PreToolUse").unwrap()[0].matcher.as_deref(), Some("^Bash$"));
    assert_eq!(parse_codex_config(&json!({ "PreToolUse": [{ "matcher": "[", "hooks": [{ "type": "command", "command": "s.sh" }] }] })).unwrap_err(), "invalid codex regex matcher \"[\" on event \"PreToolUse\"");
    let parsed = parse(json!({
        "UserPromptSubmit": [{ "matcher": "[", "hooks": [{ "type": "command", "command": "prompt.sh" }] }],
        "Stop": [{ "matcher": "(", "hooks": [{ "type": "command", "command": "stop.sh" }] }],
    }));
    assert_eq!(
        parsed
            .config
            .iter()
            .map(|(e, g)| (e.as_str(), g[0].matcher.is_none()))
            .collect::<Vec<_>>(),
        [("UserPromptSubmit", true), ("Stop", true)]
    );
}

struct Sh;

impl HookShell for Sh {
    fn run(&self, request: ShellRequest) -> Result<ShellResult, String> {
        let mut command = std::process::Command::new("/bin/sh");
        command
            .arg("-c")
            .arg(&request.command)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        if let Some(dir) = &request.workdir {
            command.current_dir(dir);
        }
        assert!(request.env.is_none());
        let mut child = command.spawn().map_err(|e| e.to_string())?;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(request.stdin.as_bytes())
            .map_err(|e| e.to_string())?;
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        Ok(ShellResult {
            exit_code: out.status.code().map(i64::from),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }
}

#[cfg(unix)]
#[test]
fn runs_codex_hook_points() {
    let dir = tempfile::tempdir().unwrap();
    let work = dir.path().canonicalize().unwrap();
    let path = work.join("hooks.json");
    std::fs::write(&path, json!({ "hooks": {
        "UserPromptSubmit": [{ "hooks": [{ "command": "cat > prompt.json; echo plain context" }] }],
        "PreToolUse": [{ "matcher": "Bash", "hooks": [{ "command": "echo '{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"ask\"}}'" }] }],
    } }).to_string()).unwrap();
    let config =
        Config::parse(&json!({ "configPath": path.to_string_lossy(), "model": "m1" })).unwrap();
    let (bridge, warnings) = load(&config).unwrap();
    assert!(warnings.is_empty());
    let options = PointOptions {
        workdir: Some(work.to_string_lossy().into_owned()),
        turn: Some(3),
        plain_stdout_as_context: true,
        ..PointOptions::default()
    };
    let merged = bridge.run_point(
        &Sh,
        "UserPromptSubmit",
        "",
        &prompt_payload("s", 3, &[json!({ "type": "text", "text": "hi" })], "m1"),
        &options,
        &mut |_| {},
    );
    assert_eq!(
        prompt_decision(&merged),
        PromptDecision::Next {
            context: Some(vec![json!({ "type": "text", "text": "plain context" })])
        }
    );
    let stdin = std::fs::read_to_string(work.join("prompt.json")).unwrap();
    assert!(stdin.starts_with("{\"session_id\":\"s\",\"transcript_path\":null,\"hook_event_name\":\"UserPromptSubmit\",\"model\":\"m1\",\"permission_mode\":\"default\",\"turn_id\":\"3\",\"prompt\":\"hi\",\"cwd\":"));
    assert!(!stdin.ends_with('\n'));
    let options = PointOptions {
        plain_stdout_as_context: false,
        ..options
    };
    let mut events = Vec::new();
    let merged = bridge.run_point(
        &Sh,
        "PreToolUse",
        "Bash",
        &pre_tool_payload(Some("s"), 3, "Bash", &json!({ "command": "ls" }), "c", "m1"),
        &options,
        &mut |e| events.push(e),
    );
    // The hook ran and asked; Codex delegates instead of asking.
    assert_eq!(
        merged.decision,
        crate::experimental::hook_protocol::MergedDecision::Ask
    );
    let results: Vec<&Value> = events
        .iter()
        .filter_map(|e| match e {
            crate::experimental::hooks_claude_code::BridgeEvent::Result(r) => Some(r),
            _ => None,
        })
        .collect();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["decision"], "ask");
    assert!(results[0]["handlerId"]
        .as_str()
        .unwrap()
        .starts_with("codex:PreToolUse:"));
    assert_eq!(pre_tool_decision(&merged, false), PreToolDecision::Next);
    assert_eq!(
        pre_tool_decision(&merged, true),
        PreToolDecision::Ask { reason: None }
    );
    assert_eq!(command_of(&json!({ "command": 5 })), "");
    assert_eq!(stop_payload("s", 2, "")["turn_id"], "2");

    let (_, warnings) = load(&Config {
        config_path: path.to_string_lossy().into_owned(),
        model: String::new(),
        default_timeout_ms: 1.0,
        stderr_summary_max_chars: 500.0,
    })
    .unwrap();
    assert!(warnings.is_empty());
    std::fs::write(
        &path,
        json!({ "Stop": [{ "hooks": [{ "type": "command", "command": "x", "async": true }] }] })
            .to_string(),
    )
    .unwrap();
    let (_, warnings) = load(&config).unwrap();
    assert_eq!(
        warnings,
        ["hooks-codex: skipping async hook on Stop (only sync command hooks run)"]
    );
}
