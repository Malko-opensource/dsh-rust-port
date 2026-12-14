//! The PTC registry (`index.ts` `PtcToolRegistry`) and its program entry
//! (`ptc.ts` `createRunCodeTransport`): one directly callable entry whose
//! programs call the registry's bindings through nested executions of the
//! tools pipeline, scheduled per run under the native concurrency contract.
use super::calls::{PtcCalls, Refusal};
use super::images::substitute_program_images;
use super::ts_types::{render_tools_sdk, ToolSdkSchema};
use super::{tool_call_limit_message, Config, PTC_ONLY_INSTRUCTION};
use crate::plugin_host::registries::system_prompt::{PromptSection, SystemPrompt, Text};
use crate::plugin_host::registries::tools::{
    execution_mode, ptc_dispatch_data, ptc_dispatch_start_data, resolve_tool_list, ExecutionMode, PreparedCall,
    PtcDispatchLog, ToolCall, ToolDefinition, ToolEntry, ToolErrorInfo, ToolExecution, ToolHandler, ToolInvocation,
    ToolOutcome, ToolRoot, ToolScope, ToolStep, Tools, TOOL_ABORTED,
};
use crate::plugin_host::registries::working_directory::working_directory;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::permissions::sandbox::{
    approve_escalation, validate_escalation_args, EscalationApproval, EscalationFailure, EscalationRequest,
    SandboxEnforcement, SandboxExecutionPolicy, SandboxMode, ESCALATION_TARGETS,
};
use crate::plugins::permissions::{ApprovalService, SandboxPolicyService};
use crate::plugins::ptc::seam::{
    ptc_runtime, PtcBindingErrorClass, PtcBindingFunction, PtcBindingNamespace, PtcFailureKind, PtcImage,
    PtcOutput, PtcProgramFormat, PtcResolution, PtcRunRequest, PtcRunResult, PtcRuntimeError, PtcRuntimeHandle,
    PtcValue, StateOwner,
};
use crate::plugins::shell::signal::{js_number, AbortController, AbortReason, AbortSignal};
use crate::plugins::shell::tool_support::{ToolError, TOOL_CONTEXT_UNAVAILABLE};
use indexmap::IndexMap;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, Weak};
use tokio::sync::{oneshot, watch, Notify};

/// `RUN_CODE_NAME`.
pub const RUN_CODE_NAME: &str = "run_code";

const TYPESCRIPT_OUTPUT_INSTRUCTION: &str = "Show selected text and images with inspect(...values).";
const RUN_CODE_DESCRIPTION_PARAM_DESCRIPTION: &str = "Clear, concise description of what this program does in active voice, 5-10 words (shown in the UI). Examples: \"Count TODO markers across packages\"; \"Read failing test and its fixture\"; \"Rename config key in every cordis.yml\".";
const ESCALATION_GUIDANCE: &str = " A sandbox escalation approves this complete program for one execution only. Nested tools retain their own policies and approvals. Request wider access only after evidence of a denial. Earlier effects may already have completed: inspect them before explicitly retrying. Programs are never replayed automatically.";
const TIMEOUT_DESCRIPTION: &str = "Positive elapsed-time budget in milliseconds, capped by the deployment maximum.";
const SANDBOX_PERMISSIONS_DESCRIPTION: &str =
    "Wider sandbox mode for this complete program execution; requires justification and approval.";
const JUSTIFICATION_DESCRIPTION: &str = "Reason this complete program needs wider access, shown to the user for approval. Use the language of the user’s current request.";

/// `runCodeFlavor`: (tool description, `code` description) for one program format.
fn flavor(format: PtcProgramFormat) -> (String, &'static str) {
    let (program, code) = match format {
        PtcProgramFormat::FunctionBody => (
            "the BODY of an async function (erasable syntax only; top-level `await` and `return` work)",
            "The program: the body of an async TypeScript function.",
        ),
        _ => (
            "the program to execute",
            "The TypeScript program to execute, following this tool's execution instructions.",
        ),
    };
    (
        format!(
            "Execute a TypeScript program against the available tools. Takes two required arguments: `code`, {program}, and `description`, a short summary of what the program does. Call tools as `await tools.name(args)` per the declarations in the system prompt. {TYPESCRIPT_OUTPUT_INSTRUCTION}"
        ),
        code,
    )
}

fn escalation_guidance(mode: Option<SandboxMode>) -> &'static str {
    if mode.is_some() { ESCALATION_GUIDANCE } else { "" }
}

fn string_param(description: &str) -> Value {
    json!({"type": "string", "description": description})
}

/// `parameterSchemaSpecToJsonSchema` of the entry's parameters for one runtime shape.
fn parameters(format: PtcProgramFormat, timeout: Option<(f64, f64)>, sandbox: bool) -> Value {
    let mut properties = Map::new();
    properties.insert("code".into(), string_param(flavor(format).1));
    properties.insert("description".into(), string_param(RUN_CODE_DESCRIPTION_PARAM_DESCRIPTION));
    if let Some((default, max)) = timeout {
        properties.insert(
            "timeoutMs".into(),
            json!({"type": "number", "description": format!(
                "Positive elapsed-time budget in milliseconds, including nested tool and approval waits. Default {}; capped at {}. Zero does not disable the deadline.",
                js_number(default), js_number(max)
            )}),
        );
    }
    if sandbox {
        properties.insert("sandbox_permissions".into(), sandbox_permissions_param());
        properties.insert("justification".into(), string_param(JUSTIFICATION_DESCRIPTION));
    }
    json!({"type": "object", "properties": properties, "required": ["code", "description"]})
}

fn sandbox_permissions_param() -> Value {
    json!({
        "type": "string",
        "description": SANDBOX_PERMISSIONS_DESCRIPTION,
        "enum": ESCALATION_TARGETS.iter().map(|mode| mode.as_str()).collect::<Vec<_>>(),
    })
}

/// The static specification arguments are validated against (every control).
static VALIDATION_SCHEMA: LazyLock<Value> = LazyLock::new(|| {
    let mut schema = parameters(PtcProgramFormat::Script, None, true);
    schema["properties"]
        .as_object_mut()
        .expect("properties")
        .insert("timeoutMs".into(), json!({"type": "number", "description": TIMEOUT_DESCRIPTION}));
    schema
});

fn context_unavailable(message: impl Into<String>) -> ToolError {
    ToolError::harness("ToolContextUnavailableError", TOOL_CONTEXT_UNAVAILABLE, message)
}

fn args_error(violation: &str) -> ToolError {
    ToolError::harness("ToolArgsError", "INVALID_ARGS", format!("invalid arguments: {violation}"))
}

fn code_run_failed(message: impl Into<String>) -> ToolError {
    ToolError::harness("CodeRunFailedError", "CODE_RUN_FAILED", message)
}

