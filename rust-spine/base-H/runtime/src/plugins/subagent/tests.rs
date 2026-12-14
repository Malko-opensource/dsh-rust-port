//! Tier-1 cases from packages/subagent/subagent/tests/*.spec.ts. Data-valued
//! expectations were recorded by running the original TypeScript functions
//! (original-841f76d) under Node; the scripts are in
//! dsh-rust-port-checks/core-subagent/expected/*.mjs and their output is
//! fixtures/*.json.
use super::assistant_output::{final_assistant_output, AssistantOutputFold};
use super::catalog::{catalog_names, external_catalog_fact, local_catalog_fact, SubagentCatalogProjection, SubagentCatalogState};
use super::child_agent::{resolve_child_agent_options, resolve_child_depth, DelegatedPolicyOverrides};
use super::consumed_work::fold_consumed_work;
use super::continuation_messages::{create_settlement_message, js_json_stringify};
use super::control::{reject_model_selection, reject_prompt, validate_control_request, ControlMethod};
use super::depth::assert_subagent_max_depth;
use super::descriptor::{fold_subagent_descriptor, snapshot_subagent_descriptor, ContinuableDescriptor};
use super::error::{Failure, SubagentError, SubagentErrorCode};
use super::lifecycle::epoch_stop_reason;
use super::model_selection::{require_initial_model, restoration_options};
use super::names::{agent_address, is_agent_name, join_agent_path, parent_agent_path, SiblingNameReservations};
use super::out_of_process::{
    assert_positive_finite, assert_usable_cwd, limit_subagent_diagnostic, settle_run_result, RunResultSettlement,
};
use super::projection::{SubagentIdentityProjection, SubagentTimingProjection};
use super::tool_model_selection::{
    assert_allowed_model_routes, preflight_selection, requested_agent_options, AllowedModelRoute,
    DelegationModelRequest,
};
use super::types::{AgentOptions, ModelSelection, StopReason, SubagentResult, NO_START_CAPABILITIES};
use crate::plugin_host::registries::projections::ProjectionDefinition;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::OnceLock;

fn fixture(name: &str) -> &'static Value {
    static PURE: OnceLock<Value> = OnceLock::new();
    static CONTROL: OnceLock<Value> = OnceLock::new();
    static TOOLSEL: OnceLock<Value> = OnceLock::new();
    match name {
        "pure" => PURE.get_or_init(|| serde_json::from_str(include_str!("fixtures/pure.json")).unwrap()),
        "control" => CONTROL.get_or_init(|| serde_json::from_str(include_str!("fixtures/control.json")).unwrap()),
        _ => TOOLSEL.get_or_init(|| serde_json::from_str(include_str!("fixtures/toolsel.json")).unwrap()),
    }
}

fn opt_str(value: &Value) -> Option<&str> {
    value.as_str()
}

fn keys(value: &Value) -> Vec<String> {
    value.as_object().map(|map| map.keys().cloned().collect()).unwrap_or_default()
}

/// Deep equality that also requires every object's key order to match.
fn assert_ordered_eq(actual: &Value, expected: &Value) {
    assert_eq!(actual, expected);
    match (actual, expected) {
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(keys(actual), keys(expected), "key order of {actual}");
            for (key, value) in a {
                assert_ordered_eq(value, &e[key]);
            }
        }
        (Value::Array(a), Value::Array(e)) => {
            for (left, right) in a.iter().zip(e) {
                assert_ordered_eq(left, right);
            }
        }
        _ => {}
    }
}

// ---- names ----

#[test]
fn agent_names_match_the_original() {
    let pure = fixture("pure");
    for case in pure["isAgentName"].as_array().unwrap() {
        assert_eq!(is_agent_name(case[0].as_str().unwrap()), case[1].as_bool().unwrap(), "{case}");
    }
    for case in pure["join"].as_array().unwrap() {
        let joined = join_agent_path(opt_str(&case[0]), opt_str(&case[1]));
        assert_eq!(joined.as_deref(), opt_str(&case[2]), "{case}");
    }
    for case in pure["address"].as_array().unwrap() {
        assert_eq!(agent_address(opt_str(&case[0]), case[1].as_str().unwrap()), case[2], "{case}");
    }
    for case in pure["parentPath"].as_array().unwrap() {
        assert_eq!(parent_agent_path(case[0].as_str().unwrap()), case[1], "{case}");
    }
}

#[test]
fn sibling_reservations_match_the_original() {
    let reservations = SiblingNameReservations::default();
    let (parent, other) = (1usize, 2usize);
    let set = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<BTreeSet<_>>();
    let mut seen = Vec::new();
    let mut take = |parent: usize, committed: &[&str], requested: Option<&str>| {
        match reservations.reserve(parent, &set(committed), requested) {
            Ok(reservation) => {
                seen.push(json!({ "ok": reservation.name }));
                Some(reservation)
            }
            Err(error) => {
                seen.push(json!({ "err": error.message, "code": error.code.as_str() }));
                None
            }
        }
    };
    let first = take(parent, &["agent-1"], None).unwrap();
    let _second = take(parent, &["agent-1"], None);
    take(parent, &[], Some("agent-2"));
    take(parent, &[], Some("Bad"));
    take(parent, &[], Some("lead"));
    take(parent, &["reviewer"], Some("reviewer"));
    let _other = take(other, &[], None);
    first.release();
    first.release();
    let _again = take(parent, &["agent-1"], None);
    take(parent, &[], Some(&"x".repeat(33)));
    assert_eq!(Value::Array(seen), fixture("pure")["reserve"]);
}

// ---- descriptor ----

