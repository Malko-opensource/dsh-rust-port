//! Cases from `packages/experimental/hooks-claude-code/tests/config.spec.ts`, and the hook-point behavior of
//! `bridge.spec.ts` driven through [`Bridge::run_point`] with real `/bin/sh` hook commands.

use super::*;
use crate::experimental::hook_protocol::{ShellRequest, ShellResult};
use std::io::Write;
use std::process::{Command, Stdio};

fn vars(root: Option<&str>, dir: Option<&str>) -> SubstitutionVars {
    SubstitutionVars {
        plugin_root: root.map(str::to_string),
        project_dir: dir.map(str::to_string),
    }
}

fn hook(command: &str, timeout_sec: Option<f64>) -> CommandHook {
    CommandHook {
        command: command.into(),
        timeout_sec,
    }
}

fn parse(raw: Value) -> ParsedConfig {
    parse_claude_code_config(&raw, &SubstitutionVars::default()).unwrap()
}

#[test]
fn substitutes_commands() {
    assert_eq!(
        substitute_command("${CLAUDE_PLUGIN_ROOT}/x.sh", &vars(Some("/p"), None)),
        "/p/x.sh"
    );
    assert_eq!(
        substitute_command(
            "${CLAUDE_PROJECT_DIR}/a ${CLAUDE_PROJECT_DIR}/b",
            &vars(None, Some("/proj"))
        ),
        "/proj/a /proj/b"
    );
    assert_eq!(
        substitute_command(
            "${CLAUDE_PLUGIN_ROOT}-${CLAUDE_PROJECT_DIR}",
            &vars(Some("/p"), Some("/d"))
        ),
        "/p-/d"
    );
    assert_eq!(
        substitute_command("${CLAUDE_PLUGIN_ROOT}/x", &vars(None, None)),
        "${CLAUDE_PLUGIN_ROOT}/x"
    );
}

