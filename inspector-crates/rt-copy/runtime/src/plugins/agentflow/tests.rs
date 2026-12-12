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
    use super::super::goal::{CreateGoalRequest, GoalService};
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
        for name in ["@deepseek-ai/dsh-llm", "@deepseek-ai/dsh-agent", "@deepseek-ai/dsh-system-prompt", "@deepseek-ai/dsh-tools"] {
            h.mount(name, json!({}));
        }
        for (name, config) in packages {
            h.mount(name, config.clone());
        }
        h
    }

    impl Harness {
        fn mount(&self, name: &str, config: Value) {
            let fiber = self.ctx.plugin(package(name), config, Scope::default()).expect("plugin");
            assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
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
}
