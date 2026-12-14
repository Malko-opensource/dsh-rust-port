//! `@deepseek-ai/dsh-tool-subagent` (packages/subagent/tool-subagent/src/index.ts):
//! the delegation tool's configuration, declaration, guidance, depth
//! context and handler.
//!
//! `agentPresets` and `subagentModelSelection` are absent here, so preset
//! configuration is refused at apply (as the original does without the
//! service) and the settings default route and allowed routes are unset.
//! `list_subagent_models` (`modelDiscovery`) is not ported.
use super::child_agent::parent_agent_options_for_delegation;
use super::depth::{assert_subagent_max_depth, delegation_depth_of};
use super::error::{Failure, SubagentError, SubagentErrorCode};
use super::interim_host::SubagentHost;
use super::manager::ActivationSpec;
use super::activation::{throw_if_aborted, Delivery};
use super::service::{ConfiguredDepth, SubagentProvider, SubagentRuntime};
use super::tool_control::tool_failure;
use super::tool_model_selection::{
    has_configured_llm_selection, preflight_selection, requested_agent_options, DelegationModelRequest,
};
use super::types::AgentOptions;
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::BoxFuture;
use serde_json::{json, Map, Value};
use std::sync::Arc;

pub const DELEGATION_SECTION: &str = "tool:subagent";
pub const DELEGATION_RETIREMENT: &str =
    "The subagent delegation tools are no longer available. Their instructions no longer apply.";

/// `Config` of tool-subagent.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolSubagentConfig {
    pub provider: String,
    pub tool_name: String,
    pub model_selection: bool,
    pub model_discovery: bool,
    pub agent_options: Option<AgentOptions>,
    pub agent_preset: Option<String>,
    pub allowed_agent_presets: Option<Vec<String>>,
    pub max_depth: Option<ConfiguredDepth>,
}

impl ToolSubagentConfig {
    /// The `apply` checks that precede any service use.
    pub fn parse(config: &Value) -> Result<Self, String> {
        for field in ["persona", "toolFilter"] {
            if config.get(field).is_some() {
                return Err(format!("tool-subagent: {field} is no longer supported; configure persona and tool plugins in an Agent Preset and select it with agentPreset (spawn only)"));
            }
        }
        let Some(provider) = config.get("provider").and_then(Value::as_str) else {
            return Err("missing required value provider".into());
        };
        let flag = |name: &str| config.get(name).and_then(Value::as_bool).unwrap_or(false);
        let agent_options = config.get("agentOptions").filter(|value| !value.is_null()).map(|options| AgentOptions {
            provider: options["provider"].as_str().map(str::to_owned),
            model: options["model"].as_str().map(str::to_owned),
            reasoning_effort: options["reasoningEffort"].as_str().map(|effort| Some(effort.to_owned())),
            max_tokens: options["maxTokens"].as_u64(),
            subagent_depth: None,
        });
        let max_depth = match config.get("maxDepth") {
            None | Some(Value::Null) => None,
            Some(Value::String(text)) if text == "provider-managed" => Some(ConfiguredDepth::ProviderManaged),
            Some(value) => {
                assert_subagent_max_depth(Some(value))?;
                // A safe integer, possibly spelled as a float (`2.0`).
                Some(ConfiguredDepth::Value(value.as_f64().map_or(0, |depth| depth as u64)))
            }
        };
        let allowed_agent_presets = config.get("allowedAgentPresets").and_then(Value::as_array).map(|items| {
            items.iter().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>()
        });
        if let Some(allowed) = &allowed_agent_presets {
            let unique: std::collections::BTreeSet<&String> = allowed.iter().collect();
            if unique.len() != allowed.len() {
                return Err("tool-subagent: allowedAgentPresets contains duplicate preset ids".into());
            }
        }
        let agent_preset = config.get("agentPreset").and_then(Value::as_str).map(str::to_owned);
        if let (Some(allowed), Some(preset)) = (&allowed_agent_presets, &agent_preset) {
            if !allowed.contains(preset) {
                return Err("tool-subagent: agentPreset must be included in allowedAgentPresets".into());
            }
        }
        Ok(Self {
            provider: provider.to_owned(),
            tool_name: config.get("toolName").and_then(Value::as_str).unwrap_or("subagent").to_owned(),
            model_selection: flag("modelSelection"),
            model_discovery: flag("modelDiscovery"),
            agent_options,
            agent_preset,
            allowed_agent_presets,
            max_depth,
        })
    }