#[test]
fn parses_claude_code_configs() {
    let groups = json!({ "PreToolUse": [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": "x.sh" }] }] });
    let bare = parse(groups.clone());
    assert_eq!(bare, parse(json!({ "hooks": groups })));
    assert_eq!(
        bare.groups("PreToolUse").unwrap(),
        [MatcherGroup {
            matcher: Some("Bash".into()),
            hooks: vec![hook("x.sh", None)]
        }]
    );
    let parsed = parse_claude_code_config(&json!({ "Stop": [{ "hooks": [{ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/s.sh", "timeout": 30 }] }] }), &vars(Some("/p"), None)).unwrap();
    assert_eq!(
        parsed.groups("Stop").unwrap(),
        [MatcherGroup {
            matcher: None,
            hooks: vec![hook("/p/s.sh", Some(30.0))]
        }]
    );
    let parsed = parse(
        json!({ "PreToolUse": [{ "hooks": [{ "type": "prompt", "prompt": "hi" }, { "type": "command", "command": "ok.sh" }, { "type": "http", "url": "http://x" }] }] }),
    );
    assert_eq!(
        parsed.groups("PreToolUse").unwrap()[0].hooks,
        [hook("ok.sh", None)]
    );
    let skipped: Vec<(&str, &str)> = parsed
        .skipped
        .iter()
        .map(|s| (s.event.as_str(), s.detail.as_str()))
        .collect();
    assert_eq!(skipped, [("PreToolUse", "prompt"), ("PreToolUse", "http")]);
    assert_eq!(
        parse(json!({ "Stop": [{ "hooks": [{ "command": "d.sh" }] }] }))
            .groups("Stop")
            .unwrap()[0]
            .hooks,
        [hook("d.sh", None)]
    );
    assert!(parse(json!({ "PreToolUse": "nope" })).config.is_empty());
    assert!(parse(
        json!({ "PreToolUse": [42, { "hooks": "no" }, { "hooks": [7, { "type": "command" }] }] })
    )
    .config
    .is_empty());
    assert!(
        parse(json!({ "Stop": [{ "hooks": [{ "type": "command", "command": 5 }] }] }))
            .config
            .is_empty()
    );
    for raw in [Value::Null, json!(42), json!([1, 2])] {
        assert!(parse(raw).config.is_empty());
    }
    assert_eq!(
        parse_claude_code_config(&json!({ "PreToolUse": [{ "matcher": "(", "hooks": [{ "type": "command", "command": "x.sh" }] }] }), &SubstitutionVars::default()).unwrap_err(),
        "invalid claude-code regex matcher \"(\" on event \"PreToolUse\""
    );
    let parsed = parse(json!({
        "UserPromptSubmit": [{ "matcher": "[", "hooks": [{ "type": "command", "command": "prompt.sh" }] }],
        "Stop": [{ "matcher": "(", "hooks": [{ "type": "command", "command": "stop.sh" }] }],
    }));
    assert_eq!(
        parsed
            .config
            .iter()
            .map(|(e, g)| (
                e.as_str(),
                g[0].matcher.clone(),
                g[0].hooks[0].command.as_str()
            ))
            .collect::<Vec<_>>(),
        [
            ("UserPromptSubmit", None, "prompt.sh"),
            ("Stop", None, "stop.sh")
        ]
    );
    let parsed = parse(json!({
        "Setup": [{ "matcher": "(", "hooks": [{ "type": "command", "command": "ignored.sh" }] }],
        "PreToolUse": [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": "kept.sh" }] }],
    }));
    assert_eq!(parsed.config.len(), 1);
}

/// `dsh-bash-local` stand-in: `/bin/sh -c` with stdin, env and working directory.
struct Sh;

impl HookShell for Sh {
    fn run(&self, request: ShellRequest) -> Result<ShellResult, String> {
        let mut command = Command::new("/bin/sh");
        command
            .arg("-c")
            .arg(&request.command)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(dir) = &request.workdir {
            command.current_dir(dir);
        }
        for (k, v) in request.env.iter().flatten() {
            command.env(k, v);
        }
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

fn bridge(dir: &std::path::Path, hooks: Value) -> (Bridge, Vec<String>) {
    let path = dir.join("settings.json");
    std::fs::write(&path, hooks.to_string()).unwrap();
    load(&Config::parse(&json!({ "configPath": path.to_string_lossy() })).unwrap()).unwrap()
}

fn run(
    bridge: &Bridge,
    point: &str,
    query: &str,
    payload: Map<String, Value>,
    workdir: &std::path::Path,
) -> (MergedHookOutcome, Vec<BridgeEvent>) {
    let mut events = Vec::new();
    let options = PointOptions {
        workdir: Some(workdir.to_string_lossy().into_owned()),
        turn: Some(1),
        ..PointOptions::default()
    };
    let merged = bridge.run_point(&Sh, point, query, &payload, &options, &mut |e| {
        events.push(e)
    });
    (merged, events)
}

#[cfg(unix)]
#[test]
fn runs_hook_points_like_the_bridge() {
    let dir = tempfile::tempdir().unwrap();
    let work = dir.path().canonicalize().unwrap();
    let (b, warnings) = bridge(
        &work,
        json!({ "hooks": {
        "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "cat > prompt.json; echo '{\"hookSpecificOutput\":{\"hookEventName\":\"UserPromptSubmit\",\"additionalContext\":\"remember\"}}'" }] }],
        "PreToolUse": [{ "matcher": "danger", "hooks": [{ "command": "echo 'danger tool blocked' >&2; exit 2" }] }],
        "PostToolUse": [{ "matcher": "*", "hooks": [{ "command": "printf %s \"$CLAUDE_PROJECT_DIR\" > project.txt; echo '{\"systemMessage\":\"hi\",\"hookSpecificOutput\":{\"hookEventName\":\"PostToolUse\",\"updatedInput\":{}}}'" }] }],
        "Stop": [{ "hooks": [{ "command": "exit 2" }] }],
    } }),
    );
    assert!(warnings.is_empty());

    let (merged, events) = run(
        &b,
        "UserPromptSubmit",
        "",
        prompt_payload("s1", &[json!({ "type": "text", "text": "hello" })]),
        &work,
    );
    assert_eq!(
        prompt_decision(&merged),
        PromptDecision::Next {
            context: Some(vec![json!({ "type": "text", "text": "remember" })])
        }
    );
    let stdin = std::fs::read_to_string(work.join("prompt.json")).unwrap();
    assert_eq!(stdin, format!("{{\"session_id\":\"s1\",\"transcript_path\":\"\",\"hook_event_name\":\"UserPromptSubmit\",\"prompt\":\"hello\",\"cwd\":{}}}\n", stringify(&json!(work.to_string_lossy()))));
    assert!(matches!(
        &events[..],
        [BridgeEvent::Invoked(_), BridgeEvent::Result(_)]
    ));

    let (merged, _) = run(
        &b,
        "PreToolUse",
        "danger",
        pre_tool_payload(Some("s1"), "danger", &json!({}), "c1"),
        &work,
    );
    assert_eq!(
        pre_tool_decision(&merged, true),
        PreToolDecision::Deny {
            reason: "danger tool blocked".into(),
            info: json!({ "name": "HookError", "code": "HOOK_DENIED" })
        }
    );
    let (merged, events) = run(
        &b,
        "PreToolUse",
        "safe",
        pre_tool_payload(Some("s1"), "safe", &json!({}), "c2"),
        &work,
    );
    assert_eq!(
        (pre_tool_decision(&merged, true), events.len()),
        (PreToolDecision::Next, 0)
    );

    let (merged, events) = run(
        &b,
        "PostToolUse",
        "any",
        post_tool_payload(Some("s1"), "any", &json!({}), "c3", &[]),
        &work,
    );
    assert_eq!(
        post_tool_decision(&merged),
        PostToolDecision::Next { context: None }
    );
    assert_eq!(
        std::fs::read_to_string(work.join("project.txt")).unwrap(),
        work.to_string_lossy()
    );
    let warns: Vec<&BridgeEvent> = events
        .iter()
        .filter(|e| matches!(e, BridgeEvent::Warn(_)))
        .collect();
    assert_eq!(warns, [&BridgeEvent::Warn("hooks-claude-code: PostToolUse hook requested updatedInput, which is not yet honored (ignored)".into()), &BridgeEvent::Warn("hooks-claude-code: PostToolUse hook emitted a systemMessage, which is not yet surfaced (ignored)".into())]);

    let (merged, events) = run(&b, "Stop", "", stop_payload("s1"), &work);
    assert_eq!(
        stop_steer(&merged).as_deref(),
        Some("continue: blocked by Stop hook")
    );
    let BridgeEvent::Result(result) = &events[1] else {
        panic!()
    };
    assert_eq!(result["decision"], "block");
    assert_eq!(result["exitCode"], 2);
    assert!(result["handlerId"]
        .as_str()
        .unwrap()
        .starts_with("claude-code:Stop:"));

    let merged = MergedHookOutcome {
        decision: MergedDecision::Ask,
        reason: Some("needs approval".into()),
        stop: false,
        stop_reason: None,
        additional_context: vec![],
        system_messages: vec![],
    };
    assert_eq!(
        pre_tool_decision(&merged, true),
        PreToolDecision::Ask {
            reason: Some("needs approval".into())
        }
    );
    assert_eq!(pre_tool_decision(&merged, false), PreToolDecision::Next);
}

#[test]
fn reports_unloadable_configs_and_checks_settings() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing.json");
    let (b, warnings) =
        load(&Config::parse(&json!({ "configPath": missing.to_string_lossy() })).unwrap()).unwrap();
    assert!(b.parsed.config.is_empty());
    assert_eq!(warnings, [format!("hooks-claude-code: could not load hook config \"{0}\": Error: ENOENT: no such file or directory, open '{0}' — no hooks registered", missing.display())]);
    let (_, warnings) = bridge(
        dir.path(),
        json!({ "PreToolUse": [{ "matcher": "(", "hooks": [{ "command": "x" }] }] }),
    );
    assert!(warnings[0].ends_with(": SyntaxError: invalid claude-code regex matcher \"(\" on event \"PreToolUse\" — no hooks registered"));
    let config =
        Config::parse(&json!({ "configPath": "/x", "stderrSummaryMaxChars": 1.5 })).unwrap();
    assert_eq!(
        load(&config).unwrap_err(),
        "hooks-claude-code: stderrSummaryMaxChars must be a positive integer"
    );
    assert_eq!(
        Config::parse(&json!({})).unwrap_err(),
        "$.configPath expected string but got undefined"
    );
    assert_eq!(subagent_payload("SubagentStop", "child-1", None), {
        let mut m = Map::new();
        m.insert("session_id".into(), json!(""));
        m.insert("transcript_path".into(), json!(""));
        m.insert("hook_event_name".into(), json!("SubagentStop"));
        m.insert("agent_id".into(), json!("child-1"));
        m.insert("agent_type".into(), json!("general-purpose"));
        m.insert("stop_hook_active".into(), json!(false));
        m
    });
}

// A JavaScript-only matcher (lookahead, backreference) is valid and keeps the rest of the file's hooks.
#[test]
fn keeps_configs_with_javascript_only_matchers() {
    let parsed = parse(json!({
        "PreToolUse": [
            { "matcher": "^(?!Read$).*", "hooks": [{ "command": "not-read.sh" }] },
            { "matcher": "(?<=mcp__)fs|^(\\w)\\1$", "hooks": [{ "command": "lookbehind.sh" }] },
            { "matcher": "Bash", "hooks": [{ "command": "deny.sh" }] },
        ],
    }));
    let groups = parsed.groups("PreToolUse").unwrap();
    assert_eq!(groups.len(), 3);
    let selected = |query: &str| -> Vec<&str> {
        select_hook_groups(Some(groups), query, MatcherMode::ClaudeCode)
            .iter()
            .map(|g| g.hooks[0].command.as_str())
            .collect()
    };
    assert_eq!(selected("Bash"), ["not-read.sh", "deny.sh"]);
    assert_eq!(selected("Read"), Vec::<&str>::new());
    assert_eq!(selected("mcp__fs"), ["not-read.sh", "lookbehind.sh"]);
    assert_eq!(selected("aa"), ["not-read.sh", "lookbehind.sh"]);
}
