//! Which turn accounts for the work an epoch consumed, and whether accepted
//! work was cancelled without any turn opening over it
//! (packages/core/agent/src/consumed-work.ts `foldConsumedWorkForEvent`).
//! Kept in the subagent area until the agent package is ported.
use super::assistant_output::{read, unreadable};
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

/// `foldConsumedWorkForEvent(state, event)`. A malformed event throws the
/// original's `TypeError` text and leaves `state` as it was.
pub fn fold_consumed_work_for_event(state: &mut ConsumedWork, event: &Value) -> Result<(), String> {
    let kind = event["type"].as_str();
    if !matches!(kind, Some("turn/start" | "step/start" | "agent/inbox/spliced" | "turn/end")) {
        return Ok(());
    }
    let data = read(event, "data")?;
    match kind {
        Some("turn/start") => state.open = read(data, "turn")?.as_u64(),
        Some("step/start") => {
            if let Some(turn) = read(data, "turn")?.as_u64() {
                state.stepped.insert(turn);
            }
        }
        Some("agent/inbox/spliced") => {
            if data.is_null() {
                return Err("Cannot destructure property 'removedCount' of 'event.data' as it is undefined.".into());
            }
            if data.get("removedCount").is_none() {
                return Ok(());
            }
            if data["outcome"] == "canceled" {
                let inserted = read(data, "inserted")?;
                let empty = match inserted {
                    Value::Array(items) => items.is_empty(),
                    Value::Null => return Err(unreadable(inserted, "length")),
                    Value::String(text) => text.is_empty(),
                    // An object without `length`: `undefined === 0` is false.
                    _ => false,
                };
                state.dropped_unrun = state.dropped_unrun || empty;
            } else if let Some(open) = state.open {
                state.claimed.insert(open);
            }
        }
        Some("turn/end") => {
            if data.is_null() {
                return Err("Cannot destructure property 'turn' of 'event.data' as it is undefined.".into());
            }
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
    Ok(())
}

/// `foldConsumedWork(events)`.
pub fn fold_consumed_work<'a>(events: impl IntoIterator<Item = &'a Value>) -> Result<ConsumedWork, String> {
    let mut state = ConsumedWork::default();
    for event in events {
        fold_consumed_work_for_event(&mut state, event)?;
    }
    Ok(state)
}
