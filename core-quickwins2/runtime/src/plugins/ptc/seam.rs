//! `@deepseek-ai/dsh-ptc-runtime` (packages/ptc-runtime/ptc-runtime): the
//! PTC execution seam `ctx.ptcRuntime` — one model-written program run
//! against host async bindings. The package has no `apply`: a provider
//! (`dsh-ptc-runtime-node`) registers `ptcRuntime` as a
//! [`PtcRuntimeHandle`]; consumers read it with
//! `ctx.get::<PtcRuntimeHandle>("ptcRuntime")`.
//!
//! Program, budget, abort and substrate failures resolve in
//! [`PtcRunResult::error`]; only contract misuse rejects, with
//! [`PtcRuntimeError`].
use crate::plugin_host::BoxFuture;
use crate::plugins::permissions::sandbox::{SandboxEnforcement, SandboxExecutionPolicy, SandboxMode};
use crate::plugins::shell::signal::AbortSignal;
use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Output globals reserved for the runtime's console, inspection function and image constructor.
pub const RESERVED_BINDING_GLOBALS: [&str; 3] = ["console", "inspect", "Image"];
/// Error fields unavailable as `PtcBindingErrorClass.memberNameProperty`.
pub const RESERVED_ERROR_MEMBERS: [&str; 3] = ["name", "message", "stack"];
/// ECMAScript keywords and strict-mode names unavailable as binding globals or error class names.
pub const RESERVED_BINDING_WORDS: [&str; 48] = [
    "await", "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do",
    "else", "enum", "export", "extends", "false", "finally", "for", "function", "if", "import", "in",
    "instanceof", "new", "null", "return", "super", "switch", "this", "throw", "true", "try", "typeof",
    "var", "void", "while", "with", "yield", "let", "static", "implements", "interface", "package",
    "private", "protected", "public", "arguments", "eval",
];

/// `RESERVED_BINDING_WORDS.has(name)`.
pub fn is_reserved_word(name: &str) -> bool {
    RESERVED_BINDING_WORDS.contains(&name)
}

/// Every [`PtcRuntimeError`] code (`PTC_RUNTIME_ERROR_CODES`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PtcRuntimeErrorCode {
    Unavailable,
    Conflict,
    InvalidArgument,
}

impl PtcRuntimeErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unavailable => "PTC_RUNTIME_UNAVAILABLE",
            Self::Conflict => "PTC_RUNTIME_CONFLICT",
            Self::InvalidArgument => "PTC_RUNTIME_INVALID_ARGUMENT",
        }
    }
}

/// A rejection of `resolve`/`run`/`release`/`registerEnvironmentInitializer`.
/// `code` is `None` for a plain `Error` (unsupported option, cleanup failure).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PtcRuntimeError {
    pub code: Option<PtcRuntimeErrorCode>,
    pub message: String,
}

impl PtcRuntimeError {
    pub fn new(message: impl Into<String>, code: PtcRuntimeErrorCode) -> Self {
        Self { code: Some(code), message: message.into() }
    }
    /// A plain `Error` without a harness code.
    pub fn plain(message: impl Into<String>) -> Self {
        Self { code: None, message: message.into() }
    }
    /// `error.name`.
    pub fn name(&self) -> &'static str {
        if self.code.is_some() { "PtcRuntimeError" } else { "Error" }
    }
    /// `String(error)`.
    pub fn display(&self) -> String {
        format!("{}: {}", self.name(), self.message)
    }
}

impl std::fmt::Display for PtcRuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// Source evaluation form (`PtcProgramFormat`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PtcProgramFormat {
    FunctionBody,
    Repl,
    Script,
    ScopedRepl,
}

impl PtcProgramFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FunctionBody => "function-body",
            Self::Repl => "repl",
            Self::Script => "script",
            Self::ScopedRepl => "scoped-repl",
        }
    }
}

/// A stored image readable from the program's execution environment (`PtcImage`).
#[derive(Clone, Debug, PartialEq)]
pub struct PtcImage {
    /// Absolute attachment file path readable in the execution world.
    pub path: String,
    /// The `ImageAttachmentRef` selected when the program inspects this value.
    pub attachment: Value,
}

impl PtcImage {
    pub fn attachment_id(&self) -> &str {
        self.attachment["attachmentId"].as_str().unwrap_or_default()
    }
}

