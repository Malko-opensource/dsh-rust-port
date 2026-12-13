//! `@deepseek-ai/dsh-session-stats` (packages/session/session-stats): the
//! `sessionStats` projection unit, a pure fold of step boundaries, stream
//! records, tool pairs and assembled assistant messages into whole-log
//! counts and wall times.
//!
//! `step/end` is the counted step event (one per entered step, whatever its
//! outcome). Model time is `step/start` → `assistant/message`; first token
//! is the first non-empty delta and survives an in-step retry; decode spans
//! first token → assembled message on steps that report output tokens; tool
//! time pairs `tool/call` → `tool/result` by callId.
//!
//! Not ported (host): the registry's client delivery (`wire.view` through
//! the projection snapshot, change feed and carriers) does not exist in
//! `plugin_host::registries::projections` yet; [`view`] is the wire view a
//! carrier would serve, and [`SessionStatsUnit::STATE_VERSION`] the cache
//! version.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::projections::{ProjectionDefinition, ProjectionHandle, SessionProjections, WireView};
use crate::plugin_host::Context;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::Arc;

pub const PACKAGE: &str = "@deepseek-ai/dsh-session-stats";
/// Cordis plugin name.
pub const NAME: &str = "session-stats";
/// Projection key.
pub const KEY: &str = "sessionStats";

/// The open step's boundary facts.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenStep {
    pub turn: Option<f64>,
    pub step: Option<f64>,
    pub start_time: f64,
    pub first_token_time: Option<f64>,
}

/// Fold state: the totals plus the in-flight boundaries they accrue from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionStatsState {
    pub turns: f64,
    pub steps: f64,
    pub llm_ms: f64,
    pub tool_ms: f64,
    pub ttft_ms: f64,
    pub ttft_steps: f64,
    pub decode_ms: f64,
    pub decode_tokens: f64,
    /// Turn of the last counted `step/end`; `None` (null) before the first.
    pub last_turn: Option<f64>,
    pub open_step: Option<OpenStep>,
    /// Dispatch times of tool calls whose result has not landed, by callId.
    pub pending_calls: HashMap<String, f64>,
}

/// A JS number as JSON: integral values without a fraction.
fn number(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        json!(value as i64)
    } else {
        json!(value)
    }
}

/// `wire.view`: exactly the totals, in the original's key order.
pub fn view(state: &SessionStatsState) -> Value {
    let mut map = Map::new();
    for (key, value) in [
        ("turns", state.turns),
        ("steps", state.steps),
        ("llmMs", state.llm_ms),
        ("toolMs", state.tool_ms),
        ("ttftMs", state.ttft_ms),
        ("ttftSteps", state.ttft_steps),
        ("decodeMs", state.decode_ms),
        ("decodeTokens", state.decode_tokens),
    ] {
        map.insert(key.into(), number(value));
    }
    Value::Object(map)
}

/// `isTokenDelta(chunk)` (dsh-llm assistant-stream.ts).
fn is_token_delta(chunk: &Value) -> bool {
    match chunk["type"].as_str() {
        Some("text-delta" | "reasoning-delta") => chunk.get("text") != Some(&json!("")),
        Some("tool-call-delta") => {
            chunk.get("argumentsDelta") != Some(&json!("")) || chunk.get("name").is_some()
        }
        _ => false,
    }
}

/// `runFirstTokenTime(run)`: a name-bearing Tool-call run starts at its
/// first member, otherwise the first non-empty fragment.
fn run_first_token_time(run: &Value) -> Option<f64> {
    let tool = run["type"] == "tool-call-chunks";
    let time0 = run["time0"].as_f64()?;
    if tool && run.get("name").is_some() {
        return Some(time0);
    }
    let fragments = run[if tool { "args" } else { "texts" }].as_array()?;
    let dt = run["dt"].as_array();
    let mut time = time0;
    for (index, fragment) in fragments.iter().enumerate() {
        if index > 0 {
            time += dt.and_then(|dt| dt.get(index - 1)).and_then(Value::as_f64).unwrap_or(f64::NAN);
        }
        if fragment.as_str() != Some("") {
            return Some(time);
        }
    }
    None
}

