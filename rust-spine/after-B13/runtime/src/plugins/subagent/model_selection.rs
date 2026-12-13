//! Initial and restored child model choices
//! (packages/subagent/subagent/src/model-selection.ts).
use super::descriptor::ContinuableDescriptor;
use super::error::{SubagentError, SubagentErrorCode};
use super::types::{AgentOptions, ModelSelection};

/// The complete initial choice a fresh child records; activation controls
/// such as `maxTokens` stay out of it.
pub fn require_initial_model(options: &AgentOptions) -> Result<ModelSelection, SubagentError> {
    match (options.provider.as_deref(), options.model.as_deref()) {
        (Some(provider), Some(model)) if !provider.is_empty() && !model.is_empty() => Ok(ModelSelection {
            provider: provider.to_owned(),
            model: model.to_owned(),
            reasoning_effort: options.effort().map(str::to_owned),
        }),
        _ => Err(SubagentError::new(
            "subagent startup requires a provider and model; select both before creating a child",
            SubagentErrorCode::ModelUnavailable,
        )),
    }
}

/// Options for a cold resume: a historical descriptor route is the fallback
/// behind the recorded choice; a maintenance selection routes a child with
/// neither.
pub fn restoration_options(
    descriptor: &ContinuableDescriptor,
    recorded: Option<&ModelSelection>,
    selecting: Option<&ModelSelection>,
) -> Result<AgentOptions, SubagentError> {
    let provider = descriptor.agent_provider.as_deref();
    let model = descriptor.agent_model.as_deref();
    let complete = provider.is_some_and(|p| !p.is_empty()) && model.is_some_and(|m| !m.is_empty());
    if recorded.is_none() && !complete {
        if let Some(selecting) = selecting {
            return Ok(AgentOptions {
                provider: Some(selecting.provider.clone()),
                model: Some(selecting.model.clone()),
                reasoning_effort: selecting.reasoning_effort.clone().map(Some),
                ..AgentOptions::default()
            });
        }
        return Err(SubagentError::new(
            "subagent has no complete saved model selection and cannot be resumed; select its model or create a new child",
            SubagentErrorCode::NotResumable,
        ));
    }
    Ok(AgentOptions {
        provider: provider.map(str::to_owned),
        model: model.map(str::to_owned),
        reasoning_effort: descriptor.agent_reasoning_effort.clone().map(Some),
        ..AgentOptions::default()
    })
}
