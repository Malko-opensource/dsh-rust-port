//! `SubagentError` (packages/subagent/subagent/src/error.ts): the typed
//! failure of the subagent seam. `code` is one [`SubagentErrorCode`]; the
//! message names the reason and the caller's next step.
use std::fmt;

/// Every machine-routable subagent failure (`SubagentErrorCode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SubagentErrorCode {
    UnsupportedCapability,
    DuplicateProvider,
    NoProvider,
    ProviderChanged,
    PresetUnavailable,
    PresetSelectionDisabled,
    PresetNotAllowed,
    ModelSelectionDisabled,
    InvalidModelSelectionSettings,
    ModelRouteNotAllowed,
    ModelUnavailable,
    LlmProviderNotFound,
    ModelDoesNotSupportImages,
    DepthExceeded,
    InvalidDepth,
    InvalidCwd,
    WorkingDirectoryUnavailable,
    Unauthorized,
    ActivationLimitReached,
    ActivationClosing,
    ActivationTeardownFailed,
    DuplicateChild,
    Draining,
    InputClosed,
    StructuredOutputPendingInput,
    Cancelled,
    NotResumable,
    NotContinuable,
    ContinuationUnavailable,
    PersistenceUnavailable,
    PersistenceUnconfirmed,
    InvalidAgentName,
    DuplicateAgentName,
    AgentNameNotFound,
    SubagentControlQueryUnavailable,
    SubagentControlProjectionsUnavailable,
    SubagentControlSessionStoreUnavailable,
}

impl SubagentErrorCode {
    pub fn as_str(self) -> &'static str {
        use SubagentErrorCode::*;
        match self {
            UnsupportedCapability => "UNSUPPORTED_CAPABILITY",
            DuplicateProvider => "DUPLICATE_PROVIDER",
            NoProvider => "NO_PROVIDER",
            ProviderChanged => "PROVIDER_CHANGED",
            PresetUnavailable => "PRESET_UNAVAILABLE",
            PresetSelectionDisabled => "PRESET_SELECTION_DISABLED",
            PresetNotAllowed => "PRESET_NOT_ALLOWED",
            ModelSelectionDisabled => "MODEL_SELECTION_DISABLED",
            InvalidModelSelectionSettings => "INVALID_MODEL_SELECTION_SETTINGS",
            ModelRouteNotAllowed => "MODEL_ROUTE_NOT_ALLOWED",
            ModelUnavailable => "MODEL_UNAVAILABLE",
            LlmProviderNotFound => "LLM_PROVIDER_NOT_FOUND",
            ModelDoesNotSupportImages => "MODEL_DOES_NOT_SUPPORT_IMAGES",
            DepthExceeded => "DEPTH_EXCEEDED",
            InvalidDepth => "INVALID_DEPTH",
            InvalidCwd => "INVALID_CWD",
            WorkingDirectoryUnavailable => "WORKING_DIRECTORY_UNAVAILABLE",
            Unauthorized => "UNAUTHORIZED",
            ActivationLimitReached => "ACTIVATION_LIMIT_REACHED",
            ActivationClosing => "ACTIVATION_CLOSING",
            ActivationTeardownFailed => "ACTIVATION_TEARDOWN_FAILED",
            DuplicateChild => "DUPLICATE_CHILD",
            Draining => "DRAINING",
            InputClosed => "INPUT_CLOSED",
            StructuredOutputPendingInput => "STRUCTURED_OUTPUT_PENDING_INPUT",
            Cancelled => "CANCELLED",
            NotResumable => "NOT_RESUMABLE",
            NotContinuable => "NOT_CONTINUABLE",
            ContinuationUnavailable => "CONTINUATION_UNAVAILABLE",
            PersistenceUnavailable => "PERSISTENCE_UNAVAILABLE",
            PersistenceUnconfirmed => "PERSISTENCE_UNCONFIRMED",
            InvalidAgentName => "INVALID_AGENT_NAME",
            DuplicateAgentName => "DUPLICATE_AGENT_NAME",
            AgentNameNotFound => "AGENT_NAME_NOT_FOUND",
            SubagentControlQueryUnavailable => "SUBAGENT_CONTROL_QUERY_UNAVAILABLE",
            SubagentControlProjectionsUnavailable => "SUBAGENT_CONTROL_PROJECTIONS_UNAVAILABLE",
            SubagentControlSessionStoreUnavailable => "SUBAGENT_CONTROL_SESSION_STORE_UNAVAILABLE",
        }
    }
}

