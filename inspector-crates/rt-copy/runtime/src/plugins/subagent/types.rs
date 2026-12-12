//! Shared subagent vocabulary (packages/subagent/subagent/src/types.ts and
//! control-types.ts) plus the gateway's `RemoteError` shape.
use serde_json::{Map, Value};

/// Why a child's run ended (`SubagentStopReason`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopReason {
    Completed,
    Aborted,
    Error,
    MaxTokens,
    Refusal,
}

impl StopReason {
    pub fn as_str(self) -> &'static str {
        match self {
            StopReason::Completed => "completed",
            StopReason::Aborted => "aborted",
            StopReason::Error => "error",
            StopReason::MaxTokens => "max-tokens",
            StopReason::Refusal => "refusal",
        }
    }
}

/// Final assistant output and terminal outcome of one run (`SubagentResult`).
#[derive(Clone, Debug, PartialEq)]
pub struct SubagentResult {
    /// Content blocks.
    pub output: Vec<Value>,
    pub structured: Option<Value>,
    pub diagnostic: Option<String>,
    pub stop_reason: StopReason,
}

impl SubagentResult {
    pub fn new(output: Vec<Value>, stop_reason: StopReason) -> Self {
        Self {
            output,
            structured: None,
            diagnostic: None,
            stop_reason,
        }
    }

    /// The JSON form, in the original's key order.
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("output".into(), Value::Array(self.output.clone()));
        if let Some(diagnostic) = &self.diagnostic {
            map.insert("diagnostic".into(), Value::String(diagnostic.clone()));
        }
        map.insert("stopReason".into(), self.stop_reason.as_str().into());
        if let Some(structured) = &self.structured {
            map.insert("structured".into(), structured.clone());
        }
        Value::Object(map)
    }
}

/// What a provider supports beyond the prompt (`SubagentCapabilities`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubagentCapabilities {
    pub agent_options: bool,
    pub agent_preset: bool,
    pub output_schema: bool,
    pub depth_limit: bool,
}

/// `NO_START_CAPABILITIES`.
pub const NO_START_CAPABILITIES: SubagentCapabilities = SubagentCapabilities {
    agent_options: false,
    agent_preset: false,
    output_schema: false,
    depth_limit: false,
};

/// A complete model choice (`ModelSelection`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ModelSelection {
    pub provider: String,
    pub model: String,
    pub reasoning_effort: Option<String>,
}

impl ModelSelection {
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("provider".into(), self.provider.clone().into());
        map.insert("model".into(), self.model.clone().into());
        if let Some(effort) = &self.reasoning_effort {
            map.insert("reasoningEffort".into(), effort.clone().into());
        }
        Value::Object(map)
    }
}

/// The agent options a child is created with (`AgentOptions` with the
/// subagent package's `subagentDepth` extension). A field is absent when
/// `None`; `reasoning_effort: Some(None)` is an explicitly undefined effort,
/// which clears an inherited one during child-option merging.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct AgentOptions {
    pub provider: Option<String>,
    pub model: Option<String>,
    pub reasoning_effort: Option<Option<String>>,
    pub max_tokens: Option<u64>,
    pub subagent_depth: Option<u64>,
}

impl AgentOptions {
    /// The effective effort (`options.reasoningEffort`).
    pub fn effort(&self) -> Option<&str> {
        self.reasoning_effort.as_ref().and_then(|effort| effort.as_deref())
    }

    /// The JSON form, keeping an explicit `undefined` effort out of it, as
    /// `JSON.stringify` does.
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        if let Some(provider) = &self.provider {
            map.insert("provider".into(), provider.clone().into());
        }
        if let Some(model) = &self.model {
            map.insert("model".into(), model.clone().into());
        }
        if let Some(Some(effort)) = &self.reasoning_effort {
            map.insert("reasoningEffort".into(), effort.clone().into());
        }
        if let Some(max) = self.max_tokens {
            map.insert("maxTokens".into(), max.into());
        }
        if let Some(depth) = self.subagent_depth {
            map.insert("subagentDepth".into(), depth.into());
        }
        Value::Object(map)
    }
}

/// A gateway failure (`RemoteError` of dsh-typert-protocol): `{code,
/// message, details}`. The integrator unifies this with the gateway's type.
#[derive(Clone, Debug, PartialEq)]
pub struct RemoteError {
    pub code: String,
    pub message: String,
    pub details: Value,
}

impl RemoteError {
    pub fn new(code: &str, message: impl Into<String>, details: Value) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details,
        }
    }

    pub fn to_json(&self) -> Value {
        serde_json::json!({ "code": self.code, "message": self.message, "details": self.details })
    }
}

impl std::fmt::Display for RemoteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