/// `assistantStreamFirstTokenTime(stream)`: time of the first token in one
/// compact stream.
pub fn assistant_stream_first_token_time(stream: &Value) -> Option<f64> {
    for record in stream.as_array()? {
        let time = if record["type"] == "chunk" {
            if is_token_delta(&record["chunk"]) {
                record["time"].as_f64()
            } else {
                None
            }
        } else {
            run_first_token_time(record)
        };
        if time.is_some() {
            return time;
        }
    }
    None
}

/// `usageOutputTokens(usage)`: provider-reported completion tokens, or
/// `None` when unreported or invalid.
fn usage_output_tokens(usage: Option<&Value>) -> Option<f64> {
    let usage = usage?.as_object()?;
    usage
        .get("outputTokens")?
        .as_f64()
        .filter(|value| value.is_finite() && *value >= 0.0)
}

fn same_step(open: &OpenStep, data: &Value) -> bool {
    open.turn == data["turn"].as_f64() && open.step == data["step"].as_f64()
}

/// A property key as JS coerces it.
fn key_of(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => "null".into(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(n) => n.as_f64().map_or_else(|| n.to_string(), crate::scalar_ops::number_text),
        _ => value.to_string(),
    }
}

/// The `sessionStats` unit (`sessionStatsProjectionDefinition`).
#[derive(Clone, Copy, Debug, Default)]
pub struct SessionStatsUnit;

impl SessionStatsUnit {
    pub const STATE_VERSION: u32 = 1;
}

impl ProjectionDefinition for SessionStatsUnit {
    type State = SessionStatsState;
    fn key(&self) -> &'static str {
        KEY
    }
    fn state_version(&self) -> u32 {
        Self::STATE_VERSION
    }
    fn init(&self, _header: &Value, _inherited: u64) -> SessionStatsState {
        SessionStatsState::default()
    }
    fn apply(&self, state: &mut SessionStatsState, event: &Value) {
        let data = &event["data"];
        let time = event["time"].as_f64().unwrap_or(f64::NAN);
        match event["type"].as_str() {
            Some("step/start") => {
                state.open_step = Some(OpenStep {
                    turn: data["turn"].as_f64(),
                    step: data["step"].as_f64(),
                    start_time: time,
                    first_token_time: None,
                });
            }
            Some("assistant/attempt") => {
                let Some(open) = state.open_step.as_mut() else { return };
                if !same_step(open, data) || open.first_token_time.is_some() {
                    return;
                }
                if let Some(first) = assistant_stream_first_token_time(&data["stream"]) {
                    open.first_token_time = Some(first);
                }
            }
            Some("assistant/message") => {
                let Some(open) = state.open_step.as_ref() else { return };
                if !same_step(open, data) {
                    return;
                }
                let first_token = open
                    .first_token_time
                    .or_else(|| assistant_stream_first_token_time(&data["stream"]));
                let start = open.start_time;
                // One assembled message per step: closing the boundary means a
                // defensive duplicate cannot accrue twice.
                state.llm_ms += (time - start).max(0.0);
                state.open_step = None;
                if let Some(first) = first_token {
                    state.ttft_ms += (first - start).max(0.0);
                    state.ttft_steps += 1.0;
                    if let Some(tokens) = usage_output_tokens(data.get("usage")) {
                        state.decode_ms += (time - first).max(0.0);
                        state.decode_tokens += tokens;
                    }
                }
            }
            Some("tool/call") => {
                state.pending_calls.insert(key_of(&data["callId"]), time);
            }
            Some("tool/result") => {
                // Own keys only: a result with no recorded call stays unmatched.
                let id = key_of(&data["message"]["source"]["callId"]);
                if let Some(dispatched) = state.pending_calls.remove(&id) {
                    state.tool_ms += (time - dispatched).max(0.0);
                }
            }
            Some("step/end") => {
                let turn = data["turn"].as_f64();
                if !(state.last_turn.is_some() && state.last_turn == turn) {
                    state.turns += 1.0;
                }
                state.steps += 1.0;
                state.last_turn = turn;
                state.open_step = None;
            }
            Some("turn/end") => {
                // A call whose result never landed belongs to a cancelled or
                // failed turn; drop the leftovers.
                state.pending_calls.clear();
            }
            _ => {}
        }
    }
}