/// The class a failure was thrown as, for callers that branch on it
/// (`instanceof SubagentError`, `LlmError`, `AttachmentError`, `ToolArgsError`).
#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    /// `SubagentError` (and its `SubagentDepthError` subclass).
    Subagent(SubagentError),
    /// `LlmError`: the LLM runtime rejected a route or effort.
    Llm { code: String, message: String },
    /// `AttachmentError`: prompt content admission failed.
    Attachment { code: String, message: String },
    /// `ToolArgsError`: the model's arguments are invalid.
    ToolArgs(Vec<String>),
    /// `ToolContextUnavailableError`.
    ToolContextUnavailable(String),
    /// `AgentWaitError` with its `WAIT_*` code.
    Wait { code: &'static str, message: String },
    /// The caller's cancellation (`AbortError`).
    Aborted,
    /// A JavaScript `TypeError` (a fold reading a malformed event), by message.
    Type(String),
    /// Any other `Error`, by message.
    Other(String),
}

impl Failure {
    pub fn message(&self) -> String {
        match self {
            Failure::Subagent(error) => error.message.clone(),
            Failure::Llm { message, .. } | Failure::Attachment { message, .. } | Failure::Wait { message, .. } => {
                message.clone()
            }
            Failure::ToolArgs(issues) => format!("invalid arguments: {}", issues.join("; ")),
            Failure::ToolContextUnavailable(message) | Failure::Other(message) | Failure::Type(message) => {
                message.clone()
            }
            Failure::Aborted => "This operation was aborted".into(),
        }
    }

    /// The subagent code, when this is a `SubagentError`.
    pub fn subagent_code(&self) -> Option<SubagentErrorCode> {
        match self {
            Failure::Subagent(error) => Some(error.code),
            _ => None,
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

impl From<SubagentError> for Failure {
    fn from(error: SubagentError) -> Self {
        Failure::Subagent(error)
    }
}

/// `SubagentError`: `name` is `SubagentError`, or `SubagentDepthError` for
/// a depth refusal, which also records both depths.
#[derive(Clone, Debug, PartialEq)]
pub struct SubagentError {
    pub code: SubagentErrorCode,
    pub message: String,
    /// `SubagentDepthError`'s `attemptedDepth` and `maxDepth`.
    pub depth: Option<(u64, u64)>,
    /// The `cause` chain's message, when one was attached.
    pub cause: Option<Box<Failure>>,
}

impl SubagentError {
    pub fn new(message: impl Into<String>, code: SubagentErrorCode) -> Self {
        Self {
            code,
            message: message.into(),
            depth: None,
            cause: None,
        }
    }

    pub fn with_cause(mut self, cause: Failure) -> Self {
        self.cause = Some(Box::new(cause));
        self
    }

    /// `new SubagentDepthError(attemptedDepth, maxDepth)`.
    pub fn depth_exceeded(attempted: u64, max: u64) -> Self {
        Self {
            code: SubagentErrorCode::DepthExceeded,
            message: format!("subagent depth {attempted} exceeds maxDepth {max}"),
            depth: Some((attempted, max)),
            cause: None,
        }
    }

    /// `error.name`.
    pub fn name(&self) -> &'static str {
        if self.depth.is_some() {
            "SubagentDepthError"
        } else {
            "SubagentError"
        }
    }
}

impl fmt::Display for SubagentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SubagentError {}
