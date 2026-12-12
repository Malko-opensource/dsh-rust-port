//! Contained lifecycle notifications for subagents
//! (packages/subagent/subagent/src/lifecycle.ts).
use super::consumed_work::ConsumedWork;
use super::types::StopReason;

/// Why a child's epoch ended, from its own log (`epochStopReason`). A
/// recorded failure wins over a cancellation; `completed` only for an epoch
/// that closed cleanly and had nothing left to run.
pub fn epoch_stop_reason(work: &ConsumedWork) -> StopReason {
    // `end?.data.reason.kind`: absent (undefined) unless a value is there.
    let kind = work
        .end
        .as_ref()
        .and_then(|end| end.get("data")?.get("reason")?.get("kind"));
    let clean = || {
        if work.dropped_unrun {
            StopReason::Aborted
        } else {
            StopReason::Completed
        }
    };
    match kind {
        None => clean(),
        Some(kind) => match kind.as_str() {
            Some("max-tokens") => StopReason::MaxTokens,
            Some("aborted" | "interrupted") => StopReason::Aborted,
            Some("error") => StopReason::Error,
            Some("blocked") => StopReason::Refusal,
            Some("completed") => clean(),
            _ => StopReason::Error,
        },
    }
}
