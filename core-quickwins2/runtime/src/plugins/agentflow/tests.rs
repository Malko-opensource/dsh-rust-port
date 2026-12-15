//! Expected values were recorded by running the original TypeScript modules
//! (original-841f76d) under tsx; see
//! dsh-rust-port-checks/core-agentflow/expected/*.json.
use super::command_goal::{parse_goal_command, render_goal, GoalCommand};
use super::compaction::{cut_balance, tool_pairing_balanced_after, tool_pairing_balanced_before};
use super::compaction_basic::{
    frame_summary, resolve_compact_spec, resolve_config as compaction_config,
    resolve_target_policy, Retention,
};
use super::goal::{decode_goal_change, fold_goal, BlockReason, GoalSnapshot, GoalView};
use super::goal_round_driver::render_goal_round_prompt;
use super::plan_mode::{apply_plan_projection, resolve_config as plan_config, PlanUnitState};
use super::repeat_tool_reminder::{
    canonicalize, detailed_reminder, preview_arguments, validate_thresholds, wildcard,
    GENTLE_REMINDER,
};
use super::todo::render_reminder;
use super::token_meter::{estimate_message, estimate_tools_tokens};
use super::tool_result_pruner::{resolve_config as prune_config, PruneConfig, ToolResultPruner};
use super::validate_args;
use serde_json::{json, Value};

fn snap(operation: &str, goal: Value, rounds: i64, created: i64, updated: i64) -> Value {
    json!({"kind": "goal/change", "version": 1, "operation": operation, "goal": goal,
        "roundsStarted": rounds, "createdAt": created, "updatedAt": updated})
}

fn g1() -> Value {
    json!({"id": "goal-a", "revision": 1, "objective": "Ship it", "phase": "active", "maxGoalRounds": 3})
}

fn with(base: &Value, patch: Value) -> Value {
    let mut out = base.clone();
    for (key, value) in patch.as_object().unwrap() {
        out[key] = value.clone();
    }
    out
}

fn goal_events() -> Vec<Value> {
    let g = g1();
    vec![
        json!({"seq": 1, "type": "goal/change", "data": snap("create", g.clone(), 0, 10, 10)}),
        json!({"seq": 2, "type": "user/message", "data": {"role": "user", "content": [], "source": {"kind": "goal", "goalId": "goal-a", "revision": 1, "round": 1}, "id": "m"}}),
        json!({"seq": 3, "type": "goal/change", "data": snap("pause", with(&g, json!({"revision": 2, "phase": "paused"})), 1, 10, 12)}),
        json!({"seq": 4, "type": "goal/change", "data": snap("resume", with(&g, json!({"revision": 3, "phase": "active"})), 1, 10, 13)}),
        json!({"seq": 5, "type": "goal/change", "data": snap("block", with(&g, json!({"revision": 4, "phase": "blocked", "blockedReason": {"code": "round-limit", "message": "stop"}})), 1, 10, 14)}),
    ]
}

#[test]
fn goal_fold_matches_original() {
    let state = fold_goal(&goal_events()).unwrap();
    let goal = state.goal.unwrap();
    assert_eq!(goal.to_json(), json!({"id": "goal-a", "revision": 4, "objective": "Ship it", "phase": "blocked", "maxGoalRounds": 3, "blockedReason": {"code": "round-limit", "message": "stop"}}));
    assert_eq!(state.rounds_started, 1);
    assert_eq!(state.created_at, Some(10));
    assert_eq!(state.updated_at, Some(14));
    assert_eq!(state.last_ref.unwrap().to_json(), json!({"id": "goal-a", "revision": 4}));
}

#[test]
fn goal_decode_errors_match_original() {
    let g = g1();
    let cases = [
        (json!({"kind": "goal/change", "version": 2}), "unsupported goal change version 2"),
        (json!({"kind": "goal/change", "version": 1, "operation": "clear", "cleared": {"id": "x", "revision": 2}, "clearedAt": 1, "extra": 1}),
            "goal clear change must have exactly cleared,clearedAt,kind,operation,version fields"),
        (json!({"kind": "goal/change", "version": 1, "operation": "nope"}), "goal change operation is invalid"),
        (snap("create", with(&g, json!({"objective": " padded "})), 0, 1, 1), "goal change goal.objective must be non-empty and normalized"),
        (snap("create", with(&g, json!({"phase": "blocked"})), 0, 1, 1),
            "goal change goal for phase blocked must have exactly blockedReason,id,maxGoalRounds,objective,phase,revision fields"),
        (snap("create", g.clone(), 0, 5, 1), "goal change updatedAt cannot precede createdAt"),
        (snap("block", with(&g, json!({"phase": "blocked", "blockedReason": {"code": "Bad", "message": "m"}})), 0, 1, 1),
            "goal change goal.blockedReason.code must be lower-kebab-case"),
    ];
    for (value, expected) in cases {
        assert_eq!(decode_goal_change(&value).unwrap_err(), expected, "{value}");
    }
}

#[test]
fn goal_transition_errors_match_original() {
    let g = g1();
    let first = goal_events()[0].clone();
    let cases = [
        (json!({"seq": 2, "type": "goal/change", "data": snap("create", with(&g, json!({"id": "goal-b"})), 0, 11, 11)}),
            Some("goal create requires a fresh active revision-one goal with zero rounds")),
        (json!({"seq": 2, "type": "goal/change", "data": snap("pause", with(&g, json!({"revision": 3, "phase": "paused"})), 0, 10, 12)}),
            Some("goal pause must advance the current goal by one revision")),
        (json!({"seq": 2, "type": "user/message", "data": {"source": {"kind": "goal", "goalId": "goal-a", "revision": 1, "round": 2}}}),
            Some("goal round at session event 2 is not the next admitted round of the active goal")),
        (json!({"seq": 2, "type": "goal/change", "data": snap("resume", with(&g, json!({"revision": 2})), 0, 10, 12)}), None),
    ];
    for (event, expected) in cases {
        let outcome = fold_goal(&[first.clone(), event.clone()]);
        assert_eq!(outcome.err().as_deref(), expected, "{event}");
    }
}

#[test]
fn plan_projection_matches_original() {
    let events = [
        json!({"type": "command/run", "data": {"commandId": "c1", "name": "plan", "args": ""}}),
        json!({"type": "command/done", "data": {"commandId": "c1", "kind": "success"}}),
        json!({"type": "plan/mode", "data": {"active": true}}),
        json!({"type": "command/run", "data": {"commandId": "c2", "name": "plan", "args": " off "}}),
        json!({"type": "command/done", "data": {"commandId": "c2", "kind": "error"}}),
        json!({"type": "command/run", "data": {"commandId": "c3", "name": "plan", "args": "off"}}),
    ];
    let expected = [
        (false, None, Some(("c1", true)), false, json!({"active": false, "pending": true})),
        (false, Some(true), None, false, json!({"active": false, "pending": true})),
        (true, None, None, true, json!({"active": true, "pending": false})),
        (true, None, Some(("c2", false)), true, json!({"active": true, "pending": true})),
        (true, None, None, true, json!({"active": true, "pending": false})),
        (true, None, Some(("c3", false)), true, json!({"active": true, "pending": true})),
    ];
    let mut state = PlanUnitState::default();
    for (event, (active, wanted, running, entered, view)) in events.iter().zip(expected) {
        state = apply_plan_projection(state, event);
        assert_eq!(state.active, active, "{event}");
        assert_eq!(state.wanted, wanted, "{event}");
        assert_eq!(state.running, running.map(|(id, wanted)| (id.to_owned(), wanted)), "{event}");
        assert_eq!(state.entered, entered, "{event}");
        assert_eq!(state.view(), view, "{event}");
    }
}

#[test]
fn plan_config_errors_match_original() {
    assert_eq!(plan_config(&json!({})).unwrap_err(), "PlanModeConfig needs a string `section`");
    assert_eq!(plan_config(&json!({"section": "  "})).unwrap_err(), "PlanModeConfig needs a non-empty `section`");
    assert_eq!(
        plan_config(&json!({"section": "x", "extra": 1, "other": 2})).unwrap_err(),
        "PlanModeConfig has unknown key(s) extra, other — config is { section }"
    );
}

#[test]
fn compaction_config_defaults_match_original() {
    let config = compaction_config(&json!({})).unwrap();
    assert_eq!(config.threshold_ratio, 0.8);
    assert_eq!(config.headroom_tokens, 65536.0);
    assert_eq!(config.retention, Retention::Ratio(0.16));
    assert_eq!(config.summarization_provider, "");
    assert_eq!(config.max_tokens, 65536.0);
    assert_eq!(config.compaction_retries, 1.0);
    assert_eq!(config.max_overflow_retries, 1.0);
    assert!(config.model_policies.is_empty());
    assert!(config.auto);
}

#[test]
fn compaction_config_errors_match_original() {
    let cases = [
        (json!({"bogus": 1}), "BasicCompactionConfig: unknown key \"bogus\""),
        (json!({"thresholdRatio": 0}), "BasicCompactionConfig.thresholdRatio (0) must be a number in (0, 1]"),
        (json!({"retainRatio": 0.9}), "BasicCompactionConfig: retainRatio (0.9) must be less than the resolved thresholdRatio (0.8)"),
        (json!({"retainRatio": 0.1, "retainTokens": 5}), "BasicCompactionConfig: retainRatio and retainTokens are mutually exclusive"),
        (json!({"headroomTokens": -1}), "BasicCompactionConfig.headroomTokens (-1) must be a non-negative integer"),
        (json!({"summarizationProvider": "a"}), "BasicCompactionConfig: summarizationProvider and summarizationModel must be set together as an empty or non-empty pair"),
        (json!({"modelPolicies": {}}), "BasicCompactionConfig: modelPolicies must be an array"),
        (json!({"modelPolicies": [{"provider": "p", "model": "m"}, {"provider": "p", "model": "m"}]}), "BasicCompactionConfig: duplicate model policy for p/m"),
        (json!({"modelPolicies": [{"provider": "", "model": "m"}]}), "BasicCompactionConfig: modelPolicies[0].provider must be a non-empty string"),
        (json!({"auto": "yes"}), "BasicCompactionConfig: auto must be a boolean"),
        (json!({"maxTokens": 1.5}), "BasicCompactionConfig.maxTokens (1.5) must be a positive integer"),
    ];
    for (config, expected) in cases {
        assert_eq!(compaction_config(&config).unwrap_err(), expected, "{config}");
    }
}

#[test]
fn compaction_target_policy_and_spec_match_original() {
    let config = compaction_config(&json!({"retainTokens": 1000, "modelPolicies": [{"provider": "p", "model": "m", "thresholdRatio": 0.5, "headroomTokens": 100}]})).unwrap();
    let p = resolve_target_policy(&config, "p", "m");
    assert_eq!((p.threshold_ratio, p.headroom_tokens, p.max_tokens), (0.5, 100.0, 100.0));
    assert_eq!(p.retention, Retention::Tokens(1000.0));
    let q = resolve_target_policy(&config, "q", "m");
    assert_eq!((q.threshold_ratio, q.headroom_tokens, q.max_tokens), (0.8, 65536.0, 65536.0));

    let base = resolve_target_policy(&compaction_config(&json!({})).unwrap(), "p", "m");
    let spec = |window: f64, reserved: f64| {
        resolve_compact_spec(&base, window, reserved)
            .map(|spec| (spec.threshold_tokens, spec.retain_tokens))
            .map_err(|error| error.message)
    };
    assert_eq!(spec(1_000_000.0, 65536.0), Ok((800_000.0, 149_514.0)));
    assert_eq!(spec(128_000.0, 0.0), Ok((62_464.0, 20_480.0)));
    assert_eq!(spec(100.0, 200.0).unwrap_err(), "compaction-basic: p/m reserves 200 completion tokens of its 100-token context window, leaving no message budget; configure the adapter model's contextWindow above the effective request maxTokens");
    assert_eq!(spec(70_000.0, 4000.0).unwrap_err(), "BasicCompactionConfig: p/m retainTokens (10560) must be less than threshold tokens 464");
    assert_eq!(spec(131_072.0, 8192.0), Ok((57_344.0, 19_660.0)));
}

