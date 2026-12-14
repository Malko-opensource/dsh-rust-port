//! Interim host seams of the web packages, until the host offers them.
//!
//! - Spine ask 29: `agent.session.requestContext()?.provider` and
//!   `agent.model.current()?.provider`. Both are read here by folding the
//!   agent's committed Session events: the latest `request/context` (what
//!   `Session.requestContext()` folds) and the latest `model/selection`.
//!   Known difference: an agent that has neither event (a fresh agent before
//!   its first request, whose model the host keeps privately) reads as no
//!   provider.
//! - Spine ask 24: per-agent tool visibility. tool-web computes which agents
//!   are offered each tool (its readiness registry) and the guidance follows
//!   that, but the tools themselves are registered for every agent.
//! - `plugins::fs::schema` (argument validation shared with the fs tools)
//!   is included by path ([`super::tool_args`]) until `plugins::fs` is
//!   registered; its `FsError` conversion is satisfied by an uninhabited
//!   stand-in.
use crate::plugin_host::registries::AgentRef;
use serde_json::Value;

fn latest(agent: &AgentRef, kind: &str) -> Option<Value> {
    agent
        .snapshot_events(0, None)
        .iter()
        .rev()
        .find(|event| event["type"] == kind)
        .map(|event| event["data"].clone())
}

/// `agent.session.requestContext()?.provider`.
pub fn request_provider(agent: &AgentRef) -> Option<String> {
    latest(agent, "request/context")?["provider"]
        .as_str()
        .map(str::to_owned)
}

/// `agent.model.current()?.provider`: the latest selection, else the route
/// of the latest request.
pub fn model_provider(agent: &AgentRef) -> Option<String> {
    match latest(agent, "model/selection") {
        Some(selection) => selection["provider"].as_str().map(str::to_owned),
        None => request_provider(agent),
    }
}
