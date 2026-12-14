//! The in-process backends: `subagent-fork-in-process` and
//! `subagent-spawn-in-process`, plus the plugin entries of the family.
use super::interim_host::{AgentRc, SpineHost};
use super::manager::{ContinuableCreateSpec, Prepare};
use super::service::{register_projections, Config, SubagentProvider, SubagentRuntime};
use super::types::SubagentCapabilities;
use crate::plugin_host::context::Scope;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::Context;
use serde_json::Value;
use std::sync::Arc;

/// `completedTurnPrefix(parent)`: the parent's log through its last `turn/end`.
pub fn completed_turn_prefix(parent: &AgentRc) -> Vec<Arc<Value>> {
    let events = parent.snapshot_events();
    let Some(last_end) = events.iter().rev().find(|event| event["type"] == "turn/end") else {
        return Vec::new();
    };
    let end = last_end["seq"].as_u64().unwrap_or(0) as usize + 1;
    events.into_iter().take(end).collect()
}

pub struct ForkInProcessProvider {
    pub name: String,
}

impl SubagentProvider for ForkInProcessProvider {
    fn name(&self) -> &str {
        &self.name
    }
    fn capabilities(&self) -> SubagentCapabilities {
        SubagentCapabilities { agent_options: true, agent_preset: false, output_schema: true, depth_limit: true }
    }
    fn inherits_parent_context(&self) -> bool {
        true
    }
    fn prepare_continuable(&self) -> Option<Prepare> {
        Some(Arc::new(|request| {
            let seed = completed_turn_prefix(&request.parent);
            Box::pin(async move {
                Ok(ContinuableCreateSpec { seed: if seed.is_empty() { None } else { Some(seed) } })
            })
        }))
    }
}

pub struct SpawnInProcessProvider {
    pub name: String,
}

impl SubagentProvider for SpawnInProcessProvider {
    fn name(&self) -> &str {
        &self.name
    }
    fn capabilities(&self) -> SubagentCapabilities {
        SubagentCapabilities { agent_options: true, agent_preset: true, output_schema: true, depth_limit: true }
    }
    fn prepare_continuable(&self) -> Option<Prepare> {
        Some(Arc::new(|_request| Box::pin(async { Ok(ContinuableCreateSpec::default()) })))
    }
}

/// `{ providerName: z.string().default(name) }`.
fn provider_name(config: &Value, default: &str) -> Result<String, String> {
    match config.get("providerName") {
        None | Some(Value::Null) => Ok(default.to_owned()),
        Some(Value::String(name)) => Ok(name.clone()),
        Some(other) => Err(format!("expected string but got {other}")),
    }
}

/// `@deepseek-ai/dsh-subagent`.
struct SubagentPlugin;

impl Plugin for SubagentPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-subagent"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["workingDirectory", "sessionProjections"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = Config::parse(&config)?;
        register_projections(ctx)?;
        let runtime = SubagentRuntime::new(ctx.clone(), config, SpineHost::new(ctx.clone()));
        ctx.provide("subagents", runtime.clone(), None)?;
        ctx.plugin(
            Arc::new(ManagerBinding { runtime }),
            Value::Null,
            Scope { inject: vec!["agents".into()], ..Scope::default() },
        )?;
        Ok(())
    }
}

/// `ctx.inject(['agents'], …)`: the manager lives while `agents` does.
pub(crate) struct ManagerBinding {
    pub(crate) runtime: Arc<SubagentRuntime>,
}

impl Plugin for ManagerBinding {
    fn name(&self) -> &str {
        "subagents.managerBinding()"
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let manager = self.runtime.bind_manager().map_err(|error| error.message())?;
        // Effects unload in reverse: the binding forgets the manager first,
        // then the manager drains and ends its owner scope (manager.ts).
        let teardown = manager.clone();
        let warn = ctx.clone();
        ctx.effect_async(move || {
            Box::pin(async move {
                if let Err(error) = teardown.teardown().await {
                    warn.warn(format!("subagents.manager() teardown failed: {}", error.message()));
                }
            })
        })?;
        let runtime = Arc::downgrade(&self.runtime);
        ctx.effect(move || {
            if let Some(runtime) = runtime.upgrade() {
                runtime.unbind_manager(&manager);
            }
        })?;
        Ok(())
    }
}

/// The two in-process backends.
struct InProcessPlugin {
    package: &'static str,
    default_name: &'static str,
    fork: bool,
}

impl Plugin for InProcessPlugin {
    fn name(&self) -> &str {
        self.package
    }
    fn inject(&self) -> Inject {
        Inject::required(&["subagents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let name = provider_name(&config, self.default_name)?;
        let runtime = ctx.get::<SubagentRuntime>("subagents").ok_or("the subagents service is unavailable")?;
        let provider: Arc<dyn SubagentProvider> = if self.fork {
            Arc::new(ForkInProcessProvider { name })
        } else {
            Arc::new(SpawnInProcessProvider { name })
        };
        runtime.register_provider(ctx, provider).map(|_| ()).map_err(|error| error.message())
    }
}

/// The plugin of one subagent-family package.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        "@deepseek-ai/dsh-subagent" => Some(Arc::new(SubagentPlugin)),
        "@deepseek-ai/dsh-subagent-fork-in-process" => Some(Arc::new(InProcessPlugin {
            package: "@deepseek-ai/dsh-subagent-fork-in-process",
            default_name: "fork",
            fork: true,
        })),
        "@deepseek-ai/dsh-subagent-spawn-in-process" => Some(Arc::new(InProcessPlugin {
            package: "@deepseek-ai/dsh-subagent-spawn-in-process",
            default_name: "spawn",
            fork: false,
        })),
        _ => super::tool_plugins::plugin(name),
    }
}