#[test]
fn checkpoint_framing_matches_original() {
    let framed = frame_summary(&[json!({"type": "text", "text": "S"})]);
    assert_eq!(framed, vec![
        json!({"type": "text", "text": "This is an automatically generated checkpoint condensing an earlier span of the conversation to free up context. Treat the captured context as established background and build on it without restating it. Continue the task directly from the messages that follow, without acknowledging this checkpoint.\n\n<compacted-summary>"}),
        json!({"type": "text", "text": "S"}),
        json!({"type": "text", "text": "</compacted-summary>"}),
    ]);
}

#[test]
fn pruner_matches_original() {
    let pruner = ToolResultPruner { config: prune_config(&json!({"thresholdChars": 60, "headChars": 10, "tailChars": 5})).unwrap() };
    let marker = "\n\n[... tool result middle pruned ...]\n\n";
    let first = pruner.prune_content(&[
        json!({"type": "text", "text": "a".repeat(30)}),
        json!({"type": "image", "data": "x"}),
        json!({"type": "text", "text": "😀".repeat(40)}),
    ]).unwrap();
    assert_eq!(first, Some(vec![
        json!({"type": "text", "text": format!("aaaaaaaaaa{marker}")}),
        json!({"type": "image", "data": "x"}),
        json!({"type": "text", "text": "😀".repeat(5)}),
    ]));
    assert_eq!(pruner.prune_content(&[json!({"type": "text", "text": "short"})]).unwrap(), None);
    let third = pruner.prune_content(&[
        json!({"type": "text", "text": "0123456789"}),
        json!({"type": "text", "text": "b".repeat(50)}),
        json!({"type": "text", "text": "tail!"}),
    ]).unwrap();
    assert_eq!(third, Some(vec![
        json!({"type": "text", "text": "0123456789"}),
        json!({"type": "text", "text": marker}),
        json!({"type": "text", "text": "tail!"}),
    ]));
}

#[test]
fn pruner_config_matches_original() {
    assert_eq!(prune_config(&Value::Null).unwrap(), PruneConfig { threshold_chars: 8192, head_chars: 4096, tail_chars: 1024 });
    let cases = [
        (json!({"x": 1}), "ToolResultPruneConfig: unknown key \"x\" (allowed: thresholdChars, headChars, tailChars)"),
        (json!({"thresholdChars": 0}), "ToolResultPruneConfig: thresholdChars (0) must be a positive integer"),
        (json!({"headChars": -1}), "ToolResultPruneConfig: headChars (-1) must be a non-negative integer"),
        (json!({"thresholdChars": 10}), "ToolResultPruneConfig: headChars + marker + tailChars (5159) must be at most thresholdChars (10)"),
    ];
    for (config, expected) in cases {
        assert_eq!(prune_config(&config).unwrap_err(), expected, "{config}");
    }
}

#[test]
fn token_estimates_match_original() {
    assert_eq!(estimate_message(&json!({"role": "user", "content": [{"type": "text", "text": "hello world, 한글 😀"}]})), 13);
    assert_eq!(estimate_message(&json!({"role": "system", "content": [{"type": "text", "text": "  sys prompt  "}, {"type": "text", "text": ""}, {"type": "image", "source": "x"}]})), 15);
    assert_eq!(estimate_message(&json!({"role": "assistant", "content": [{"type": "reasoning", "text": "think"}, {"type": "tool-call", "id": "c1", "name": "read", "arguments": "{\"path\":\"a\"}"}]})), 18);
    assert_eq!(estimate_message(&json!({"role": "user", "content": [{"type": "image", "mediaType": "image/png", "data": "abcd", "offloaded": true}]})), 22);
    assert_eq!(estimate_tools_tokens(Some(&json!({"tools": [{"name": "a", "description": "b", "parameters": {"type": "object"}}]}))), 20);
}

fn todos() -> Vec<(String, String)> {
    [("alpha task", "completed"), ("beta \"quoted\"", "completed"), ("gamma 한글", "in_progress"), ("delta", "pending"), ("epsilon", "pending")]
        .iter()
        .map(|(content, status)| ((*content).to_owned(), (*status).to_owned()))
        .collect()
}

const REMINDER_HEAD: &str = "<system-reminder>\nAn open task list has remained unchanged while the work continued. Reconcile it with actual progress before proceeding when the list is still useful. Invoke `todo_write` with `todos` set to the entire replacement array: move finished work to `completed` as soon as it finishes, mark work currently underway `in_progress`, and leave later work `pending`. Rebuild the array when its items no longer match the task. If tracking adds no value, clear the recorded list with `todos: []`. Keep this maintenance note out of the response to the user.\n\nCurrent todo list:\n";
const OMITTED: &str = "[todo items outside this excerpt omitted; rebuild or clear the list instead of guessing their contents]\n</system-reminder>";

#[test]
fn todo_reminder_matches_original() {
    let full = render_reminder(&todos(), 100_000);
    assert_eq!(full, format!("{REMINDER_HEAD}1. [completed] \"alpha task\"\n2. [completed] \"beta \\\"quoted\\\"\"\n3. [in_progress] \"gamma 한글\"\n4. [pending] \"delta\"\n5. [pending] \"epsilon\"\n</system-reminder>"));
    assert_eq!(render_reminder(&todos(), 730), format!("{REMINDER_HEAD}3. [in_progress] \"gamma 한글\"\n{OMITTED}"));
    for max in [711, 691, 200] {
        assert_eq!(render_reminder(&todos(), max), format!("{REMINDER_HEAD}{OMITTED}"), "{max}");
    }
}

#[test]
fn repeat_tool_texts_match_original() {
    assert_eq!(GENTLE_REMINDER, "You are repeating the exact same tool call with identical arguments. Carefully analyze the previous result before calling again: if the task is not complete, try a different approach or different arguments instead of repeating the call.");
    assert_eq!(detailed_reminder("read_file", 5, "{\"a\":1}"), "Repeated tool call detected:\n- tool: read_file\n- consecutive_calls: 5\n- arguments: {\"a\":1}\nThe repeated calls are not making progress. Do not call this tool with these exact arguments again. Inspect the latest result and choose a different action, different arguments, or finish the task if enough evidence has been gathered.");
    assert_eq!(canonicalize(&json!({"b": [{"d": 1, "c": 2}], "a": "x", "é": 1, "Z": null})), "{\"Z\":null,\"a\":\"x\",\"b\":[{\"c\":2,\"d\":1}],\"é\":1}");
    assert_eq!(preview_arguments(&"x".repeat(20), 10), "xxxxxxxxxx… (+10 more chars)");
    assert_eq!(preview_arguments("abc", 10), "abc");
    assert_eq!(validate_thresholds(&[json!(3), json!(5), json!(8)]).unwrap(), vec![3, 5, 8]);
    assert_eq!(validate_thresholds(&[json!(5), json!(3)]).unwrap(), vec![3, 5]);
    assert_eq!(validate_thresholds(&[]).unwrap_err(), "repeat-tool-reminder: `thresholds` must not be empty");
    assert_eq!(validate_thresholds(&[json!(0)]).unwrap_err(), "repeat-tool-reminder: invalid threshold 0 — every threshold must be an integer >= 2");
    assert_eq!(validate_thresholds(&[json!(1.5)]).unwrap_err(), "repeat-tool-reminder: invalid threshold 1.5 — every threshold must be an integer >= 2");
    assert!(wildcard("mcp__*").is_match("mcp__x"));
    assert!(!wildcard("a.b").is_match("axb"));
    assert!(!wildcard("read").is_match("read_file"));
}

/// JavaScript number text, including a shortest-digits tie, which goes to
/// the even digit (Number::toString; values printed by Node).
#[test]
fn js_number_text_breaks_ties_to_even() {
    use super::repeat_tool_reminder::js_number_string;
    for (value, text) in [
        (78125.0 / 131072.0, "0.5960464477539062"),
        (5e-324, "5e-324"),
        (1.5e21, "1.5e+21"),
        (0.1 + 0.2, "0.30000000000000004"),
        (3.0 * 2f64.powi(-20), "0.00000286102294921875"),
        (-0.5, "-0.5"),
    ] {
        assert_eq!(js_number_string(value), text);
    }
}

/// A late result of an old agent instance continues its own chain and never
/// touches the chain of a later instance with the same id (the original's
/// `WeakMap<Agent, Chain>`, repeat-tool-reminder index.ts).
#[test]
fn repeat_chains_are_per_agent_instance() {
    let guard = super::repeat_tool_reminder::Guard::new(&json!({"thresholds": [2]})).unwrap();
    let arguments = json!({"path": "a"});
    let observe = |instance| guard.observe_text("a", instance, "read", &arguments, false).map(|(_, count)| count);
    assert_eq!(observe(1), None);
    assert_eq!(observe(2), None);
    assert_eq!(observe(1), Some(2));
    assert_eq!(observe(2), Some(2));
}