#[test]
fn descriptor_parsing_matches_the_original() {
    for case in fixture("pure")["descriptor"].as_array().unwrap() {
        let events = vec![
            json!({ "type": "x", "data": {} }),
            json!({ "type": "subagent/descriptor", "seq": 1, "data": case[0] }),
            json!({ "type": "subagent/descriptor", "seq": 2, "data": { "version": 3, "mode": "one-shot", "provider": "later" } }),
        ];
        let actual = match fold_subagent_descriptor(&events) {
            Ok(descriptor) => json!({ "ok": descriptor.map(|d| d.to_json()) }),
            Err(error) => json!({ "err": error, "code": "Error" }),
        };
        assert_ordered_eq(&actual, &case[1]);
    }
    assert_ordered_eq(
        &snapshot_subagent_descriptor("spawn", "child").to_json(),
        &fixture("pure")["snapshot"],
    );
}

// ---- catalog ----

fn fold_catalog(events: &[Value], inherited: u64) -> SubagentCatalogState {
    let definition = SubagentCatalogProjection;
    let mut state = definition.init(&json!({ "version": 4, "id": "p" }), inherited);
    for event in events {
        definition.apply(&mut state, event);
    }
    state
}

fn catalog_facts() -> Vec<Value> {
    vec![
        json!({ "version": 0, "childId": "a", "childCreatedAt": 1, "mode": "one-shot" }),
        json!({ "version": 1, "childId": "b", "childCreatedAt": 2, "mode": "one-shot", "label": "x" }),
        json!({ "version": 0, "childId": "c", "childCreatedAt": 3, "mode": "continuable", "label": "y" }),
        json!({ "version": 1, "childId": "d", "childCreatedAt": 4, "mode": "unknown" }),
        json!({ "version": 1, "childId": "d2", "childCreatedAt": 4, "mode": "unknown", "label": "u" }),
        json!({ "version": 2, "childId": "e", "childCreatedAt": 5, "mode": "external" }),
        json!({ "version": 2, "childId": "f", "childCreatedAt": 6, "mode": "external", "label": "z" }),
        json!({ "version": 3, "childId": "g", "childCreatedAt": 7, "mode": "continuable", "label": "w", "name": "reviewer" }),
        json!({ "name": "auditor", "mode": "external", "childCreatedAt": 8, "childId": "h", "version": 3 }),
        json!({ "label": "q", "version": 3, "mode": "continuable", "name": "n1", "childId": "i", "childCreatedAt": 9 }),
    ]
}

#[test]
fn catalog_fold_matches_the_original() {
    let pure = fixture("pure");
    let own: Vec<Value> = catalog_facts()
        .into_iter()
        .enumerate()
        .map(|(seq, data)| json!({ "type": "subagent/catalog", "seq": seq, "time": 0, "data": data }))
        .collect();
    let entries = fold_catalog(&own, 0).entries().unwrap();
    assert_ordered_eq(&Value::Array(entries.clone()), &pure["catalogView"]);
    let names: BTreeSet<String> = pure["catalogNames"].as_array().unwrap().iter().map(|n| n.as_str().unwrap().to_owned()).collect();
    assert_eq!(catalog_names(&entries), names);

    let mixed: Vec<Value> = catalog_facts()
        .into_iter()
        .enumerate()
        .map(|(seq, data)| {
            let kind = if seq % 2 == 1 { "subagent/catalog" } else { "x" };
            json!({ "type": kind, "seq": seq, "time": 0, "data": data })
        })
        .collect();
    assert_ordered_eq(&Value::Array(fold_catalog(&mixed, 4).entries().unwrap()), &pure["catalogInherited"]);
}

#[test]
fn catalog_rejects_every_invalid_fact_the_original_rejects() {
    let cases = fixture("pure")["catalogInvalid"].as_array().unwrap();
    assert_eq!(cases.len(), 23);
    for case in cases {
        let event = json!({ "type": "subagent/catalog", "seq": 0, "time": 0, "data": case[0] });
        let state = fold_catalog(&[event], 0);
        assert_eq!(case[1], "rejected");
        assert!(state.entries().is_err(), "accepted {}", case[0]);
    }
}

#[test]
fn catalog_ignores_inherited_invalid_facts_and_keeps_failing_after_an_own_invalid_fact() {
    let bad = json!({ "version": 9, "childId": "x", "childCreatedAt": 0, "mode": "one-shot" });
    let good = json!({ "version": 3, "childId": "g", "childCreatedAt": 7, "mode": "continuable", "label": "w", "name": "reviewer" });
    let inherited = fold_catalog(
        &[
            json!({ "type": "subagent/catalog", "seq": 0, "data": bad }),
            json!({ "type": "subagent/catalog", "seq": 1, "data": good }),
        ],
        1,
    );
    assert_eq!(inherited.entries().unwrap().len(), 1);
    let own = fold_catalog(
        &[
            json!({ "type": "subagent/catalog", "seq": 0, "data": bad }),
            json!({ "type": "subagent/catalog", "seq": 1, "data": good }),
        ],
        0,
    );
    assert!(own.entries().is_err());
}

// ---- timing and identity projections (timing-projection.spec.ts) ----

fn timing_event(kind: &str, seq: u64, time: i64, reason: &str) -> Value {
    let data = if kind == "turn/end" { json!({ "turn": 1, "reason": { "kind": reason } }) } else { json!({}) };
    json!({ "type": kind, "seq": seq, "time": time, "data": data })
}

fn fold_timing(events: &[(&str, i64)]) -> Value {
    fold_timing_with(&events.iter().map(|(kind, time)| (*kind, *time, "completed")).collect::<Vec<_>>())
}

