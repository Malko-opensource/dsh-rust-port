//! Which turn accounts for the work an epoch consumed, and whether accepted
//! work was cancelled without any turn opening over it
//! (packages/core/agent/src/consumed-work.ts `foldConsumedWorkForEvent`).
//! Kept in the subagent area until the agent package is ported.
use serde_json::Value;
use std::collections::BTreeSet;

/// `ConsumedWorkFoldState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConsumedWork {
    /// The accounting `turn/end` event.
    pub end: Option<Value>,
    pub dropped_unrun: bool,
    pub open: Option<u64>,
    pub stepped: BTreeSet<u64>,
    pub claimed: BTreeSet<u64>,
}

/// Whether a turn that only claimed input still accounts for it.
fn accounts_for_claim(reason: &Value) -> bool {
    reason["kind"] != "completed"
}

/// `foldConsumedWorkForEvent(state, event)`.
pub fn fold_consumed_work_for_event(state: &mut ConsumedWork, event: &Value) {
    let data = &event["data"];
    match event["type"].as_str() {
        Some("turn/start") => state.open = data["turn"].as_u64(),
        Some("step/start") => {
            if let Some(turn) = data["turn"].as_u64() {
                state.stepped.insert(turn);
            }
        }
        Some("agent/inbox/spliced") => {
            if data.get("removedCount").is_none() {
                return;
            }
            if data["outcome"] == "canceled" {
                let inserted_empty = data["inserted"].as_array().is_none_or(Vec::is_empty);
                state.dropped_unrun = state.dropped_unrun || inserted_empty;
            } else if let Some(open) = state.open {
                state.claimed.insert(open);
            }
        }
        Some("turn/end") => {
            let turn = data["turn"].as_u64().unwrap_or_default();
            state.open = None;
            let had_step = state.stepped.remove(&turn);
            let had_claim = state.claimed.remove(&turn);
            if had_step || (had_claim && accounts_for_claim(&data["reason"])) {
                state.end = Some(event.clone());
                state.dropped_unrun = false;
            }
        }
        _ => {}
    }
}

/// `foldConsumedWork(events)`.
pub fn fold_consumed_work<'a>(events: impl IntoIterator<Item = &'a Value>) -> ConsumedWork {
    let mut state = ConsumedWork::default();
    for event in events {
        fold_consumed_work_for_event(&mut state, event);
    }
    state
}
