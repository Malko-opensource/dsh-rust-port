//! Child model selection for the delegation tool
//! (packages/subagent/tool-subagent/src/model-selection.ts and the
//! `subagent-model-selection-settings` service in
//! model-selection-settings.ts).
use super::error::{Failure, SubagentError, SubagentErrorCode};
use super::types::AgentOptions;
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// One provider/model pair a child may select (`AllowedModelRoute`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AllowedModelRoute {
    pub provider: String,
    pub model: String,
}

impl AllowedModelRoute {
    pub fn to_json(&self) -> Value {
        json!({ "provider": self.provider, "model": self.model })
    }
}

/// `assertAllowedModelRoutes(routes)`: an array of distinct, non-empty routes.
pub fn assert_allowed_model_routes(routes: &Value) -> Result<Vec<AllowedModelRoute>, SubagentError> {
    let invalid = |message: String| SubagentError::new(message, SubagentErrorCode::InvalidModelSelectionSettings);
    let Value::Array(candidates) = routes else {
        return Err(invalid("subagent model selection requires an array of routes".into()));
    };
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for candidate in candidates {
        let provider = candidate.get("provider").and_then(Value::as_str).filter(|p| !p.is_empty());
        let model = candidate.get("model").and_then(Value::as_str).filter(|m| !m.is_empty());
        let (Some(provider), Some(model), true) = (provider, model, candidate.is_object()) else {
            return Err(invalid(
                "subagent model selection requires non-empty provider and model ids".into(),
            ));
        };
        let route = AllowedModelRoute {
            provider: provider.to_owned(),
            model: model.to_owned(),
        };
        if !seen.insert(route.clone()) {
            return Err(invalid(format!(
                "subagent model selection repeats route \"{provider}/{model}\""
            )));
        }
        out.push(route);
    }
    Ok(out)
}

/// The model-facing child route fields (`DelegationModelRequest`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DelegationModelRequest {
    pub provider: Option<String>,
    pub model: Option<String>,
    pub reasoning_effort: Option<String>,
}

impl DelegationModelRequest {
    /// `delegationModelRequest(args)`: empty strings count as omitted.
    pub fn from_args(args: &Value) -> Self {
        let text = |key: &str| {
            args.get(key)
                .and_then(Value::as_str)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        };
        Self {
            provider: text("provider"),
            model: text("model"),
            reasoning_effort: text("reasoning_effort"),
        }
    }

    /// `hasDelegationModelRequest(request)`.
    pub fn is_requested(&self) -> bool {
        self.provider.is_some() || self.model.is_some() || self.reasoning_effort.is_some()
    }
}

const ROUTE_DISCOVERY_HINT: &str =
    " Call `list_subagent_models`, if available, to see the routes you may select.";

/// The current selection policy: the enabled Host setting's routes, or
/// `None` while it is disabled (`ModelSelectionPolicy`).
pub type ModelSelectionPolicy = Option<Vec<AllowedModelRoute>>;

/// `requestedAgentOptions(configured, request, enabled, policy, parentOptions)`.
pub fn requested_agent_options(
    configured: Option<&AgentOptions>,
    request: &DelegationModelRequest,
    enabled: bool,
    policy: Option<&[AllowedModelRoute]>,
    parent: &AgentOptions,
) -> Result<Option<AgentOptions>, Failure> {
    if !request.is_requested() {
        return Ok(configured.cloned());
    }
    if !enabled {
        return Err(SubagentError::new(
            "child model selection is disabled for this tool instance",
            SubagentErrorCode::ModelSelectionDisabled,
        )
        .into());
    }
    let (Some(provider), Some(model)) = (&request.provider, &request.model) else {
        let issue = if request.reasoning_effort.is_none() {
            "child LLM `provider` and `model` must be supplied together."
        } else {
            "child LLM `reasoning_effort` requires both `provider` and `model`; supply both or omit all three fields."
        };
        return Err(Failure::ToolArgs(vec![format!("{issue}{ROUTE_DISCOVERY_HINT}")]));
    };
    let route = AllowedModelRoute {
        provider: provider.clone(),
        model: model.clone(),
    };
    assert_allowed_model_selection(policy, parent, &route)?;
    let mut options = configured.cloned().unwrap_or_default();
    options.provider = Some(provider.clone());
    options.model = Some(model.clone());
    options.reasoning_effort = Some(request.reasoning_effort.clone());
    Ok(Some(options))
}