fn fold_timing_with(events: &[(&str, i64, &str)]) -> Value {
    let definition = SubagentTimingProjection;
    let mut state = definition.init(&Value::Null, 0);
    for (seq, (kind, time, reason)) in events.iter().enumerate() {
        definition.apply(&mut state, &timing_event(kind, seq as u64, *time, reason));
    }
    state.view()
}

#[test]
fn identity_keeps_historical_one_shot_without_a_label() {
    let definition = SubagentIdentityProjection;
    let mut state = definition.init(&Value::Null, 0);
    assert_eq!(state.view(), Value::Null);
    definition.apply(
        &mut state,
        &json!({ "type": "subagent/descriptor", "seq": 1, "time": 110, "data": { "version": 3, "mode": "one-shot", "provider": "spawn" } }),
    );
    assert_eq!(state.view(), json!({ "mode": "one-shot", "seq": 1 }));
    assert_eq!((definition.key(), definition.state_version()), ("subagent", 2));
}

#[test]
fn timing_resets_at_the_child_descriptor_and_sums_later_turns() {
    assert_eq!(SubagentTimingProjection.init(&Value::Null, 0).view(), json!({ "settledMs": 0 }));
    assert_eq!(
        fold_timing(&[
            ("turn/start", 100),
            ("subagent/descriptor", 110),
            ("turn/end", 300),
            ("turn/start", 1_000),
            ("subagent/descriptor", 1_100),
            ("turn/end", 4_100),
            ("turn/start", 10_000),
            ("turn/end", 12_000),
        ]),
        json!({ "settledMs": 5_100, "lastTurnCompleted": true })
    );
}

#[test]
fn timing_exposes_an_open_turn_and_never_subtracts() {
    assert_eq!(
        fold_timing(&[
            ("turn/start", 1_000),
            ("subagent/descriptor", 1_100),
            ("turn/end", 900),
            ("turn/start", 2_000),
            ("assistant/attempt", 2_500),
        ]),
        json!({ "settledMs": 0, "active": { "since": 2_000, "through": 2_500 } })
    );
}

#[test]
fn timing_publishes_only_the_latest_closed_turn_completion() {
    assert_eq!(
        fold_timing_with(&[
            ("turn/start", 100, "completed"),
            ("subagent/descriptor", 110, "completed"),
            ("turn/end", 200, "completed"),
            ("turn/start", 300, "completed"),
            ("turn/end", 400, "interrupted"),
        ]),
        json!({ "settledMs": 200, "lastTurnCompleted": false })
    );
    assert_eq!(
        fold_timing(&[("turn/start", 100), ("subagent/descriptor", 110), ("turn/end", 200), ("turn/start", 300)]),
        json!({ "settledMs": 100, "active": { "since": 300, "through": 300 } })
    );
}

#[test]
fn timing_ignores_pre_descriptor_turns_and_unrelated_events() {
    let definition = SubagentTimingProjection;
    let initial = definition.init(&Value::Null, 0);
    let mut state = initial.clone();
    definition.apply(&mut state, &timing_event("assistant/attempt", 0, 1, ""));
    definition.apply(&mut state, &timing_event("turn/end", 1, 2, "completed"));
    assert_eq!(state, initial);
    definition.apply(&mut state, &timing_event("subagent/descriptor", 2, 3, ""));
    let descriptor = state.clone();
    definition.apply(&mut state, &timing_event("turn/end", 3, 4, "completed"));
    assert_eq!(state, descriptor);
    assert_eq!(
        fold_timing(&[("turn/start", 100), ("turn/end", 200), ("subagent/descriptor", 300)]),
        json!({ "settledMs": 0 })
    );
}

// ---- consumed work and epoch stop reasons ----

#[test]
fn epoch_stop_reasons_match_the_original() {
    let ev = |kind: &str, data: Value| json!({ "type": kind, "seq": 0, "time": 0, "data": data });
    let splice = |extra: Value| {
        let mut data = json!({ "target": "next-turn", "start": 0, "inserted": [] });
        for (key, value) in extra.as_object().unwrap() {
            data[key] = value.clone();
        }
        ev("agent/inbox/spliced", data)
    };
    let start = |turn: u64| ev("turn/start", json!({ "turn": turn }));
    let step = |turn: u64| ev("step/start", json!({ "turn": turn }));
    let end = |turn: u64, kind: &str| ev("turn/end", json!({ "turn": turn, "reason": { "kind": kind } }));
    let claim = || splice(json!({ "removedCount": 1 }));
    let drop = || splice(json!({ "removedCount": 1, "outcome": "canceled" }));
    let scenarios: Vec<(&str, Vec<Value>)> = vec![
        ("empty", vec![]),
        ("completed", vec![start(1), claim(), step(1), end(1, "completed")]),
        ("maxTokens", vec![start(1), step(1), end(1, "max-tokens")]),
        ("interrupted", vec![start(1), step(1), end(1, "interrupted")]),
        ("aborted", vec![start(1), step(1), end(1, "aborted")]),
        ("error", vec![start(1), step(1), end(1, "error")]),
        ("blockedClaim", vec![start(1), claim(), end(1, "blocked")]),
        ("completedClaimOnly", vec![start(1), claim(), end(1, "completed")]),
        ("droppedBefore", vec![drop()]),
        ("droppedReplaced", vec![splice(json!({ "removedCount": 1, "outcome": "canceled", "inserted": [{ "id": "m" }] }))]),
        ("droppedAfterTurn", vec![start(1), step(1), end(1, "completed"), drop()]),
        ("droppedThenTurn", vec![drop(), start(2), step(2), end(2, "completed")]),
        ("noRemovedCount", vec![start(1), splice(json!({})), end(1, "aborted")]),
        ("unknownKind", vec![start(1), step(1), end(1, "forked")]),
        ("emptyTurn", vec![start(1), end(1, "error")]),
        ("twoTurns", vec![start(1), step(1), end(1, "error"), start(2), step(2), end(2, "completed")]),
        ("claimOutsideTurn", vec![claim(), start(1), end(1, "aborted")]),
    ];
    let expected = &fixture("pure")["consumed"];
    assert_eq!(scenarios.len(), expected.as_object().unwrap().len());
    for (name, events) in scenarios {
        let work = fold_consumed_work(&events).unwrap();
        let actual = json!({
            "endTurn": work.end.as_ref().map(|end| end["data"]["turn"].clone()),
            "droppedUnrun": work.dropped_unrun,
            "stop": epoch_stop_reason(&work).as_str(),
        });
        assert_eq!(actual, expected[name], "{name}");
    }
}

