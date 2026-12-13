//! The plugins of `@deepseek-ai/dsh-tool-subagent` and
//! `@deepseek-ai/dsh-tool-subagent-control` (their `apply`): the native
//! handlers, the `subagent:identity` and `tool:{name}:depth` contexts, and
//! the shared delegation guidance.
//!
//! Declarations that the SDK catalog captured (`send_message`,
//! `list_agents`, `wait_agent`) are reused from it; `interrupt_agent` and the
//! delegation tool are built here from the original's definitions.
use super::service::{SubagentProvider, SubagentRuntime};
use super::tool_control::{identity_provider, InterruptAgent, ListAgents, SendMessage, WaitAgent};
use super::tool_list_models::ListSubagentModels;
use super::tool_subagent::{guidance_text, SubagentTool, ToolSubagentConfig, DELEGATION_SECTION};
use crate::plugin_host::context::Effect;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::system_prompt::{AssembleContext, PromptContext, PromptSection, SystemPrompt, Text};
use crate::plugin_host::events::Next;
use crate::plugin_host::registries::tools::{ToolDefinition, ToolExecution, ToolOutcome, Tools, ToolsExecute};
use crate::plugin_host::Context;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

fn services(ctx: &Context) -> Result<(Arc<Tools>, Arc<SystemPrompt>, Arc<SubagentRuntime>), String> {
    let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
    let prompt = ctx.get::<SystemPrompt>("systemPrompt").ok_or("the systemPrompt service is unavailable")?;
    let runtime = ctx.get::<SubagentRuntime>("subagents").ok_or("the subagents service is unavailable")?;
    Ok((tools, prompt, runtime))
}

fn captured_tool(name: &str) -> Result<ToolDefinition, String> {
    crate::plugins::captured::tool(name).ok_or_else(|| format!("no captured schema for tool {name}"))
}

/// The `interrupt_agent` declaration (tool-subagent-control index.ts).
pub fn interrupt_definition() -> ToolDefinition {
    ToolDefinition {
        name: "interrupt_agent".into(),
        description: "Ask a subagent to stop its current work. This call returns without waiting for it to stop. You can continue a local subagent's conversation later with send_message. External executions stop permanently and cannot receive follow-ups. Subagents it started will keep running.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "agent": {
                    "type": "string",
                    "description": "The name of an agent created under you: your direct child or a deeper descendant."
                }
            },
            "required": ["agent"]
        }),
        defer_loading: false,
    }
}

/// `{ interrupt: z.boolean().default(true) }`.
pub fn control_interrupt(config: &Value) -> Result<bool, String> {
    match config.get("interrupt") {
        None | Some(Value::Null) => Ok(true),
        Some(Value::Bool(flag)) => Ok(*flag),
        Some(other) => Err(format!("expected boolean but got {other}")),
    }
}

/// `@deepseek-ai/dsh-tool-subagent-control`.
pub struct ToolSubagentControlPlugin;

impl Plugin for ToolSubagentControlPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-tool-subagent-control"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "subagents", "agents", "systemPrompt"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let interrupt = control_interrupt(&config)?;
        let (tools, prompt, runtime) = services(ctx)?;
        let host = runtime.host();
        tools.register(
            ctx,
            captured_tool("list_agents")?,
            Some(Arc::new(ListAgents { runtime: runtime.clone(), host: host.clone() })),
        )?;
        // `subagent-control.waits()`: unloading ends every pending wait.
        let (unload, lifetime) = tokio::sync::watch::channel(false);
        ctx.effect(move || {
            unload.send_replace(true);
        })?;
        let wait = Arc::new(WaitAgent::new(host.clone(), lifetime));
        tools.register(ctx, captured_tool("wait_agent")?, Some(wait.clone()))?;
        // `execute(args, exec)` needs `exec.rootCallId`, which only the
        // pipeline's execution carries: the body runs at `tools/execute`.
        ctx.on::<ToolsExecute>(Arc::new(move |exec: Arc<ToolExecution>, next: Next<ToolOutcome>| {
            if exec.name != "wait_agent" {
                return next();
            }
            let wait = wait.clone();
            Box::pin(async move { Ok(wait.execute_in(&exec).await) })
        }))?;
        tools.register(
            ctx,
            captured_tool("send_message")?,
            Some(Arc::new(SendMessage { runtime: runtime.clone(), host: host.clone() })),
        )?;
        prompt.context(
            ctx,
            PromptContext {
                name: "subagent:identity".into(),
                order: crate::plugins::core::context_order("SUBAGENT_DELEGATION")?,
                text: Text::Fallible(identity_provider(runtime.clone(), host.clone())),
                interpolate: false,
            },
        )?;
        if !interrupt {
            return Ok(());
        }
        tools.register(ctx, interrupt_definition(), Some(Arc::new(InterruptAgent { runtime, host })))?;
        Ok(())
    }
}

/// The mounted delegation tool of one tool-subagent instance.
struct Mounted {
    tool: Effect,
    guidance: Effect,
}

/// `@deepseek-ai/dsh-tool-subagent`.
pub struct ToolSubagentPlugin;

