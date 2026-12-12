//! Cases from `packages/experimental/hook-protocol/tests/{matcher,codec,merge,runner,events,detached}.spec.ts`.

use super::*;
use std::cell::RefCell;

use MatcherMode::{ClaudeCode, Codex};

#[test]
fn matcher_semantics() {
    for mode in [ClaudeCode, Codex] {
        assert!(matches_matcher(None, "Bash", mode));
        assert!(matches_matcher(Some(""), "anything", mode));
        assert!(matches_matcher(Some("*"), "whatever", mode));
    }
    assert!(matches_matcher(Some("Bash"), "Bash", ClaudeCode));
    assert!(!matches_matcher(Some("Bash"), "BashOutput", ClaudeCode));
    assert!(matches_matcher(Some("Edit|Write"), "Write", ClaudeCode));
    assert!(!matches_matcher(Some("Edit|Write"), "EditFile", ClaudeCode));
    assert!(matches_matcher(Some("^Bash$"), "Bash", ClaudeCode));
    assert!(matches_matcher(Some("Bash.*"), "BashOutput", ClaudeCode));
    assert!(matches_matcher(Some(".*\\.ts$"), "foo.ts", ClaudeCode));
    assert!(!matches_matcher(Some(".*\\.ts$"), "foo.js", ClaudeCode));
    assert!(matches_matcher(Some("Bash"), "BashOutput", Codex));
    assert!(matches_matcher(Some("Edit|Write"), "Edit", Codex));
    assert!(!matches_matcher(Some("^Bash$"), "BashOutput", Codex));
    assert!(!matches_matcher(Some("("), "x", ClaudeCode));
    assert!(!matches_matcher(Some("["), "x", Codex));
    for (m, mode) in [
        (None, ClaudeCode),
        (Some(""), Codex),
        (Some("*"), Codex),
        (Some("Edit|Write"), ClaudeCode),
        (Some("^Bash$"), ClaudeCode),
        (Some("Edit|Write"), Codex),
    ] {
        assert_eq!(matcher_diagnostic(m, mode), None);
    }
    assert_eq!(
        matcher_diagnostic(Some("("), ClaudeCode).as_deref(),
        Some("invalid claude-code regex matcher \"(\"")
    );
    assert_eq!(
        matcher_diagnostic(Some("["), Codex).as_deref(),
        Some("invalid codex regex matcher \"[\"")
    );
}

#[test]
fn selects_nonempty_matching_groups_in_config_order() {
    let hook = |c: &str| CommandHook {
        command: c.into(),
        timeout_sec: None,
    };
    for mode in [ClaudeCode, Codex] {
        assert!(select_hook_groups(None, "Bash", mode).is_empty());
        let groups = vec![
            MatcherGroup {
                matcher: Some("*".into()),
                hooks: vec![],
            },
            MatcherGroup {
                matcher: Some("*".into()),
                hooks: vec![hook("first")],
            },
            MatcherGroup {
                matcher: Some("Read".into()),
                hooks: vec![hook("unmatched")],
            },
            MatcherGroup {
                matcher: Some("^Bash$".into()),
                hooks: vec![hook("second"), hook("third")],
            },
        ];
        let selected = select_hook_groups(Some(&groups), "Bash", mode);
        assert!(
            std::ptr::eq(selected[0], &groups[1])
                && std::ptr::eq(selected[1], &groups[3])
                && selected.len() == 2
        );
    }
    let group = [MatcherGroup {
        matcher: Some("Bash".into()),
        hooks: vec![hook("matched")],
    }];
    assert!(select_hook_groups(Some(&group), "BashOutput", ClaudeCode).is_empty());
    assert_eq!(
        select_hook_groups(Some(&group), "BashOutput", Codex).len(),
        1
    );
}

fn out(code: Option<i64>, stdout: &str, stderr: &str) -> HookOutput {
    parse_hook_output(code, stdout, stderr, None)
}