// ---- assistant output (assistant-output.spec.ts) ----

fn message(content: Value) -> Value {
    json!({ "type": "assistant/message", "data": { "stream": [], "message": { "content": content } } })
}

fn text_delta(text: &str) -> Value {
    json!({ "type": "assistant/attempt", "data": { "stream": [{ "type": "text-chunks", "time0": 0, "index": 0, "dt": [], "texts": [text] }] } })
}

fn reasoning_delta(text: &str) -> Value {
    json!({ "type": "assistant/attempt", "data": { "stream": [{ "type": "reasoning-chunks", "time0": 0, "index": 0, "dt": [], "texts": [text] }] } })
}

fn tool_result(text: &str) -> Value {
    json!({ "type": "tool/result", "data": { "message": { "role": "tool", "toolCallId": "call-1", "content": [{ "type": "text", "text": text }], "isError": false } } })
}

fn text(text: &str) -> Value {
    json!({ "type": "text", "text": text })
}

#[test]
fn final_output_selects_the_last_non_empty_message() {
    let events = [message(json!([text("step one")])), message(json!([text("step two")])), message(json!([]))];
    assert_eq!(final_assistant_output(&events).unwrap(), Some(vec![text("step two")]));
    let events = [
        text_delta("earlier partial"),
        message(json!([text("complete answer")])),
        text_delta("later partial"),
        message(json!([])),
    ];
    assert_eq!(final_assistant_output(&events).unwrap(), Some(vec![text("complete answer")]));
    let reasoning = json!([{ "type": "reasoning", "text": "complete reasoning" }]);
    let events = [text_delta("streamed text"), message(reasoning.clone()), text_delta("later partial")];
    assert_eq!(final_assistant_output(&events).unwrap(), Some(reasoning.as_array().unwrap().clone()));
}

#[test]
fn final_output_falls_back_to_text_deltas_only() {
    let events = [
        reasoning_delta("thinking"),
        text_delta("partial "),
        tool_result("tool output"),
        text_delta("answer"),
        message(json!([])),
    ];
    assert_eq!(final_assistant_output(&events).unwrap(), Some(vec![text("partial answer")]));
    assert_eq!(final_assistant_output(&[] as &[Value]).unwrap(), None);
    assert_eq!(final_assistant_output(&[reasoning_delta("thinking"), message(json!([]))]).unwrap(), None);
    let chunk = json!({ "type": "assistant/attempt", "data": { "stream": [
        { "type": "chunk", "chunk": { "type": "text-delta", "text": "a" } },
        { "type": "chunk", "chunk": { "type": "reasoning-delta", "text": "b" } },
        { "type": "text-chunks", "texts": ["c", "d"] },
    ] } });
    assert_eq!(final_assistant_output(&[chunk]).unwrap(), Some(vec![text("acd")]));
}

#[test]
fn output_fold_takes_raw_text_and_keeps_a_selected_message() {
    let mut fold = AssistantOutputFold::new();
    fold.push_text("partial ");
    fold.push_text("");
    fold.push_text("answer");
    assert_eq!(fold.collect(), Some(vec![text("partial answer")]));
    let mut fold = AssistantOutputFold::new();
    fold.push_text("partial");
    fold.push(&message(json!([text("complete answer")]))).unwrap();
    fold.push_text(" late text");
    assert_eq!(fold.collect(), Some(vec![text("complete answer")]));
    assert_eq!(AssistantOutputFold::new().collect(), None);
}

// ---- settlement messages (continuation-messages.spec.ts) ----

const CHILD_ID: &str = "settled-child";
const CHILD_NAME: &str = "reviewer/checker";

fn summary() -> Value {
    text(&format!("Background subagent {CHILD_NAME} finished and will do no further work unless you send it more."))
}

fn settle(stop: StopReason, output: Vec<Value>) -> Value {
    create_settlement_message(CHILD_ID, CHILD_NAME, &SubagentResult::new(output, stop), true, false)
}

#[test]
fn settlement_records_each_stop_reason() {
    for stop in [StopReason::Completed, StopReason::Aborted, StopReason::MaxTokens, StopReason::Refusal, StopReason::Error] {
        let message = settle(stop, vec![text("  answer\n")]);
        assert_eq!(message["source"]["kind"], "subagent-settled");
        assert_eq!(message["source"]["form"], "notice");
        assert_eq!(message["source"]["senderSessionId"], CHILD_ID);
        assert_eq!(message["source"]["stopReason"], stop.as_str());
        assert_eq!(message["content"].as_array().unwrap()[1..], [text("Its closing message:"), text("  answer\n")]);
    }
}