    /// `presets.configured`.
    pub fn presets_configured(&self) -> bool {
        self.agent_preset.is_some() || self.allowed_agent_presets.is_some()
    }

    /// The `apply`-time refusal without the `agentPresets` service.
    pub fn assert_services(&self, has_agent_presets: bool) -> Result<(), String> {
        if self.presets_configured() && !has_agent_presets {
            return Err("tool-subagent: agent preset selection requires the agent-presets service".into());
        }
        Ok(())
    }

    /// `assertSubagentProviderConfiguration(provider)`.
    pub fn assert_provider(&self, runtime: &SubagentRuntime, provider: &dyn SubagentProvider) -> Result<(), String> {
        let capabilities = provider.capabilities();
        if self.presets_configured() && (!capabilities.agent_preset || provider.inherits_parent_context()) {
            return Err(format!(
                "tool-subagent: provider \"{}\" does not support independent agent preset selection",
                provider.name()
            ));
        }
        let depth = runtime.resolve_max_depth(self.max_depth).map_err(|error| error.message())?;
        if depth.is_some() && !capabilities.depth_limit {
            return Err(format!(
                "tool-subagent: provider \"{}\" cannot enforce maxDepth (no depthLimit capability) — set maxDepth: 'provider-managed' to leave the recursion budget to the provider",
                provider.name()
            ));
        }
        if self.agent_options.is_some() && !capabilities.agent_options {
            return Err(format!("tool-subagent: provider \"{}\" does not support child agentOptions", provider.name()));
        }
        if self.model_selection && !capabilities.agent_options {
            return Err(format!("tool-subagent: provider \"{}\" does not support child model selection", provider.name()));
        }
        Ok(())
    }

    /// The tool declaration for `provider` (`defineTool` compiled).
    pub fn definition(&self, provider: &dyn SubagentProvider) -> ToolDefinition {
        let inherits = provider.inherits_parent_context();
        let (lead, prompt_description) = if inherits {
            (
                "Delegate a task to a subagent that inherits this conversation: a child agent seeded with all completed turns so far (it does not see the current in-flight turn). Use this when the subtask builds on this conversation's context — a follow-up analysis, a review, a continuation — without consuming this conversation's context for the work itself. You receive its result, not its intermediate steps.",
                "The task for the subagent. It already sees this conversation's completed turns, so build on them freely and state only what is new.",
            )
        } else {
            (
                "Delegate a self-contained task to a subagent (a separate agent that works in its own context) to offload focused, independent work — research, a scoped implementation, an analysis — so it does not consume this conversation's context. The subagent returns its result, not its intermediate steps.",
                "The complete, self-contained task for the subagent. It does not share this conversation's context, so include everything it needs.",
            )
        };
        let mut description = format!("{lead} This tool starts an independently managed subagent and immediately returns its name. If you are still online when it finishes, the runtime automatically delivers its completion notice. The notice includes the final answer unless the child sent you a message just before finishing.");
        description.push_str(if provider.prepare_continuable().is_some() {
            " Use `send_message` to steer it while running or continue its conversation after it finishes."
        } else {
            " This backend does not accept follow-up messages."
        });
        if self.model_selection && inherits {
            description.push_str(" Changing the route can prevent provider-side reuse of the inherited conversation prefix.");
        }
        let mut properties = Map::new();
        properties.insert("description".into(), json!({ "type": "string", "description": "A short (3-5 word) description of the delegated task, for display. Use the language of the user's current request." }));
        properties.insert("name".into(), json!({ "type": "string", "description": "Optional short name for the subagent, unique among the subagents you create: lower-case letters, digits, and hyphens, starting with a letter, at most 32 characters; lead is reserved for the root agent. Omitted names default to agent-1, agent-2, and so on." }));
        properties.insert("prompt".into(), json!({ "type": "string", "description": prompt_description }));
        if let Some(choices) = &self.allowed_agent_presets {
            let fallback = match &self.agent_preset {
                None => "Omit to inherit the parent agent's current preset.".to_owned(),
                Some(preset) => format!("Omit to use {preset}."),
            };
            properties.insert(
                "agent_preset".into(),
                json!({ "type": "string", "enum": choices, "description": format!("Agent preset for this child. {fallback}") }),
            );
        }
        if self.model_selection {
            let source =
                if self.model_discovery { " Use a provider id listed by `list_subagent_models`." } else { "" };
            properties.insert("provider".into(), json!({ "type": "string", "description": format!("LLM provider id for the subagent. Set it with `model` only when the task requires a specific model.{source}") }));
            properties.insert("model".into(), json!({ "type": "string", "description": "Model id within that provider; requires `provider`." }));
            properties.insert("reasoning_effort".into(), json!({ "type": "string", "description": "Reasoning effort id; requires `provider` and `model`. Omit to use that model's default effort." }));
        }
        ToolDefinition {
            name: self.tool_name.clone(),
            description,
            parameters: json!({ "type": "object", "properties": properties, "required": ["description", "prompt"] }),
            defer_loading: false,
        }
    }