impl Plugin for ToolSubagentPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-tool-subagent"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "subagents", "systemPrompt"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = ToolSubagentConfig::parse(&config)?;
        config.assert_services(ctx.has("agentPresets"))?;
        let (tools, prompt, runtime) = services(ctx)?;
        let host = runtime.host();
        let check = {
            let (config, runtime) = (config.clone(), runtime.clone());
            move |provider: &Arc<dyn SubagentProvider>| -> Result<(), String> {
                if provider.name() == config.provider {
                    config.assert_provider(&runtime, provider.as_ref())?;
                }
                Ok(())
            }
        };
        // A provider that this instance cannot serve fails its registration.
        ctx.on::<super::lifecycle::ProviderAdded>(Arc::new(move |provider: &Arc<dyn SubagentProvider>| {
            if let Err(error) = check(provider) {
                panic!("{error}");
            }
        }))?;
        if let Some(provider) = runtime.get_provider(&config.provider) {
            config.assert_provider(&runtime, provider.as_ref())?;
        }
        if config.model_discovery {
            tools.register(
                ctx,
                super::tool_list_models::definition(),
                Some(Arc::new(ListSubagentModels { host: host.clone() })),
            )?;
        }
        let mounted: Arc<Mutex<Option<Mounted>>> = Arc::default();
        let mount = {
            let (ctx, config, runtime, host, tools, prompt, mounted) =
                (ctx.clone(), config.clone(), runtime.clone(), host.clone(), tools.clone(), prompt.clone(), mounted.clone());
            move |provider: Arc<dyn SubagentProvider>| -> Result<(), String> {
                config.assert_provider(&runtime, provider.as_ref())?;
                let definition = config.definition(provider.as_ref());
                let handler = SubagentTool {
                    config: config.clone(),
                    runtime: runtime.clone(),
                    host: host.clone(),
                    provider: provider.clone(),
                };
                let tool = tools.register(&ctx, definition, Some(Arc::new(handler)))?;
                runtime.add_delegation_tool(&config.tool_name);
                let guidance = match delegation_guidance(&ctx, &prompt, &runtime) {
                    Ok(guidance) => guidance,
                    Err(error) => {
                        runtime.remove_delegation_tool(&config.tool_name);
                        tool.dispose();
                        return Err(error);
                    }
                };
                *mounted.lock().unwrap() = Some(Mounted { tool, guidance });
                Ok(())
            }
        };
        let unmount = {
            let (runtime, tool_name, mounted) = (runtime.clone(), config.tool_name.clone(), mounted.clone());
            move || {
                if let Some(current) = mounted.lock().unwrap().take() {
                    runtime.remove_delegation_tool(&tool_name);
                    current.guidance.dispose();
                    current.tool.dispose();
                }
            }
        };
        // Register listeners before checking presence so no change is missed.
        {
            let (name, mounted, mount) = (config.provider.clone(), mounted.clone(), mount.clone());
            ctx.on::<super::lifecycle::ProviderAdded>(Arc::new(move |provider: &Arc<dyn SubagentProvider>| {
                if provider.name() == name && mounted.lock().unwrap().is_none() {
                    if let Err(error) = mount(provider.clone()) {
                        panic!("{error}");
                    }
                }
            }))?;
        }
        {
            let (name, unmount) = (config.provider.clone(), unmount.clone());
            ctx.on::<super::lifecycle::ProviderRemoved>(Arc::new(move |removed: &str| {
                if removed == name {
                    unmount();
                }
            }))?;
        }
        ctx.effect(unmount)?;
        match runtime.get_provider(&config.provider) {
            Some(present) => mount(present)?,
            None => ctx.warn(format!(
                "subagent provider \"{}\" not registered yet; the \"{}\" tool will register when it appears",
                config.provider, config.tool_name
            )),
        }
        let (depth_config, depth_runtime, depth_mounted) = (config.clone(), runtime.clone(), mounted.clone());
        prompt.context(
            ctx,
            PromptContext {
                name: format!("tool:{}:depth", config.tool_name),
                order: crate::plugins::core::context_order("SUBAGENT_DELEGATION")?,
                text: Text::Fallible(Arc::new(move |context: &AssembleContext| {
                    let Some(agent) = &context.agent else { return Ok(String::new()) };
                    if depth_mounted.lock().unwrap().is_none() {
                        return Ok(String::new());
                    }
                    let agent = depth_runtime.host().caller(agent);
                    let runtime_depth = agent.runtime_subagent_depth().map_err(|error| error.message())?;
                    let header_depth = agent.header()["delegationDepth"].as_u64();
                    depth_config
                        .depth_context(&depth_runtime, runtime_depth.map(|depth| depth as f64), header_depth)
                        .map_err(|error| error.message())
                })),
                interpolate: false,
            },
        )?;
        Ok(())
    }
}

/// The shared `tool:subagent` guidance over every mounted delegation tool.
/// Each instance contributes it; the latest live registration renders.
fn delegation_guidance(ctx: &Context, prompt: &Arc<SystemPrompt>, runtime: &Arc<SubagentRuntime>) -> Result<Effect, String> {
    let runtime = Arc::downgrade(runtime);
    prompt.section(
        ctx,
        PromptSection {
            name: DELEGATION_SECTION.into(),
            order: crate::plugins::core::section_order("TOOL_SUBAGENT")?,
            text: Text::Provided(Arc::new(move |_context: &AssembleContext| {
                let Some(runtime) = runtime.upgrade() else { return String::new() };
                let names = runtime.delegation_tools();
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                guidance_text(&names, runtime.max_active_subagents())
            })),
            interpolate: false,
        },
    )
}

/// The plugin of a tool package, if it is one of this family's.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        "@deepseek-ai/dsh-tool-subagent" => Some(Arc::new(ToolSubagentPlugin)),
        "@deepseek-ai/dsh-tool-subagent-control" => Some(Arc::new(ToolSubagentControlPlugin)),
        _ => None,
    }
}
