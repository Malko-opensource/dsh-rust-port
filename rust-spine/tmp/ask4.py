import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port-checks/rust-spine/work/runtime/src/plugin_host/registries/tools.rs'; s=open(p).read()
def rep(old,new):
    global s
    assert s.count(old)==1, old[:70]; s=s.replace(old,new)
rep("""/// The settled result of one call. Build it with `..ToolOutcome::default()`
/// so fields added later (ask 4: `value`, `error`) do not break callers.
#[derive(Clone, Debug, Default)]
pub struct ToolOutcome {
    pub content: Vec<Value>,
    pub is_error: bool,
    pub meta: Option<Value>,
}

impl ToolOutcome {
    pub fn error(text: impl Into<String>) -> Self {
        Self {
            content: vec![json!({"type": "text", "text": text.into()})],
            is_error: true,
            meta: None,
        }
    }
}""","""/// `ToolErrorInfo`: the structured identity of a failure (`HarnessError`
/// name and code). Persisted on `tool/result` as `error`.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ToolErrorInfo {
    pub name: String,
    pub code: String,
    /// Raw user-facing detail; kept off the model-facing content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `ToolFailure`: the canonical failure of a call.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolFailure {
    /// The message without the `Error: ` envelope.
    pub message: String,
    pub info: Option<ToolErrorInfo>,
}

/// The settled result of one call (`ToolExecutionResult`). Build it with
/// `..ToolOutcome::default()` so later fields do not break callers.
#[derive(Clone, Debug, Default)]
pub struct ToolOutcome {
    pub content: Vec<Value>,
    pub is_error: bool,
    pub meta: Option<Value>,
    /// The execution-local canonical value of a success (MCP
    /// `{content, structuredContent}`, raw resource JSON, ...). Never
    /// written into `tool/result`.
    pub value: Option<Value>,
    /// The failure of an error result: its message and identity. Only
    /// `error.info` is persisted (`tool/result` data `error`).
    pub error: Option<ToolFailure>,
}

impl ToolOutcome {
    /// An error result whose content is `text` as given, with no identity.
    pub fn error(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            content: vec![json!({"type": "text", "text": text}), ],
            is_error: true,
            error: Some(ToolFailure {
                message: text.strip_prefix("Error: ").unwrap_or(&text).to_owned(),
                info: None,
            }),
            ..Self::default()
        }
    }

    /// `toolErrorResult`: content `Error: <message>` and the failure with
    /// its optional identity.
    pub fn failure(message: impl Into<String>, info: Option<ToolErrorInfo>) -> Self {
        let message = message.into();
        Self {
            content: vec![json!({"type": "text", "text": format!("Error: {message}")})],
            is_error: true,
            error: Some(ToolFailure { message, info }),
            ..Self::default()
        }
    }

    /// A success with its model-facing content and canonical value.
    pub fn success(content: Vec<Value>, value: Value) -> Self {
        Self {
            content,
            value: Some(value),
            ..Self::default()
        }
    }
}

/// `TOOL_ABORTED_BEFORE_DISPATCH`.
pub const TOOL_ABORTED_BEFORE_DISPATCH: &str = "ABORTED_BEFORE_DISPATCH";""")
rep("""            let outcome = if *signal.borrow() {
                ToolOutcome::error("Tool call was aborted")
            } else {
                match self.handler(&name) {
                    None => ToolOutcome::error(format!("Unknown tool: {name}")),""","""            let outcome = if *signal.borrow() {
                ToolOutcome::failure(
                    "tool call aborted before dispatch",
                    Some(ToolErrorInfo {
                        name: "AbortError".into(),
                        code: TOOL_ABORTED_BEFORE_DISPATCH.into(),
                        reason: None,
                    }),
                )
            } else {
                match self.handler(&name) {
                    None => ToolOutcome::failure(
                        format!("unknown tool \\"{name}\\""),
                        Some(ToolErrorInfo {
                            name: "ToolNotFoundError".into(),
                            code: "UNKNOWN_TOOL".into(),
                            reason: None,
                        }),
                    ),""")
rep("""            let mut data = json!({"turn": turn, "step": step, "message": message});
            if let Some(meta) = outcome.meta {
                data["meta"] = meta;
            }""","""            let mut data = json!({"turn": turn, "step": step, "message": message});
            if let Some(info) = outcome.error.as_ref().and_then(|error| error.info.as_ref()) {
                data["error"] = serde_json::to_value(info).map_err(|error| error.to_string())?;
            }
            if let Some(meta) = outcome.meta {
                data["meta"] = meta;
            }""")
s=s.replace('json!({"type": "text", "text": text}), ]','json!({"type": "text", "text": text})]')
open(p,'w').write(s)
print("ask4 applied")