#[test]
fn exit_code_semantics() {
    let o = out(Some(0), "", "");
    assert_eq!(
        (o.exit_code, o.decision, o.r#continue),
        (Some(0), None, None)
    );
    let o = out(Some(2), "", "this command is not allowed");
    assert_eq!(
        (o.decision, o.reason.as_deref(), o.stderr.as_str()),
        (
            Some(Decision::Block),
            Some("this command is not allowed"),
            "this command is not allowed"
        )
    );
    let o = out(Some(2), "", "   ");
    assert_eq!((o.decision, o.reason), (Some(Decision::Block), None));
    let o = out(Some(1), "", "some warning");
    assert_eq!((o.decision, o.stderr.as_str()), (None, "some warning"));
    let o = out(None, "", "spawn failed: ENOENT");
    assert_eq!((o.exit_code, o.decision), (None, None));
}

#[test]
fn structured_stdout() {
    let o = out(
        Some(0),
        r#"{"continue":false,"stopReason":"budget exceeded","systemMessage":"heads up"}"#,
        "",
    );
    assert_eq!(
        (
            o.r#continue,
            o.stop_reason.as_deref(),
            o.system_message.as_deref()
        ),
        (Some(false), Some("budget exceeded"), Some("heads up"))
    );
    assert_eq!(
        out(Some(0), r#"{"decision":"block","reason":"nope"}"#, "").decision,
        Some(Decision::Block)
    );
    assert_eq!(
        out(Some(0), r#"{"decision":"approve"}"#, "").decision,
        Some(Decision::Approve)
    );
    for d in ["deny", "allow", "ask", "maybe"] {
        assert_eq!(
            out(Some(0), &format!(r#"{{"decision":"{d}"}}"#), "").decision,
            None
        );
    }
    let o = out(
        Some(0),
        r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny"}}"#,
        "",
    );
    assert_eq!(
        (o.hook_event_name.as_deref(), o.decision),
        (Some("PreToolUse"), Some(Decision::Deny))
    );
    let o = out(
        Some(0),
        r#"{"decision":"approve","hookSpecificOutput":{"permissionDecision":"deny","permissionDecisionReason":"denied by policy"}}"#,
        "",
    );
    assert_eq!(
        (o.decision, o.reason.as_deref()),
        (Some(Decision::Deny), Some("denied by policy"))
    );
    let o = out(
        Some(0),
        r#"{"hookSpecificOutput":{"additionalContext":"remember X","updatedInput":{"command":"safe"}}}"#,
        "",
    );
    assert_eq!(o.additional_context.as_deref(), Some("remember X"));
    assert_eq!(
        Value::Object(o.updated_input.unwrap()),
        json!({ "command": "safe" })
    );
    let mismatched = r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"no","additionalContext":"x","updatedInput":{"command":"y"}}}"#;
    let o = parse_hook_output(Some(0), mismatched, "", Some("Stop"));
    assert_eq!(o.hook_event_name.as_deref(), Some("PreToolUse"));
    assert!(
        o.decision.is_none()
            && o.reason.is_none()
            && o.additional_context.is_none()
            && o.updated_input.is_none()
    );
    assert_eq!(
        parse_hook_output(Some(0), mismatched, "", Some("PreToolUse")).decision,
        Some(Decision::Deny)
    );
    let o = parse_hook_output(
        Some(0),
        r#"{"hookSpecificOutput":{"permissionDecision":"deny","additionalContext":"x"}}"#,
        "",
        Some("Stop"),
    );
    assert!(o.hook_event_name.is_none() && o.decision.is_none() && o.additional_context.is_none());
    let o = parse_hook_output(
        Some(0),
        r#"{"decision":"block","reason":"top","continue":false,"stopReason":"halt","hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow"}}"#,
        "",
        Some("Stop"),
    );
    assert_eq!(
        (
            o.decision,
            o.reason.as_deref(),
            o.r#continue,
            o.stop_reason.as_deref()
        ),
        (
            Some(Decision::Block),
            Some("top"),
            Some(false),
            Some("halt")
        )
    );
    assert_eq!(out(Some(0), "{ not valid json", "").decision, None);
    assert_eq!(
        out(Some(0), "just some text output", "").stdout,
        "just some text output"
    );
    assert_eq!(
        out(Some(0), "  {\"decision\":\"block\"}  \n", "").stdout,
        "{\"decision\":\"block\"}"
    );
    assert_eq!(out(Some(0), "[1,2,3]", "").decision, None);
    let o = out(Some(2), r#"{"decision":"approve"}"#, "blocked");
    assert_eq!(
        (o.decision, o.reason.as_deref()),
        (Some(Decision::Block), Some("blocked"))
    );
}

#[test]
fn merges_outputs() {
    let with = |d: Option<Decision>, reason: Option<&str>| HookOutput {
        decision: d,
        reason: reason.map(str::to_string),
        ..HookOutput::default()
    };
    let merged = merge_hook_outputs(&[
        with(Some(Decision::Allow), Some("ok")),
        with(Some(Decision::Deny), Some("a")),
        with(Some(Decision::Block), Some("b")),
        with(Some(Decision::Ask), Some("c")),
    ]);
    assert_eq!(
        (merged.decision, merged.reason.as_deref()),
        (MergedDecision::Deny, Some("a\n\nb"))
    );
    let merged = merge_hook_outputs(&[with(Some(Decision::Approve), Some("ignored"))]);
    assert_eq!(
        (merged.decision, merged.reason),
        (MergedDecision::Allow, None)
    );
    assert_eq!(merge_hook_outputs(&[]).decision, MergedDecision::None);
    let stops = [
        HookOutput {
            r#continue: Some(false),
            stop_reason: Some("first".into()),
            additional_context: Some("ctx".into()),
            ..HookOutput::default()
        },
        HookOutput {
            r#continue: Some(false),
            stop_reason: Some("second".into()),
            system_message: Some("m".into()),
            additional_context: Some(String::new()),
            ..HookOutput::default()
        },
    ];
    let merged = merge_hook_outputs(&stops);
    assert_eq!(
        (merged.stop, merged.stop_reason.as_deref()),
        (true, Some("first"))
    );
    assert_eq!(
        (merged.additional_context, merged.system_messages),
        (vec!["ctx".to_string()], vec!["m".to_string()])
    );
}

struct Recording {
    requests: RefCell<Vec<ShellRequest>>,
    reply: Result<ShellResult, String>,
}

impl HookShell for Recording {
    fn run(&self, request: ShellRequest) -> Result<ShellResult, String> {
        self.requests.borrow_mut().push(request);
        self.reply.clone()
    }
}

fn clock() -> impl FnMut() -> f64 {
    let mut t = 0.0;
    move || {
        t += 5.0;
        t
    }
}

fn options(payload: &Value) -> RunHookOptions<'_> {
    RunHookOptions {
        payload,
        env: None,
        cwd: None,
        signal: AbortSignal::new(),
        trailing_newline: true,
        default_timeout_ms: 1000.0,
        expected_event_name: None,
    }
}

#[test]
fn runs_hooks() {
    let shell = Recording {
        requests: RefCell::new(vec![]),
        reply: Ok(ShellResult {
            exit_code: Some(0),
            ..ShellResult::default()
        }),
    };
    let payload = json!({ "hook_event_name": "PreToolUse", "tool_name": "Bash" });
    run_hook(
        &shell,
        &CommandHook {
            command: "my-hook.sh".into(),
            timeout_sec: None,
        },
        RunHookOptions {
            default_timeout_ms: 60000.0,
            ..options(&payload)
        },
        &mut clock(),
    );
    let a = json!({ "a": 1 });
    run_hook(
        &shell,
        &CommandHook {
            command: "h".into(),
            timeout_sec: Some(3.0),
        },
        RunHookOptions {
            trailing_newline: false,
            env: Some(vec![("CLAUDE_PROJECT_DIR".into(), "/proj".into())]),
            cwd: Some("/work".into()),
            ..options(&a)
        },
        &mut clock(),
    );
    let requests = shell.requests.borrow();
    assert_eq!(
        requests[0].stdin,
        "{\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Bash\"}\n"
    );
    assert_eq!(
        (requests[0].command.as_str(), requests[0].timeout_ms),
        ("my-hook.sh", 60000.0)
    );
    assert_eq!(
        (
            requests[1].stdin.as_str(),
            requests[1].timeout_ms,
            requests[1].workdir.as_deref()
        ),
        ("{\"a\":1}", 3000.0, Some("/work"))
    );
    assert_eq!(requests[1].env.as_ref().unwrap()[0].1, "/proj");
    assert_eq!(DEFAULT_HOOK_TIMEOUT_MS, 600_000.0);

    let empty = json!({});
    let shell = Recording {
        requests: RefCell::new(vec![]),
        reply: Ok(ShellResult {
            exit_code: Some(0),
            stdout: r#"{"decision":"block","reason":"no"}"#.into(),
            stderr: String::new(),
        }),
    };
    let r = run_hook(
        &shell,
        &CommandHook {
            command: "h".into(),
            timeout_sec: None,
        },
        options(&empty),
        &mut clock(),
    );
    assert_eq!(
        (r.output.decision, r.output.reason.as_deref(), r.duration_ms),
        (Some(Decision::Block), Some("no"), 5.0)
    );
    let shell = Recording {
        requests: RefCell::new(vec![]),
        reply: Ok(ShellResult {
            exit_code: None,
            stdout: String::new(),
            stderr: "killed".into(),
        }),
    };
    let r = run_hook(
        &shell,
        &CommandHook {
            command: "h".into(),
            timeout_sec: None,
        },
        options(&empty),
        &mut clock(),
    );
    assert_eq!(
        (
            r.output.exit_code,
            r.output.decision,
            r.output.stderr.as_str()
        ),
        (None, None, "killed")
    );
    let shell = Recording {
        requests: RefCell::new(vec![]),
        reply: Err("bad workdir: ENOENT".into()),
    };
    let r = run_hook(
        &shell,
        &CommandHook {
            command: "h".into(),
            timeout_sec: None,
        },
        options(&empty),
        &mut clock(),
    );
    assert_eq!(
        (r.output.exit_code, r.output.stderr.as_str()),
        (None, "bad workdir: ENOENT")
    );
    let shell = Recording { requests: RefCell::new(vec![]), reply: Ok(ShellResult { exit_code: Some(0), stdout: r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny"}}"#.into(), stderr: String::new() }) };
    let r = run_hook(
        &shell,
        &CommandHook {
            command: "h".into(),
            timeout_sec: None,
        },
        RunHookOptions {
            expected_event_name: Some("Stop"),
            ..options(&empty)
        },
        &mut clock(),
    );
    assert_eq!(
        (r.output.hook_event_name.as_deref(), r.output.decision),
        (Some("PreToolUse"), None)
    );
}

#[test]
fn builds_events_and_summaries() {
    let invoked = hook_invoked_event(&HookInvocation {
        turn: 2,
        point: "Stop".into(),
        dialect: Codex,
        handler_id: "h2".into(),
        matcher: None,
    });
    assert_eq!(
        invoked,
        json!({ "turn": 2, "point": "Stop", "dialect": "codex", "handlerId": "h2" })
    );
    let output = parse_hook_output(Some(2), "", "blocked", None);
    let mut output = output;
    output.decision = Some(Decision::Deny);
    let result = hook_result_event(&HookResultRecord {
        turn: 1,
        point: "PreToolUse",
        handler_id: "h1",
        output: &output,
        stderr_summary_max_chars: 500,
        duration_ms: 5.0,
    });
    assert_eq!(
        stringify(&result),
        r#"{"turn":1,"point":"PreToolUse","handlerId":"h1","decision":"deny","exitCode":2,"stderrSummary":"blocked","durationMs":5}"#
    );
    let stop = HookOutput {
        r#continue: Some(false),
        ..HookOutput::default()
    };
    let pass = HookOutput::default();
    let decision = |o: &HookOutput| {
        hook_result_event(&HookResultRecord {
            turn: 0,
            point: "p",
            handler_id: "h",
            output: o,
            stderr_summary_max_chars: 500,
            duration_ms: 0.0,
        })["decision"]
            .clone()
    };
    assert_eq!(
        (decision(&stop), decision(&pass)),
        (json!("stop"), json!("pass"))
    );
    assert_eq!(summarize_stderr("", 500), None);
    assert_eq!(summarize_stderr("  \n\t ", 500), None);
    assert_eq!(
        summarize_stderr("  blocked: bad tool  ", 500).as_deref(),
        Some("blocked: bad tool")
    );
    assert_eq!(summarize_stderr("abc", 3).as_deref(), Some("abc"));
    assert_eq!(summarize_stderr("abcdef", 4).as_deref(), Some("abcd…"));
    assert_eq!(
        summarize_stderr(&"x".repeat(600), 500),
        Some(format!("{}…", "x".repeat(500)))
    );
}

#[test]
fn detached_runs_abort_and_drain() {
    let runs = DetachedRuns::new();
    let done = Arc::new(Mutex::new(Vec::new()));
    for i in 0..3 {
        let (signal, done) = (runs.signal.clone(), done.clone());
        runs.track(move || {
            while !signal.aborted() {
                std::thread::yield_now();
            }
            done.lock().unwrap().push((i, signal.reason()));
        });
    }
    runs.drain();
    assert_eq!(done.lock().unwrap().len(), 3);
    assert_eq!(runs.signal.reason().as_deref(), Some(DETACHED_ABORT_REASON));
    assert_eq!(runs.inflight(), 0);
}

/// `new RegExp(p).test(i)` for each pattern and input, recorded with Node (`js_regexp_cases.json`; `null` is a
/// `SyntaxError`).
#[test]
fn js_regexp_matches_node() {
    let cases: Value = serde_json::from_str(include_str!("js_regexp_cases.json")).unwrap();
    let inputs: Vec<&str> = cases["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let mut mismatches = Vec::new();
    for case in cases["out"].as_array().unwrap() {
        let pattern = case[0].as_str().unwrap();
        let actual = js_regexp::JsRegExp::new(pattern).ok().map(|re| {
            inputs
                .iter()
                .map(|i| if re.test(i) { '1' } else { '0' })
                .collect::<String>()
        });
        let expected = case[1].as_str().map(str::to_string);
        if actual != expected {
            mismatches.push(format!(
                "{pattern:?}: expected {expected:?}, got {actual:?}"
            ));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert!(matches_matcher(
        Some("^(?!Bash$).*"),
        "Read",
        MatcherMode::Codex
    ));
    assert!(!matches_matcher(
        Some("^(?!Bash$).*"),
        "Bash",
        MatcherMode::ClaudeCode
    ));
    assert_eq!(
        matcher_diagnostic(Some("(?<=mcp__)\\w+"), MatcherMode::Codex),
        None
    );
}

/// The generated corpus (`js_regexp_corpus.json`, from `exp-scripts/regexp/gen-corpus.mjs` with Node 24.22.3, the
/// original's CI runtime): seeded random patterns over every construct of the grammar, a seeded section of nested and
/// sibling duplicate names, and targeted direction-sensitive captures, group names, modifiers, one-byte `(?i:)`
/// folding, duplicate names and Annex B escapes, each against a shared input list; `null` is a `SyntaxError` from
/// `new RegExp`. Long cases are concatenations of `[piece, repeat]`, each recorded in its own Node process.
///
/// Known difference, not counted as parity: V8 refuses the deepest nestings at first `.test` ("Stack overflow") or
/// aborts the process in its compiler (`fatal: SIGABRT`); the port answers them. Exactly those rows may differ.
/// The same generator under Node 26.13.1 differs from Node 24 in 85 rows and 4 long cases (Unicode 18 names,
/// one-byte folding, the duplicate-name rule); the port follows Node 24.
#[test]
fn js_regexp_matches_the_generated_corpus() {
    let corpus: Value = serde_json::from_str(include_str!("js_regexp_corpus.json")).unwrap();
    let list = |key: &str| -> Vec<String> {
        corpus[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect()
    };
    let (inputs, extra) = (list("inputs"), list("extra"));
    assert_eq!(corpus["node"], "v24.22.3");
    let mut mismatches = Vec::new();
    let mut pairs = 0;
    for case in corpus["cases"].as_array().unwrap() {
        let pattern = case[0].as_str().unwrap();
        let against = if case.get(2).is_some() {
            &extra
        } else {
            &inputs
        };
        let actual = js_regexp::JsRegExp::new(pattern).ok().map(|re| {
            against
                .iter()
                .map(|i| if re.test(i) { '1' } else { '0' })
                .collect::<String>()
        });
        let expected = case[1].as_str().map(str::to_string);
        pairs += expected.as_ref().map_or(1, String::len);
        if actual != expected {
            mismatches.push(format!(
                "{pattern:?}: expected {expected:?}, got {actual:?}"
            ));
        }
    }
    let build = |pieces: &Value| -> String {
        pieces
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                p[0].as_str()
                    .unwrap()
                    .repeat(p[1].as_u64().unwrap() as usize)
            })
            .collect()
    };
    let mut refused = Vec::new();
    for (index, case) in corpus["long"].as_array().unwrap().iter().enumerate() {
        let (pattern, input) = (build(&case["p"]), build(&case["i"]));
        let compiled = js_regexp::JsRegExp::new(&pattern);
        let label: String = pattern.chars().take(40).collect();
        match &case["r"] {
            Value::Null => {
                if compiled.is_ok() {
                    mismatches.push(format!("long {label:?}: expected a SyntaxError"));
                }
            }
            Value::Bool(expected) => match compiled {
                Ok(re) if re.test(&input) == *expected => {}
                other => mismatches.push(format!(
                    "long {label:?}: expected {expected}, got {:?}",
                    other.map(|re| re.test(&input))
                )),
            },
            // V8 refused the match; the port answers it (the known difference).
            Value::String(reason) => {
                refused.push((index, reason.clone()));
                match compiled {
                    Ok(re) => {
                        let _ = re.test(&input);
                    }
                    Err(error) => mismatches.push(format!(
                        "long {label:?}: V8 parsed it ({reason}), the port refused it: {error}"
                    )),
                }
                continue;
            }
            other => panic!("unexpected result {other}"),
        }
        pairs += 1;
    }
    let expected_refusals: Vec<(usize, String)> = [
        (10, "exec: Stack overflow"),
        (11, "exec: Stack overflow"),
        (13, "exec: Stack overflow"),
        (17, "fatal: SIGABRT"),
        (18, "fatal: SIGABRT"),
    ]
    .iter()
    .map(|(i, r)| (*i, r.to_string()))
    .collect();
    assert_eq!(refused, expected_refusals, "the known-difference rows");
    assert!(pairs > 115_000, "{pairs} pairs");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

/// Case folding under `(?i:)` for every non-surrogate UTF-16 unit against the generated `Canonicalize` table
/// (Node 24.22.3, Unicode 17.0), as `exp-scripts/regexp/check-fold.mjs` checks V8: a unit matches each member of
/// its fold class, its neighbours and its ASCII case partner exactly when the canonical forms agree. That script
/// finds three exceptions on Node 24 (263,502 checks), all a one-byte subject against a non-Latin-1 pattern unit;
/// the port reproduces them.
#[test]
fn js_regexp_folds_like_node_24() {
    use super::js_regexp_tables::CANONICALIZE;
    let canon = |u: u16| {
        CANONICALIZE
            .binary_search_by_key(&u, |(a, _)| *a)
            .map_or(u, |i| CANONICALIZE[i].1)
    };
    let surrogate = |u: u16| (0xD800..=0xDFFF).contains(&u);
    let mut classes: std::collections::HashMap<u16, Vec<u16>> = std::collections::HashMap::new();
    for u in 0..=0xFFFFu16 {
        classes.entry(canon(u)).or_default().push(u);
    }
    let exceptions = [(0x178u16, 0xFFu16), (0x39C, 0xB5), (0x3BC, 0xB5)];
    let mut checked = 0;
    let mut bad = Vec::new();
    for u in (0..=0xFFFFu16).filter(|u| !surrogate(*u)) {
        let atom = js_regexp::JsRegExp::new(&format!("^(?i:\\u{:04x})$", u)).unwrap();
        let class = js_regexp::JsRegExp::new(&format!("^(?i:[\\u{:04x}])$", u)).unwrap();
        let mut candidates = classes[&canon(u)].clone();
        candidates.extend([u ^ 0x20, u.wrapping_add(1), u.wrapping_sub(1)]);
        candidates.sort_unstable();
        candidates.dedup();
        for v in candidates.into_iter().filter(|v| !surrogate(*v)) {
            let want = canon(u) == canon(v) && !exceptions.contains(&(u, v));
            let text = String::from_utf16(&[v]).unwrap();
            let (a, c) = (atom.test(&text), class.test(&text));
            checked += 1;
            if a != want || c != want {
                bad.push(format!("{u:04x} {v:04x}: atom {a}, class {c}, want {want}"));
            }
        }
    }
    assert!(checked > 130_000, "{checked} checks");
    assert!(
        bad.is_empty(),
        "{} mismatches:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// Parsing, matching and dropping use no native stack in proportion to the pattern or text: deep nesting, long
/// sequences and long repetitions run on a 256 KiB thread, including the error path that drops deeply nested code.
#[test]
fn js_regexp_runs_deep_patterns_on_a_small_stack() {
    let worker = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let nest = |open: &str, depth: usize, inner: &str, tail: &str| {
                format!("{}{inner}{}{tail}", open.repeat(depth), ")".repeat(depth))
            };
            let deep = js_regexp::JsRegExp::new(&nest("(?:", 100_000, "a", "")).unwrap();
            assert!(deep.test("a"));
            let captures = js_regexp::JsRegExp::new(&nest("(", 30_000, "a", "")).unwrap();
            assert!(captures.test("xa"));
            let behind = js_regexp::JsRegExp::new(&nest("(?<=", 20_000, "a", "b")).unwrap();
            assert!(behind.test("ab"));
            assert!(js_regexp::JsRegExp::new(&nest("(", 30_000, "a", "{2,1}")).is_err());
            assert!(js_regexp::JsRegExp::new(&nest("(?:", 50_000, "a", "")[1..]).is_err());
            let long = "a".repeat(200_000);
            assert!(js_regexp::JsRegExp::new(&long).unwrap().test(&long));
            assert!(js_regexp::JsRegExp::new("^(?:a|b)*$").unwrap().test(&long));
            assert!(js_regexp::JsRegExp::new("^(a+)+$").unwrap().test(&long));
            assert!(!js_regexp::JsRegExp::new("^(?:a)*b$").unwrap().test(&long));
        })
        .unwrap();
    worker.join().unwrap();
}

/// detached.ts: every concurrent `drain` waits for the runs in flight, not only the first caller.
#[test]
fn concurrent_drains_all_wait_for_the_runs() {
    for _ in 0..20 {
        let runs = DetachedRuns::new();
        let finished = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        for _ in 0..3 {
            let finished = Arc::clone(&finished);
            let signal = runs.signal.clone();
            runs.track(move || {
                while !signal.aborted() {
                    std::thread::yield_now();
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
                finished.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            });
        }
        let drains: Vec<_> = (0..3)
            .map(|_| {
                let runs = runs.clone();
                let finished = Arc::clone(&finished);
                std::thread::spawn(move || {
                    runs.drain();
                    finished.load(std::sync::atomic::Ordering::SeqCst)
                })
            })
            .collect();
        for drain in drains {
            assert_eq!(drain.join().unwrap(), 3);
        }
        assert_eq!(runs.inflight(), 0);
    }
}
