//! Adapter for the product module `runtime/src/experimental/forge/schedule.rs`, used only by this comparison.
#![forbid(unsafe_code)]

#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/experimental/forge/schedule.rs"]
mod schedule;

use schedule::{ChangeRequestState, ChecksRollup, Mergeability, PollIntervals, PollStatus};

fn number(value: &serde_json::Value, key: &str) -> f64 {
    match value.get(key) {
        Some(serde_json::Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(serde_json::Value::Object(o)) => match o.get("$num").and_then(|v| v.as_str()) {
            Some("-0") => -0.0,
            Some("Infinity") => f64::INFINITY,
            Some("-Infinity") => f64::NEG_INFINITY,
            Some(text) => text.parse().unwrap_or(f64::NAN),
            None => f64::NAN,
        },
        _ => f64::NAN,
    }
}

fn intervals(value: &serde_json::Value) -> PollIntervals {
    PollIntervals {
        active_interval_ms: number(value, "activeIntervalMs"),
        idle_interval_ms: number(value, "idleIntervalMs"),
        max_backoff_ms: number(value, "maxBackoffMs"),
    }
}

fn text<'a>(value: &'a serde_json::Value, key: &str) -> &'a str {
    value.get(key).and_then(|v| v.as_str()).unwrap_or("")
}

/// Port of `nextPollDelay` (`src/schedule.ts:26`).
pub fn next_poll_delay(
    status: serde_json::Value,
    intervals_value: serde_json::Value,
    unknown_before: bool,
) -> Result<Option<f64>, String> {
    // The product's types make a null status impossible; the original reads `.state` of it.
    if status.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'state')".into());
    }
    if intervals_value.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'idleIntervalMs')".into());
    }
    // Values outside the declared unions behave as "open"/known/settled in the original's comparisons.
    let state =
        ChangeRequestState::parse(text(&status, "state")).unwrap_or(ChangeRequestState::Open);
    let mergeability =
        Mergeability::parse(text(&status, "mergeability")).unwrap_or(Mergeability::Mergeable);
    let checks_rollup =
        ChecksRollup::parse(text(&status, "checksRollup")).unwrap_or(ChecksRollup::Success);
    Ok(schedule::next_poll_delay(
        PollStatus {
            state,
            mergeability,
            checks_rollup,
        },
        intervals(&intervals_value),
        unknown_before,
    ))
}

/// Port of `backoffDelay` (`src/schedule.ts:44`).
pub fn backoff_delay(failures: f64, intervals_value: serde_json::Value) -> Result<f64, String> {
    if intervals_value.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'maxBackoffMs')".into());
    }
    Ok(schedule::backoff_delay(
        failures,
        intervals(&intervals_value),
    ))
}