/// `requireRuntimeLanguage`.
fn require_language(runtime: PtcRuntimeHandle) -> Result<PtcRuntimeHandle, ToolError> {
    if runtime.language() != "typescript" {
        return Err(context_unavailable(format!(
            "dsh-tools: unsupported PTC runtime language {}; use a TypeScript provider (language: \"typescript\")",
            Value::from(runtime.language())
        )));
    }
    Ok(runtime)
}

/// The state owner of one Agent (`stateOwner: exec.agent`): one identity per
/// Session, shared by every registry, as the original passes the Agent object.
fn state_owner(agent: &str) -> StateOwner {
    static OWNERS: LazyLock<Mutex<HashMap<String, StateOwner>>> = LazyLock::new(Mutex::default);
    OWNERS.lock().unwrap().entry(agent.to_owned()).or_default().clone()
}

/// Entry, runtime and limits of one PTC registry (`PtcToolRegistryOptions`).
pub struct PtcToolRegistryOptions {
    /// Model-facing program entry name; a root registry uses `run_code`.
    pub name: String,
    /// Capability instructions replacing the runtime's default entry description.
    pub description: Option<String>,
    /// Fixed runtime; `None` reads the context's `ptcRuntime` for each program.
    pub runtime: Option<PtcRuntimeHandle>,
    pub config: Config,
}

/// What `projectContent` may show for one settled call: its canonical value
/// or failure and the captured output with images.
struct Inspection {
    value: Option<Value>,
    failure: Option<(String, ToolErrorInfo, Vec<Value>)>,
    output: Vec<PtcOutput>,
}

struct Inner {
    ctx: Context,
    options: PtcToolRegistryOptions,
    /// Pin key of this registry's step bindings.
    id: u64,
    /// Identity of the program entry.
    entry_id: u64,
    tools: Option<Arc<Tools>>,
    own: Mutex<Vec<ToolEntry>>,
    includes: Mutex<Vec<(u64, Arc<dyn Fn(Option<&str>) -> Vec<ToolEntry> + Send + Sync>)>>,
    /// The registrations a root receives from `tools.setRoot`.
    root: Mutex<Option<Weak<Tools>>>,
    calls: Arc<PtcCalls>,
    inspections: Mutex<HashMap<String, Inspection>>,
    /// (agent, provider) pairs whose release is registered on the Agent.
    retained: Mutex<HashSet<(String, usize)>>,
}

/// A PTC registry: one program entry; its registrations and included
/// entries are bindings programs call, not entries, so a model-direct call
/// to a binding fails as `UNKNOWN_TOOL`.
#[derive(Clone)]
pub struct PtcToolRegistry(Arc<Inner>);

impl PtcToolRegistry {
    /// `new PtcToolRegistry(ctx, options)`.
    pub fn new(ctx: &Context, options: PtcToolRegistryOptions) -> Result<Self, String> {
        if let Some(runtime) = &options.runtime {
            require_language(runtime.clone()).map_err(|error| error.message)?;
        }
        let calls = PtcCalls::mount(ctx)?;
        Ok(Self(Arc::new(Inner {
            ctx: ctx.clone(),
            options,
            id: ToolEntry::mint(),
            entry_id: ToolEntry::mint(),
            tools: ctx.get::<Tools>("tools"),
            own: Mutex::default(),
            includes: Mutex::default(),
            root: Mutex::default(),
            calls,
            inspections: Mutex::default(),
            retained: Mutex::default(),
        })))
    }

    pub fn name(&self) -> &str {
        &self.0.options.name
    }

    /// `register(tool)`: add one program binding; the returned closure removes it.
    pub fn register(&self, entry: ToolEntry) -> impl FnOnce() + Send + 'static {
        let id = entry.id();
        self.0.own.lock().unwrap().push(entry);
        let inner = Arc::downgrade(&self.0);
        move || {
            if let Some(inner) = inner.upgrade() {
                inner.own.lock().unwrap().retain(|entry| entry.id() != id);
            }
        }
    }

    /// `include(registry)`: bind another source's entries in programs.
    pub fn include(&self, source: Arc<dyn Fn(Option<&str>) -> Vec<ToolEntry> + Send + Sync>) -> impl FnOnce() + Send + 'static {
        let id = ToolEntry::mint();
        self.0.includes.lock().unwrap().push((id, source));
        let inner = Arc::downgrade(&self.0);
        move || {
            if let Some(inner) = inner.upgrade() {
                inner.includes.lock().unwrap().retain(|(own, _)| *own != id);
            }
        }
    }

    /// The program entry (`get(name)` / `getAll()`), its schema projected
    /// from the current runtime.
    pub fn entry(&self) -> ToolEntry {
        ToolEntry::with_id(self.0.entry_id, self.0.definition(), Some(Arc::new(RunCode(self.0.clone()))))
    }

    /// `bindings(scope, toolStep)`: with a model step, the first query pins
    /// the step's bindings so its declarations and program calls agree.
    pub fn bindings(&self, agent: Option<&str>, step: Option<&ToolStep>) -> Result<Vec<ToolEntry>, String> {
        self.0.bindings(agent, step)
    }

    /// `declaredBy(toolStep)`.
    pub fn declared_by(&self, step: Option<&ToolStep>) -> bool {
        self.0.declared_by(step)
    }

    /// `renderSdk(toolStep)`.
    pub fn render_sdk(&self, step: &ToolStep) -> Result<String, String> {
        self.0.render_sdk(step)
    }

    /// `reset(agent)`: clear one Agent's retained environment without
    /// executing program code, then queue the model-visible state-loss notice.
    pub async fn reset(&self, agent: &AgentRef) -> Result<(), ToolError> {
        let runtime = self.0.runtime()?;
        let reset_failed = |message: String| ToolError::harness("CodeResetFailedError", "CODE_RESET_FAILED", message);
        if !runtime.retains_state() {
            return Err(reset_failed("The PTC runtime does not retain an environment".into()));
        }
        let owner = state_owner(&agent.id());
        let release: Box<dyn FnOnce() -> BoxFuture<'static, Result<(), String>> + Send> =
            Box::new(move || runtime.release(&owner));
        let notified = agent.clone();
        let notify = Box::new(move || {
            notified.inject(crate::plugins::subagent::continuation_messages::create_user_message(
                vec![json!({"type": "text", "text": "Program environment reset; retained variables cleared. Completed tool effects remain."})],
                json!({"kind": "ptc-mode"}),
            ))
        });
        self.0.calls.reset(&agent.id(), release, Some(notify)).await.map_err(|error| {
            reset_failed(format!(
                "Program environment reset failed: {error}. State may not be cleared; retry the host reset before running more code."
            ))
        })
    }

    /// `mountRoot()`: select this registry as the root of `ctx`'s scope and
    /// contribute the PTC-only rule and the SDK section for each step that
    /// declares its entry. Disposed with `ctx`'s fiber.
    pub fn mount_root(&self, ctx: &Context) -> Result<(), String> {
        let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
        let prompt = ctx.get::<SystemPrompt>("systemPrompt").ok_or("the systemPrompt service is unavailable")?;
        *self.0.root.lock().unwrap() = Some(Arc::downgrade(&tools));
        if let Err(error) = tools.set_root(ctx, std::rc::Rc::new(Root(self.clone()))) {
            *self.0.root.lock().unwrap() = None;
            return Err(error);
        }
        let registry = self.clone();
        prompt.section(
            ctx,
            PromptSection {
                name: "tools:ptc-only".into(),
                order: crate::plugins::core::section_order("PTC_ONLY")?,
                interpolate: false,
                text: Text::Provided(Arc::new(move |cx| {
                    if registry.declared_by(cx.tool_step().as_deref()) { PTC_ONLY_INSTRUCTION.to_owned() } else { String::new() }
                })),
            },
        )?;
        let registry = self.clone();
        prompt.section(
            ctx,
            PromptSection {
                name: "tools:sdk".into(),
                order: crate::plugins::core::section_order("TOOLS_SDK")?,
                interpolate: false,
                text: Text::Fallible(Arc::new(move |cx| match cx.tool_step() {
                    Some(step) if registry.declared_by(Some(&step)) => registry.render_sdk(&step),
                    _ => Ok(String::new()),
                })),
            },
        )?;
        Ok(())
    }
}