/// `assertAllowedModelSelection(policy, parentOptions, route)`.
pub fn assert_allowed_model_selection(
    policy: Option<&[AllowedModelRoute]>,
    parent: &AgentOptions,
    route: &AllowedModelRoute,
) -> Result<(), SubagentError> {
    let allowed = match policy {
        None => {
            Some(route.provider.as_str()) == parent.provider.as_deref()
                && Some(route.model.as_str()) == parent.model.as_deref()
        }
        Some(routes) => routes.contains(route),
    };
    if allowed {
        return Ok(());
    }
    let limited = if policy.is_none() {
        "; while subagent model selection is disabled, explicit selection is limited to the parent route"
    } else {
        ""
    };
    Err(SubagentError::new(
        format!(
            "child LLM route \"{}/{}\" is not allowed by the current subagent model selection setting{limited}.{ROUTE_DISCOVERY_HINT}",
            route.provider, route.model
        ),
        SubagentErrorCode::ModelRouteNotAllowed,
    ))
}

/// `hasConfiguredLlmSelection(options)`.
pub fn has_configured_llm_selection(options: Option<&AgentOptions>) -> bool {
    options.is_some_and(|o| o.provider.is_some() || o.model.is_some() || o.effort().is_some())
}

/// The choice `preflightChildLlmRoute` validates: the requested route over
/// the parent's, keeping the parent's effort only on an unchanged route.
pub fn preflight_selection(
    parent: &AgentOptions,
    requested: Option<&AgentOptions>,
    inherit_parent_reasoning_effort: bool,
) -> Result<super::types::ModelSelection, Failure> {
    let provider = requested.and_then(|r| r.provider.clone()).or_else(|| parent.provider.clone());
    let model = requested.and_then(|r| r.model.clone()).or_else(|| parent.model.clone());
    let (Some(provider), Some(model)) = (provider, model) else {
        return Err(Failure::ToolContextUnavailable(
            "cannot select child LLM values without an effective provider and model".into(),
        ));
    };
    let route_changed = Some(&provider) != parent.provider.as_ref() || Some(&model) != parent.model.as_ref();
    let reasoning_effort = requested
        .and_then(AgentOptions::effort)
        .map(str::to_owned)
        .or_else(|| {
            (inherit_parent_reasoning_effort && !route_changed)
                .then(|| parent.effort().map(str::to_owned))
                .flatten()
        });
    Ok(super::types::ModelSelection {
        provider,
        model,
        reasoning_effort,
    })
}

/// The `subagentModelSelection` service's configuration
/// (`SubagentModelSelectionConfig`).
#[derive(Clone, Debug, PartialEq)]
pub struct ModelSelectionSettings {
    pub enabled: bool,
    /// The configured `allowedModels` value, validated on read.
    pub allowed_models: Value,
    pub default_model: Option<AllowedModelRoute>,
}

impl ModelSelectionSettings {
    /// `allowedRoutes()`: the enabled setting's routes, `None` while disabled.
    pub fn allowed_routes(&self) -> Result<Option<Vec<AllowedModelRoute>>, SubagentError> {
        if !self.enabled {
            return Ok(None);
        }
        let routes = assert_allowed_model_routes(&self.allowed_models)?;
        if routes.is_empty() {
            return Err(SubagentError::new(
                "enabled subagent model selection requires at least one allowed model",
                SubagentErrorCode::InvalidModelSelectionSettings,
            ));
        }
        Ok(Some(routes))
    }

    /// `defaultRoute()`.
    pub fn default_route(&self) -> Option<AllowedModelRoute> {
        self.default_model.clone()
    }
}
