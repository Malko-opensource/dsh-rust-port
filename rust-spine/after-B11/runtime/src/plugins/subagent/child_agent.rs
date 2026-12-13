//! Shared in-process child composition
//! (packages/subagent/subagent/src/child-agent.ts): the delegation-depth
//! budget, the durable session metadata, the resolved child options and the
//! delegated policy seed. The scoped setup (`applyChildComposition`) lives
//! with the manager, which owns the child's creation context.
use super::depth::{delegation_depth_of, is_safe_integer};
use super::error::SubagentError;
use super::types::{AgentOptions, ModelSelection};
use serde_json::{json, Map, Value};

/// `resolveChildDepth(parent, maxDepth)`: the parent's depth plus one,
/// refused beyond `max_depth`. `runtime_depth` is the parent's
/// `options.subagentDepth` as a JavaScript number.
pub fn resolve_child_depth(
    runtime_depth: Option<f64>,
    header_depth: Option<u64>,
    max_depth: Option<u64>,
) -> Result<u64, SubagentError> {
    let child = delegation_depth_of(runtime_depth, header_depth)? as f64 + 1.0;
    if !is_safe_integer(child) {
        return Err(SubagentError::new(
            "subagent child depth exceeds the safe-integer range",
            super::error::SubagentErrorCode::InvalidDepth,
        ));
    }
    let child = child as u64;
    if let Some(max) = max_depth {
        if child > max {
            return Err(SubagentError::depth_exceeded(child, max));
        }
    }
    Ok(child)
}

/// `parentAgentOptionsForDelegation(parent)`: the parent's created options
/// without their route, overlaid with its current model choice.
pub fn parent_agent_options_for_delegation(
    created: &AgentOptions,
    current: Option<&ModelSelection>,
) -> AgentOptions {
    AgentOptions {
        provider: current.map(|s| s.provider.clone()),
        model: current.map(|s| s.model.clone()),
        reasoning_effort: current.and_then(|s| s.reasoning_effort.clone()).map(Some),
        max_tokens: created.max_tokens,
        subagent_depth: created.subagent_depth,
    }
}

/// `resolveChildAgentOptions(parent, requested, childDepth)`: the parent's
/// route, effort and token budget unless overridden, stamped with the
/// child's depth. A changed route without a named effort drops the
/// parent's effort.
pub fn resolve_child_agent_options(
    parent: &AgentOptions,
    requested: Option<&AgentOptions>,
    child_depth: u64,
) -> AgentOptions {
    let mut resolved = AgentOptions {
        provider: parent.provider.clone(),
        model: parent.model.clone(),
        reasoning_effort: parent.effort().map(|e| Some(e.to_owned())),
        max_tokens: parent.max_tokens,
        subagent_depth: None,
    };
    if let Some(requested) = requested {
        if requested.provider.is_some() {
            resolved.provider = requested.provider.clone();
        }
        if requested.model.is_some() {
            resolved.model = requested.model.clone();
        }
        if requested.reasoning_effort.is_some() {
            resolved.reasoning_effort = requested.reasoning_effort.clone();
        }
        if requested.max_tokens.is_some() {
            resolved.max_tokens = requested.max_tokens;
        }
    }
    resolved.subagent_depth = Some(child_depth);
    let route_changed = resolved.provider != parent.provider || resolved.model != parent.model;
    let effort_named = requested.and_then(AgentOptions::effort).is_some();
    if route_changed && !effort_named {
        resolved.reasoning_effort = None;
    }
    // An explicit `undefined` effort is absent from the resolved object.
    if resolved.reasoning_effort == Some(None) {
        resolved.reasoning_effort = None;
    }
    resolved
}

/// `childSessionMeta(parent, childDepth, isSeeded, selectedPreset)`: the
/// child Session's durable creation metadata, as `CreateAgentOptions.meta`.
/// `composed_preset` is the parent's live composition
/// (`agentPresets.composedPreset(parent.ctx)`), when the service exists.
pub fn child_session_meta(
    parent_header: &Value,
    child_depth: u64,
    is_seeded: bool,
    selected_preset: Option<&str>,
    composed_preset: Option<&str>,
) -> Value {
    let mut meta = Map::new();
    if let Some(cwd) = parent_header.get("cwd").filter(|cwd| !cwd.is_null()) {
        meta.insert("cwd".into(), cwd.clone());
    }
    if let Some(preset) = selected_preset.or(composed_preset) {
        meta.insert("agentPreset".into(), preset.into());
    }
    meta.insert("parentSession".into(), parent_header["id"].clone());
    meta.insert("isSeeded".into(), is_seeded.into());
    meta.insert("origin".into(), "subagent".into());
    meta.insert("delegationDepth".into(), child_depth.into());
    Value::Object(meta)
}

/// The delegation-scope and message-authorship statement every in-process
/// child receives as a runtime context.
pub const SUBAGENT_DELEGATION_CONTEXT: &str = "You are a delegated subagent: your permission scope was fixed when you were started and cannot be widened from inside this session — operations that require approval are rejected automatically. When the task needs access beyond that scope, do not retry the denied operation; state the limitation in your reply so the delegating agent can handle it. Messages from other agents begin with \"Agent <name> sent a message:\". Other user messages come from the human user, who reads this conversation directly. You can still message other agents to coordinate, but answer the human user in your reply.";

/// Policy seeded onto a child's log at the delegation boundary
/// (`DelegatedPolicyOverrides`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DelegatedPolicyOverrides {
    /// `auto` or `danger-full-access` when the parent runs in either.
    pub permission_preset: Option<String>,
    /// The parent session's explicit sandbox-mode override.
    pub sandbox_mode: Option<String>,
    /// `never` whenever the approval capability is composed.
    pub approval_policy: Option<&'static str>,
}

impl DelegatedPolicyOverrides {
    /// `captureDelegatedPolicyOverrides(parent)` from the parent's facts:
    /// its current permission preset, its sandbox override, and whether an
    /// approval service is composed.
    pub fn capture(preset: Option<&str>, sandbox_override: Option<&str>, has_approval: bool) -> Self {
        Self {
            permission_preset: preset
                .filter(|preset| matches!(*preset, "auto" | "danger-full-access"))
                .map(str::to_owned),
            sandbox_mode: sandbox_override.map(str::to_owned),
            approval_policy: has_approval.then_some("never"),
        }
    }

    /// The events `appendDelegatedPolicyOverrides` appends, in order.
    pub fn events(&self) -> Vec<(&'static str, Value)> {
        let mut events = Vec::new();
        if let Some(mode) = &self.sandbox_mode {
            events.push(("sandbox/mode", json!({ "mode": mode, "source": "delegation" })));
        }
        if let Some(policy) = self.approval_policy {
            events.push(("approval/policy", json!({ "policy": policy, "source": "delegation" })));
        }
        if let Some(preset) = &self.permission_preset {
            events.push(("permission/preset", json!({ "preset": preset })));
        }
        events
    }
}