/// The registry as a scope's root: its only entry is the program entry.
struct Root(PtcToolRegistry);

impl ToolRoot for Root {
    fn entries(&self, _agent: Option<&str>) -> Vec<ToolEntry> {
        vec![self.0.entry()]
    }
    fn entry(&self, name: &str, _agent: Option<&str>) -> Option<ToolEntry> {
        (name == self.0.name()).then(|| self.0.entry())
    }
}

impl Inner {
    /// The runtime for the next program (`requirePtcRuntime`).
    fn runtime(&self) -> Result<PtcRuntimeHandle, ToolError> {
        if let Some(runtime) = &self.options.runtime {
            return Ok(runtime.clone());
        }
        let runtime = ptc_runtime(&self.ctx).ok_or_else(|| {
            context_unavailable("dsh-tools: mode \"ptc\" requires a PTC runtime — load a ctx.ptcRuntime implementation (e.g. @deepseek-ai/dsh-ptc-runtime-node) or load @deepseek-ai/dsh-tool-registry-native")
        })?;
        require_language(runtime)
    }

    /// `entry.sandboxMode()`: without failing when no runtime is loaded.
    fn sandbox_mode(&self) -> Option<SandboxMode> {
        self.options.runtime.clone().or_else(|| ptc_runtime(&self.ctx)).and_then(|runtime| runtime.sandbox_mode())
    }

    /// The entry's definition, read from the current runtime (the original's
    /// `description` / `parameters` getters). Known difference: without a
    /// runtime the original's getters throw; this projects the default
    /// function-body flavor without controls.
    fn definition(&self) -> ToolDefinition {
        let runtime = self.runtime().ok();
        let format = runtime.as_ref().map_or(PtcProgramFormat::FunctionBody, |runtime| runtime.program_format());
        let instructions = runtime.as_ref().map(|runtime| runtime.execution_instructions()).unwrap_or_default();
        let mode = runtime.as_ref().and_then(|runtime| runtime.sandbox_mode());
        let mut description = self.options.description.clone().unwrap_or_else(|| flavor(format).0);
        if !instructions.is_empty() {
            description.push(' ');
            description.push_str(&instructions);
        }
        description.push_str(" Each program starts in the Session's current directory. Running programs keep their initial directory.");
        description.push_str(escalation_guidance(mode));
        ToolDefinition {
            name: self.options.name.clone(),
            description,
            parameters: parameters(format, runtime.as_ref().and_then(|runtime| runtime.timeout()), mode.is_some()),
            defer_loading: false,
        }
    }

    fn entry_key(&self) -> ToolEntry {
        ToolEntry::with_id(self.entry_id, ToolDefinition {
            name: self.options.name.clone(),
            description: String::new(),
            parameters: Value::Null,
            defer_loading: false,
        }, None)
    }

    fn declared_by(&self, step: Option<&ToolStep>) -> bool {
        step.is_some_and(|step| step.declares(&self.entry_key()))
    }

    /// `bindingEntries.resolveAll(scope)`: registrations, then inclusions.
    fn resolve_all(&self, agent: Option<&str>) -> Result<Vec<ToolEntry>, String> {
        let mut all = self.own.lock().unwrap().clone();
        let root = self.root.lock().unwrap().clone();
        if let Some(tools) = root.and_then(|tools| tools.upgrade()) {
            all.extend(tools.registrations(agent));
        }
        let includes: Vec<_> = self.includes.lock().unwrap().iter().map(|(_, source)| source.clone()).collect();
        for include in includes {
            all.extend(include(agent));
        }
        resolve_tool_list(all)
    }

    /// The step's pinned bindings (`declaredBindings`).
    fn declared(&self, step: &ToolStep) -> Result<IndexMap<String, ToolEntry>, String> {
        let pinned = step.pinned(self.id, || {
            self.resolve_all(Some(step.agent()))
                .map(|entries| entries.into_iter().map(|entry| (entry.definition.name.clone(), entry)).collect::<IndexMap<_, _>>())
        });
        (*pinned).clone()
    }

    fn bindings(&self, agent: Option<&str>, step: Option<&ToolStep>) -> Result<Vec<ToolEntry>, String> {
        match step {
            None => self.resolve_all(agent),
            Some(step) => Ok(self.declared(step)?.into_values().collect()),
        }
    }

    /// `binding(name, scope, toolStep)`: the current binding, only while it
    /// is the one the step pinned.
    fn binding(&self, name: &str, agent: Option<&str>, step: Option<&ToolStep>) -> Option<ToolEntry> {
        let current = self.resolve_all(agent).ok()?.into_iter().find(|entry| entry.definition.name == name)?;
        match step {
            None => Some(current),
            Some(step) => self.declared(step).ok()?.get(name).filter(|pinned| pinned.same(&current)).map(|_| current),
        }
    }

    fn render_sdk(&self, step: &ToolStep) -> Result<String, String> {
        let runtime = self.runtime().map_err(|error| error.message)?;
        let schemas: Vec<ToolSdkSchema> = self
            .bindings(Some(step.agent()), Some(step))?
            .into_iter()
            .map(|entry| ToolSdkSchema {
                output: entry.handler.as_ref().and_then(|handler| handler.output_schema()).unwrap_or(Value::Null),
                name: entry.definition.name,
                description: entry.definition.description,
                parameters: entry.definition.parameters,
            })
            .collect();
        Ok(render_tools_sdk(&schemas, runtime.program_format()))
    }

