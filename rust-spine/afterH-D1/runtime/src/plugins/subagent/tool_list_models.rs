//! `list_subagent_models` (packages/subagent/tool-subagent/src/list-models.ts):
//! the routes available for explicit child model selection.
//!
//! The LLM catalog reads (`listProviders`, `listModels`, `resolveModelInfo`
//! with names and reasoning efforts) are spine ask 19; they reach the host
//! through [`SubagentHost::llm_catalog`].
use super::child_agent::parent_agent_options_for_delegation;
use super::error::{Failure, SubagentError, SubagentErrorCode};
use super::interim_host::{AgentRc, SubagentHost};
use super::tool_control::tool_failure;
use super::tool_model_selection::AllowedModelRoute;
use crate::plugin_host::registries::tools::{ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use serde_json::{json, Value};
use std::sync::Arc;

/// `LlmProviderInfo` as listed.
#[derive(Clone, Debug, PartialEq)]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
}

/// One advertised reasoning effort.
#[derive(Clone, Debug, PartialEq)]
pub struct EffortInfo {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
}

/// `ModelInfo` as the listing renders it.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    /// `reasoning.efforts` and `reasoning.defaultEffort`.
    pub efforts: Vec<EffortInfo>,
    pub default_effort: Option<String>,
}

/// The `llm` catalog reads the listing needs (spine ask 19).
pub trait LlmCatalog: Send + Sync {
    fn list_providers(&self) -> Result<Vec<ProviderInfo>, Failure>;
    fn list_models(&self, provider: &str) -> BoxFuture<'static, Result<Vec<ModelInfo>, Failure>>;
    fn resolve_model_info(&self, provider: &str, model: &str, signal: Signal) -> BoxFuture<'static, Result<ModelInfo, Failure>>;
}

fn model_line(provider: &str, model: &ModelInfo) -> String {
    let description = model.description.as_ref().map(|text| format!(": {text}")).unwrap_or_default();
    format!("{provider}/{} — {}{description}", model.id, model.name)
}

fn has_text(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).filter(|text| !text.trim().is_empty()).map(str::to_owned)
}