/// A binding resolution or argument: lossless JSON that may carry host-issued images.
#[derive(Clone, Debug, PartialEq)]
pub enum PtcValue {
    Json(Value),
    Array(Vec<PtcValue>),
    Object(Vec<(String, PtcValue)>),
    Image(PtcImage),
}

impl From<Value> for PtcValue {
    fn from(value: Value) -> Self {
        PtcValue::Json(value)
    }
}

/// What a binding resolves with: the value delivered to the program and,
/// for an unchanged object or array, host-authored inspection text
/// (`PtcInspectableValue`).
#[derive(Clone, Debug, PartialEq)]
pub struct PtcResolution {
    pub value: PtcValue,
    pub inspection: Option<String>,
}

impl PtcResolution {
    pub fn json(value: Value) -> Self {
        Self { value: PtcValue::Json(value), inspection: None }
    }
}

/// One host-side function exposed to the program as an async callable
/// (`PtcBindingFunction`). A rejection surfaces inside the program as a
/// rejection of the call; the text is the thrown error's message.
pub type PtcBindingFunction =
    Arc<dyn Fn(Value) -> BoxFuture<'static, Result<PtcResolution, String>> + Send + Sync>;

/// Program-visible typed rejection for one namespace (`PtcBindingErrorClass`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PtcBindingErrorClass {
    pub name: String,
    pub member_name_property: String,
}

/// One global object of bindings (`PtcBindingNamespace`); functions keep declaration order.
#[derive(Clone)]
pub struct PtcBindingNamespace {
    pub global: String,
    pub functions: Vec<(String, PtcBindingFunction)>,
    pub error_class: Option<PtcBindingErrorClass>,
}

impl PtcBindingNamespace {
    pub fn function(&self, name: &str) -> Option<&PtcBindingFunction> {
        self.functions.iter().find(|(own, _)| own == name).map(|(_, f)| f)
    }
}

/// Object identity for retained state (`stateOwner`): each value is a distinct owner.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StateOwner(u64);

impl StateOwner {
    pub fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

impl Default for StateOwner {
    fn default() -> Self {
        Self::new()
    }
}

/// Caller inputs for one program (`PtcRunRequest`).
#[derive(Clone, Default)]
pub struct PtcRunRequest {
    pub program: String,
    pub discard_completion: bool,
    pub state_owner: Option<StateOwner>,
    pub bindings: Vec<PtcBindingNamespace>,
    pub cwd: Option<String>,
    /// `None` = omitted (provider default); `Some(None)` = explicit null (no deadline).
    pub timeout_ms: Option<Option<f64>>,
    pub sandbox_policy: Option<SandboxExecutionPolicy>,
    pub signal: Option<AbortSignal>,
}

/// Fully resolved execution inputs (`PtcRunSpec`).
#[derive(Clone)]
pub struct PtcRunSpec {
    pub program: String,
    pub discard_completion: bool,
    pub state_owner: Option<StateOwner>,
    pub bindings: Vec<PtcBindingNamespace>,
    pub cwd: String,
    pub timeout_ms: Option<f64>,
    pub sandbox_policy: Option<SandboxExecutionPolicy>,
    pub signal: Option<AbortSignal>,
}

impl std::fmt::Debug for PtcRunSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PtcRunSpec")
            .field("program", &self.program)
            .field("cwd", &self.cwd)
            .field("timeout_ms", &self.timeout_ms)
            .finish_non_exhaustive()
    }
}

/// File confinement applied to a program (`PtcRunSandbox`).
#[derive(Clone, Debug, PartialEq)]
pub struct PtcRunSandbox {
    pub mode: SandboxMode,
    pub denied: bool,
    pub enforcement: Option<SandboxEnforcement>,
}

/// `PtcRunFailure.kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PtcFailureKind {
    Exception,
    Timeout,
    Abort,
    WorkerExit,
    InvalidOutput,
    OutputLimit,
    Protocol,
    SandboxUnavailable,
}

impl PtcFailureKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Exception => "exception",
            Self::Timeout => "timeout",
            Self::Abort => "abort",
            Self::WorkerExit => "worker-exit",
            Self::InvalidOutput => "invalid-output",
            Self::OutputLimit => "output-limit",
            Self::Protocol => "protocol",
            Self::SandboxUnavailable => "sandbox-unavailable",
        }
    }
}

/// Why a run failed (`PtcRunFailure`).
#[derive(Clone, Debug, PartialEq)]
pub struct PtcRunFailure {
    pub kind: PtcFailureKind,
    pub message: String,
}