    /// `readableImage(ref)`: a program image when attachment storage exposes
    /// a path readable in the program filesystem.
    fn readable_image(&self, attachment: &Value) -> Result<Option<PtcImage>, String> {
        let (Some(store), Some(fs)) = (
            crate::plugins::attachments::attachments(&self.ctx),
            self.ctx.get::<crate::plugins::fs::service::FsService>("fs"),
        ) else {
            return Ok(None);
        };
        let reference: crate::plugins::attachments::AttachmentRef =
            serde_json::from_value(attachment.clone()).map_err(|error| error.to_string())?;
        let Some(host) = store.image_host_path(&reference).map_err(|error| format!("{error:?}"))? else {
            return Ok(None);
        };
        Ok(fs
            .process_path_from_host_path(&host.to_string_lossy())
            .map(|path| PtcImage { path, attachment: attachment.clone() }))
    }
}

/// The program entry's handler.
struct RunCode(Arc<Inner>);

impl ToolHandler for RunCode {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        Box::pin(run_code(self.0.clone(), call, None))
    }
    fn execute_in(&self, call: ToolInvocation, scope: ToolScope) -> BoxFuture<'static, ToolOutcome> {
        Box::pin(run_code(self.0.clone(), call, Some(scope)))
    }
    /// `projectContent`: a call whose output carried images shows them, in
    /// emission order, while its settled result is still the one it returned.
    fn project_content(&self, exec: &ToolExecution, outcome: &ToolOutcome) -> Option<Vec<Value>> {
        let selected = self.0.inspections.lock().unwrap().remove(&exec.call_id)?;
        if outcome.is_error {
            let (message, info, content) = selected.failure?;
            let error = outcome.error.as_ref()?;
            if error.message != message || error.info.as_ref() != Some(&info) || outcome.content != content {
                return None;
            }
            let mut projected = outcome.content.clone();
            projected.extend(render_run_output(&RunOutput::default(), "", Some(&selected.output), &self.0.options.name));
            return Some(projected);
        }
        let value = selected.value?;
        if outcome.value.as_ref() != Some(&value) {
            return None;
        }
        Some(render_run_output(
            &RunOutput::from_value(&value),
            escalation_guidance(self.0.sandbox_mode()),
            Some(&selected.output),
            &self.0.options.name,
        ))
    }
    /// `presentCall`: the model-authored description titles the execute card.
    fn present_call(&self, args: &Value) -> Option<Value> {
        Some(json!({"card": "generic", "title": args["description"], "kind": "execute", "rawInput": args["code"]}))
    }
}

/// The canonical value of a run (`RunCodeOutput`).
#[derive(Default)]
struct RunOutput {
    logs: Vec<String>,
    truncated: bool,
    sandbox: Option<Value>,
}

impl RunOutput {
    fn from_value(value: &Value) -> Self {
        Self {
            logs: value["logs"].as_array().into_iter().flatten().filter_map(|log| log.as_str().map(str::to_owned)).collect(),
            truncated: value["outputTruncated"] == true,
            sandbox: value.get("sandbox").cloned(),
        }
    }
}

/// `renderRunOutput`: captured text, selected images and the applied file
/// policy in emission order.
fn render_run_output(value: &RunOutput, guidance: &str, output: Option<&[PtcOutput]>, tool_name: &str) -> Vec<Value> {
    let logs: Vec<PtcOutput>;
    let output = match output {
        Some(output) => output,
        None => {
            logs = value.logs.iter().cloned().map(PtcOutput::Text).collect();
            &logs
        }
    };
    let mut content = Vec::new();
    let append = |content: &mut Vec<Value>, text: String| {
        if !text.is_empty() {
            content.push(json!({"type": "text", "text": text}));
        }
    };
    let mut remaining = String::new();
    for block in output {
        match block {
            PtcOutput::Text(text) => remaining.push_str(text),
            image => {
                append(&mut content, std::mem::take(&mut remaining));
                content.push(image.to_json());
            }
        }
    }
    append(&mut content, remaining);
    let mut details = Vec::new();
    if value.truncated {
        details.push("Program completed. Output was truncated; read current state for missing information without repeating completed actions.".to_owned());
    }
    if let Some(sandbox) = &value.sandbox {
        if sandbox["enforcement"] == "partial" {
            details.push("File sandbox enforcement is partial on this host.".into());
        }
        if sandbox["denied"] == true {
            details.push(format!("The {} file sandbox denied an operation.{guidance}", sandbox["mode"].as_str().unwrap_or_default()));
        }
    }
    append(&mut content, details.join("\n"));
    if content.is_empty() {
        vec![json!({"type": "text", "text": format!("({tool_name} completed with no output)")})]
    } else {
        content
    }
}

fn sandbox_json(result: &PtcRunResult) -> Option<Value> {
    result.to_json().get("sandbox").cloned()
}

/// The outer call's execution as the pipeline saw it (a direct `execute`
/// builds it: the call is its own root).
fn outer_execution(call: &ToolInvocation, scope: Option<&ToolScope>) -> Arc<ToolExecution> {
    match scope {
        Some(scope) => scope.exec.clone(),
        None => Arc::new(ToolExecution {
            agent: Some(call.agent.clone()),
            parent: None,
            root_call_id: call.call_id.clone(),
            turn: call.turn,
            step: call.step,
            call_id: call.call_id.clone(),
            name: call.name.clone(),
            arguments: call.arguments.clone(),
            call_seq: call.call_seq,
            signal: call.signal.clone(),
        }),
    }
}

const OUTER_ABORT: &str = "AbortError: This operation was aborted";

async fn run_code(inner: Arc<Inner>, call: ToolInvocation, scope: Option<ToolScope>) -> ToolOutcome {
    let violations = crate::plugins::agentflow::validate_args(&VALIDATION_SCHEMA, &call.arguments);
    if !violations.is_empty() {
        return args_error(&violations.join("; ")).outcome();
    }
    if call.arguments["description"].as_str().unwrap_or_default().trim().is_empty() {
        return args_error("invalid description: expected a non-empty string").outcome();
    }
    let runtime = match inner.runtime() {
        Ok(runtime) => runtime,
        Err(error) => return error.outcome(),
    };
    let exec = outer_execution(&call, scope.as_ref());
    let tool_step = scope.and_then(|scope| scope.tool_step);
    let signal = AbortSignal::from_registry(&call.signal, OUTER_ABORT);
    let session = call.agent.id();
    let serialized = runtime.sandbox_mode().is_some() || runtime.retains_state();
    let program = Program { inner: inner.clone(), runtime: runtime.clone(), call, exec, tool_step };
    let result = if serialized {
        let mode_inner = inner.clone();
        let mode_agent = program.call.agent.clone();
        let mode_runtime = runtime.clone();
        match inner
            .calls
            .run(
                &session,
                &signal,
                move || {
                    mode_runtime.sandbox_mode()?;
                    mode_inner.standing_policy(&mode_agent).ok().map(|policy| policy.mode)
                },
                |call_signal| program.run(call_signal),
            )
            .await
        {
            Ok(result) => result,
            Err(Refusal::Aborted) => Err(ToolError::harness("AbortError", TOOL_ABORTED, "This operation was aborted")),
            Err(Refusal::Failed { message, code }) => Err(ToolError::harness("CodeRunFailedError", code, message)),
        }
    } else {
        program.run(signal).await
    };
    result.unwrap_or_else(|error| error.outcome())
}

