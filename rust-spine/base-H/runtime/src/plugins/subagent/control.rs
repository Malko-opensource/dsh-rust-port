//! Browser-facing subagent request validation and stable control failures
//! (packages/subagent/subagent/src/control.ts).
use super::error::{Failure, SubagentErrorCode};
use super::types::RemoteError;
use super::zod::{object_issues, Field};
use serde_json::{json, Value};

/// The control methods with payload checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlMethod {
    Prompt,
    Interrupt,
    SelectModel,
}

impl ControlMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            ControlMethod::Prompt => "subagent.prompt",
            ControlMethod::Interrupt => "subagent.interrupt",
            ControlMethod::SelectModel => "subagent.selectModel",
        }
    }
}

/// `validateControlRequest(method, payload)`: `gateway/bad-request` with
/// zod's issues.
pub fn validate_control_request(method: ControlMethod, payload: &Value) -> Result<(), RemoteError> {
    let session = || ("childSessionId", Field::NonEmptyString { optional: false });
    let issues = match method {
        ControlMethod::Prompt => object_issues(
            payload,
            &[session(), ("delivery", Field::Enum(&["queue", "steer"]))],
        ),
        ControlMethod::Interrupt => object_issues(payload, &[session()]),
        ControlMethod::SelectModel => object_issues(
            payload,
            &[
                session(),
                ("provider", Field::NonEmptyString { optional: false }),
                ("model", Field::NonEmptyString { optional: false }),
                ("reasoningEffort", Field::NonEmptyString { optional: true }),
            ],
        ),
    };
    if issues.is_empty() {
        return Ok(());
    }
    Err(RemoteError::new(
        "gateway/bad-request",
        format!("invalid payload for {}", method.as_str()),
        json!({ "issues": issues }),
    ))
}

fn is_cancellation(error: &Failure, aborted: bool) -> bool {
    aborted || error.subagent_code() == Some(SubagentErrorCode::Cancelled)
}

/// `rejectPrompt(error, childSessionId, signal)`: admission failures the
/// caller can act on keep their code; everything else is internal.
pub fn reject_prompt(error: &Failure, child_session_id: &str, aborted: bool) -> RemoteError {
    use SubagentErrorCode::*;
    let child = || json!({ "childSessionId": child_session_id });
    if is_cancellation(error, aborted) {
        return RemoteError::new("gateway/cancelled", "subagent prompt was cancelled", json!({}));
    }
    if let Failure::Attachment { code, message } = error {
        return RemoteError::new("subagent/attachment-invalid", message.clone(), json!({ "reason": code }));
    }
    if let Failure::Subagent(subagent) = error {
        match subagent.code {
            ModelDoesNotSupportImages => {
                return RemoteError::new(
                    "subagent/attachment-invalid",
                    subagent.message.clone(),
                    json!({ "reason": subagent.code.as_str() }),
                )
            }
            NotResumable => {
                return RemoteError::new("subagent/not-resumable", "subagent cannot be resumed", child())
            }
            Unauthorized => {
                return RemoteError::new(
                    "subagent/unauthorized",
                    "subagent membership in the active tree could not be verified",
                    child(),
                )
            }
            Draining | ActivationClosing | ActivationLimitReached | ContinuationUnavailable
            | PersistenceUnavailable => {
                return RemoteError::new(
                    "subagent/delivery-unavailable",
                    "subagent follow-up is temporarily unavailable",
                    child(),
                )
            }
            _ => {}
        }
    }
    RemoteError::new("gateway/internal", "subagent prompt failed", json!({}))
}

/// `rejectModelSelection(error, childSessionId, signal)`: persistence
/// uncertainty takes precedence over cancellation.
pub fn reject_model_selection(error: &Failure, child_session_id: &str, aborted: bool) -> RemoteError {
    use SubagentErrorCode::*;
    let child = || json!({ "childSessionId": child_session_id });
    if error.subagent_code() == Some(PersistenceUnconfirmed) {
        return RemoteError::new(
            "subagent/model-selection-unconfirmed",
            "the child model choice may have changed, but persistence is unconfirmed; reload its state before retrying",
            child(),
        );
    }
    if is_cancellation(error, aborted) {
        return RemoteError::new("gateway/cancelled", "subagent model selection was cancelled", json!({}));
    }
    if let Failure::Llm { message, .. } = error {
        return RemoteError::new("subagent/model-unavailable", message.clone(), child());
    }
    if let Some(code) = error.subagent_code() {
        match code {
            ModelUnavailable => {
                return RemoteError::new(
                    "subagent/model-unavailable",
                    "the selected subagent model is unavailable; choose another model or retry",
                    child(),
                )
            }
            Unauthorized => {
                return RemoteError::new(
                    "subagent/unauthorized",
                    "subagent model selection is not authorized",
                    child(),
                )
            }
            NotResumable | UnsupportedCapability | NotContinuable => {
                return RemoteError::new(
                    "subagent/not-resumable",
                    "subagent does not support model selection",
                    child(),
                )
            }
            Draining | ActivationClosing | ContinuationUnavailable | PersistenceUnavailable => {
                return RemoteError::new(
                    "subagent/model-selection-unavailable",
                    "subagent model selection is temporarily unavailable",
                    child(),
                )
            }
            _ => {}
        }
    }
    RemoteError::new("gateway/internal", "subagent model selection failed", json!({}))
}