/// toolHistory compares definitions by `JSON.stringify` text
/// (tool-history.ts:34): `1` and `1.0`, and array-index keys in another
/// order, are the same definition; a changed value starts a new series.
#[test]
fn tool_history_redeclaration_uses_javascript_stringify() {
    use super::repeat_tool_reminder::js_stringify;
    assert_eq!(js_stringify(&json!({"b": 1.0, "2": [1.5e21, 0.1], "1": -0.0, "__proto__": null})), r#"{"1":0,"2":[1.5e+21,0.1],"b":1,"__proto__":null}"#);
    let parse = |text: &str| serde_json::from_str::<Value>(text).unwrap();
    let header = |seq: u64, tools: &str| json!({"seq": seq, "type": "request/header", "data": {"reason": "step", "header": {"tools": parse(tools)}}});
    let first = r#"[{"name":"a","parameters":{"2":true,"1":1,"x":1}}]"#;
    let same = r#"[{"name":"a","parameters":{"1":1.0,"2":true,"x":1.0}}]"#;
    let changed = r#"[{"name":"a","parameters":{"1":1,"2":true,"x":2}}]"#;
    let history = super::compaction_basic::tool_history(&[header(1, first), header(2, same)]).unwrap();
    assert_eq!(history["tools"].to_string(), parse(first).to_string());
    let history = super::compaction_basic::tool_history(&[header(1, first), header(2, changed)]).unwrap();
    assert_eq!(history["tools"].to_string(), parse(changed).to_string());
}

/// The goal dispatcher's owner checks its inbox and gives the dispatcher up
/// in one critical section: a `goal/change` offered on another thread while
/// the dispatcher is owned is applied before the release, never left for a
/// later turn (goal.spec.ts:528). Each episode races one turn against one
/// offer, sweeping the offer across the turn, and checks before the next
/// turn can drain the inbox.
#[test]
fn dispatcher_never_strands_an_offered_event() {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    const EPISODES: usize = 20_000;
    let dispatch = super::dispatcher::Dispatchers::default();
    let applied = AtomicUsize::new(0);
    let (started, turned) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let mut stranded = None;
    std::thread::scope(|scope| {
        scope.spawn(|| {
            for episode in 1..=EPISODES {
                while started.load(SeqCst) < episode {
                    std::hint::spin_loop();
                }
                dispatch.acquire("agent", false).expect("not a mutation").finish(|_| {
                    applied.fetch_add(1, SeqCst);
                });
                turned.store(episode, SeqCst);
            }
        });
        for episode in 1..=EPISODES {
            started.store(episode, SeqCst);
            for _ in 0..(episode * 7) % 512 {
                std::hint::spin_loop();
            }
            if let Some(turn) = dispatch.offer("agent", &json!(episode)) {
                applied.fetch_add(1, SeqCst);
                turn.finish(|_| {
                    applied.fetch_add(1, SeqCst);
                });
            }
            while turned.load(SeqCst) < episode {
                std::hint::spin_loop();
            }
            if applied.load(SeqCst) < episode && stranded.is_none() {
                stranded = Some(episode);
            }
        }
    });
    assert_eq!(stranded, None, "an offered event was left in the inbox after the release");
}

fn blocked_view() -> GoalView {
    GoalView {
        goal: GoalSnapshot {
            id: "g".into(),
            revision: 2,
            objective: "Fix \"it\"".into(),
            phase: "blocked".into(),
            blocked_reason: Some(BlockReason { code: "needs-input".into(), message: "Need key".into() }),
            max_goal_rounds: 8,
        },
        rounds_started: 3,
        created_at: 1,
        updated_at: 2,
        activation: "disarmed",
    }
}

#[test]
fn goal_command_parse_and_render_match_original() {
    let parsed: Vec<GoalCommand> = ["", "  CLEAR ", "pause", "Resume", "edit", "edit  new obj ", "EDIT\tx", "editor thing", "build it"]
        .iter()
        .map(|input| parse_goal_command(input))
        .collect();
    assert_eq!(parsed, vec![
        GoalCommand::Show, GoalCommand::Clear, GoalCommand::Pause, GoalCommand::Resume, GoalCommand::InvalidEdit,
        GoalCommand::Edit("new obj".into()), GoalCommand::Edit("x".into()),
        GoalCommand::Create("editor thing".into()), GoalCommand::Create("build it".into()),
    ]);
    assert_eq!(render_goal("Goal", &blocked_view()), "Goal\nStatus: blocked\nBlocker: needs-input: Need key\nObjective: Fix \"it\"\nRounds: 3/8\nActivation: disarmed\n\nCommands: /goal edit <objective>, /goal resume, /goal clear");
    let mut active = blocked_view();
    active.goal.phase = "active".into();
    active.goal.blocked_reason = None;
    active.activation = "armed";
    assert_eq!(render_goal("Goal created", &active), "Goal created\nStatus: active\nObjective: Fix \"it\"\nRounds: 3/8\nActivation: armed\n\nCommands: /goal edit <objective>, /goal pause, /goal clear");
}

#[test]
fn goal_round_prompt_matches_original() {
    let blocks = render_goal_round_prompt(&blocked_view(), 4);
    assert_eq!(blocks, vec![json!({"type": "text", "text": "<goal_round>\nObjective: \"Fix \\\"it\\\"\"\nRound: 4/8\n\nContinue working toward the objective in this same session. Treat the current workspace, tool results, and durable session state as authoritative; inspect them instead of assuming earlier narration is still current. Make concrete progress and verify the result. Before claiming completion, gather evidence that the whole objective is achieved, read the current goal, and mark it complete. If work remains, leave the goal active for the next round. Follow the configured goal-tool policy before reporting a blocker.\n</goal_round>"})]);
}

fn assistant(seq: u64, calls: usize) -> Value {
    let content: Vec<Value> = (0..calls).map(|i| json!({"type": "tool-call", "id": format!("c{seq}-{i}"), "name": "t", "arguments": "{}"})).collect();
    json!({"seq": seq, "type": "assistant/message", "data": {"message": {"role": "assistant", "content": content}}})
}

fn tool_result(seq: u64) -> Value {
    json!({"seq": seq, "type": "tool/result", "data": {"message": {"role": "tool", "content": []}}})
}

#[test]
fn tool_pairing_balance() {
    let user = json!({"seq": 1, "type": "user/message", "data": {"role": "user", "content": []}});
    let events = vec![user, assistant(2, 2), tool_result(3), tool_result(4), assistant(5, 0)];
    let nodes = [1, 2, 3, 4, 5];
    assert_eq!(cut_balance(&events, &nodes).unwrap(), vec![true, true, false, false, true, true]);
    assert!(tool_pairing_balanced_before(&events, &nodes, 2).unwrap());
    assert!(!tool_pairing_balanced_before(&events, &nodes, 3).unwrap());
    assert!(!tool_pairing_balanced_after(&events, &nodes, 3).unwrap());
    assert!(tool_pairing_balanced_after(&events, &nodes, 4).unwrap());
    assert_eq!(tool_pairing_balanced_after(&events, &nodes, 9).unwrap_err(), "tool-pairing balance: surface seq 9 not found");
    let orphan = vec![tool_result(1)];
    assert_eq!(cut_balance(&orphan, &[1]).unwrap_err(), "tool-pairing balance: tool/result at surface seq 1 has no matching tool-call (corrupt surface)");
}

#[test]
fn argument_validation_matches_original() {
    let schema = json!({"type": "object", "additionalProperties": false, "properties": {
        "objective": {"type": "string"}, "status": {"type": "string", "enum": ["a", "b"]},
        "list": {"type": "array", "items": {"type": "integer"}}
    }, "required": ["objective"]});
    assert!(validate_args(&schema, &json!({"objective": "x"})).is_empty());
    assert_eq!(validate_args(&schema, &json!({"status": "c", "extra": 1})), vec![
        "missing required property \"objective\"".to_owned(),
        "\"status\" must be one of [\"a\",\"b\"]".to_owned(),
        "\"extra\" is not a declared property (additionalProperties: false)".to_owned(),
    ]);
    assert_eq!(validate_args(&schema, &json!({"objective": 1, "list": [1, 1.5, "x"]})), vec![
        "\"objective\" must be a string".to_owned(),
        "\"list[1]\" must be an integer".to_owned(),
        "\"list[2]\" must be an integer".to_owned(),
    ]);
    assert_eq!(validate_args(&schema, &json!("nope")), vec!["\"arguments\" must be an object".to_owned()]);
}

#[test]
fn compaction_instruction_matches_original() {
    assert_eq!(super::compaction_basic::compaction_instruction(), "You are now acting as a compaction engine for this AI coding assistant. Condense the conversation ABOVE into a structured checkpoint that lets another model resume the work with no loss of essential context.\n\nOutput EXACTLY the Markdown structure below: keep every section, in order. Use terse bullets, not prose paragraphs. Write \"(none)\" for an empty section — never drop a section.\n\n## Primary Request and Intent\n- [the user's original and evolving goals; quote verbatim where the exact wording matters]\n\n## Key Technical Concepts\n- [technologies, frameworks, patterns, and conventions in play]\n\n## Files and Code\n- [exact path: why it matters, key changes or snippets]\n\n## Errors and Fixes\n- [error: how it was resolved, plus any related user feedback]\n\n## Pending Jobs\n- [explicitly requested work not yet completed]\n\n## Current Work\n- [precisely what was in progress at this checkpoint]\n\n## Next Step\n- [the single next action, directly in line with the most recent request, or \"(none)\"]\n\n## Critical Context\n- [decisions and their rationale, constraints, user preferences, open questions, data needed to continue]\n\nRules:\n- Write concise English engineering prose. Preserve exact file paths, commands, error strings, identifiers, numeric values, function signatures, and syntax fragments.\n- Capture user feedback and explicit instructions faithfully, especially corrections.\n- Do NOT mention this summarization request or that the context was compacted.\n- Output only the checkpoint text: do not call any tool or take any other action.\n- If the conversation already contains a <compacted-summary> block, it is a PRIOR checkpoint. Do not copy it forward verbatim: preserve still-true facts, drop stale ones, and merge newer information into a single consolidated summary under the same structure.");
}

// ------------------------------------------------------------ host cases
// A real plugin host with real agents and Session logs (the same harness
// shape as plugins/fs/tests.rs). Cases follow packages/todo/tool-todo/tests,
// packages/goal/goal/tests and packages/compaction/*/tests.
mod host {
    use super::super::compaction_basic::Engine;
    use super::super::goal::{CreateGoalRequest, GoalService, GoalView};
    use super::super::tool_result_pruner::ToolResultPruner;
    use crate::plugin_host::context::Scope;
    use crate::plugin_host::registries::tools::Tools;
    use crate::plugin_host::registries::AgentRef;
    use crate::plugin_host::{Context, FiberState, Plugin, Root, RootFacts};
    use crate::plugins::agent_loop::{Agent, Agents};
    use serde_json::{json, Value};
    use std::collections::HashMap;
    use std::sync::Arc;
    use tokio::sync::watch;

    // The worker check area next to this repository (dsh-rust-port-checks is a sibling of dsh-rust-port).
    const CHECKS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../dsh-rust-port-checks/core-agentflow"
    );

    struct Harness {
        ctx: Context,
        dir: tempfile::TempDir,
    }

    fn package(name: &str) -> Arc<dyn Plugin> {
        super::super::plugin(name)
            .or_else(|| crate::plugins::core::plugin(name))
            .or_else(|| crate::plugins::agent_loop::plugin(name))
            .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
            .or_else(|| crate::plugins::interim::plugin(name))
            .unwrap_or_else(|| panic!("no plugin {name}"))
    }

    fn host(packages: &[(&str, Value)]) -> Harness {
        let base = std::fs::canonicalize(CHECKS)
            .ok()
            .filter(|dir| dir.is_dir())
            .unwrap_or_else(std::env::temp_dir);
        let dir = tempfile::Builder::new().prefix("agentflow-test-").tempdir_in(base).unwrap();
        let ctx = Root::new(RootFacts {
            home: dir.path().to_path_buf(),
            cwd: dir.path().to_string_lossy().into_owned(),
            env: HashMap::new(),
            platform: "darwin",
            resolve_package: Box::new(|_| None),
        });
        let h = Harness { ctx, dir };
        let root = h.dir.path().join("sessions").to_string_lossy().into_owned();
        h.mount("@deepseek-ai/dsh-session-persistence-jsonl", json!({"root": root, "compression": "none"}));
        for name in ["@deepseek-ai/dsh-llm", "@deepseek-ai/dsh-agent", "@deepseek-ai/dsh-agent-loop", "@deepseek-ai/dsh-system-prompt", "@deepseek-ai/dsh-tools"] {
            h.mount(name, json!({}));
        }
        for (name, config) in packages {
            h.mount(name, config.clone());
        }
        h
    }

    impl Harness {
        fn mount(&self, name: &str, config: Value) -> Arc<crate::plugin_host::Fiber> {
            let fiber = self.ctx.plugin(package(name), config, Scope::default()).expect("plugin");
            assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
            fiber
        }

        async fn agent(&self, id: &str) -> AgentRef {
            let agents = self.ctx.get::<Agents>("agents").unwrap();
            let cwd = self.dir.path().to_string_lossy().into_owned();
            let agent: Arc<Agent> = agents.create(id, &cwd, "mock", "mock").await.unwrap();
            agent
        }

        fn events(&self, agent: &AgentRef) -> Vec<Value> {
            let live = self.ctx.get::<Agents>("agents").unwrap().get(&agent.id()).unwrap();
            live.session()
                .logical_events()
                .unwrap()
                .iter()
                .map(|text| serde_json::from_str(text).unwrap())
                .collect()
        }

        async fn call(&self, agent: &AgentRef, name: &str, args: Value) -> (String, bool) {
            let tools = self.ctx.get::<Tools>("tools").unwrap();
            let (_tx, signal) = watch::channel(false);
            let id = format!("call-{}", uuid::Uuid::new_v4());
            tools
                .execute(agent, 1, 1, &[json!({"id": id, "name": name, "arguments": args.to_string()})], &signal)
                .await
                .unwrap();
            let result = self.events(agent).into_iter().rev().find(|event| event["type"] == "tool/result").unwrap();
            let message = &result["data"]["message"];
            (message["content"][0]["text"].as_str().unwrap_or_default().to_owned(), message["isError"].as_bool().unwrap())
        }

        fn todo_writes(&self, agent: &AgentRef) -> Vec<Value> {
            self.events(agent).into_iter().filter(|e| e["type"] == "todo/write").map(|e| e["data"]["todos"].clone()).collect()
        }
    }

    fn todo_host(parallel: bool) -> Harness {
        host(&[("@deepseek-ai/dsh-tool-todo", json!({"allowParallelInProgress": parallel}))])
    }

    #[tokio::test]
    async fn todo_write_records_the_list_and_counts() {
        let h = todo_host(true);
        let agent = h.agent("writer").await;
        let todos = json!([{"content": "plan", "status": "in_progress"}, {"content": "build", "status": "pending"}]);
        let (text, is_error) = h.call(&agent, "todo_write", json!({"todos": todos})).await;
        assert!(!is_error, "{text}");
        assert!(text.contains("1 pending, 1 in progress, 0 completed"), "{text}");
        assert_eq!(h.todo_writes(&agent).last(), Some(&todos));
    }

    #[tokio::test]
    async fn todo_write_stores_trimmed_content_and_replaces() {
        let h = todo_host(true);
        let agent = h.agent("trim").await;
        h.call(&agent, "todo_write", json!({"todos": [{"content": "  plan the work  ", "status": "pending"}]})).await;
        assert_eq!(h.todo_writes(&agent).last(), Some(&json!([{"content": "plan the work", "status": "pending"}])));
        let next = json!([{"content": "a", "status": "completed"}, {"content": "b", "status": "in_progress"}]);
        h.call(&agent, "todo_write", json!({"todos": next})).await;
        assert_eq!(h.todo_writes(&agent).last(), Some(&next));
    }

    #[tokio::test]
    async fn todo_write_rejects_invalid_lists_without_logging() {
        let h = todo_host(false);
        let agent = h.agent("single").await;
        let parallel = json!([{"content": "a", "status": "in_progress"}, {"content": "b", "status": "in_progress"}]);
        let cases = [
            (json!({"todos": parallel}), "at most one task may be in_progress"),
            (json!({"todos": [{"content": "x", "status": "doing"}]}), "must be one of"),
            (json!({"todos": "nope"}), "must be an array"),
            (json!({"todos": [{"content": "   ", "status": "pending"}]}), "non-empty"),
            (json!({"todos": [{"content": "dup", "status": "pending"}, {"content": "dup", "status": "completed"}]}), "duplicate"),
            (json!({"todos": [{"content": "a", "status": "pending", "children": []}]}), "not a declared property"),
        ];
        for (args, fragment) in cases {
            let (text, is_error) = h.call(&agent, "todo_write", args.clone()).await;
            assert!(is_error, "{args}");
            assert!(text.contains(fragment), "{args}: {text}");
        }
        assert!(h.todo_writes(&agent).is_empty());
        let (_, is_error) = h.call(&agent, "todo_write", json!({"todos": [{"content": "a", "status": "in_progress"}, {"content": "b", "status": "pending"}]})).await;
        assert!(!is_error);
    }

    #[tokio::test]
    async fn todo_description_follows_parallel_policy() {
        let single = todo_host(false);
        let description = |h: &Harness| {
            h.ctx.get::<Tools>("tools").unwrap().definitions().into_iter().find(|d| d.name == "todo_write").unwrap().description
        };
        let text = description(&single);
        assert!(text.contains("keep exactly one todo `in_progress`") && !text.contains("several only"));
        let text = description(&todo_host(true));
        assert!(text.contains("several only when work runs in parallel") && !text.contains("exactly one"));
    }

    #[tokio::test]
    async fn goal_service_commits_replayable_changes() {
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("goal").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let created = goals.create(&agent, &CreateGoalRequest { objective: "Ship it".into(), max_goal_rounds: Some(3.0) }).unwrap();
        assert_eq!((created.goal.revision, created.goal.phase.as_str(), created.activation), (1, "active", "armed"));
        let paused = goals.pause(&agent, &created.goal.goal_ref()).unwrap();
        assert_eq!((paused.goal.revision, paused.goal.phase.as_str()), (2, "paused"));
        // A stale ref is rejected.
        assert!(goals.pause(&agent, &created.goal.goal_ref()).is_err());
        let resumed = goals.resume(&agent, &paused.goal.goal_ref()).unwrap();
        assert_eq!(resumed.goal.phase, "active");
        let folded = super::super::goal::fold_goal(&h.events(&agent)).unwrap();
        assert_eq!(folded.goal.unwrap(), resumed.goal);
        let changes: Vec<String> = h.events(&agent).iter().filter(|e| e["type"] == "goal/change").map(|e| e["data"]["operation"].as_str().unwrap().to_owned()).collect();
        assert_eq!(changes, ["create", "pause", "resume"]);
        assert_eq!(goals.get(&agent).unwrap().unwrap(), resumed);
    }

    fn compaction_host() -> Harness {
        host(&[
            ("@deepseek-ai/dsh-token-meter", json!({})),
            ("@deepseek-ai/dsh-compaction-tool-result-pruner", json!({"thresholdChars": 60, "headChars": 10, "tailChars": 5})),
            ("@deepseek-ai/dsh-compaction-basic", json!({})),
        ])
    }

    #[tokio::test]
    async fn manual_compaction_without_history_is_a_no_op() {
        let h = compaction_host();
        let agent = h.agent("empty").await;
        let engine = h.ctx.get::<Engine>("compaction").unwrap();
        let (_tx, signal) = watch::channel(false);
        assert_eq!(engine.compact_now(&agent, &signal, None).await.unwrap(), None);
        assert_eq!(super::super::command_compact::expected_failure(super::super::compaction::ManualCode::Busy),
            "Compaction is unavailable because this process has an active compaction, or the agent is not idle.");
    }

    #[tokio::test]
    async fn pruner_replaces_oversized_tool_results_on_the_surface() {
        let h = compaction_host();
        let agent = h.agent("prune").await;
        agent.append("user/message", json!({"role": "user", "content": [{"type": "text", "text": "go"}], "source": {"kind": "user"}, "id": "u1"}), None, true).unwrap();
        agent.append("assistant/message", json!({"turn": 1, "step": 1, "message": {"role": "assistant", "content": [{"type": "tool-call", "id": "c1", "name": "t", "arguments": "{}"}], "source": {"kind": "model", "provider": "mock", "model": "mock"}, "id": "a1"}, "stream": []}), None, true).unwrap();
        let big = format!("{}{}", "a".repeat(40), "z".repeat(40));
        let result_seq = agent.append("tool/result", json!({"turn": 1, "step": 1, "message": {"role": "tool", "source": {"kind": "tool", "callId": "c1"}, "toolCallId": "c1", "content": [{"type": "text", "text": big}], "isError": false, "id": "r1"}}), None, true).unwrap();
        let pruner = h.ctx.get::<ToolResultPruner>("toolResultPruner").unwrap();
        let (entries, removed) = pruner.prune_session(&agent).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!((entries[0].original_seq, entries[0].chars_before, entries[0].chars_after), (result_seq, 80, 10 + 39 + 5));
        assert_eq!(removed, 80 - 54);
        let events = h.events(&agent);
        let prune = events.iter().find(|e| e["type"] == "compaction/prune").unwrap();
        assert_eq!(prune["data"]["shadowedSeqs"], json!([result_seq]));
        let replacement = events.iter().rev().find(|e| e["type"] == "tool/result").unwrap();
        assert_eq!(replacement["data"]["message"]["content"][0]["text"], json!(format!("aaaaaaaaaa\n\n[... tool result middle pruned ...]\n\nzzzzz")));
        // The surface now carries the replacement in the original position.
        let surface = super::super::interim_host::SessionSurface::of_events(&events).unwrap();
        assert_eq!(surface.nodes.len(), 3);
        assert_eq!(surface.nodes[2], replacement["seq"].as_u64().unwrap());
        // A second pass finds nothing over the threshold.
        assert!(pruner.prune_session(&agent).unwrap().0.is_empty());
    }

    // ------------------------------------------------ scripted model calls

    use crate::plugin_host::registries::llm::{
        Adapter, BoxStream, ChunkStream, GenerateOptions, Llm, ModelInfo,
    };
    use crate::plugin_host::BoxFuture;
    use std::collections::VecDeque;
    use std::sync::Mutex;
    use std::time::Duration;
    use tokio::sync::Semaphore;

    /// One scripted reply: optional gate, then chunks.
    struct Reply {
        gate: Option<Arc<Semaphore>>,
        chunks: Vec<Value>,
    }

    #[derive(Default)]
    struct Script {
        replies: Mutex<VecDeque<Reply>>,
        bodies: Mutex<Vec<Value>>,
    }

    impl Script {
        /// Resolve once more than `count` model calls were made.
        async fn called_after(&self, count: usize) {
            while self.bodies.lock().unwrap().len() <= count {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        }
    }

    struct ScriptedStream {
        gate: Option<Arc<Semaphore>>,
        chunks: VecDeque<Value>,
    }

    impl ChunkStream for ScriptedStream {
        fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
            Box::pin(async move {
                if let Some(gate) = self.gate.take() {
                    gate.acquire().await.unwrap().forget();
                }
                let chunk = self.chunks.pop_front();
                if chunk.as_ref().is_some_and(|chunk| chunk["type"] == STALL) {
                    std::future::pending::<()>().await;
                }
                chunk
            })
        }
    }

    /// A scripted chunk at which the stream stalls for ever.
    const STALL: &str = "test/stall";

    struct ScriptedAdapter(Arc<Script>);

    impl Adapter for ScriptedAdapter {
        fn model_info(&self, _provider: &str, _model: &str) -> Result<ModelInfo, String> {
            Ok(ModelInfo { context_window: Some(1_000_000), ..ModelInfo::default() })
        }
        fn stream(&self, options: GenerateOptions) -> BoxStream {
            self.0.bodies.lock().unwrap().push(options.body.clone());
            let reply = self.0.replies.lock().unwrap().pop_front().unwrap_or_else(|| text_reply("ok"));
            Box::new(ScriptedStream { gate: reply.gate, chunks: reply.chunks.into() })
        }
    }

    /// A complete assistant text reply with block events.
    fn text_reply(text: &str) -> Reply {
        Reply {
            gate: None,
            chunks: vec![
                json!({"type": "block-start", "index": 0, "blockType": "text"}),
                json!({"type": "text-delta", "index": 0, "text": text}),
                json!({"type": "block-end", "index": 0, "block": {"type": "text", "text": text}}),
                json!({"type": "usage", "usage": {"inputTokens": 10, "outputTokens": 2, "totalTokens": 12}}),
                json!({"type": "finish", "reason": {"kind": "stop"}}),
            ],
        }
    }

    impl Harness {
        fn script(&self) -> Arc<Script> {
            let script = Arc::new(Script::default());
            let llm = self.ctx.get::<Llm>("llm").unwrap();
            llm.register_adapter(&self.ctx, vec!["mock".into()], Arc::new(ScriptedAdapter(script.clone()))).unwrap();
            script
        }

        fn live(&self, agent: &AgentRef) -> Arc<Agent> {
            self.ctx.get::<Agents>("agents").unwrap().get(&agent.id()).unwrap()
        }

        /// Queue human input and wait until the agent is idle again.
        async fn turn(&self, agent: &AgentRef, text: &str) {
            let live = self.live(agent);
            let message = super::super::user_message(vec![super::super::text_block(text)], json!({"kind": "user"}));
            live.followup(message).unwrap();
            tokio::time::timeout(Duration::from_secs(10), live.when_idle()).await.expect("turn settles");
        }
    }

    async fn wait_until(mut done: impl FnMut() -> bool) -> bool {
        for _ in 0..1000 {
            if done() {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        false
    }

    fn of_type<'a>(events: &'a [Value], kind: &str) -> Vec<&'a Value> {
        events.iter().filter(|event| event["type"] == kind).collect()
    }

    #[tokio::test]
    async fn manual_compaction_replaces_history_closes_and_flushes() {
        let h = compaction_host();
        let script = h.script();
        let agent = h.agent("compact").await;
        h.turn(&agent, &"long history ".repeat(400)).await;
        h.turn(&agent, "and a short follow-up").await;
        // The summarizer answers delta-only (no block events), as a
        // delta-only provider does (assembler.ts:38).
        script.replies.lock().unwrap().push_back(Reply {
            gate: None,
            chunks: vec![
                json!({"type": "text-delta", "index": 0, "text": "Short "}),
                json!({"type": "text-delta", "index": 0, "text": "summary."}),
                json!({"type": "finish", "reason": {"kind": "stop"}}),
            ],
        });
        let engine = h.ctx.get::<Engine>("compaction").unwrap();
        let (_tx, signal) = watch::channel(false);
        let result = engine.compact_now(&agent, &signal, Some("cmd-1".into())).await.unwrap().expect("compacted");
        assert!(!result.shadowed_seqs.is_empty());
        assert_eq!(result.summary, vec![json!({"type": "text", "text": "Short summary."})]);
        let body = script.bodies.lock().unwrap().last().cloned().unwrap();
        assert_eq!(body["purpose"], "compaction");
        assert!(body["toolHistory"].is_object(), "{body}");
        let events = h.events(&agent);
        let start = of_type(&events, "compaction/start");
        let end = of_type(&events, "compaction/end");
        assert_eq!((start.len(), end.len()), (1, 1));
        assert!(end[0]["data"].get("error").is_none(), "{}", end[0]);
        assert_eq!(start[0]["data"]["sourceCommandId"], "cmd-1");
        let summary = of_type(&events, "compaction/summary");
        let replacement = events.iter().find(|event| event["type"] == "user/message" && event["surfaceOp"].is_object()).unwrap();
        let seq = |event: &Value| event["seq"].as_u64().unwrap();
        assert!(seq(start[0]) < seq(summary[0]) && seq(summary[0]) < seq(replacement) && seq(replacement) < seq(end[0]));
        assert_eq!(result.end_seq, seq(end[0]));
        let surface = super::super::interim_host::SessionSurface::of_events(
            &events.iter().filter(|event| event["type"] != "session").cloned().collect::<Vec<_>>(),
        )
        .unwrap();
        assert!(surface.nodes.contains(&seq(replacement)));
        assert!(result.shadowed_seqs.iter().all(|shadowed| !surface.nodes.contains(shadowed)));
        // Flushed: the closing event is durable in the session file.
        let mut durable = String::new();
        for entry in walk(&h.dir.path().join("sessions")) {
            durable.push_str(&std::fs::read_to_string(entry).unwrap_or_default());
        }
        assert!(durable.contains("compaction/end"), "session file lacks the close");
    }

    fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(walk(&path));
            } else {
                files.push(path);
            }
        }
        files
    }

    /// The summarizer fails on the first invalid chunk, as the original's
    /// `for await (…) assembler.push(chunk)` does (summarizer.ts:161), even
    /// when the provider stalls after it.
    #[tokio::test]
    async fn summarizer_fails_on_the_first_invalid_chunk() {
        let h = compaction_host();
        let script = h.script();
        let agent = h.agent("invalid").await;
        h.turn(&agent, &"long history ".repeat(400)).await;
        h.turn(&agent, "and a short follow-up").await;
        script.replies.lock().unwrap().push_back(Reply {
            gate: None,
            chunks: vec![json!({"type": "bogus-chunk"}), json!({"type": STALL})],
        });
        let engine = h.ctx.get::<Engine>("compaction").unwrap();
        let (_tx, signal) = watch::channel(false);
        let failure = tokio::time::timeout(Duration::from_secs(10), engine.compact_now(&agent, &signal, None))
            .await
            .expect("fails without waiting for the stream to end")
            .unwrap_err();
        let text = super::super::compaction_basic::error_chain(&failure);
        assert!(text.contains("unreachable variant in BlockAssembler.push"), "{text}");
    }

    #[tokio::test]
    async fn dropped_compaction_closes_before_the_next_one() {
        let h = compaction_host();
        let script = h.script();
        let agent = h.agent("interrupt").await;
        h.turn(&agent, &"long history ".repeat(400)).await;
        h.turn(&agent, "and a short follow-up").await;
        // The summarizer never answers; the transaction future is dropped
        // while it waits, as the agent drops a pre-step on Stop.
        script.replies.lock().unwrap().push_back(Reply { gate: Some(Arc::new(Semaphore::new(0))), chunks: vec![] });
        let engine = h.ctx.get::<Engine>("compaction").unwrap();
        let (_tx, signal) = watch::channel(false);
        let before = script.bodies.lock().unwrap().len();
        tokio::select! {
            biased;
            _ = script.called_after(before) => {}
            _ = engine.compact_now(&agent, &signal, None) => panic!("the summarizer cannot answer"),
        }
        let events = h.events(&agent);
        let end = of_type(&events, "compaction/end");
        assert_eq!((of_type(&events, "compaction/start").len(), end.len()), (1, 1));
        assert_eq!(end[0]["data"]["error"], "This operation was aborted");
        // The next compaction is not reported busy.
        script.replies.lock().unwrap().push_back(text_reply("Short summary."));
        let result = engine.compact_now(&agent, &signal, None).await.unwrap();
        assert!(result.is_some());
    }

    /// A goal created while a human turn runs, with more human input queued
    /// behind it; returns once `done` holds for the log (or times out).
    async fn competing_round(done: impl Fn(&[Value]) -> bool) -> (Harness, AgentRef, Vec<Value>, bool) {
        let h = host(&[("@deepseek-ai/dsh-goal", json!({})), ("@deepseek-ai/dsh-goal-round-driver", json!({}))]);
        let script = h.script();
        let agent = h.agent("rounds").await;
        let live = h.live(&agent);
        // Hold the first human turn inside its model call.
        let gate = Arc::new(Semaphore::new(0));
        let mut first = text_reply("first answer");
        first.gate = Some(gate.clone());
        script.replies.lock().unwrap().push_back(first);
        live.followup(super::super::user_message(vec![super::super::text_block("first")], json!({"kind": "user"}))).unwrap();
        script.called_after(0).await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        goals.create(&agent, &CreateGoalRequest { objective: "Finish".into(), max_goal_rounds: Some(1.0) }).unwrap();
        live.followup(super::super::user_message(vec![super::super::text_block("second")], json!({"kind": "user"}))).unwrap();
        gate.add_permits(1);
        let reached = wait_until(|| done(&h.events(&agent))).await;
        let events = h.events(&agent);
        (h, agent, events, reached)
    }

    fn trace(events: &[Value]) -> String {
        events
            .iter()
            .map(|event| format!("{} {} {}", event["seq"], event["type"], event["data"].to_string().chars().take(160).collect::<String>()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn is_round_queue(event: &Value) -> bool {
        event["type"] == "agent/inbox/spliced" && event["data"]["inserted"][0]["source"]["kind"] == "goal"
    }

    #[tokio::test]
    async fn goal_round_is_reserved_only_behind_competing_human_input() {
        let (_h, _agent, events, reached) = competing_round(|events| events.iter().any(is_round_queue)).await;
        assert!(reached, "{}", trace(&events));
        let queued = events.iter().position(is_round_queue).unwrap();
        let before: Vec<&str> = of_type(&events[..queued], "user/message")
            .iter()
            .map(|event| event["data"]["content"][0]["text"].as_str().unwrap())
            .collect();
        // Both human inputs were admitted before the driver reserved round 1,
        // and the reservation follows the second turn's end.
        assert_eq!(before, ["first", "second"]);
        assert_eq!(events[queued - 1]["type"], "turn/end");
        let round = &events[queued]["data"]["inserted"][0]["source"];
        assert_eq!((round["revision"].as_u64(), round["round"].as_u64()), (Some(1), Some(1)));
    }

    /// goal-round-driver.spec.ts "admits exact numbered rounds until the
    /// durable round cap": each admitted round starts a request series.
    #[tokio::test]
    async fn admits_exact_numbered_rounds_until_the_durable_round_cap() {
        let h = host(&[("@deepseek-ai/dsh-goal", json!({})), ("@deepseek-ai/dsh-goal-round-driver", json!({}))]);
        let script = h.script();
        script.replies.lock().unwrap().extend([text_reply("round one"), text_reply("round two")]);
        let agent = h.agent("round-cap").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let created = goals
            .create(&agent, &CreateGoalRequest { objective: "finish twice".into(), max_goal_rounds: Some(2.0) })
            .unwrap();
        let blocked = |events: &[Value]| {
            events.iter().any(|event| event["type"] == "goal/change" && event["data"]["operation"] == "block")
        };
        let reached = wait_until(|| blocked(&h.events(&agent))).await;
        let events = h.events(&agent);
        assert!(reached, "{}", trace(&events));
        let goal = goals.get(&agent).unwrap().unwrap();
        assert_eq!(goal.goal.id, created.goal.id);
        assert_eq!((goal.goal.phase.as_str(), goal.rounds_started, goal.activation), ("blocked", 2, "disarmed"));
        let reason = goal.goal.blocked_reason.unwrap();
        assert_eq!(
            (reason.code.as_str(), reason.message.as_str()),
            ("round-limit", "Goal reached its configured limit of 2 rounds.")
        );
        assert_eq!(script.bodies.lock().unwrap().len(), 2);
        let rounds: Vec<u64> = of_type(&events, "user/message")
            .iter()
            .filter(|event| event["data"]["source"]["kind"] == "goal")
            .filter_map(|event| event["data"]["source"]["round"].as_u64())
            .filter(|round| *round > 0)
            .collect();
        assert_eq!(rounds, [1, 2]);
        let bodies = script.bodies.lock().unwrap();
        assert!(bodies[0].to_string().contains("Round: 1/2"));
        assert!(bodies[1].to_string().contains("Round: 2/2"));
        let reasons: Vec<&Value> = of_type(&events, "request/header").into_iter().map(|event| &event["data"]["reason"]).collect();
        assert_eq!(reasons, [&json!("initial"), &json!("series")], "{}", trace(&events));
    }

    #[tokio::test]
    async fn goal_round_is_admitted_behind_competing_human_input() {
        let done = |events: &[Value]| events.iter().any(|event| event["type"] == "goal/change" && event["data"]["operation"] == "block");
        let (h, agent, events, reached) = competing_round(done).await;
        assert!(reached, "{}", trace(&events));
        let inputs: Vec<String> = of_type(&events, "user/message")
            .iter()
            .map(|event| match event["data"]["source"]["kind"].as_str().unwrap() {
                "goal" => format!("goal round {}", event["data"]["source"]["round"]),
                _ => event["data"]["content"][0]["text"].as_str().unwrap().to_owned(),
            })
            .collect();
        assert_eq!(inputs, ["first", "second", "goal round 1"]);
        let goal = h.ctx.get::<GoalService>("goals").unwrap().get(&agent).unwrap().unwrap();
        assert_eq!((goal.goal.phase.as_str(), goal.rounds_started), ("blocked", 1));
        assert_eq!(goal.goal.blocked_reason.unwrap().code, "round-limit");
    }

    #[tokio::test]
    async fn goal_changes_publish_after_the_append() {
        use super::super::goal::GoalChangedEvent;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("publish").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let seen: Arc<Mutex<Vec<(String, usize)>>> = Arc::default();
        let (record, ctx) = (seen.clone(), h.ctx.clone());
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(move |agent: &AgentRef, change| {
                let live = ctx.get::<Agents>("agents").unwrap().get(&agent.id()).unwrap();
                let logged = live.session().logical_events().unwrap().iter().filter(|text| text.contains("goal/change")).count();
                record.lock().unwrap().push((change.operation.clone(), logged));
            }))
            .unwrap();
        let created = goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        goals.pause(&agent, &created.goal.goal_ref()).unwrap();
        assert_eq!(*seen.lock().unwrap(), [("create".to_owned(), 1), ("pause".to_owned(), 2)]);
        // Concurrent mutations on one revision: exactly one wins. Concurrent
        // callers are tasks on the host thread (thread policy), as they are
        // callers on the original's one event loop.
        let paused = goals.get(&agent).unwrap().unwrap().goal.goal_ref();
        let contenders: Vec<_> = (0..4)
            .map(|_| {
                let (goals, agent, paused) = (goals.clone(), agent.clone(), paused.clone());
                tokio::spawn(async move {
                    tokio::task::yield_now().await;
                    goals.resume(&agent, &paused).is_ok()
                })
            })
            .collect();
        let mut results = Vec::new();
        for contender in contenders {
            results.push(contender.await.unwrap());
        }
        assert_eq!(results.iter().filter(|ok| **ok).count(), 1, "{results:?}");
    }

    #[test]
    fn repeat_identity_matches_javascript_stringify() {
        use super::super::repeat_tool_reminder::{canonicalize, js_number_string};
        assert_eq!(canonicalize(&json!({"b": 1.0, "10": true, "2": null, "a": [1.5, 1e21, 1e-7]})),
            "{\"2\":null,\"10\":true,\"a\":[1.5,1e+21,1e-7],\"b\":1}");
        assert_eq!(js_number_string(123456789012.0), "123456789012");
        assert_eq!(js_number_string(-0.000001), "-0.000001");
        assert_eq!(js_number_string(1.2345e-7), "1.2345e-7");
    }

    #[test]
    fn assembler_keeps_first_seen_order_and_first_close() {
        let mut assembler = super::super::assembler::BlockAssembler::default();
        for chunk in [
            json!({"type": "text-delta", "index": 3, "text": "late"}),
            json!({"type": "block-start", "index": 1, "blockType": "text"}),
            json!({"type": "text-delta", "index": 1, "text": "x"}),
            json!({"type": "block-end", "index": 1, "block": {"type": "text", "text": "first"}}),
            json!({"type": "block-end", "index": 1, "block": {"type": "text", "text": "second"}}),
            json!({"type": "text-delta", "index": 1, "text": "ignored"}),
        ] {
            assembler.push(&chunk).unwrap();
        }
        assert_eq!(assembler.blocks().unwrap(), vec![json!({"type": "text", "text": "late"}), json!({"type": "text", "text": "first"})]);
        let replayed = super::super::assembler::assemble_assistant_stream(&[
            json!({"type": "text-chunks", "index": 0, "texts": ["a", "b"]}),
            json!({"type": "tool-call-chunks", "index": 1, "id": "c", "name": "t", "args": ["{", "}"]}),
        ])
        .unwrap();
        assert_eq!(replayed.blocks().unwrap(), vec![
            json!({"type": "text", "text": "ab"}),
            json!({"type": "tool-call", "id": "c", "name": "t", "arguments": "{}"}),
        ]);
    }

    #[test]
    fn assembler_rejects_unknown_variants() {
        let mut assembler = super::super::assembler::BlockAssembler::default();
        assert_eq!(assembler.push(&json!({"type": "mystery"})).unwrap_err(), "unreachable variant in BlockAssembler.push: {\"type\":\"mystery\"}");
        let replayed = super::super::assembler::assemble_assistant_stream(&[json!({"type": "odd"})]);
        assert_eq!(replayed.err().unwrap(), "unreachable variant in assembleAssistantStream: {\"type\":\"odd\"}");
    }

    #[test]
    fn derived_messages_skip_empty_and_keep_developer() {
        use super::super::interim_host::derive_event_message;
        let developer = json!({"type": "developer/message", "data": {"message": {"role": "developer", "content": [{"type": "text", "text": "d"}]}}});
        assert!(derive_event_message(&developer).is_some());
        let empty = json!({"type": "assistant/message", "data": {"message": {"role": "assistant", "content": []}}});
        assert!(derive_event_message(&empty).is_none());
        let system = json!({"type": "system/message", "data": {"message": {"role": "system", "content": ""}}});
        assert!(derive_event_message(&system).is_none());
    }

    #[tokio::test]
    async fn nested_goal_mutation_during_publication_fails() {
        use crate::plugin_host::registries::agents::SessionEvent;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("nested").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let nested: Arc<Mutex<Vec<String>>> = Arc::default();
        let observed: Arc<Mutex<Option<GoalView>>> = Arc::default();
        let (record, seen, service) = (nested.clone(), observed.clone(), goals.clone());
        h.ctx
            .on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
                if event["type"] == "goal/change" && event["data"]["operation"] == "create" {
                    // goal.spec.ts:500: a reentrant observer reads the committed view.
                    let current = service.get(agent).unwrap().unwrap();
                    *seen.lock().unwrap() = Some(current.clone());
                    let outcome = service.pause(agent, &current.goal.goal_ref()).map(|_| ()).map_err(|error| error.message);
                    record.lock().unwrap().push(format!("{outcome:?}"));
                }
            }))
            .unwrap();
        let created = goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        assert_eq!(created.activation, "armed");
        assert_eq!(observed.lock().unwrap().as_ref(), Some(&created));
        assert_eq!(*nested.lock().unwrap(), [format!("{:?}", Err::<(), _>(super::super::interim_host::REENTRANT_APPEND))]);
        let changes = h.events(&agent).iter().filter(|event| event["type"] == "goal/change").count();
        assert_eq!(changes, 1);
    }

    /// goal/changed listener 1 pauses during create: the nested pause reaches
    /// every listener before listener 2 receives create, and create returns
    /// its own snapshot with the activation read afterwards (index.ts:597).
    #[tokio::test]
    async fn nested_goal_changes_dispatch_depth_first() {
        use super::super::goal::GoalChangedEvent;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("depth").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let order: Arc<Mutex<Vec<String>>> = Arc::default();
        let (first, service) = (order.clone(), goals.clone());
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(move |agent: &AgentRef, change| {
                first.lock().unwrap().push(format!("1:{}", change.operation));
                if change.operation == "create" {
                    service.pause(agent, &change.goal_ref).unwrap();
                }
            }))
            .unwrap();
        let second = order.clone();
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(move |_agent: &AgentRef, change| {
                second.lock().unwrap().push(format!("2:{}", change.operation));
            }))
            .unwrap();
        let created = goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        assert_eq!(*order.lock().unwrap(), ["1:create", "1:pause", "2:pause", "2:create"]);
        assert_eq!((created.goal.revision, created.goal.phase.as_str(), created.activation), (1, "active", "disarmed"));
        let current = goals.get(&agent).unwrap().unwrap();
        assert_eq!((current.goal.revision, current.goal.phase.as_str()), (2, "paused"));
    }

    /// A `session/event` listener on agent A mutates agent B.
    #[tokio::test]
    async fn cross_agent_mutation_from_a_listener_succeeds() {
        use crate::plugin_host::registries::agents::SessionEvent;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let a = h.agent("cross-a").await;
        let b = h.agent("cross-b").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let outcome: Arc<Mutex<Vec<String>>> = Arc::default();
        let (record, service, other) = (outcome.clone(), goals.clone(), b.clone());
        h.ctx
            .on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
                if agent.id() == "cross-a" && event["type"] == "goal/change" {
                    let result = service.create(&other, &CreateGoalRequest { objective: "B".into(), max_goal_rounds: None });
                    record.lock().unwrap().push(format!("{:?}", result.map(|view| view.activation).map_err(|error| error.message)));
                }
            }))
            .unwrap();
        goals.create(&a, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        assert_eq!(*outcome.lock().unwrap(), [format!("{:?}", Ok::<_, String>("armed"))]);
        assert_eq!(goals.get(&b).unwrap().unwrap().goal.objective, "B");
    }

    /// goal.spec.ts:470: a failing observer is contained and later observers run.
    #[tokio::test]
    async fn panicking_goal_observer_is_contained() {
        use super::super::goal::GoalChangedEvent;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("panics").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(|_agent: &AgentRef, _change| panic!("broken observer")))
            .unwrap();
        let seen: Arc<Mutex<Vec<String>>> = Arc::default();
        let record = seen.clone();
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(move |_agent: &AgentRef, change| {
                record.lock().unwrap().push(change.operation.clone());
            }))
            .unwrap();
        let created = goals.create(&agent, &CreateGoalRequest { objective: "notify".into(), max_goal_rounds: None }).unwrap();
        assert_eq!(created.goal.phase, "active");
        assert_eq!(*seen.lock().unwrap(), ["create"]);
        // The dispatcher was released: the next mutation still runs.
        goals.pause(&agent, &created.goal.goal_ref()).unwrap();
        assert_eq!(*seen.lock().unwrap(), ["create", "pause"]);
    }

    /// An external goal/change delivered by another caller (a second task on
    /// the host thread, as callers share the original's one loop) while this
    /// task takes and releases the dispatcher between its own calls is
    /// applied, never stranded (goal.spec.ts:528 disarm), 200 times.
    #[tokio::test]
    async fn external_change_is_never_stranded_on_release() {
        use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("stranded").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        for round in 0..200 {
            let created = goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
            assert_eq!(created.activation, "armed");
            let mut edited = created.goal.to_json();
            edited["revision"] = json!(created.goal.revision + 1);
            edited["objective"] = json!(format!("external {round}"));
            let change = json!({"kind": "goal/change", "version": 1, "operation": "edit", "goal": edited,
                "roundsStarted": created.rounds_started, "createdAt": created.created_at, "updatedAt": created.updated_at});
            let done = Arc::new(AtomicBool::new(false));
            let external = {
                let (agent, done) = (agent.clone(), done.clone());
                tokio::spawn(async move {
                    // Let the other task take the dispatcher first.
                    for _ in 0..round % 3 {
                        tokio::task::yield_now().await;
                    }
                    agent.append("goal/change", change, None, false).unwrap();
                    done.store(true, SeqCst);
                })
            };
            // Hold and release the dispatcher repeatedly (a refused resume
            // changes nothing) while the other task delivers.
            while !done.load(SeqCst) {
                assert!(goals.resume(&agent, &created.goal.goal_ref()).is_err());
                tokio::task::yield_now().await;
            }
            external.await.unwrap();
            let current = goals.get(&agent).unwrap().unwrap();
            assert_eq!((current.goal.revision, current.activation), (created.goal.revision + 1, "disarmed"), "round {round}");
            goals.complete(&agent, &current.goal.goal_ref()).unwrap();
        }
    }

    #[tokio::test]
    async fn goal_activation_survives_interleaved_appends() {
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("interleave").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        // The writer is another task on the host thread; both yield between
        // their calls so the appends interleave with the goal's turns.
        let writer = {
            let (agent, stop) = (agent.clone(), stop.clone());
            tokio::spawn(async move {
                let mut count = 0u64;
                while !stop.load(std::sync::atomic::Ordering::SeqCst) && count < 400 {
                    count += 1;
                    let id = format!("noise-{count}");
                    agent.append("user/message", json!({"role": "user", "content": [{"type": "text", "text": "noise"}], "source": {"kind": "user"}, "id": id}), None, true).unwrap();
                    tokio::task::yield_now().await;
                }
            })
        };
        // Every activation change; a commit's activation is applied once, so
        // a late listener never re-arms after the explicit disarm below.
        let arms = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counted = arms.clone();
        h.ctx
            .on::<super::super::goal::GoalActivationChangedEvent>(Arc::new(move |payload: &Value| {
                if payload["goal"]["activation"] == "armed" {
                    counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                }
            }))
            .unwrap();
        for _ in 0..20 {
            let created = goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
            assert_eq!(created.activation, "armed");
            tokio::task::yield_now().await;
            assert_eq!(goals.get(&agent).unwrap().unwrap().activation, "armed");
            tokio::task::yield_now().await;
            goals.disarm(&agent).unwrap();
            tokio::task::yield_now().await;
            goals.complete(&agent, &created.goal.goal_ref()).unwrap();
            tokio::task::yield_now().await;
        }
        stop.store(true, std::sync::atomic::Ordering::SeqCst);
        writer.await.unwrap();
        assert_eq!(arms.load(std::sync::atomic::Ordering::SeqCst), 20);
    }

    #[tokio::test]
    async fn driver_unload_awaits_retiring_and_replacement_tasks() {
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("drain").await;
        let probe = super::super::goal_round_driver::unload_drain_probe(&h.ctx, &agent).await;
        // Each spawn's handle is already stored when the state lock is released.
        assert_eq!(probe.runs_at_release, [1, 2]);
        // The replacement did not drop the retiring task's handle.
        assert_eq!(probe.runs_before_unload, 2);
        // Unload returned only after both tasks finished.
        assert_eq!(probe.finished_after_unload, [true, true]);
    }

    /// Pinned teardown (goal-round-driver.spec.ts:1100): unloading the driver
    /// when its queued round reaches the inbox cancels the round and awaits
    /// the driver task. The goal stays active and disarmed with no round
    /// started, and the model is never called.
    #[tokio::test]
    async fn driver_unload_cancels_a_queued_round() {
        use crate::plugin_host::registries::agents::AgentInboxInserted;
        use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let driver = h.mount("@deepseek-ai/dsh-goal-round-driver", json!({}));
        let script = h.script();
        let agent = h.agent("teardown").await;
        let unloading = Arc::new(AtomicBool::new(false));
        let (ctx, flag) = (h.ctx.clone(), unloading.clone());
        h.ctx
            .on::<AgentInboxInserted>(Arc::new(move |_agent: &AgentRef, message: &Value| {
                if message["source"]["kind"] == "goal" && !flag.swap(true, SeqCst) {
                    driver.stop(&ctx);
                }
            }))
            .unwrap();
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        goals.create(&agent, &CreateGoalRequest { objective: "unload while queued".into(), max_goal_rounds: None }).unwrap();
        assert!(wait_until(|| unloading.load(SeqCst)).await, "the round never reached the inbox");
        tokio::time::timeout(Duration::from_secs(10), h.ctx.root().settle()).await.expect("unload settles");
        tokio::time::timeout(Duration::from_secs(10), h.live(&agent).when_idle()).await.unwrap();
        let view = goals.get(&agent).unwrap().unwrap();
        let events = h.events(&agent);
        assert_eq!((view.goal.phase.as_str(), view.activation, view.rounds_started), ("active", "disarmed", 0), "{}", trace(&events));
        assert_eq!(script.bodies.lock().unwrap().len(), 0, "{}", trace(&events));
    }

    /// A drive that passed its readiness check while unload snapshots the
    /// driver installs nothing and submits nothing (index.ts:455-480).
    #[tokio::test]
    async fn drive_after_the_unload_snapshot_submits_nothing() {
        use super::super::goal_round_driver::BEFORE_INSTALL;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let driver = h.mount("@deepseek-ai/dsh-goal-round-driver", json!({}));
        let script = h.script();
        let agent = h.agent("install-race").await;
        let ctx = h.ctx.clone();
        BEFORE_INSTALL.lock().unwrap().insert("install-race".into(), Box::new(move || driver.stop(&ctx)));
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        goals.create(&agent, &CreateGoalRequest { objective: "race".into(), max_goal_rounds: None }).unwrap();
        assert!(wait_until(|| !BEFORE_INSTALL.lock().unwrap().contains_key("install-race")).await, "the drive never reached installation");
        tokio::time::timeout(Duration::from_secs(10), h.ctx.root().settle()).await.expect("unload settles");
        tokio::time::timeout(Duration::from_secs(10), h.live(&agent).when_idle()).await.unwrap();
        let view = goals.get(&agent).unwrap().unwrap();
        let events = h.events(&agent);
        assert_eq!((view.activation, view.rounds_started), ("disarmed", 0), "{}", trace(&events));
        assert_eq!(script.bodies.lock().unwrap().len(), 0, "{}", trace(&events));
        // Nothing was submitted at all (not queued and then retracted).
        let queued_round = events.iter().any(|event| {
            event["type"] == "agent/inbox/spliced"
                && event["data"]["inserted"].as_array().is_some_and(|inserted| inserted.iter().any(|message| message["source"]["kind"] == "goal"))
        });
        assert!(!queued_round, "{}", trace(&events));
    }

    fn external_edit(goals: &GoalService, agent: &AgentRef, objective: &str) -> Value {
        let current = goals.get(agent).unwrap().unwrap();
        let mut edited = current.goal.to_json();
        edited["revision"] = json!(current.goal.revision + 1);
        edited["objective"] = json!(objective);
        json!({"kind": "goal/change", "version": 1, "operation": "edit", "goal": edited,
            "roundsStarted": current.rounds_started, "createdAt": current.created_at, "updatedAt": current.updated_at})
    }

    /// An external change appended while a `goal/changed` observer runs (a
    /// synchronous nested append, the only way another write reaches the
    /// session during the observer on the original's one loop) disarms
    /// before a nested edit reads the activation, and the edit keeps it
    /// disarmed (goal index.ts:262, 598).
    #[tokio::test]
    async fn nested_edit_after_an_external_change_keeps_it_disarmed() {
        use super::super::goal::{EditGoalRequest, GoalChangedEvent};
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("external-nested").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let service = goals.clone();
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(move |agent: &AgentRef, change| {
                if change.operation != "create" {
                    return;
                }
                let external = external_edit(&service, agent, "external");
                agent.append("goal/change", external, None, false).unwrap();
                let current = service.get(agent).unwrap().unwrap();
                let request = EditGoalRequest { objective: Some("local".into()), max_goal_rounds: None };
                service.edit(agent, &current.goal.goal_ref(), &request).unwrap();
            }))
            .unwrap();
        goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        let current = goals.get(&agent).unwrap().unwrap();
        assert_eq!((current.goal.revision, current.goal.objective.as_str(), current.activation), (3, "local", "disarmed"));
    }

    /// A `goal/changed` observer whose work pauses the same agent completes,
    /// as the synchronous nested call does in the original (dispatch.ts:127).
    /// Under the thread policy a worker never touches host state, so the
    /// observer makes the call itself on the host thread.
    #[tokio::test]
    async fn observer_joining_a_worker_that_mutates_the_agent_completes() {
        use super::super::goal::GoalChangedEvent;
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("join-worker").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let service = goals.clone();
        h.ctx
            .on::<GoalChangedEvent>(Arc::new(move |agent: &AgentRef, change| {
                if change.operation != "create" {
                    return;
                }
                service.pause(agent, &change.goal_ref).map(|_| ()).map_err(|error| error.message).unwrap();
            }))
            .unwrap();
        goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        let current = goals.get(&agent).unwrap().unwrap();
        assert_eq!((current.goal.revision, current.goal.phase.as_str(), current.activation), (2, "paused", "disarmed"));
    }

    /// A cycle across two agents' publications: A's create publishes and its
    /// listener creates B's goal; B's listener, nested inside A's
    /// publication, pauses A. The pause fails as the pinned nested append
    /// does, instead of committing a pause that A's create then overwrites
    /// with `armed` (session index.ts:659); A's listener then edits B, whose
    /// publication is over (single loop: the nesting is the only cycle).
    #[tokio::test]
    async fn cycle_mutation_into_a_publishing_goal_is_refused() {
        use super::super::goal::EditGoalRequest;
        use super::super::interim_host::{on_session_event, REENTRANT_APPEND};
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let a = h.agent("cycle-a").await;
        let b = h.agent("cycle-b").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let created_b: Arc<Mutex<Option<Result<(), String>>>> = Arc::default();
        let paused: Arc<Mutex<Option<Result<(), String>>>> = Arc::default();
        let edited: Arc<Mutex<Option<Result<(), String>>>> = Arc::default();
        let (service, (a_id, b_id)) = (goals.clone(), (a.clone(), b.clone()));
        let (created_slot, paused_slot, edited_slot) = (created_b.clone(), paused.clone(), edited.clone());
        on_session_event(&h.ctx, move |agent: &AgentRef, event: &Value| {
            if event["type"] != "goal/change" || event["data"]["operation"] != "create" {
                return;
            }
            if agent.id() == a_id.id() {
                // A publishes its create, then B publishes its own inside it.
                let request = CreateGoalRequest { objective: "B".into(), max_goal_rounds: None };
                let outcome = service.create(&b_id, &request).map(|_| ()).map_err(|error| error.message);
                *created_slot.lock().unwrap() = Some(outcome);
                let current = service.get(&b_id).unwrap().unwrap();
                let request = EditGoalRequest { objective: Some("from A".into()), max_goal_rounds: None };
                let outcome = service.edit(&b_id, &current.goal.goal_ref(), &request).map(|_| ()).map_err(|error| error.message);
                *edited_slot.lock().unwrap() = Some(outcome);
            } else if agent.id() == b_id.id() {
                // B publishes its create while A still publishes, then pauses A.
                let current = service.get(&a_id).unwrap().unwrap();
                let outcome = service.pause(&a_id, &current.goal.goal_ref()).map(|_| ()).map_err(|error| error.message);
                *paused_slot.lock().unwrap() = Some(outcome);
            }
        })
        .unwrap();
        goals.create(&a, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        assert_eq!(created_b.lock().unwrap().clone(), Some(Ok(())));
        assert_eq!(paused.lock().unwrap().clone(), Some(Err(REENTRANT_APPEND.to_owned())));
        assert_eq!(edited.lock().unwrap().clone(), Some(Ok(())));
        let current = goals.get(&a).unwrap().unwrap();
        assert_eq!((current.goal.revision, current.goal.phase.as_str(), current.activation), (1, "active", "armed"));
        let current = goals.get(&b).unwrap().unwrap();
        assert_eq!((current.goal.revision, current.goal.objective.as_str()), (2, "from A"));
    }

    /// The committer publishes its own activation edge inside its
    /// publication, as the session's delivery does on the original's one
    /// loop: a mutation from an activation listener re-enters and fails
    /// (session index.ts:659). Another caller's delivery cannot be in flight
    /// at the same time on the host thread: an append from inside a delivery
    /// is itself refused (asserted below).
    #[tokio::test]
    async fn activation_edge_published_by_the_committer_refuses_mutation() {
        use super::super::goal::GoalActivationChangedEvent;
        use super::super::interim_host::{on_session_event, REENTRANT_APPEND};
        let h = host(&[("@deepseek-ai/dsh-goal", json!({}))]);
        let agent = h.agent("fallback").await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let during_delivery: Arc<Mutex<Option<Result<(), String>>>> = Arc::default();
        let (slot, service) = (during_delivery.clone(), goals.clone());
        on_session_event(&h.ctx, move |agent: &AgentRef, event: &Value| {
            if event["type"] == "user/message" && event["data"]["id"] == "hold" {
                let request = CreateGoalRequest { objective: "during".into(), max_goal_rounds: None };
                *slot.lock().unwrap() = Some(service.create(agent, &request).map(|_| ()).map_err(|error| error.message));
            }
        })
        .unwrap();
        agent.append("user/message", json!({"role": "user", "content": [{"type": "text", "text": "hold"}], "source": {"kind": "user"}, "id": "hold"}), None, true).unwrap();
        assert_eq!(during_delivery.lock().unwrap().clone(), Some(Err(REENTRANT_APPEND.to_owned())));
        assert!(goals.get(&agent).unwrap().is_none());
        let outcome: Arc<Mutex<Option<Result<(), String>>>> = Arc::default();
        let (slot, service, target) = (outcome.clone(), goals.clone(), agent.clone());
        h.ctx
            .on::<GoalActivationChangedEvent>(Arc::new(move |payload: &Value| {
                if payload["goal"]["activation"] != "armed" || slot.lock().unwrap().is_some() {
                    return;
                }
                let current = service.get(&target).unwrap().unwrap();
                let result = service.pause(&target, &current.goal.goal_ref()).map(|_| ()).map_err(|error| error.message);
                *slot.lock().unwrap() = Some(result);
            }))
            .unwrap();
        let created = goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        assert_eq!(outcome.lock().unwrap().clone(), Some(Err(REENTRANT_APPEND.to_owned())));
        assert_eq!(created.activation, "armed");
        let current = goals.get(&agent).unwrap().unwrap();
        assert_eq!((current.goal.revision, current.goal.phase.as_str(), current.activation), (1, "active", "armed"));
    }

    /// A context-window overflow compacts the routed session and retries the
    /// request once (compaction-basic index.ts:240).
    #[tokio::test]
    async fn context_overflow_compacts_and_retries() {
        let h = compaction_host();
        let script = h.script();
        let agent = h.agent("overflow").await;
        h.turn(&agent, &"long history ".repeat(400)).await;
        h.turn(&agent, "and a short follow-up").await;
        let calls = script.bodies.lock().unwrap().len();
        let failure = json!({"type": "finish", "reason": {"kind": "error", "failure": {"code": "CONTEXT_WINDOW_EXCEEDED", "message": "context window exceeded"}}});
        script.replies.lock().unwrap().extend([
            Reply { gate: None, chunks: vec![failure] },
            Reply { gate: None, chunks: vec![json!({"type": "text-delta", "index": 0, "text": "Summary."}), json!({"type": "finish", "reason": {"kind": "stop"}})] },
            text_reply("after recovery"),
        ]);
        h.turn(&agent, "third").await;
        let events = h.events(&agent);
        let bodies = script.bodies.lock().unwrap().clone();
        assert_eq!(bodies.len(), calls + 3, "{}", trace(&events));
        assert_eq!(bodies[calls + 1]["purpose"], "compaction");
        assert_eq!(of_type(&events, "compaction/end").len(), 1, "{}", trace(&events));
        let end = of_type(&events, "turn/end");
        assert_eq!(end.last().unwrap()["data"]["reason"]["kind"], "completed", "{}", trace(&events));
        let answer = of_type(&events, "assistant/message");
        assert_eq!(answer.last().unwrap()["data"]["message"]["content"][0]["text"], "after recovery");
    }

    /// `IMAGE_OFFLOAD_REQUIRED` offloads the oldest surface image and retries
    /// without spending a retry (compaction-image-offload index.ts:27).
    #[tokio::test]
    async fn image_offload_request_error_retries() {
        let h = host(&[("@deepseek-ai/dsh-compaction-image-offload", json!({}))]);
        let script = h.script();
        let agent = h.agent("offload").await;
        let failure = json!({"type": "finish", "reason": {"kind": "error", "failure": {"code": "IMAGE_OFFLOAD_REQUIRED", "message": "too many images", "offloadImages": 1}}});
        script.replies.lock().unwrap().extend([Reply { gate: None, chunks: vec![failure] }, text_reply("seen")]);
        let live = h.live(&agent);
        let image = json!({"type": "image", "data": "aGVsbG8=", "mimeType": "image/png"});
        live.followup(super::super::user_message(vec![super::super::text_block("look"), image], json!({"kind": "user"}))).unwrap();
        tokio::time::timeout(Duration::from_secs(10), live.when_idle()).await.unwrap();
        let events = h.events(&agent);
        assert_eq!(of_type(&events, "image/offload").len(), 1, "{}", trace(&events));
        assert_eq!(script.bodies.lock().unwrap().len(), 2, "{}", trace(&events));
        assert_eq!(of_type(&events, "turn/end").last().unwrap()["data"]["reason"]["kind"], "completed");
    }

    /// A scripted `userQuestions` channel.
    struct Questions(Mutex<VecDeque<Result<Value, super::super::interim_host::QuestionFailure>>>);

    impl super::super::interim_host::QuestionChannel for Questions {
        fn ask(&self, _agent: &AgentRef, questions: Value, _signal: crate::plugin_host::registries::Signal)
            -> BoxFuture<'static, Result<Value, super::super::interim_host::QuestionFailure>> {
            assert_eq!(questions[0]["id"], "plan-review");
            let answer = self.0.lock().unwrap().pop_front().expect("a scripted answer");
            Box::pin(async move { answer })
        }
    }

    fn plan_host(answers: Option<Vec<Result<Value, super::super::interim_host::QuestionFailure>>>) -> Harness {
        let h = host(&[]);
        if let Some(answers) = answers {
            let channel = Questions(Mutex::new(answers.into()));
            h.ctx.provide("userQuestions", Arc::new(super::super::interim_host::UserQuestions(Arc::new(channel))), None).unwrap();
        }
        h.mount("@deepseek-ai/dsh-plan-mode", json!({"section": "Plan carefully."}));
        h
    }

    /// plan-mode.spec.ts "registers only when a commands service is
    /// composed": the `ctx.inject(['commands'])` child registers `/plan` once
    /// a command registry is mounted, also after plan mode itself.
    #[tokio::test]
    async fn plan_registers_only_when_a_commands_service_is_composed() {
        let h = plan_host(None);
        assert!(h.ctx.get::<crate::plugin_host::registries::commands::Commands>("commands").is_none());
        h.mount("@deepseek-ai/dsh-commands", json!({}));
        let agent = h.agent("plain-plan-command").await;
        let commands = h.ctx.get::<crate::plugin_host::registries::commands::Commands>("commands").unwrap();
        assert_eq!(
            commands.list_for(&agent),
            [json!({"definitionId": "@deepseek-ai/dsh-plan-mode", "name": "plan", "description": "Enter or leave plan mode", "input": {"hint": "[off|message]", "attachments": true}})]
        );
        let (_tx, signal) = watch::channel(false);
        assert!(commands.execute(&agent, "/mode", vec![], signal.clone()).await.unwrap().is_none());
        assert!(commands.execute(&agent, "/plan", vec![], signal).await.unwrap().is_some());
    }

    fn review(selected: &[&str], custom: Option<&str>) -> Value {
        let mut item = json!({"id": "plan-review", "selected": selected});
        if let Some(custom) = custom {
            item["custom"] = json!(custom);
        }
        json!({"answers": [item]})
    }

    /// `exit_plan_mode` (plan-mode index.ts:312): refused outside plan mode,
    /// without a heading or without a review channel; feedback keeps
    /// planning; approval leaves plan mode at the next accepted step.
    #[tokio::test]
    async fn exit_plan_mode_reviews_the_plan() {
        use super::super::plan_mode::PlanModeController;
        let plan = json!({"plan": "# Ship it\n- step"});
        let h = plan_host(None);
        let agent = h.agent("no-channel").await;
        let controller = h.ctx.get::<PlanModeController>("planMode").unwrap();
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await, ("Error: exit_plan_mode is only available in plan mode".into(), true));
        // The thrown error's identity is recorded with the result (pipeline.ts:768).
        let result = h.events(&agent).into_iter().rev().find(|event| event["type"] == "tool/result").unwrap();
        assert_eq!(result["data"]["error"], json!({"name": "PlanModeError", "code": "PLAN_NOT_ACTIVE"}));
        controller.set(&agent, true).unwrap();
        assert_eq!(h.call(&agent, "exit_plan_mode", json!({"plan": "no heading"})).await,
            ("Error: invalid arguments: exit_plan_mode requires a non-empty markdown plan starting with a # heading".into(), true));
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await,
            ("Error: no user-questions channel is available to review the plan; ask the user to switch the session mode instead".into(), true));

        let h = plan_host(Some(vec![
            Ok(review(&["Keep planning"], None)),
            Ok(review(&["Approve"], Some("more detail"))),
            Err(super::super::interim_host::QuestionFailure { message: "cancelled".into(), code: Some("ASK_CANCELLED".into()) }),
            Ok(review(&["Approve"], None)),
        ]));
        let agent = h.agent("review").await;
        let controller = h.ctx.get::<PlanModeController>("planMode").unwrap();
        controller.set(&agent, true).unwrap();
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await,
            ("Error: The user chose to keep planning; revise the plan and present it again.".into(), true));
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await,
            ("Error: The user chose to keep planning; their feedback: more detail".into(), true));
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await,
            ("The user dismissed the plan review to reply in their own words; plan mode remains active.".into(), false));
        assert_eq!(controller.get(&agent).unwrap(), json!({"active": true}));
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await,
            ("Plan approved — plan mode exited; carry out the plan starting with your next step.".into(), false));
        assert_eq!(controller.get(&agent).unwrap(), json!({"active": true, "pending": false}));
    }

    #[tokio::test]
    async fn host_pause_aborts_the_running_turn() {
        let h = host(&[("@deepseek-ai/dsh-goal", json!({})), ("@deepseek-ai/dsh-goal-round-driver", json!({}))]);
        let script = h.script();
        let agent = h.agent("pause").await;
        let live = h.live(&agent);
        let gate = Arc::new(Semaphore::new(0));
        let mut first = text_reply("answer");
        first.gate = Some(gate.clone());
        script.replies.lock().unwrap().push_back(first);
        live.followup(super::super::user_message(vec![super::super::text_block("work")], json!({"kind": "user"}))).unwrap();
        script.called_after(0).await;
        let goals = h.ctx.get::<GoalService>("goals").unwrap();
        let created = goals.create(&agent, &CreateGoalRequest { objective: "A".into(), max_goal_rounds: None }).unwrap();
        goals.pause(&agent, &created.goal.goal_ref()).unwrap();
        gate.add_permits(1);
        tokio::time::timeout(Duration::from_secs(10), live.when_idle()).await.unwrap();
        let events = h.events(&agent);
        let end = of_type(&events, "turn/end");
        assert_eq!(end[0]["data"]["reason"]["kind"], "aborted", "{}", trace(&events));
    }
}