impl Inner {
    /// `resolveSandboxPolicy`: standing authority for a confining runtime.
    fn standing_policy(&self, agent: &AgentRef) -> Result<SandboxExecutionPolicy, ToolError> {
        let service = self
            .ctx
            .get::<SandboxPolicyService>("sandboxPolicy")
            .ok_or_else(|| context_unavailable("dsh-tools: confined PTC runtime requires sandboxPolicy"))?;
        service
            .resolve(Some(agent), None)
            .map_err(|error| ToolError::harness(error.name, error.code, error.message))
    }
}

/// One `run_code` call.
struct Program {
    inner: Arc<Inner>,
    runtime: PtcRuntimeHandle,
    call: ToolInvocation,
    exec: Arc<ToolExecution>,
    tool_step: Option<Arc<ToolStep>>,
}

impl Program {
    async fn run(self, call_signal: AbortSignal) -> Result<ToolOutcome, ToolError> {
        let Program { inner, runtime, call, exec, tool_step } = self;
        let args = &call.arguments;
        let sandbox_permissions = args.get("sandbox_permissions").and_then(Value::as_str);
        let justification = args.get("justification").and_then(Value::as_str);
        let standing_mode = runtime.sandbox_mode();
        if standing_mode.is_none() && (sandbox_permissions.is_some() || justification.is_some()) {
            return Err(args_error("sandbox_permissions and justification are not available for this PTC runtime"));
        }
        validate_escalation_args(sandbox_permissions, justification)
            .map_err(|error| ToolError::harness(error.name, error.code, error.message))?;
        let timeout = args.get("timeoutMs").and_then(Value::as_f64);
        if timeout.is_some() && runtime.timeout().is_none() {
            return Err(args_error("timeoutMs is not available for this PTC runtime"));
        }
        if timeout.is_some_and(|timeout| !timeout.is_finite() || timeout <= 0.0) {
            return Err(args_error("invalid timeoutMs: expected a positive finite number"));
        }
        let standing = match standing_mode {
            None => None,
            Some(_) => Some(inner.standing_policy(&call.agent)?),
        };
        let mut policy = standing.clone();
        if let (Some(requested), Some(justification), Some(confined)) = (sandbox_permissions, justification, &standing) {
            let mode = approve_escalation(
                EscalationRequest {
                    requested_mode: requested.to_owned(),
                    justification: justification.to_owned(),
                    effective_mode: confined.mode,
                    subject: "program".into(),
                },
                EscalationApproval {
                    approver: inner.ctx.get::<ApprovalService>("approval"),
                    agent: Some(call.agent.clone()),
                    call_id: call.call_id.clone(),
                    tool_name: inner.options.name.clone(),
                    signal: Some(call_signal.to_registry()),
                },
            )
            .await
            .map_err(|failure| match failure {
                EscalationFailure::Refused(error) => ToolError::harness(error.name, error.code, error.message),
                EscalationFailure::Aborted => ToolError::harness("AbortError", TOOL_ABORTED, "This operation was aborted"),
                EscalationFailure::Approval(message) => ToolError::plain(message),
            })?;
            policy = Some(SandboxExecutionPolicy { mode, ..confined.clone() });
        }
        let directories = working_directory(&inner.ctx)
            .ok_or_else(|| context_unavailable("dsh-tools: run_code with an Agent requires workingDirectory"))?;
        let cwd = directories.ensure(&call.agent, Some(call_signal.to_registry())).await.map_err(ToolError::plain)?;
        if call_signal.aborted() {
            return Err(ToolError::harness("AbortError", TOOL_ABORTED, "This operation was aborted"));
        }
        let Some(tools) = inner.tools.clone() else {
            return Err(context_unavailable("dsh-tools: run_code requires the tools service"));
        };
        let bindings = inner
            .bindings(Some(&call.agent.id()), tool_step.as_deref())
            .map_err(|error| ToolError::harness("ToolCompositionError", "INVALID_TOOL_COMPOSITION", error))?;
        let run = Run::new(&inner, tools, &call, exec.clone(), tool_step.clone(), &call_signal);
        let functions: Vec<(String, PtcBindingFunction)> = bindings
            .iter()
            .map(|entry| (entry.definition.name.clone(), run.binding(entry.definition.name.clone())))
            .collect();
        let agent_id = call.agent.id();
        // The original provider's release runs when the Agent is disposed.
        let provider = Arc::as_ptr(&runtime) as *const () as usize;
        if inner.retained.lock().unwrap().insert((agent_id.clone(), provider)) {
            let released = runtime.clone();
            let owner = state_owner(&agent_id);
            let _ = call.agent.context().effect(move || {
                let release = released.release(&owner);
                tokio::spawn(async move {
                    let _ = release.await;
                });
            });
        }
        let same_mode = policy.as_ref().map(|policy| policy.mode) == standing.as_ref().map(|policy| policy.mode);
        let tool_name = inner.options.name.clone();
        let outcome = async {
            let spec = runtime
                .resolve(PtcRunRequest {
                    program: args["code"].as_str().unwrap_or_default().to_owned(),
                    discard_completion: true,
                    state_owner: same_mode.then(|| state_owner(&agent_id)),
                    bindings: vec![PtcBindingNamespace {
                        global: "tools".into(),
                        functions,
                        error_class: Some(PtcBindingErrorClass {
                            name: "ToolCallError".into(),
                            member_name_property: "toolName".into(),
                        }),
                    }],
                    cwd: Some(cwd),
                    timeout_ms: timeout.map(Some),
                    sandbox_policy: policy,
                    signal: Some(run.signal.clone()),
                })
                .map_err(runtime_rejection)?;
            let per_minute = inner.options.config.max_sub_calls_per_minute;
            run.max_sub_calls.store(
                spec.timeout_ms.map_or(u64::MAX, |ms| (ms / 60_000.0 * per_minute as f64).floor() as u64),
                Ordering::SeqCst,
            );
            runtime.run(spec).await.map_err(runtime_rejection)
        }
        .await;
        // Abort sub-dispatches and drain every in-flight dispatch before the
        // call settles (queued-unstarted ones are abandoned unlogged).
        run.controller.abort(AbortReason::Other(format!("{tool_name} settled")));
        run.drain().await;
        let deferred = std::mem::take(&mut *run.deferred.lock().unwrap());
        let concluded = run.concluded.load(Ordering::SeqCst);
        let with_contexts = |outcome: ToolOutcome| ToolOutcome {
            additional_contexts: deferred.clone(),
            ..outcome
        };
        let result = match outcome {
            Ok(result) => result,
            Err(error) => return Ok(with_contexts(error.outcome())),
        };
        let logs: Vec<String> = result
            .output
            .iter()
            .filter_map(|block| match block {
                PtcOutput::Text(text) => Some(text.clone()),
                PtcOutput::Image(_) => None,
            })
            .collect();
        let has_images = result.output.iter().any(|block| matches!(block, PtcOutput::Image(_)));
        if let Some(error) = &result.error {
            let limit = run.limit.lock().unwrap().clone();
            let failure = if error.kind == PtcFailureKind::Abort && *call.signal.borrow() && limit.is_none() {
                let message = if runtime.retains_state() {
                    format!("tool call aborted: {}", error.message)
                } else {
                    "tool call aborted".to_owned()
                };
                ToolError::harness(
                    "AbortError",
                    TOOL_ABORTED,
                    format!("{message}{}", if result.output_truncated { "\nOutput was truncated." } else { "" }),
                )
            } else {
                let logs_text = if !logs.is_empty() && !has_images { format!("\nCaptured output:\n{}", logs.concat()) } else { String::new() };
                let sandbox_text = result.sandbox.as_ref().map_or(String::new(), |sandbox| {
                    format!(
                        "{}File sandbox: {}{}{}.",
                        if logs_text.ends_with('\n') { "" } else { "\n" },
                        sandbox.mode.as_str(),
                        sandbox.enforcement.map_or(String::new(), |enforcement| format!(
                            "; enforcement: {}",
                            match enforcement {
                                SandboxEnforcement::Full => "full",
                                SandboxEnforcement::Partial => "partial",
                            }
                        )),
                        if sandbox.denied { "; operation denied" } else { "" },
                    )
                });
                let failure_text = match &limit {
                    Some(limit) if *limit != error.message => format!("{limit}\n{}", error.message),
                    _ => error.message.clone(),
                };
                let denied = result.sandbox.as_ref().is_some_and(|sandbox| sandbox.denied);
                code_run_failed(format!(
                    "code run failed ({}): {failure_text}{logs_text}{sandbox_text}{}{}",
                    error.kind.as_str(),
                    if denied { escalation_guidance(runtime.sandbox_mode()) } else { "" },
                    if result.output_truncated { "\nOutput was truncated." } else { "" },
                ))
            };
            let outcome = failure.outcome();
            if has_images {
                let (name, code) = failure.info.clone().unwrap_or_default();
                inner.inspections.lock().unwrap().insert(
                    call.call_id.clone(),
                    Inspection {
                        value: None,
                        failure: Some((failure.message.clone(), ToolErrorInfo { name, code, reason: None }, outcome.content.clone())),
                        output: result.output.clone(),
                    },
                );
            }
            return Ok(with_contexts(outcome));
        }
        let mut value = Map::new();
        value.insert("logs".into(), logs.clone().into());
        if result.output_truncated {
            value.insert("outputTruncated".into(), true.into());
        }
        if let Some(sandbox) = sandbox_json(&result) {
            value.insert("sandbox".into(), sandbox);
        }
        let value = Value::Object(value);
        if has_images {
            inner.inspections.lock().unwrap().insert(
                call.call_id.clone(),
                Inspection { value: Some(value.clone()), failure: None, output: result.output.clone() },
            );
        }
        let content = render_run_output(&RunOutput::from_value(&value), escalation_guidance(inner.sandbox_mode()), None, &tool_name);
        Ok(ToolOutcome {
            concludes_turn: concluded,
            ..with_contexts(ToolOutcome::success(content, value))
        })
    }
}