/// Register the unit on `sessionProjections` for the life of `ctx`'s fiber.
pub fn register(ctx: &Context) -> Result<ProjectionHandle<SessionStatsUnit>, String> {
    let projections = ctx
        .get::<SessionProjections>("sessionProjections")
        .ok_or("the sessionProjections service is unavailable")?;
    // `wire: { viewSchema: sessionStatsSchema, view, summary: false }`.
    projections.register_wire(ctx, SessionStatsUnit, WireView { summary: false, reads: Some(reads), ..WireView::new(view) })
}

/// The event types the fold reads.
fn reads(event_type: &str) -> bool {
    matches!(
        event_type,
        "step/start" | "assistant/attempt" | "assistant/message" | "tool/call" | "tool/result" | "step/end" | "turn/end"
    )
}

struct SessionStatsPlugin;

impl Plugin for SessionStatsPlugin {
    fn name(&self) -> &str {
        NAME
    }
    fn inject(&self) -> Inject {
        Inject::required(&["sessionProjections"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        register(ctx).map(|_| ())
    }
}

pub fn plugin() -> Arc<dyn Plugin> {
    Arc::new(SessionStatsPlugin)
}

#[cfg(test)]
mod tests {
    //! packages/session/session-stats/tests/projection.spec.ts
    use super::*;
    use crate::plugins::context::testkit::{self, Clock, TestAgent};

    fn totals(overrides: Value) -> Value {
        let mut base = json!({
            "turns": 0, "steps": 0, "llmMs": 0, "toolMs": 0, "ttftMs": 0, "ttftSteps": 0,
            "decodeMs": 0, "decodeTokens": 0,
        });
        for (key, value) in overrides.as_object().unwrap() {
            base[key] = value.clone();
        }
        base
    }

    // ---- registry drive -------------------------------------------------

    struct Harness {
        ctx: Context,
        agent: Arc<TestAgent>,
    }

    fn harness() -> Harness {
        let dir = testkit::scratch("stats");
        let ctx = testkit::root_at(dir.path(), HashMap::new());
        testkit::provide_projections(&ctx);
        let agent = TestAgent::new("counted", &Clock::at(0.0));
        Harness { ctx, agent }
    }

    fn close_step(agent: &TestAgent, turn: u64, step: u64) -> u64 {
        agent.push("step/start", json!({"turn": turn, "step": step}));
        agent.push("step/end", json!({"turn": turn, "step": step}))
    }

    fn read(handle: &ProjectionHandle<SessionStatsUnit>, agent: &TestAgent) -> Value {
        view(&handle.state_of(agent))
    }

    fn matches(value: &Value, subset: Value) -> bool {
        subset.as_object().unwrap().iter().all(|(key, expected)| &value[key] == expected)
    }

    #[test]
    fn serves_zero_figures_on_the_empty_log() {
        let h = harness();
        let handle = register(&h.ctx).unwrap();
        assert_eq!(read(&handle, &h.agent), totals(json!({})));
    }

    #[test]
    fn counts_distinct_turns_and_closed_steps() {
        let h = harness();
        let handle = register(&h.ctx).unwrap();
        h.agent.push("turn/start", json!({"turn": 1}));
        close_step(&h.agent, 1, 1);
        assert_eq!(read(&handle, &h.agent), totals(json!({"turns": 1, "steps": 1})));
        close_step(&h.agent, 1, 2);
        h.agent.push("turn/end", json!({"turn": 1, "reason": {"kind": "completed"}}));
        h.agent.push("turn/start", json!({"turn": 2}));
        close_step(&h.agent, 2, 1);
        h.agent.push("turn/end", json!({"turn": 2, "reason": {"kind": "completed"}}));
        assert_eq!(read(&handle, &h.agent), totals(json!({"turns": 2, "steps": 3})));
    }

    #[test]
    fn does_not_count_a_rejected_or_empty_turn() {
        let h = harness();
        let handle = register(&h.ctx).unwrap();
        h.agent.push("turn/start", json!({"turn": 1}));
        h.agent.push("turn/end", json!({"turn": 1, "reason": {"kind": "blocked"}}));
        assert_eq!(read(&handle, &h.agent), totals(json!({})));
    }

    #[test]
    fn counts_a_cancelled_step_without_an_assistant_message() {
        let h = harness();
        let handle = register(&h.ctx).unwrap();
        h.agent.push("turn/start", json!({"turn": 1}));
        close_step(&h.agent, 1, 1);
        h.agent.push("turn/end", json!({"turn": 1, "reason": {"kind": "aborted", "reason": {"kind": "legacy"}}}));
        assert!(matches(&read(&handle, &h.agent), json!({"turns": 1, "steps": 1})));
    }

    #[test]
    fn adds_no_extra_step_for_a_max_tokens_usage_host_message() {
        let h = harness();
        let handle = register(&h.ctx).unwrap();
        h.agent.push("turn/start", json!({"turn": 1}));
        h.agent.push("step/start", json!({"turn": 1, "step": 1}));
        h.agent.push(
            "assistant/message",
            json!({"stream": [], "turn": 1, "step": 1, "message": {"role": "assistant", "content": [], "source": {"kind": "model", "provider": "mock", "model": "mock"}}}),
        );
        h.agent.push("step/end", json!({"turn": 1, "step": 1}));
        h.agent.push("turn/end", json!({"turn": 1, "reason": {"kind": "max-tokens"}}));
        assert!(matches(
            &read(&handle, &h.agent),
            json!({"turns": 1, "steps": 1, "ttftSteps": 0, "decodeTokens": 0})
        ));
    }

    #[test]
    fn folds_steps_already_in_the_log_when_the_plugin_mounts_late() {
        let h = harness();
        h.agent.push("turn/start", json!({"turn": 1}));
        close_step(&h.agent, 1, 1);
        close_step(&h.agent, 1, 2);
        h.agent.push("turn/end", json!({"turn": 1, "reason": {"kind": "completed"}}));
        let handle = register(&h.ctx).unwrap();
        assert!(matches(&read(&handle, &h.agent), json!({"turns": 1, "steps": 2})));
    }

    /// The key is held while the plugin is mounted and released when it
    /// unloads (observed through the registry's key-sharing check: the
    /// projection snapshot that lists keys is not ported).
    #[test]
    fn holds_the_key_only_while_mounted() {
        struct Other;
        impl ProjectionDefinition for Other {
            type State = u8;
            fn key(&self) -> &'static str {
                KEY
            }
            fn state_version(&self) -> u32 {
                99
            }
            fn init(&self, _: &Value, _: u64) -> u8 {
                0
            }
            fn apply(&self, _: &mut u8, _: &Value) {}
        }
        let h = harness();
        let projections = h.ctx.get::<SessionProjections>("sessionProjections").unwrap();
        let fiber = testkit::mount(&h.ctx, plugin(), Value::Null);
        assert!(projections.register(&h.ctx, Other).is_err(), "key not held while mounted");
        fiber.stop(&h.ctx);
        assert!(projections.register(&h.ctx, Other).is_ok(), "key still held after unload");
    }

    // ---- wall-time fold (controlled timestamps) -------------------------

    fn at(time: f64, kind: &str, data: Value) -> Value {
        json!({"type": kind, "seq": time, "time": time, "data": data})
    }

    fn chunks(list: &[(f64, Value)]) -> Value {
        Value::Array(list.iter().map(|(time, chunk)| json!({"type": "chunk", "time": time, "chunk": chunk})).collect())
    }

    fn attempt_at(time: f64, list: &[(f64, Value)], turn: u64, step: u64) -> Value {
        at(time, "assistant/attempt", json!({"turn": turn, "step": step, "stream": chunks(list)}))
    }

    fn message_at(time: f64, list: &[(f64, Value)], usage: Option<Value>) -> Value {
        let mut data = json!({
            "turn": 1, "step": 1,
            "message": {"role": "assistant", "content": [{"type": "text", "text": "answer"}], "source": {"kind": "model", "provider": "mock", "model": "mock"}},
            "stream": chunks(list),
        });
        if let Some(usage) = usage {
            data["usage"] = usage;
        }
        at(time, "assistant/message", data)
    }

    fn fold_state(events: &[Value]) -> SessionStatsState {
        let unit = SessionStatsUnit;
        let mut state = unit.init(&Value::Null, 0);
        for event in events {
            unit.apply(&mut state, event);
        }
        state
    }

    fn fold(events: &[Value]) -> Value {
        view(&fold_state(events))
    }

    fn text(text: &str) -> Value {
        json!({"type": "text-delta", "index": 0, "text": text})
    }

    fn step_start(time: f64) -> Value {
        at(time, "step/start", json!({"turn": 1, "step": 1}))
    }

    fn step_end(time: f64) -> Value {
        at(time, "step/end", json!({"turn": 1, "step": 1}))
    }

    #[test]
    fn accrues_model_first_token_and_decode_time_from_one_step() {
        assert_eq!(
            fold(&[
                step_start(1_000.0),
                message_at(4_800.0, &[(1_800.0, text("a"))], Some(json!({"inputTokens": 10, "outputTokens": 60}))),
                step_end(4_900.0),
            ]),
            totals(json!({"turns": 1, "steps": 1, "llmMs": 3_800, "ttftMs": 800, "ttftSteps": 1, "decodeMs": 3_000, "decodeTokens": 60}))
        );
    }

    #[test]
    fn keeps_the_first_attempt_token_boundary_across_an_in_step_retry() {
        assert_eq!(
            fold(&[
                step_start(1_000.0),
                attempt_at(1_100.0, &[(1_100.0, text(""))], 1, 1),
                attempt_at(2_000.0, &[(1_200.0, json!({"type": "reasoning-delta", "index": 0, "text": "x"}))], 1, 1),
                attempt_at(2_500.0, &[(1_500.0, text("later"))], 1, 1),
                at(2_000.0, "llm/retry", json!({"turn": 1, "step": 1})),
                message_at(5_000.0, &[(3_000.0, text("y"))], None),
                step_end(5_100.0),
            ]),
            totals(json!({"turns": 1, "steps": 1, "llmMs": 4_000, "ttftMs": 200, "ttftSteps": 1}))
        );
    }

    #[test]
    fn ignores_empty_deltas_non_token_chunks_and_chunks_outside_the_open_step() {
        assert_eq!(
            fold(&[
                attempt_at(500.0, &[(500.0, text("stray"))], 1, 1),
                step_start(1_000.0),
                attempt_at(1_300.0, &[(1_300.0, text("other"))], 2, 9),
                message_at(
                    2_000.0,
                    &[
                        (1_100.0, json!({"type": "block-start", "index": 0, "blockType": "text"})),
                        (1_200.0, text("")),
                        (1_400.0, text("first")),
                    ],
                    None
                ),
                step_end(2_100.0),
            ]),
            totals(json!({"turns": 1, "steps": 1, "llmMs": 1_000, "ttftMs": 400, "ttftSteps": 1}))
        );
    }

    #[test]
    fn uses_non_empty_tool_call_names_or_arguments_as_the_first_token() {
        assert_eq!(
            fold(&[
                step_start(1_000.0),
                message_at(
                    2_000.0,
                    &[
                        (1_100.0, json!({"type": "tool-call-delta", "index": 0, "id": "call-1", "argumentsDelta": ""})),
                        (1_200.0, json!({"type": "tool-call-delta", "index": 0, "id": "call-1", "name": "read", "argumentsDelta": ""})),
                    ],
                    None
                ),
                step_end(2_100.0),
            ]),
            totals(json!({"turns": 1, "steps": 1, "llmMs": 1_000, "ttftMs": 200, "ttftSteps": 1}))
        );
        assert_eq!(
            fold(&[
                step_start(1_000.0),
                message_at(2_000.0, &[(1_300.0, json!({"type": "tool-call-delta", "index": 0, "id": "call-1", "argumentsDelta": "{"}))], None),
                step_end(2_100.0),
            ]),
            totals(json!({"turns": 1, "steps": 1, "llmMs": 1_000, "ttftMs": 300, "ttftSteps": 1}))
        );
    }

    /// Packed runs (the compact stream form the loop records): the first
    /// non-empty fragment's reconstructed time, and a named Tool-call run's
    /// first member. Expected values recorded from the original's
    /// `assistantStreamFirstTokenTime`.
    #[test]
    fn reads_the_first_token_from_packed_runs() {
        let text_run = json!([{"type": "text-chunks", "index": 0, "time0": 100, "dt": [5, 7], "texts": ["", "", "a"]}]);
        assert_eq!(assistant_stream_first_token_time(&text_run), Some(112.0));
        let named = json!([{"type": "tool-call-chunks", "index": 0, "time0": 100, "dt": [5], "id": "c", "name": "read", "args": ["", ""]}]);
        assert_eq!(assistant_stream_first_token_time(&named), Some(100.0));
        let unnamed = json!([{"type": "tool-call-chunks", "index": 0, "time0": 100, "dt": [5], "id": "c", "args": ["", "{"]}]);
        assert_eq!(assistant_stream_first_token_time(&unnamed), Some(105.0));
        let empty = json!([{"type": "reasoning-chunks", "index": 0, "time0": 100, "dt": [], "texts": [""]}]);
        assert_eq!(assistant_stream_first_token_time(&empty), None);
    }

    #[test]
    fn leaves_a_cancelled_step_untimed() {
        assert_eq!(
            fold(&[
                step_start(1_000.0),
                attempt_at(1_500.0, &[(1_500.0, text("partial"))], 1, 1),
                step_end(2_000.0),
            ]),
            totals(json!({"turns": 1, "steps": 1}))
        );
    }

    fn result(time: f64, call_id: &str) -> Value {
        at(time, "tool/result", json!({"turn": 1, "step": 1, "message": {"source": {"kind": "tool", "callId": call_id}}}))
    }

    fn call(time: f64, call_id: &str) -> Value {
        at(time, "tool/call", json!({"turn": 1, "step": 1, "callId": call_id, "name": "read", "arguments": "{}"}))
    }

    #[test]
    fn pairs_tool_wall_time_by_call_id_ignores_orphans_and_prunes_at_turn_end() {
        assert_eq!(
            fold(&[
                step_start(1_000.0),
                call(1_100.0, "a"),
                call(1_200.0, "b"),
                result(4_200.0, "b"),
                result(1_600.0, "a"),
                result(5_000.0, "ghost"),
                step_end(5_100.0),
            ]),
            totals(json!({"turns": 1, "steps": 1, "toolMs": 3_500}))
        );
        assert_eq!(
            fold(&[
                step_start(1_000.0),
                call(1_100.0, "orphan"),
                step_end(2_000.0),
                at(2_100.0, "turn/end", json!({"turn": 1, "reason": {"kind": "aborted", "reason": {"kind": "legacy"}}})),
                result(9_000.0, "orphan"),
            ]),
            totals(json!({"turns": 1, "steps": 1}))
        );
    }

    #[test]
    fn pairs_only_own_pending_call_keys() {
        assert_eq!(
            fold(&[step_start(1_000.0), result(1_500.0, "toString"), step_end(2_000.0)]),
            totals(json!({"turns": 1, "steps": 1}))
        );
        assert_eq!(
            fold(&[step_start(1_000.0), call(1_100.0, "constructor"), result(1_600.0, "constructor"), step_end(2_000.0)]),
            totals(json!({"turns": 1, "steps": 1, "toolMs": 500}))
        );
    }

    #[test]
    fn skips_decode_for_an_invalid_usage_report_and_ignores_a_duplicate_message() {
        let events = vec![
            step_start(1_000.0),
            message_at(2_000.0, &[(1_400.0, text("a"))], Some(json!({"inputTokens": 1, "outputTokens": -5}))),
        ];
        let mut closed = events.clone();
        closed.push(step_end(2_100.0));
        assert_eq!(
            fold(&closed),
            totals(json!({"turns": 1, "steps": 1, "llmMs": 1_000, "ttftMs": 400, "ttftSteps": 1}))
        );
        let state = fold_state(&events);
        let mut again = state.clone();
        SessionStatsUnit.apply(&mut again, &message_at(2_050.0, &[], None));
        assert_eq!(again, state);
    }

    #[test]
    fn accrues_nothing_for_unrelated_events_and_clamps_negative_skew() {
        let state = SessionStatsUnit.init(&Value::Null, 0);
        let mut untouched = state.clone();
        SessionStatsUnit.apply(&mut untouched, &at(1.0, "user/message", json!({"content": []})));
        assert_eq!(untouched, state);
        assert_eq!(
            fold(&[step_start(2_000.0), message_at(1_000.0, &[], None), step_end(2_100.0)]),
            totals(json!({"turns": 1, "steps": 1}))
        );
    }
}