    /// The `tool:{toolName}:depth` context text for an agent at `depth`.
    pub fn depth_context(&self, runtime: &SubagentRuntime, runtime_depth: Option<f64>, header_depth: Option<u64>) -> Result<String, Failure> {
        let Some(max_depth) = runtime.resolve_max_depth(self.max_depth)? else { return Ok(String::new()) };
        let depth = delegation_depth_of(runtime_depth, header_depth)?;
        if depth < max_depth {
            return Ok(String::new());
        }
        let tool = &self.tool_name;
        Ok(format!(
            "Delegation depth for `{tool}`: current {depth}, maximum {max_depth}, remaining levels 0. Do not call `{tool}` at this depth; carry out the work directly."
        ))
    }

    /// `presets.resolve(args)`.
    fn resolve_preset(&self, args: &Value) -> Result<Option<String>, Failure> {
        let Some(id) = args.get("agent_preset") else { return Ok(self.agent_preset.clone()) };
        let Some(choices) = &self.allowed_agent_presets else {
            return Err(SubagentError::new(
                "agent_preset selection is disabled for this tool instance",
                SubagentErrorCode::PresetSelectionDisabled,
            )
            .into());
        };
        match id.as_str() {
            Some(id) if choices.iter().any(|choice| choice == id) => Ok(Some(id.to_owned())),
            _ => Err(SubagentError::new(
                format!("agent_preset must be one of: {}", choices.join(", ")),
                SubagentErrorCode::PresetNotAllowed,
            )
            .into()),
        }
    }
}

/// The delegation guidance text over the tools sharing the section.
pub fn guidance_text(available: &[&str], max_active: u64) -> String {
    let names: Vec<String> = available.iter().map(|name| format!("`{name}`")).collect();
    format!("Start independent delegations with {} together in one assistant message and continue useful work while they run. The concurrency limit of all the subagents is {max_active}. When only waiting for their results remains, end your turn instead of sleeping or polling; the next result starts a new turn. Collect the subagent results required to complete the task before giving the user a final answer.\n\nBash, formatters, code generators, and scripts can overwrite concurrent edits without conflict detection; coordinate their changes explicitly. The agent integrating the work must review the final diff and run relevant tests.", names.join(" or "))
}

/// The tool's handler, bound to the provider it was mounted for.
pub struct SubagentTool {
    pub config: ToolSubagentConfig,
    pub runtime: Arc<SubagentRuntime>,
    pub host: Arc<dyn SubagentHost>,
    pub provider: Arc<dyn SubagentProvider>,
}