/// A runtime rejection: a coded `PtcRuntimeError` keeps its identity; an
/// uncoded one becomes `CODE_RUN_FAILED`.
fn runtime_rejection(error: PtcRuntimeError) -> ToolError {
    match error.code {
        Some(code) => ToolError::harness("PtcRuntimeError", code.as_str(), error.message),
        None => code_run_failed(format!("code run failed: {}", error.message)),
    }
}

// ------------------------------------------------------------ the per-run scheduler

/// A settled sub-call as the program receives it.
struct Settled {
    is_error: bool,
    message: String,
    value: PtcValue,
    content: Vec<Value>,
    image_removed: bool,
}

/// One submitted program call (`PendingDispatch`).
struct Slot {
    sub_call_id: String,
    name: String,
    /// The dispatched value and its sibling logged copy.
    arguments: Value,
    logged: Value,
    mode: Mutex<Option<ExecutionMode>>,
    parked: Mutex<Option<PreparedCall>>,
    /// The parked result before `complete` carried an image.
    parked_image: AtomicBool,
    settled: AtomicBool,
    answer: Mutex<Option<oneshot::Sender<Result<Settled, String>>>>,
}

impl Slot {
    fn answer(&self, outcome: Result<Settled, String>) {
        if let Some(answer) = self.answer.lock().unwrap().take() {
            let _ = answer.send(outcome);
        }
    }
}

#[derive(Default)]
struct Lanes {
    pending: VecDeque<Arc<Slot>>,
    commit: VecDeque<Arc<Slot>>,
    in_flight: usize,
    exclusive: bool,
    driving: bool,
}

/// One run's scheduler: starts strictly in submission order, commits in
/// submission order through the head-of-line cursor, consecutive parallel
/// calls overlap up to `maxParallelSubCalls`, an exclusive call runs alone
/// and holds its barrier through its commit. Every ordered stage (start
/// event, prepare, complete, context deferral, settle) runs in the one
/// driver lane; only dispatch overlaps.
struct Run {
    inner: Arc<Inner>,
    tools: Arc<Tools>,
    agent: AgentRef,
    exec: Arc<ToolExecution>,
    tool_step: Option<Arc<ToolStep>>,
    turn: u64,
    step: u64,
    call_seq: u64,
    controller: AbortController,
    signal: AbortSignal,
    registry_signal: crate::plugin_host::registries::Signal,
    attempts: AtomicU64,
    max_sub_calls: AtomicU64,
    max_parallel: usize,
    limit: Mutex<Option<String>>,
    lanes: Mutex<Lanes>,
    wake: Notify,
    driving: watch::Sender<bool>,
    log_work: watch::Sender<usize>,
    deferred: Mutex<Vec<Value>>,
    concluded: AtomicBool,
}