#[test]
fn settlement_reports_only_closing_text() {
    let reasoning = json!({ "type": "reasoning", "text": "private child reasoning" });
    let call = json!({ "type": "tool-call", "id": "child-call", "name": "read", "arguments": "{}" });
    for output in [vec![reasoning.clone(), text("answer")], vec![text("answer"), call.clone()]] {
        let message = settle(StopReason::Completed, output);
        assert_eq!(message["role"], "user");
        assert_eq!(message["content"], json!([summary(), text("Its closing message:"), text("answer")]));
        assert_ordered_eq(
            &json!(keys(&message)),
            &json!(["content", "source", "role", "id"]),
        );
    }
    for output in [vec![], vec![reasoning.clone()], vec![text("")]] {
        assert_eq!(
            settle(StopReason::Completed, output)["content"],
            json!([summary(), text("It left no closing message.")])
        );
    }
    let (first, second) = (text("  first\n"), text("\n第二段  "));
    assert_eq!(
        settle(StopReason::Completed, vec![reasoning, first.clone(), call, second.clone()])["content"],
        json!([summary(), text("Its closing message:"), first, second])
    );
}

#[test]
fn settlement_keeps_structured_results_and_diagnostics() {
    let mut terminal = SubagentResult::new(vec![text("final answer")], StopReason::Completed);
    terminal.structured = Some(json!({ "answer": 42 }));
    terminal.diagnostic = Some("safe diagnostic".into());
    assert_eq!(
        create_settlement_message(CHILD_ID, CHILD_NAME, &terminal, true, false)["content"],
        json!([summary(), text("Its closing message:"), text("final answer"),
            text("Structured result: {\"answer\":42}"), text("safe diagnostic")])
    );
    terminal.output = vec![text("final answer, restated")];
    assert_eq!(
        create_settlement_message(CHILD_ID, CHILD_NAME, &terminal, true, true)["content"],
        json!([summary(),
            text("It sent you a message just before finishing, so its closing message is omitted."),
            text("Structured result: {\"answer\":42}"), text("safe diagnostic")])
    );
    assert_eq!(js_json_stringify(&json!({ "a": 1.5, "b": [1e21, 0.1], "c": "\u{2028}" })), "{\"a\":1.5,\"b\":[1e+21,0.1],\"c\":\"\u{2028}\"}");
}

// ---- out-of-process helpers (out-of-process.spec.ts) ----

#[test]
fn no_start_capabilities_advertise_nothing() {
    let caps = NO_START_CAPABILITIES;
    assert!(!caps.agent_options && !caps.agent_preset && !caps.output_schema && !caps.depth_limit);
}

#[test]
fn positive_finite_bounds() {
    assert!(assert_positive_finite("p", "graceMs", 1.0).is_ok());
    assert_eq!(assert_positive_finite("p", "graceMs", 0.0).unwrap_err(), "p: graceMs must be a positive finite number");
    for value in [-5.0, f64::NAN, f64::INFINITY] {
        assert!(assert_positive_finite("p", "graceMs", value).is_err());
    }
}

fn scratch_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("subagent-oop-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn usable_cwd_resolution() {
    let tmp = std::env::temp_dir();
    let tmp = tmp.to_str().unwrap();
    assert_eq!(assert_usable_cwd("p", "config cwd", tmp).unwrap(), tmp);
    let relative = assert_usable_cwd("p", "config cwd", "relative/path").unwrap_err();
    assert_eq!((relative.code, relative.name()), (SubagentErrorCode::InvalidCwd, "SubagentError"));
    assert_eq!(relative.message, "p: config cwd must be an absolute path: relative/path");
    let missing = format!("{tmp}/dsh-no-such-dir-xyz");
    let error = assert_usable_cwd("p", "config cwd", &missing).unwrap_err();
    assert_eq!(error.message, format!("p: config cwd is not an accessible directory: {missing}"));

    let dir = scratch_dir("file");
    let file = dir.join("plain.txt");
    std::fs::write(&file, "not a dir\n").unwrap();
    let error = assert_usable_cwd("p", "config cwd", file.to_str().unwrap()).unwrap_err();
    assert!(error.message.contains("not an accessible directory"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(unix)]
#[test]
fn usable_cwd_requires_search_permission() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch_dir("noexec");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o600)).unwrap();
    let error = assert_usable_cwd("p", "config cwd", dir.to_str().unwrap()).unwrap_err();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(error.message.contains("not an accessible directory"));
}

#[test]
fn diagnostics_are_bounded_on_a_character_boundary() {
    let expected = &fixture("pure")["diagnostic"];
    assert_eq!(limit_subagent_diagnostic("ok"), expected["short"]);
    assert_eq!(limit_subagent_diagnostic(&"x".repeat(4096)).len() as u64, expected["exact"].as_u64().unwrap());
    assert_eq!(limit_subagent_diagnostic(&"é".repeat(3000)), expected["long"]);
    assert_eq!(limit_subagent_diagnostic(&"y".repeat(5000)), expected["ascii"]);
}