impl PtcRunFailure {
    pub fn new(kind: PtcFailureKind, message: impl Into<String>) -> Self {
        Self { kind, message: message.into() }
    }
}

/// One captured output fragment (`PtcOutput`).
#[derive(Clone, Debug, PartialEq)]
pub enum PtcOutput {
    Text(String),
    /// An inspected image's `ImageAttachmentRef`.
    Image(Value),
}

impl PtcOutput {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Text(text) => json!({"type": "text", "text": text}),
            Self::Image(attachment) => json!({"type": "image", "attachment": attachment}),
        }
    }
}

/// The outcome of one run (`PtcRunResult`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PtcRunResult {
    pub sandbox: Option<PtcRunSandbox>,
    pub value: Option<Value>,
    pub output: Vec<PtcOutput>,
    pub output_truncated: bool,
    pub error: Option<PtcRunFailure>,
}

impl PtcRunResult {
    /// The result as the original's object (optional fields omitted).
    pub fn to_json(&self) -> Value {
        let mut out = Map::new();
        if let Some(sandbox) = &self.sandbox {
            let mut s = Map::new();
            s.insert("mode".into(), sandbox.mode.as_str().into());
            s.insert("denied".into(), sandbox.denied.into());
            if let Some(enforcement) = sandbox.enforcement {
                s.insert(
                    "enforcement".into(),
                    match enforcement {
                        SandboxEnforcement::Full => "full",
                        SandboxEnforcement::Partial => "partial",
                    }
                    .into(),
                );
            }
            out.insert("sandbox".into(), Value::Object(s));
        }
        if let Some(value) = &self.value {
            out.insert("value".into(), value.clone());
        }
        out.insert("output".into(), self.output.iter().map(PtcOutput::to_json).collect());
        if self.output_truncated {
            out.insert("outputTruncated".into(), true.into());
        }
        if let Some(error) = &self.error {
            out.insert("error".into(), json!({"kind": error.kind.as_str(), "message": error.message}));
        }
        Value::Object(out)
    }
}

/// A registered environment initializer's disposer (`registerEnvironmentInitializer` return).
pub type InitializerDisposer = Arc<dyn Fn() -> BoxFuture<'static, Result<(), String>> + Send + Sync>;

/// The `ptcRuntime` service (`PtcRuntime`).
pub trait PtcRuntime: Send + Sync {
    /// Source language, lowercase (`'typescript'`).
    fn language(&self) -> &str;
    /// Execution substrate descriptor (`'process'`).
    fn isolation(&self) -> &str;
    fn program_format(&self) -> PtcProgramFormat {
        PtcProgramFormat::FunctionBody
    }
    fn retains_state(&self) -> bool {
        false
    }
    /// Release an owner's retained environment and await its resources.
    fn release(&self, owner: &StateOwner) -> BoxFuture<'static, Result<(), String>> {
        let _ = owner;
        Box::pin(async { Ok(()) })
    }
    /// Register source evaluated once per new environment.
    fn register_environment_initializer(&self, program: &str) -> Result<InitializerDisposer, String> {
        let _ = program;
        Err("PTC runtime: environment initialization is unsupported".into())
    }
    fn execution_instructions(&self) -> String {
        String::new()
    }
    fn sandbox_mode(&self) -> Option<SandboxMode> {
        None
    }
    /// `{ defaultMs, maxMs }`, or `None` when per-call overrides are unsupported.
    fn timeout(&self) -> Option<(f64, f64)> {
        None
    }
    /// Resolve supported options and provider defaults before execution.
    fn resolve(&self, request: PtcRunRequest) -> Result<PtcRunSpec, PtcRuntimeError>;
    /// Execute resolved inputs; program outcomes resolve as result fields.
    fn run(&self, spec: PtcRunSpec) -> BoxFuture<'static, Result<PtcRunResult, PtcRuntimeError>>;
}

/// The stored form of the `ptcRuntime` service.
pub type PtcRuntimeHandle = Arc<dyn PtcRuntime>;

/// `ctx.get('ptcRuntime')`.
pub fn ptc_runtime(ctx: &crate::plugin_host::Context) -> Option<PtcRuntimeHandle> {
    ctx.get::<PtcRuntimeHandle>("ptcRuntime").map(|handle| (*handle).clone())
}