impl Run {
    fn new(
        inner: &Arc<Inner>,
        tools: Arc<Tools>,
        call: &ToolInvocation,
        exec: Arc<ToolExecution>,
        tool_step: Option<Arc<ToolStep>>,
        call_signal: &AbortSignal,
    ) -> Arc<Self> {
        let controller = AbortController::new();
        let signal = controller.signal();
        // The run-scoped abort follows the call's signal in.
        let follower = controller.clone();
        let outer = call_signal.clone();
        let own = signal.clone();
        tokio::spawn(async move {
            tokio::select! {
                reason = outer.wait() => follower.abort(reason),
                _ = own.wait() => {}
            }
        });
        Arc::new(Self {
            inner: inner.clone(),
            tools,
            agent: call.agent.clone(),
            exec,
            tool_step,
            turn: call.turn,
            step: call.step,
            call_seq: call.call_seq,
            registry_signal: signal.to_registry(),
            controller,
            signal,
            attempts: AtomicU64::new(0),
            max_sub_calls: AtomicU64::new(u64::MAX),
            max_parallel: inner.options.config.max_parallel_sub_calls as usize,
            limit: Mutex::default(),
            lanes: Mutex::default(),
            wake: Notify::new(),
            driving: watch::channel(false).0,
            log_work: watch::channel(0).0,
            deferred: Mutex::default(),
            concluded: AtomicBool::new(false),
        })
    }

    fn tool_name(&self) -> &str {
        &self.inner.options.name
    }

    fn over_reason(&self) -> Option<String> {
        self.signal.reason().map(|reason| reason.display())
    }

    /// The program-side function of one binding.
    fn binding(self: &Arc<Self>, name: String) -> PtcBindingFunction {
        let run = Arc::downgrade(self);
        Arc::new(move |arguments: Value| {
            let run = run.clone();
            let name = name.clone();
            Box::pin(async move {
                let Some(run) = run.upgrade() else {
                    return Err(format!("run is over; {name} not dispatched"));
                };
                run.call(name, arguments).await
            })
        })
    }

    async fn call(self: Arc<Self>, name: String, arguments: Value) -> Result<PtcResolution, String> {
        let tool = self.tool_name().to_owned();
        // FIXME (original): image-producing tools should declare their program result adaptation.
        let uses_program_image = name == "read_image" || name == "cua";
        if let Some(reason) = self.over_reason() {
            return Err(format!("{tool} run is over ({reason}); {name} not dispatched"));
        }
        // Counted before queuing so repeated failed calls also exhaust the allowance.
        let n = self.attempts.fetch_add(1, Ordering::SeqCst) + 1;
        let max = self.max_sub_calls.load(Ordering::SeqCst);
        if n > max {
            let message =
                tool_call_limit_message(max, n, self.inner.options.config.max_sub_calls_per_minute, &tool);
            let reason = format!("ToolCallLimitExceededError: {message}");
            self.controller.abort(AbortReason::Other(reason.clone()));
            if self.over_reason().as_deref() == Some(reason.as_str()) {
                *self.limit.lock().unwrap() = Some(message.clone());
            }
            return Err(message);
        }
        let (answer, settled) = oneshot::channel();
        let slot = Arc::new(Slot {
            sub_call_id: format!("{}:ptc:{n}", self.exec.call_id),
            name: name.clone(),
            logged: arguments.clone(),
            arguments,
            mode: Mutex::default(),
            parked: Mutex::default(),
            parked_image: AtomicBool::new(false),
            settled: AtomicBool::new(false),
            answer: Mutex::new(Some(answer)),
        });
        self.lanes.lock().unwrap().pending.push_back(slot);
        self.ensure_driver();
        let outcome = settled
            .await
            .unwrap_or_else(|_| Err(format!("{tool} run is over; {name} tool call abandoned")))?;
        // A budget expiry or outer cancel while this call was in flight
        // already aborted the dispatch; stop the program now.
        if let Some(reason) = self.over_reason() {
            return Err(format!("{tool} run is over ({reason}); {name} result discarded"));
        }
        if outcome.is_error {
            return Err(outcome.message);
        }
        if uses_program_image {
            let images: Vec<&Value> = outcome.content.iter().filter(|block| block["type"] == "image").collect();
            if images.len() == 1 {
                return match self.inner.readable_image(&images[0]["attachment"]) {
                    Ok(Some(image)) => Ok(PtcResolution { value: PtcValue::Image(image), inspection: None }),
                    _ => Err("Image storage must expose a readable path in the program filesystem".into()),
                };
            }
            if outcome.image_removed {
                return Err(format!(
                    "Image output was removed by a tool output policy.\n{}",
                    text_content(&outcome.content, "\n")
                ));
            }
            if name == "read_image" || images.len() > 1 {
                return Err("Image-producing tools must return exactly one image".into());
            }
        }
        let is_object = match &outcome.value {
            PtcValue::Json(value) => value.is_object() || value.is_array(),
            _ => true,
        };
        if is_object && outcome.content.iter().all(|block| block["type"] == "text") {
            let inspection = outcome.content.iter().map(|block| block["text"].as_str().unwrap_or_default()).collect::<Vec<_>>().join("\n");
            return Ok(PtcResolution { value: outcome.value, inspection: Some(inspection) });
        }
        Ok(PtcResolution { value: outcome.value, inspection: None })
    }

    /// Start the driver lane unless it runs, and wake it.
    fn ensure_driver(self: &Arc<Self>) {
        let start = {
            let mut lanes = self.lanes.lock().unwrap();
            let start = !lanes.driving;
            if start {
                lanes.driving = true;
                self.driving.send_replace(true);
            }
            start
        };
        if start {
            let run = self.clone();
            tokio::spawn(async move { run.drive().await });
        } else {
            self.wake.notify_one();
        }
    }

    /// The single ordered lane: commit the settled head, else start the next
    /// queued call when its slot is free, else sleep until a body settles or
    /// a call is submitted; stop at quiescence.
    async fn drive(self: Arc<Self>) {
        loop {
            let head = {
                let mut lanes = self.lanes.lock().unwrap();
                if lanes.commit.front().is_some_and(|slot| slot.settled.load(Ordering::SeqCst)) {
                    lanes.commit.pop_front()
                } else {
                    None
                }
            };
            if let Some(slot) = head {
                self.commit(&slot).await;
                // The barrier covers post-execute.
                if *slot.mode.lock().unwrap() == Some(ExecutionMode::Exclusive) {
                    self.lanes.lock().unwrap().exclusive = false;
                }
                continue;
            }
            let next = self.lanes.lock().unwrap().pending.front().cloned();
            if let Some(slot) = next {
                if let Some(reason) = self.over_reason() {
                    self.lanes.lock().unwrap().pending.pop_front();
                    slot.answer(Err(format!("{} run is over ({reason}); {} tool call abandoned", self.tool_name(), slot.name)));
                    continue;
                }
                // Reclassified at start time (fail-closed on registry changes).
                let entry = self.lookup(&slot.name);
                let mode = execution_mode(entry.as_ref(), &slot.arguments);
                let started = {
                    let mut lanes = self.lanes.lock().unwrap();
                    let capacity = !lanes.exclusive
                        && match mode {
                            ExecutionMode::Exclusive => lanes.in_flight == 0,
                            ExecutionMode::Parallel => lanes.in_flight < self.max_parallel,
                        };
                    if capacity {
                        if mode == ExecutionMode::Exclusive {
                            lanes.exclusive = true;
                        }
                        lanes.pending.pop_front();
                        // Joined before start so the commit cursor keeps submission order.
                        lanes.commit.push_back(slot.clone());
                    }
                    capacity
                };
                if started {
                    *slot.mode.lock().unwrap() = Some(mode);
                    self.start(&slot, entry).await;
                    continue;
                }
            }
            {
                let mut lanes = self.lanes.lock().unwrap();
                if lanes.pending.is_empty() && lanes.commit.is_empty() && lanes.in_flight == 0 {
                    lanes.driving = false;
                    self.driving.send_replace(false);
                    return;
                }
            }
            self.wake.notified().await;
        }
    }