#[tokio::test]
async fn settle_run_result_contracts() {
    let none = || Vec::new();
    let partial = || vec![text("partial")];
    let no = || false;
    let yes = || true;
    let done = settle_run_result(
        async { Ok(SubagentResult::new(vec![text("done")], StopReason::Completed)) },
        RunResultSettlement { collect_output: &none, collect_diagnostic: None, cancelled: &no, on_error: None },
    )
    .await;
    assert_eq!(done.stop_reason, StopReason::Completed);

    let torn = settle_run_result(
        async { Err("pipe torn mid-cancel".into()) },
        RunResultSettlement { collect_output: &partial, collect_diagnostic: None, cancelled: &yes, on_error: None },
    )
    .await;
    assert_eq!(torn.to_json(), json!({ "output": [text("partial")], "stopReason": "aborted" }));

    let seen = std::sync::Mutex::new(Vec::new());
    let sink = |error: &str, stop: StopReason| {
        seen.lock().unwrap().push(format!("{}:{error}", stop.as_str()));
        panic!("sink failure must be contained");
    };
    let failed = settle_run_result(
        async { Err("transport died".into()) },
        RunResultSettlement { collect_output: &none, collect_diagnostic: None, cancelled: &no, on_error: Some(&sink) },
    )
    .await;
    assert_eq!(failed.stop_reason, StopReason::Error);
    assert_eq!(*seen.lock().unwrap(), ["error:transport died"]);

    let p = || vec![text("p")];
    let diagnostic = || Some("z".repeat(5000));
    let flattened = settle_run_result(
        async { Err("boom".into()) },
        RunResultSettlement { collect_output: &p, collect_diagnostic: Some(&diagnostic), cancelled: &no, on_error: None },
    )
    .await;
    let expected = &fixture("pure")["errorDiag"];
    assert_eq!(flattened.to_json(), *expected);
}

// ---- model selection (model-selection.spec.ts) ----

fn options(provider: Option<&str>, model: Option<&str>, effort: Option<&str>) -> AgentOptions {
    AgentOptions {
        provider: provider.map(str::to_owned),
        model: model.map(str::to_owned),
        reasoning_effort: effort.map(|e| Some(e.to_owned())),
        ..AgentOptions::default()
    }
}

#[test]
fn initial_model_selection() {
    let mut full = options(Some("p"), Some("m"), Some("high"));
    full.max_tokens = Some(2048);
    assert_eq!(require_initial_model(&full).unwrap().to_json(), json!({ "provider": "p", "model": "m", "reasoningEffort": "high" }));
    assert_eq!(require_initial_model(&options(Some("p"), Some("m"), None)).unwrap().to_json(), json!({ "provider": "p", "model": "m" }));
    for partial in [options(None, None, None), options(Some("p"), None, None), options(None, Some("m"), None)] {
        assert_eq!(require_initial_model(&partial).unwrap_err().code, SubagentErrorCode::ModelUnavailable);
    }
}

#[test]
fn restored_child_options() {
    let current = ContinuableDescriptor { provider: "spawn".into(), label: "child".into(), ..Default::default() };
    let historical = ContinuableDescriptor {
        agent_provider: Some("initial".into()),
        agent_model: Some("historical".into()),
        agent_reasoning_effort: Some("low".into()),
        ..current.clone()
    };
    let recorded = ModelSelection { provider: "chosen".into(), model: "next".into(), reasoning_effort: None };
    assert_eq!(restoration_options(&current, Some(&recorded), None).unwrap(), AgentOptions::default());
    for recorded in [Some(&recorded), None] {
        assert_eq!(
            restoration_options(&historical, recorded, None).unwrap().to_json(),
            json!({ "provider": "initial", "model": "historical", "reasoningEffort": "low" })
        );
        let without_effort = ContinuableDescriptor { agent_reasoning_effort: None, ..historical.clone() };
        assert_eq!(
            restoration_options(&without_effort, recorded, None).unwrap().to_json(),
            json!({ "provider": "initial", "model": "historical" })
        );
    }
    let partial = ContinuableDescriptor { agent_model: None, ..historical.clone() };
    for descriptor in [&current, &partial] {
        let error = restoration_options(descriptor, None, None).unwrap_err();
        assert_eq!(error.code, SubagentErrorCode::NotResumable);
        assert!(error.message.contains("no complete saved model selection"));
    }
    assert_eq!(
        restoration_options(&partial, Some(&recorded), None).unwrap().to_json(),
        json!({ "provider": "initial", "reasoningEffort": "low" })
    );
    let selecting = ModelSelection { provider: "repair".into(), model: "chosen".into(), reasoning_effort: Some("high".into()) };
    assert_eq!(restoration_options(&current, None, Some(&selecting)).unwrap().to_json(), selecting.to_json());
    assert_eq!(restoration_options(&current, Some(&recorded), Some(&selecting)).unwrap(), AgentOptions::default());
    assert_eq!(
        restoration_options(&historical, None, Some(&selecting)).unwrap().to_json(),
        json!({ "provider": "initial", "model": "historical", "reasoningEffort": "low" })
    );
}

// ---- child options and depth (child-agent.spec.ts) ----

fn parent_options() -> AgentOptions {
    AgentOptions { max_tokens: Some(512), ..options(Some("parent-provider"), Some("parent-model"), Some("high")) }
}

#[test]
fn child_options_inherit_and_clear_effort_like_the_original() {
    let parent = parent_options();
    assert_eq!(
        resolve_child_agent_options(&parent, None, 1).to_json(),
        json!({ "provider": "parent-provider", "model": "parent-model", "reasoningEffort": "high", "maxTokens": 512, "subagentDepth": 1 })
    );
    let explicit_undefined = AgentOptions { reasoning_effort: Some(None), ..options(Some("parent-provider"), Some("parent-model"), None) };
    assert_eq!(resolve_child_agent_options(&parent, Some(&explicit_undefined), 1).effort(), None);
    assert_eq!(parent.effort(), Some("high"));
    assert_eq!(resolve_child_agent_options(&parent, Some(&options(None, Some("parent-model"), None)), 1).effort(), Some("high"));
    assert_eq!(
        resolve_child_agent_options(&parent, Some(&options(None, Some("child-model"), None)), 1).to_json(),
        json!({ "provider": "parent-provider", "model": "child-model", "maxTokens": 512, "subagentDepth": 1 })
    );
    assert_eq!(
        resolve_child_agent_options(&parent, Some(&options(Some("child-provider"), Some("child-model"), Some("max"))), 1).to_json(),
        json!({ "provider": "child-provider", "model": "child-model", "reasoningEffort": "max", "maxTokens": 512, "subagentDepth": 1 })
    );
}