/// `listSubagentModels(ctx, request, exec)`. `routes` is
/// `subagentModelSelection.allowedRoutes()` (absent here: `None`).
pub async fn list_subagent_models(
    host: &dyn SubagentHost,
    routes: Option<Vec<AllowedModelRoute>>,
    caller: Option<AgentRc>,
    args: &Value,
    signal: Signal,
) -> Result<String, Failure> {
    let provider_arg = has_text(args.get("provider"));
    let model_arg = has_text(args.get("model"));
    let agent =
        caller.ok_or_else(|| Failure::ToolContextUnavailable("list_subagent_models requires a calling agent".into()))?;
    let selection_enabled = routes.is_some();
    let routes = match routes {
        Some(routes) => routes,
        None => {
            let parent = parent_agent_options_for_delegation(&agent.options()?, agent.model_current()?.as_ref());
            let (Some(provider), Some(model)) = (parent.provider, parent.model) else {
                return Err(Failure::ToolContextUnavailable(
                    "cannot discover child LLM routes without a parent provider and model".into(),
                ));
            };
            vec![AllowedModelRoute { provider, model }]
        }
    };
    let Some(llm) = host.llm_catalog() else {
        return Err(Failure::ToolContextUnavailable(
            "cannot discover child LLM routes because the `llm` service is unavailable".into(),
        ));
    };
    if model_arg.is_some() && provider_arg.is_none() {
        return Err(Failure::ToolArgs(vec!["`model` requires `provider`".into()]));
    }
    let Some(provider_id) = provider_arg else {
        let providers: Vec<ProviderInfo> = llm
            .list_providers()?
            .into_iter()
            .filter(|provider| routes.iter().any(|route| route.provider == provider.id))
            .collect();
        return Ok(if providers.is_empty() {
            "(no LLM providers)".into()
        } else {
            providers.iter().map(|provider| format!("{} — {}", provider.id, provider.name)).collect::<Vec<_>>().join("\n")
        });
    };
    let allowed: Vec<&AllowedModelRoute> = routes.iter().filter(|route| route.provider == provider_id).collect();
    let Some(first) = allowed.first() else {
        return Err(SubagentError::new(
            format!("LLM provider \"{provider_id}\" is not allowed by the current subagent model selection setting"),
            SubagentErrorCode::ModelRouteNotAllowed,
        )
        .into());
    };
    let providers = llm.list_providers()?;
    let Some(provider) = providers.iter().find(|candidate| candidate.id == provider_id) else {
        let available: Vec<&str> = providers
            .iter()
            .filter(|candidate| routes.iter().any(|route| route.provider == candidate.id))
            .map(|candidate| candidate.id.as_str())
            .collect();
        let available = if available.is_empty() { "(none)".to_owned() } else { available.join(", ") };
        return Err(SubagentError::new(
            format!("LLM provider \"{provider_id}\" is not registered; available providers: {available}"),
            SubagentErrorCode::LlmProviderNotFound,
        )
        .into());
    };
    let Some(model_id) = model_arg else {
        let models = if selection_enabled {
            llm.list_models(&provider.id)
                .await?
                .into_iter()
                .filter(|model| allowed.iter().any(|route| route.model == model.id))
                .collect::<Vec<_>>()
        } else {
            vec![llm.resolve_model_info(&provider.id, &first.model, signal.clone()).await?]
        };
        super::activation::throw_if_aborted(&signal)?;
        return Ok(if models.is_empty() {
            format!("(no advertised models for {})", provider.id)
        } else {
            models.iter().map(|model| model_line(&provider.id, model)).collect::<Vec<_>>().join("\n")
        });
    };
    if !allowed.iter().any(|route| route.model == model_id) {
        return Err(SubagentError::new(
            format!(
                "child LLM route \"{}/{model_id}\" is not allowed by the current subagent model selection setting",
                provider.id
            ),
            SubagentErrorCode::ModelRouteNotAllowed,
        )
        .into());
    }
    let model = llm.resolve_model_info(&provider.id, &model_id, signal).await?;
    let efforts: Vec<String> = model
        .efforts
        .iter()
        .map(|effort| {
            let default = if model.default_effort.as_deref() == Some(effort.id.as_str()) { " (default)" } else { "" };
            let description = effort.description.as_ref().map(|text| format!(": {text}")).unwrap_or_default();
            format!("{}{default} — {}{description}", effort.id, effort.name)
        })
        .collect();
    let efforts = if efforts.is_empty() { "(no advertised reasoning efforts)".to_owned() } else { efforts.join("\n") };
    Ok(format!("{}\nReasoning efforts:\n{efforts}", model_line(&provider.id, &model)))
}

/// The declaration (`defineTool` compiled).
pub fn definition() -> crate::plugin_host::registries::tools::ToolDefinition {
    crate::plugin_host::registries::tools::ToolDefinition {
        name: "list_subagent_models".into(),
        description: "Inspect the routes available for explicit subagent model selection. No arguments: authorized providers. `provider`: that provider's authorized models. `provider` + `model`: that model and its reasoning efforts.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "provider": { "type": "string", "description": "Provider id from the no-argument listing." },
                "model": { "type": "string", "description": "Exact model id; requires provider." },
            },
        }),
        defer_loading: false,
    }
}

pub struct ListSubagentModels {
    pub host: Arc<dyn SubagentHost>,
}

impl ToolHandler for ListSubagentModels {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let host = self.host.clone();
        Box::pin(async move {
            let listed =
                list_subagent_models(host.as_ref(), None, Some(host.caller(&call.agent)), &call.arguments, call.signal.clone())
                    .await;
            match listed {
                Ok(text) if !*call.signal.borrow() => {
                    super::tool_control::success(vec![json!({ "type": "text", "text": text.clone() })], None, Value::String(text))
                }
                Ok(_) => tool_failure(&Failure::Aborted, true),
                Err(error) => tool_failure(&error, *call.signal.borrow()),
            }
        })
    }
}