    fn lookup(&self, name: &str) -> Option<ToolEntry> {
        self.inner.binding(name, Some(&self.agent.id()), self.tool_step.as_deref())
    }

    /// Ordered stage: the start event, then prepare (pre-execute and
    /// guards); the dispatch it allows is launched to overlap.
    async fn start(self: &Arc<Self>, slot: &Arc<Slot>, entry: Option<ToolEntry>) {
        let _ = self.agent.append(
            "tool/ptc-dispatch-start",
            ptc_dispatch_start_data(&self.exec, &slot.sub_call_id, &slot.name, &slot.logged),
            None,
            false,
        );
        let prepared = self
            .tools
            .prepare(
                ToolCall {
                    agent: self.agent.clone(),
                    parent: Some(self.exec.call_id.clone()),
                    root_call_id: Some(self.exec.root_call_id.clone()),
                    turn: self.turn,
                    step: self.step,
                    call_id: slot.sub_call_id.clone(),
                    name: slot.name.clone(),
                    arguments: slot.arguments.clone(),
                    call_seq: self.call_seq,
                    signal: self.registry_signal.clone(),
                    tool_step: self.tool_step.clone(),
                },
                entry,
                None,
            )
            .await;
        if !prepared.dispatches() {
            slot.parked_image.store(has_image(prepared.staged()), Ordering::SeqCst);
            *slot.parked.lock().unwrap() = Some(prepared);
            slot.settled.store(true, Ordering::SeqCst);
            return;
        }
        self.lanes.lock().unwrap().in_flight += 1;
        let run = self.clone();
        let slot = slot.clone();
        tokio::spawn(async move {
            let dispatched = run.tools.dispatch(prepared).await;
            slot.parked_image.store(has_image(dispatched.staged()), Ordering::SeqCst);
            *slot.parked.lock().unwrap() = Some(dispatched);
            slot.settled.store(true, Ordering::SeqCst);
            run.lanes.lock().unwrap().in_flight -= 1;
            run.wake.notify_one();
        });
    }

    /// Ordered stage: complete (post-execute, finalize, tools/result),
    /// program images or deferred context, the program's value, the settle
    /// event as tracked side work.
    async fn commit(self: &Arc<Self>, slot: &Arc<Slot>) {
        let Some(parked) = slot.parked.lock().unwrap().take() else { return };
        let result = self.tools.complete(parked).await;
        let uses_program_image = slot.name == "read_image" || slot.name == "cua";
        let images: Vec<Value> = result.content.iter().filter(|block| block["type"] == "image").cloned().collect();
        let value = result.value.clone().unwrap_or(Value::Null);
        let mut program_value = None;
        if !uses_program_image && !result.is_error && !images.is_empty() {
            // The ordered lane must not fail: a failed substitution keeps the content in model context.
            let inner = self.inner.clone();
            let mut image = |reference: &Value| inner.readable_image(reference).map(|image| image.map(PtcValue::Image));
            match substitute_program_images(&value, &images, &mut image) {
                Ok(substituted) => program_value = substituted,
                Err(error) => self.inner.ctx.warn(format!("tools: {} result images stay in model context: {error}", slot.name)),
            }
            if program_value.is_none() {
                self.deferred.lock().unwrap().push(crate::plugins::subagent::continuation_messages::create_user_message(
                    result.content.clone(),
                    json!({"kind": "ptc-mode"}),
                ));
            }
        }
        self.deferred.lock().unwrap().extend(result.additional_contexts.iter().cloned());
        if result.concludes_turn && !result.is_error {
            self.concluded.store(true, Ordering::SeqCst);
        }
        let image_removed = slot.parked_image.load(Ordering::SeqCst) && images.is_empty();
        // The program gets its value now; the log listener never delays it.
        slot.answer(Ok(Settled {
            is_error: result.is_error,
            message: result.error.as_ref().map(|error| error.message.clone()).unwrap_or_default(),
            value: program_value.unwrap_or(PtcValue::Json(value)),
            content: result.content.clone(),
            image_removed,
        }));
        self.log_work.send_modify(|count| *count += 1);
        let run = self.clone();
        let slot = slot.clone();
        tokio::spawn(async move {
            let logged = run
                .tools
                .shape_dispatch_log(PtcDispatchLog {
                    exec: run.exec.clone(),
                    sub_call_id: slot.sub_call_id.clone(),
                    name: slot.name.clone(),
                    is_error: result.is_error,
                    content: result.content.clone(),
                })
                .await;
            if let Ok(data) = ptc_dispatch_data(&run.exec, &slot.sub_call_id, &slot.name, &slot.logged, &result, logged) {
                let _ = run.agent.append("tool/ptc-dispatch", data, None, false);
            }
            run.log_work.send_modify(|count| *count -= 1);
        });
        // Backpressure: beyond the pool cap of pending log appends, later
        // sub-calls cannot start.
        let max = self.max_parallel;
        let _ = self.log_work.subscribe().wait_for(|count| *count <= max).await;
    }

    /// Every dispatch settled and committed, and every settle event appended.
    async fn drain(self: &Arc<Self>) {
        self.ensure_driver();
        let _ = self.driving.subscribe().wait_for(|driving| !driving).await;
        let _ = self.log_work.subscribe().wait_for(|count| *count == 0).await;
    }
}

fn has_image(outcome: Option<&ToolOutcome>) -> bool {
    outcome.is_some_and(|outcome| outcome.content.iter().any(|block| block["type"] == "image"))
}

/// `extractTextContent(content, { separator })`.
fn text_content(content: &[Value], separator: &str) -> String {
    content.iter().filter(|block| block["type"] == "text").filter_map(|block| block["text"].as_str()).collect::<Vec<_>>().join(separator)
}