#[test]
fn delegation_depth_limits() {
    for depth in [-1.0, -0.0, 0.5, f64::NAN, f64::INFINITY] {
        let error = resolve_child_depth(Some(depth), None, None).unwrap_err();
        assert_eq!((error.code, error.name()), (SubagentErrorCode::InvalidDepth, "SubagentError"));
        assert_eq!(error.message, "agent subagentDepth must be a non-negative safe integer");
    }
    let error = resolve_child_depth(Some(9_007_199_254_740_991.0), None, None).unwrap_err();
    assert_eq!(error.code, SubagentErrorCode::InvalidDepth);
    assert_eq!(error.message, "subagent child depth exceeds the safe-integer range");
    assert_eq!(resolve_child_depth(Some(1.0), None, Some(2)).unwrap(), 2);
    let refused = resolve_child_depth(Some(2.0), None, Some(2)).unwrap_err();
    assert_eq!((refused.code, refused.name()), (SubagentErrorCode::DepthExceeded, "SubagentDepthError"));
    assert_eq!(refused.message, "subagent depth 3 exceeds maxDepth 2");
    assert_eq!(resolve_child_depth(None, Some(4), None).unwrap(), 5);
    assert!(assert_subagent_max_depth(Some(&json!(-1))).is_err());
    assert!(assert_subagent_max_depth(Some(&json!(3))).is_ok());
}

#[test]
fn delegated_policy_events_in_append_order() {
    let overrides = DelegatedPolicyOverrides::capture(Some("auto"), Some("read-only"), true);
    let events: Vec<Value> = overrides.events().into_iter().map(|(kind, data)| json!([kind, data])).collect();
    assert_eq!(
        events,
        [
            json!(["sandbox/mode", { "mode": "read-only", "source": "delegation" }]),
            json!(["approval/policy", { "policy": "never", "source": "delegation" }]),
            json!(["permission/preset", { "preset": "auto" }]),
        ]
    );
    assert!(DelegatedPolicyOverrides::capture(Some("ask"), None, false).events().is_empty());
}

// ---- control validation (control.ts, recorded zod issues) ----

#[test]
fn control_validation_matches_recorded_zod_issues() {
    let cases = fixture("control").as_array().unwrap();
    for case in cases {
        let method = match case["method"].as_str().unwrap() {
            "subagent.prompt" => ControlMethod::Prompt,
            "subagent.interrupt" => ControlMethod::Interrupt,
            _ => ControlMethod::SelectModel,
        };
        let actual = match validate_control_request(method, &case["payload"]) {
            Ok(()) => json!({ "ok": true }),
            Err(error) => json!({ "error": serde_json::to_value(&error).unwrap() }),
        };
        let expected = if case.get("ok").is_some() { json!({ "ok": true }) } else { json!({ "error": case["error"] }) };
        assert_ordered_eq(&actual, &expected);
    }
}

// ---- tool-subagent model selection (recorded from model-selection.ts) ----

#[test]
fn allowed_routes_match_the_original() {
    for case in fixture("toolsel")["routes"].as_array().unwrap() {
        let actual = match assert_allowed_model_routes(&case["input"]) {
            Ok(routes) => json!({ "ok": routes.iter().map(AllowedModelRoute::to_json).collect::<Vec<_>>() }),
            Err(error) => json!({ "err": error.message, "code": error.code.as_str() }),
        };
        assert_eq!(actual, case["result"], "{}", case["input"]);
    }
}

#[test]
fn delegation_requests_match_the_original() {
    for case in fixture("toolsel")["request"].as_array().unwrap() {
        let request = DelegationModelRequest::from_args(&case["input"]);
        let mut actual = serde_json::Map::new();
        for (key, value) in [("provider", &request.provider), ("model", &request.model), ("reasoning_effort", &request.reasoning_effort)] {
            if let Some(value) = value {
                actual.insert(key.into(), value.clone().into());
            }
        }
        assert_eq!(Value::Object(actual), case["result"]);
    }
}

fn agent_options_of(value: &Value) -> Option<AgentOptions> {
    let map = value.as_object()?;
    Some(AgentOptions {
        provider: map.get("provider").and_then(Value::as_str).map(str::to_owned),
        model: map.get("model").and_then(Value::as_str).map(str::to_owned),
        reasoning_effort: map.get("reasoningEffort").map(|v| v.as_str().map(str::to_owned)),
        max_tokens: map.get("maxTokens").and_then(Value::as_u64),
        subagent_depth: None,
    })
}

#[test]
fn requested_agent_options_match_the_original() {
    let parent = AgentOptions { max_tokens: Some(9), ..options(Some("pp"), Some("pm"), Some("high")) };
    for case in fixture("toolsel")["requested"].as_array().unwrap() {
        let input = &case["input"];
        let configured = agent_options_of(&input[0]);
        let request = DelegationModelRequest::from_args(&input[1]);
        let policy: Option<Vec<AllowedModelRoute>> = input[3].get("routes").map(|routes| assert_allowed_model_routes(routes).unwrap());
        let actual = match requested_agent_options(configured.as_ref(), &request, input[2].as_bool().unwrap(), policy.as_deref(), &parent) {
            Ok(None) => json!({ "ok": "<undefined>" }),
            Ok(Some(options)) => {
                let mut json = options.to_json();
                if options.reasoning_effort == Some(None) {
                    json["reasoningEffort"] = "<undefined>".into();
                }
                json!({ "ok": json })
            }
            Err(Failure::Subagent(error)) => json!({ "err": error.message, "code": error.code.as_str() }),
            Err(error @ Failure::ToolArgs(_)) => json!({ "err": error.message(), "code": "INVALID_ARGS" }),
            Err(other) => panic!("unexpected {other:?}"),
        };
        assert_eq!(actual, case["result"], "{input}");
    }
}