impl SubagentTool {
    async fn run(&self, call: &ToolInvocation) -> Result<Value, Failure> {
        // The invocation's own agent, never re-resolved by id.
        let parent = self.host.caller(&call.agent);
        let args = &call.arguments;
        let agent_preset = self.config.resolve_preset(args)?;
        let model_request = DelegationModelRequest::from_args(args);
        let requested = model_request.is_requested();
        let route_defaults = self.provider.agent_route_defaults();
        let parent_options = parent_agent_options_for_delegation(&parent.options()?, parent.model_current()?.as_ref());
        let requires_route_preflight = requested || has_configured_llm_selection(self.config.agent_options.as_ref());
        let configured = match (&route_defaults, requires_route_preflight) {
            (Some(defaults), true) => {
                let mut merged = defaults.clone();
                if let Some(options) = &self.config.agent_options {
                    merge_defined(&mut merged, options);
                }
                Some(merged)
            }
            _ => self.config.agent_options.clone(),
        };
        let requested_options = requested_agent_options(
            configured.as_ref(),
            &model_request,
            self.config.model_selection,
            None,
            &parent_options,
        )?;
        if self.provider.prepare_continuable().is_none() && requires_route_preflight {
            if !self.host.has_llm() {
                return Err(Failure::ToolContextUnavailable(
                    "cannot resolve the selected child LLM route because the `llm` service is unavailable".into(),
                ));
            }
            let inherit = route_defaults.is_none() && !requested;
            let selection = preflight_selection(&parent_options, requested_options.as_ref(), inherit)?;
            self.host.resolve_call_config(&selection, call.signal.clone()).await?;
            if !self.runtime.get_provider(&self.config.provider).is_some_and(|current| Arc::ptr_eq(&current, &self.provider)) {
                return Err(SubagentError::new(
                    format!(
                        "subagent provider \"{}\" changed while resolving the child LLM route; retry the delegation",
                        self.config.provider
                    ),
                    SubagentErrorCode::ProviderChanged,
                )
                .into());
            }
        }
        throw_if_aborted(&call.signal)?;
        let max_depth = self.runtime.resolve_max_depth(self.config.max_depth)?;
        let started = self
            .runtime
            .start_activation(ActivationSpec {
                provider: self.config.provider.clone(),
                label: args["description"].as_str().unwrap_or_default().to_owned(),
                name: args.get("name").and_then(Value::as_str).map(str::to_owned),
                child_id: None,
                signal: call.signal.clone(),
                delivery: Delivery::Parent,
                cwd: None,
                agent_preset,
                prompt: vec![json!({ "type": "text", "text": args["prompt"] })],
                parent,
                agent_options: requested_options,
                output_schema: None,
                max_depth,
            })
            .await?;
        Ok(json!({ "kind": "activation", "name": started.name }))
    }
}

/// `{ ...defaults, ...options }` over the defined fields of `options`.
fn merge_defined(target: &mut AgentOptions, options: &AgentOptions) {
    if options.provider.is_some() {
        target.provider = options.provider.clone();
    }
    if options.model.is_some() {
        target.model = options.model.clone();
    }
    if options.reasoning_effort.is_some() {
        target.reasoning_effort = options.reasoning_effort.clone();
    }
    if options.max_tokens.is_some() {
        target.max_tokens = options.max_tokens;
    }
}

impl ToolHandler for SubagentTool {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("subagent")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = SubagentTool {
            config: self.config.clone(),
            runtime: self.runtime.clone(),
            host: self.host.clone(),
            provider: self.provider.clone(),
        };
        Box::pin(async move {
            match tool.run(&call).await {
                Ok(value) if !*call.signal.borrow() => super::tool_control::success(
                    vec![json!({ "type": "text", "text": format!("started subagent {}", value["name"].as_str().unwrap_or_default()) })],
                    Some(json!({ "kind": value["kind"], "name": value["name"] })),
                    value,
                ),
                Ok(_) => tool_failure(&Failure::Aborted, true),
                Err(error) => tool_failure(&error, *call.signal.borrow()),
            }
        })
    }
}
