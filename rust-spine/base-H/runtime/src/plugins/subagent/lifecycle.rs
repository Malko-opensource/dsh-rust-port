//! Contained lifecycle notifications for subagents
//! (packages/subagent/subagent/src/lifecycle.ts).
use super::consumed_work::ConsumedWork;
use super::types::StopReason;
use crate::plugin_host::events::Event;
use crate::plugin_host::Context;
use serde_json::Value;
use super::service::SubagentProvider;
use std::sync::Arc;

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

/// `subagent/start` (emit, scoped to the tree root): the run info
/// `{ runId, provider, parentSessionId, id, local }`.
pub struct SubagentStart;
impl Event for SubagentStart {
    const NAME: &'static str = "subagent/start";
    type Listener = dyn Fn(&Value) + Send + Sync;
}

/// `subagent/end` (emit, scoped to the tree root): the run info plus
/// `stopReason` and `lastAssistantMessage?`.
pub struct SubagentEnd;
impl Event for SubagentEnd {
    const NAME: &'static str = "subagent/end";
    type Listener = dyn Fn(&Value) + Send + Sync;
}

/// `subagent/provider-added` (emit): the registered provider.
pub struct ProviderAdded;
impl Event for ProviderAdded {
    const NAME: &'static str = "subagent/provider-added";
    type Listener = dyn Fn(&Arc<dyn SubagentProvider>) + Send + Sync;
}

/// `subagent/provider-removed` (emit): the provider's name.
pub struct ProviderRemoved;
impl Event for ProviderRemoved {
    const NAME: &'static str = "subagent/provider-removed";
    type Listener = dyn Fn(&str) + Send + Sync;
}

fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "<unrenderable thrown value>".into())
}

/// The contained scoped dispatch of `createLifecycleEmitter`: listeners of
/// the tree root's receiver hear it; a throwing listener is logged.
pub fn emit_scoped(ctx: &Context, start: bool, info: &Value, root_id: &str) {
    let (name, listeners) = if start {
        ("subagent/start", ctx.listeners_for::<SubagentStart>(root_id))
    } else {
        ("subagent/end", ctx.listeners_for::<SubagentEnd>(root_id))
    };
    for listener in listeners {
        if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener(info))) {
            ctx.warn(format!("subagent: {name} listener threw: Error: {}", panic_text(&*payload)));
        }
    }
}

/// `ctx.emit('subagent/provider-added', provider)`: a throwing listener
/// propagates (registration rolls back), so delivery stops at it.
pub fn emit_provider_added(ctx: &Context, provider: &Arc<dyn SubagentProvider>) -> Result<(), String> {
    for listener in ctx.listeners::<ProviderAdded>() {
        if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener(provider))) {
            return Err(panic_text(&*payload));
        }
    }
    Ok(())
}

/// The contained `subagent/provider-removed` emission.
pub fn emit_provider_removed(ctx: &Context, name: &str) {
    for listener in ctx.listeners::<ProviderRemoved>() {
        if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener(name))) {
            ctx.warn(format!("subagent: subagent/provider-removed listener threw: Error: {}", panic_text(&*payload)));
        }
    }
}