#[test]
fn preflight_selection_matches_the_original() {
    for case in fixture("toolsel")["preflight"].as_array().unwrap() {
        let input = &case["input"];
        let parent = agent_options_of(&input[0]).unwrap();
        let requested = agent_options_of(&input[1]);
        let actual = match preflight_selection(&parent, requested.as_ref(), input[2].as_bool().unwrap()) {
            Ok(selection) => json!({ "input": input, "ok": selection.to_json() }),
            Err(error) => json!({ "input": input, "err": error.message(), "code": "ToolContextUnavailableError" }),
        };
        assert_eq!(actual, *case);
    }
}

#[test]
fn prompt_failures_map_onto_stable_codes() {
    use SubagentErrorCode::*;
    let fail = |code| Failure::Subagent(SubagentError::new("backend detail", code));
    let child = json!({ "childSessionId": "c" });
    for (code, remote) in [
        (NotResumable, "subagent/not-resumable"),
        (Unauthorized, "subagent/unauthorized"),
        (Draining, "subagent/delivery-unavailable"),
        (ActivationClosing, "subagent/delivery-unavailable"),
        (ActivationLimitReached, "subagent/delivery-unavailable"),
        (ContinuationUnavailable, "subagent/delivery-unavailable"),
        (PersistenceUnavailable, "subagent/delivery-unavailable"),
    ] {
        let error = reject_prompt(&fail(code), "c", false);
        assert_eq!((error.code.as_str(), &error.details), (remote, &child));
    }
    let hidden = reject_prompt(&fail(AgentNameNotFound), "c", false);
    assert_eq!((hidden.code.as_str(), hidden.message.as_str(), &hidden.details), ("gateway/internal", "subagent prompt failed", &json!({})));
    assert_eq!(reject_prompt(&fail(Cancelled), "c", false).code, "gateway/cancelled");
    assert_eq!(reject_prompt(&Failure::Other("boom".into()), "c", true).code, "gateway/cancelled");
    let images = reject_prompt(&fail(ModelDoesNotSupportImages), "c", false);
    assert_eq!((images.code.as_str(), &images.details), ("subagent/attachment-invalid", &json!({ "reason": "MODEL_DOES_NOT_SUPPORT_IMAGES" })));
    let attachment = reject_prompt(&Failure::Attachment { code: "TOO_MANY_IMAGES".into(), message: "m".into() }, "c", false);
    assert_eq!((attachment.code.as_str(), &attachment.details), ("subagent/attachment-invalid", &json!({ "reason": "TOO_MANY_IMAGES" })));
}

#[test]
fn model_selection_failures_map_onto_stable_codes() {
    use SubagentErrorCode::*;
    let fail = |code| Failure::Subagent(SubagentError::new("backend detail", code));
    for (code, remote) in [
        (ModelUnavailable, "subagent/model-unavailable"),
        (Unauthorized, "subagent/unauthorized"),
        (NotResumable, "subagent/not-resumable"),
        (UnsupportedCapability, "subagent/not-resumable"),
        (NotContinuable, "subagent/not-resumable"),
        (Draining, "subagent/model-selection-unavailable"),
        (ContinuationUnavailable, "subagent/model-selection-unavailable"),
    ] {
        let error = reject_model_selection(&fail(code), "c", false);
        assert_eq!((error.code.as_str(), &error.details), (remote, &json!({ "childSessionId": "c" })));
    }
    for aborted in [false, true] {
        assert_eq!(reject_model_selection(&fail(PersistenceUnconfirmed), "c", aborted).code, "subagent/model-selection-unconfirmed");
    }
    assert_eq!(reject_model_selection(&fail(Cancelled), "c", false).code, "gateway/cancelled");
    let llm = reject_model_selection(&Failure::Llm { code: "X".into(), message: "bad route".into() }, "c", false);
    assert_eq!((llm.code.as_str(), llm.message.as_str()), ("subagent/model-unavailable", "bad route"));
    let hidden = reject_model_selection(&fail(ActivationLimitReached), "c", false);
    assert_eq!((hidden.code.as_str(), hidden.message.as_str()), ("gateway/internal", "subagent model selection failed"));
}

#[test]
fn established_children_fold_into_catalog_rows() {
    let before = crate::plugins::now_ms();
    let external = external_catalog_fact("external", "External work", "agent-1");
    let after = crate::plugins::now_ms();
    let local = local_catalog_fact("local", 2, "Implement", "reviewer");
    let state = fold_catalog(
        &[
            json!({ "type": "subagent/catalog", "seq": 0, "time": 0, "data": external }),
            json!({ "type": "session/title", "seq": 1, "time": 0, "data": { "title": "Parent" } }),
            json!({ "type": "subagent/catalog", "seq": 2, "time": 0, "data": local }),
        ],
        0,
    );
    let entries = state.entries().unwrap();
    let created = entries[0]["createdAt"].as_i64().unwrap();
    assert!(before <= created && created <= after);
    assert_ordered_eq(
        &json!(entries),
        &json!([
            { "id": "external", "createdAt": created, "mode": "external", "label": "External work", "name": "agent-1" },
            { "id": "local", "createdAt": 2, "mode": "continuable", "label": "Implement", "name": "reviewer" },
        ]),
    );
    let definition = SubagentCatalogProjection;
    assert_eq!((definition.key(), definition.state_version()), ("subagentCatalog", 6));
}
