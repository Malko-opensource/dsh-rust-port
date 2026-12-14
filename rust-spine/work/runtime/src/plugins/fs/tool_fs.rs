//! `@deepseek-ai/dsh-tool-fs` (packages/fs/tool-fs): model-facing `read`,
//! `write`, `edit` and `apply_patch` over `ctx.fs`; `read_image` registers
//! only while an `attachments` service is mounted (`read_image.rs`).
//!
//! Design note (original 841f76d → Rust):
//! - `defineTool` is unrolled per tool: the parameter schema is written as the
//!   JSON the original compiles, arguments are parsed and validated by
//!   [`super::schema`], and `render` / `presentationMeta` produce the
//!   outcome's content and meta.
//! - Provider calls block. The handlers run on the runtime (host) thread, as
//!   the original's tool bodies run on its event loop: every provider call
//!   goes to the blocking pool through [`OffFs`] with owned arguments, and
//!   the host calls (`workingDirectory.ensure`, the `fs/*` events) stay on
//!   the awaiting task, in the original's order (thread policy).
//! - `workingDirectory.ensure(agent)` is the agent's current directory: the
//!   interim working-directory service has no recovery step yet.
use super::diff::{compute_hunk_diffs, diffs_json};
use super::patch;
use super::read_render::{build_window, format_read_output, ReadWindow, READ_MAX_BYTES, READ_MAX_LINE_LENGTH};
use super::sandbox::{remediate_fs_error, EscalationArgs, FsSandboxController};
use super::schema::{checked_arguments, js_trim, ToolFailure};
use super::service::*;
use crate::plugin_host::registries::Signal;
use crate::plugin_host::registries::system_prompt::{PromptSection, SystemPrompt, Text};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::{BoxFuture, Context};
use serde_json::{json, Map, Value};
use std::sync::Arc;

pub const READ_LIMIT: f64 = 2000.0;
pub const STREAM_MIN_SIZE: f64 = 10.0 * 1024.0 * 1024.0;

/// Resolved `Config`.
#[derive(Clone, Debug)]
pub struct ToolFsConfig {
    pub read: bool,
    pub read_image: bool,
    pub write: bool,
    pub edit: bool,
    pub apply_patch: bool,
    pub read_limit: f64,
    pub read_max_line_length: f64,
    pub read_max_bytes: f64,
    pub read_stream_min_size: f64,
}

fn bool_field(config: &Value, key: &str, default: Option<bool>) -> Result<Option<bool>, String> {
    super::search::config_bool(config, key, default)
}

fn number_field(config: &Value, key: &str, default: f64) -> Result<f64, String> {
    super::search::config_number(config, key, default)
}

impl ToolFsConfig {
    pub fn parse(config: &Value) -> Result<Self, String> {
        let config = &super::search::config_object(config)?;
        // Schemastery's field order: read, readImage, write, edit, applyPatch, ...
        let read = bool_field(config, "read", Some(true))?.unwrap_or(true);
        let read_image = bool_field(config, "readImage", Some(true))?.unwrap_or(true);
        let write = bool_field(config, "write", Some(true))?.unwrap_or(true);
        let edit = bool_field(config, "edit", Some(true))?.unwrap_or(true);
        let resolved = Self {
            read,
            read_image,
            write,
            edit,
            apply_patch: bool_field(config, "applyPatch", None)?.unwrap_or(edit),
            read_limit: number_field(config, "readLimit", READ_LIMIT)?,
            read_max_line_length: number_field(config, "readMaxLineLength", READ_MAX_LINE_LENGTH)?,
            read_max_bytes: number_field(config, "readMaxBytes", READ_MAX_BYTES)?,
            read_stream_min_size: number_field(config, "readStreamMinSize", STREAM_MIN_SIZE)?,
        };
        for (name, value) in [
            ("readLimit", resolved.read_limit),
            ("readMaxLineLength", resolved.read_max_line_length),
            ("readMaxBytes", resolved.read_max_bytes),
            ("readStreamMinSize", resolved.read_stream_min_size),
        ] {
            if !value.is_finite() || value.fract() != 0.0 || value < 1.0 {
                return Err(format!("tool-fs: {name} must be a positive integer"));
            }
        }
        Ok(resolved)
    }
}

/// The services one tool call uses.
#[derive(Clone)]
pub(super) struct Env {
    pub ctx: Context,
}

impl Env {
    pub fn fs(&self) -> Result<Arc<FsService>, ToolFailure> {
        self.ctx
            .get::<FsService>("fs")
            .ok_or_else(|| ToolFailure::plain("the fs service is unavailable"))
    }
}

/// `sessionResolveOptions(ctx, exec).cwd`: `ctx.workingDirectory.ensure(exec.agent,
/// exec.signal)`, the Session's current directory once any pending change
/// settled. Its rejection is not an `FsError` in the original, so it is
/// carried as a foreign error and propagates as the thrown value.
pub(super) async fn ensure_cwd(ctx: &Context, call: &ToolInvocation) -> Result<String, FsError> {
    let service = crate::plugin_host::registries::working_directory::working_directory(ctx)
        .ok_or_else(|| FsError::foreign("ctx.workingDirectory is not available", "Error", ""))?;
    service
        .ensure(&call.agent, Some(call.signal.clone()))
        .await
        .map_err(|message| FsError::foreign(message, "Error", ""))
}

pub(super) fn actor(call: &ToolInvocation) -> FsActor {
    FsActor {
        agent: Some(call.agent.clone()),
        call_id: Some(call.call_id.clone()),
        tool_name: Some(call.name.clone()),
    }
}

/// Run blocking provider work on the blocking pool ([`crate::offthread::blocking`]).
/// The job captures plain data and the provider, never host handles.
pub(super) async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    crate::offthread::blocking(work).await
}

/// The fs provider as host-side tool code calls it: each call clones its
/// arguments into one [`blocking`] job and awaits it, so the caller stays on
/// the runtime thread between provider calls and may reach host state there.
#[derive(Clone)]
pub(super) struct OffFs(pub Arc<FsService>);

impl std::ops::Deref for OffFs {
    type Target = FsService;
    fn deref(&self) -> &FsService {
        &self.0
    }
}

impl OffFs {
    /// Run `work` against the provider on the blocking pool.
    pub async fn run<T: Send + 'static>(&self, work: impl FnOnce(&FsService) -> T + Send + 'static) -> T {
        let fs = self.0.clone();
        blocking(move || work(&fs)).await
    }

    pub async fn resolve(&self, path: &str, cwd: Option<&str>, signal: Option<&Signal>) -> Result<FsTarget, FsError> {
        let (path, cwd, signal) = (path.to_owned(), cwd.map(str::to_owned), signal.cloned());
        self.run(move |fs| fs.resolve(&path, cwd.as_deref(), signal.as_ref())).await
    }

    pub async fn stat(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<Option<FsInfo>, FsError> {
        let (target, signal) = (target.clone(), signal.cloned());
        self.run(move |fs| fs.stat(&target, signal.as_ref())).await
    }

    pub async fn lstat(&self, path: &str, cwd: Option<&str>, signal: Option<&Signal>) -> Result<Option<FsPathInfo>, FsError> {
        let (path, cwd, signal) = (path.to_owned(), cwd.map(str::to_owned), signal.cloned());
        self.run(move |fs| fs.lstat(&path, cwd.as_deref(), signal.as_ref())).await
    }

    pub async fn read_text(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<String, FsError> {
        let (target, signal) = (target.clone(), signal.cloned());
        self.run(move |fs| fs.read_text(&target, signal.as_ref())).await
    }

    pub async fn write_text(
        &self,
        target: &FsTarget,
        content: &str,
        expected: Option<&FsWriteIntent>,
        signal: Option<&Signal>,
        policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsWriteOutcome, FsError> {
        let (target, content, expected, signal, policy) =
            (target.clone(), content.to_owned(), expected.cloned(), signal.cloned(), policy.cloned());
        self.run(move |fs| fs.write_text(&target, &content, expected.as_ref(), signal.as_ref(), policy.as_ref()))
            .await
    }

    pub async fn edit_text(
        &self,
        target: &FsTarget,
        edit: &FsEditRequest,
        expected: Option<&FsVersion>,
        signal: Option<&Signal>,
        policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsEditOutcome, FsError> {
        let (target, edit, expected, signal, policy) =
            (target.clone(), edit.clone(), expected.cloned(), signal.cloned(), policy.cloned());
        self.run(move |fs| fs.edit_text(&target, &edit, expected.as_ref(), signal.as_ref(), policy.as_ref()))
            .await
    }
}

fn text_outcome(text: String, meta: Value) -> ToolOutcome {
    ToolOutcome {
        content: vec![json!({"type": "text", "text": text})],
        is_error: false,
        meta: Some(crate::plugins::fs::schema::js_json(meta)),
        ..ToolOutcome::default()
    }
}

/// Register one guidance section `tool:<name>`.
pub(super) fn guidance(ctx: &Context, name: &str, order: &str, text: String) -> Result<(), String> {
    let prompt = ctx
        .get::<SystemPrompt>("systemPrompt")
        .ok_or("the systemPrompt service is unavailable")?;
    prompt.section(
        ctx,
        PromptSection {
            name: format!("tool:{name}"),
            order: crate::plugins::core::section_order(order)?,
            text: Text::Static(text),
            interpolate: false,
        },
    )?;
    Ok(())
}

pub(super) fn register(ctx: &Context, definition: ToolDefinition, handler: Arc<dyn ToolHandler>) -> Result<(), String> {
    let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
    tools.register(ctx, definition, Some(handler))?;
    Ok(())
}

pub(super) fn object_schema(properties: Map<String, Value>, required: &[&str]) -> Value {
    let mut schema = Map::new();
    schema.insert("type".into(), json!("object"));
    schema.insert("properties".into(), Value::Object(properties));
    if !required.is_empty() {
        schema.insert("required".into(), json!(required));
    }
    Value::Object(schema)
}

// --- read ---

struct ReadInput {
    file_path: String,
    offset: f64,
    limit: f64,
}

fn positive_integer(value: Option<&Value>, name: &str, default: f64) -> Result<f64, ToolFailure> {
    match value.and_then(Value::as_f64) {
        None => Ok(default),
        Some(n) if n.is_finite() && n.fract() == 0.0 && n >= 1.0 => Ok(n),
        Some(_) => Err(ToolFailure::arg(format!("{name} must be a positive integer"))),
    }
}

/// `parseReadArgs(args, maxLimit)`.
fn parse_read_args(args: &Value, max_limit: f64) -> Result<ReadInput, ToolFailure> {
    let file_path = args["file_path"].as_str().unwrap_or_default();
    if js_trim(file_path).is_empty() {
        return Err(ToolFailure::arg("file_path must be a non-empty string"));
    }
    let offset = positive_integer(args.get("offset"), "offset", 1.0)?;
    let limit = positive_integer(args.get("limit"), "limit", max_limit)?;
    if limit > max_limit {
        return Err(ToolFailure::arg(format!("limit must be less than or equal to {}", max_limit as u64)));
    }
    Ok(ReadInput {
        file_path: file_path.to_owned(),
        offset,
        limit,
    })
}

/// `resolveRegularReadTarget(ctx, exec, requestedPath)`.
pub(super) async fn resolve_regular_read_target(
    env: &Env,
    fs: &OffFs,
    call: &ToolInvocation,
    requested: &str,
) -> Result<(FsTarget, FsInfo), FsError> {
    let cwd = ensure_cwd(&env.ctx, call).await?;
    let target = fs.resolve(requested, Some(&cwd), Some(&call.signal)).await?;
    let Some(info) = fs.stat(&target, Some(&call.signal)).await? else {
        observed(&env.ctx, &target, &FsObservation::Absent, &actor(call))?;
        return Err(FsError::new(
            format!("cannot read \"{}\": not found", target.display_path),
            FsErrorCode::NotFound,
        ));
    };
    if info.file_type != FileType::File {
        return Err(FsError::new(
            format!("cannot read \"{}\": not a regular file", target.display_path),
            FsErrorCode::NotRegularFile,
        ));
    }
    Ok((target, info))
}

#[derive(Clone)]
struct ReadTool {
    env: Env,
    config: ToolFsConfig,
    parameters: Value,
}

impl ReadTool {
    async fn run(&self, call: &ToolInvocation) -> Result<ToolOutcome, ToolFailure> {
        let args = checked_arguments(&self.parameters, &call.arguments)?;
        let input = parse_read_args(&args, self.config.read_limit)?;
        let fs = OffFs(self.env.fs()?);
        let (target, info) = resolve_regular_read_target(&self.env, &fs, call, &input.file_path).await?;
        let request = ReadWindow {
            offset: input.offset,
            limit: input.limit,
            max_line_length: self.config.read_max_line_length,
            max_bytes: self.config.read_max_bytes,
        };
        let stream = info.size.is_none_or(|size| size as f64 >= self.config.read_stream_min_size);
        let (job_target, signal) = (target.clone(), call.signal.clone());
        let window = fs
            .run(move |fs| {
                let chunks: Box<dyn Iterator<Item = Result<String, FsError>>> = if stream {
                    fs.stream_text(&job_target, Some(&signal))?
                } else {
                    Box::new(std::iter::once(fs.read_text(&job_target, Some(&signal))))
                };
                build_window(chunks, &request, &job_target.display_path)
            })
            .await?;
        let path = fs.process_path(&target);
        observed(&self.env.ctx, &target, &FsObservation::Present(info.version), &actor(call))?;
        // output.render: recompute the byte cap from the value, as the original does.
        let offset = input.offset as u64;
        let end = window.lines.last().map_or(offset.saturating_sub(1), |line| line.number);
        let truncated = (window.lines.len() as f64) < input.limit && end < window.total_lines;
        let text = format_read_output(&path, offset, &window.lines, window.total_lines, truncated);
        let mut meta = json!({
            "path": path,
            "offset": offset,
            "lines": window.lines.iter().map(|line| json!({"number": line.number, "text": line.text_string()})).collect::<Vec<_>>(),
            "totalLines": window.total_lines,
        });
        let wire = crate::wire::WireText(path.encode_utf16().collect());
        if let Some(lang) = crate::read_tool::lang_from_path(&wire) {
            meta["lang"] = json!(lang);
        }
        Ok(text_outcome(text, meta))
    }
}

impl ToolHandler for ReadTool {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("read_missing")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = self.clone();
        Box::pin(async move { tool.run(&call).await.unwrap_or_else(|failure| failure.outcome()) })
    }
}

fn apply_read_tool(ctx: &Context, config: &ToolFsConfig) -> Result<(), String> {
    let mut properties = Map::new();
    properties.insert("file_path".into(), json!({"type": "string", "description": "Path to read, resolved by the filesystem backend."}));
    properties.insert("offset".into(), json!({"type": "number", "description": "1-based first line to return. Defaults to 1."}));
    properties.insert(
        "limit".into(),
        json!({"type": "number", "description": format!("Maximum number of lines to return. Defaults to {}.", config.read_limit as u64)}),
    );
    let parameters = object_schema(properties, &["file_path"]);
    let tool = ReadTool {
        env: Env { ctx: ctx.clone() },
        config: config.clone(),
        parameters: parameters.clone(),
    };
    register(
        ctx,
        ToolDefinition {
            name: "read".into(),
            description: "Read a UTF-8 text file and return line-numbered content.".into(),
            parameters,
            defer_loading: false,
        },
        Arc::new(tool),
    )?;
    guidance(
        ctx,
        "read",
        "TOOL_READ",
        "Use the read tool — not shell commands like cat, sed, head, or tail — to inspect text files. Use offset and limit to read a line range or continue a large file.".into(),
    )
}

// --- write / edit ---

/// `mutationResult(ctx, target, outcome, exec)`: observation plus canonical path.
fn mutation_path(env: &Env, fs: &FsService, target: &FsTarget, version: &FsVersion, call: &ToolInvocation) -> Result<String, ToolFailure> {
    observed(&env.ctx, target, &FsObservation::Present(version.clone()), &actor(call))?;
    Ok(fs.process_path(target))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mutation {
    Write,
    Edit,
}

struct MutationTool {
    env: Env,
    kind: Mutation,
    parameters: Value,
    sandbox: Arc<FsSandboxController>,
}

impl MutationTool {
    async fn run(self: Arc<Self>, call: ToolInvocation) -> Result<ToolOutcome, ToolFailure> {
        let args = checked_arguments(&self.parameters, &call.arguments)?;
        let file_path = args["file_path"].as_str().unwrap_or_default().to_owned();
        if js_trim(&file_path).is_empty() {
            return Err(ToolFailure::arg("file_path must be a non-empty string"));
        }
        let edit = if self.kind == Mutation::Edit {
            let old_string = args["old_string"].as_str().unwrap_or_default();
            let new_string = args["new_string"].as_str().unwrap_or_default();
            if old_string.is_empty() {
                return Err(ToolFailure::arg("old_string must be a non-empty string"));
            }
            if old_string == new_string {
                return Err(ToolFailure::arg("old_string and new_string must differ"));
            }
            Some(FsEditRequest {
                old_string: old_string.to_owned(),
                new_string: new_string.to_owned(),
                replace_all: args.get("replace_all").and_then(Value::as_bool).unwrap_or(false),
            })
        } else {
            None
        };
        let name = if self.kind == Mutation::Write { "write" } else { "edit" };
        let policy = self
            .sandbox
            .resolve_policy(name, &EscalationArgs::from_args(&args), &call.agent, &call.call_id, &call.signal)
            .await?;
        self.mutate(&call, &args, &file_path, edit, policy).await
    }

    async fn mutate(
        &self,
        call: &ToolInvocation,
        args: &Value,
        file_path: &str,
        edit: Option<FsEditRequest>,
        policy: Option<SandboxExecutionPolicy>,
    ) -> Result<ToolOutcome, ToolFailure> {
        let fs = OffFs(self.env.fs()?);
        let cwd = ensure_cwd(&self.env.ctx, call).await?;
        let target = fs.resolve(file_path, Some(&cwd), Some(&call.signal)).await?;
        let exec = actor(call);
        let failed = |error: FsError| -> ToolFailure {
            remediate_fs_error(self.sandbox.map_error(error, policy.as_ref()), &target.display_path).into()
        };
        match edit {
            None => {
                let content = args["content"].as_str().unwrap_or_default();
                let intent = write_intent(&self.env.ctx, &target, &exec, None).await?;
                let outcome = fs
                    .write_text(&target, content, intent.as_ref(), Some(&call.signal), policy.as_ref())
                    .await
                    .map_err(failed)?;
                let path = mutation_path(&self.env, &fs, &target, &outcome.version, call)?;
                let text = format!(
                    "<path>{path}</path>\n<type>file</type>\n<content>\n{} file\n</content>",
                    if outcome.operation == WriteOperation::Create { "Created" } else { "Updated" }
                );
                let diffs = match &outcome.before {
                    None => json!([]),
                    Some(before) => diffs_json(&compute_hunk_diffs(&path, before, &outcome.after)),
                };
                Ok(text_outcome(
                    text,
                    json!({"operation": outcome.operation.as_str(), "path": path, "diffs": diffs}),
                ))
            }
            Some(edit) => {
                let outcome = match edit_intent(&self.env.ctx, &target, &exec).await {
                    Ok(intent) => fs.edit_text(&target, &edit, intent.as_ref(), Some(&call.signal), policy.as_ref()).await,
                    Err(error) => Err(error),
                };
                let outcome = outcome.map_err(failed)?;
                let path = mutation_path(&self.env, &fs, &target, &outcome.version, call)?;
                let text = if edit.replace_all {
                    format!("The file {path} has been updated. All occurrences were successfully replaced.")
                } else {
                    format!("The file {path} has been updated successfully.")
                };
                Ok(text_outcome(
                    text,
                    json!({"path": path, "diffs": diffs_json(&compute_hunk_diffs(&path, &outcome.before, &outcome.after))}),
                ))
            }
        }
    }
}

struct Shared<T>(Arc<T>);

impl ToolHandler for Shared<MutationTool> {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema(match self.0.kind {
            Mutation::Write => "write",
            Mutation::Edit => "edit",
        })
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = self.0.clone();
        Box::pin(async move { tool.run(call).await.unwrap_or_else(|failure| failure.outcome()) })
    }
}

fn apply_write_tool(ctx: &Context, sandbox: &Arc<FsSandboxController>, with_edit: bool) -> Result<(), String> {
    let mut properties = Map::new();
    properties.insert(
        "file_path".into(),
        json!({"type": "string", "description": "Path to write, resolved by the filesystem backend. Provide `file_path` before `content` in the arguments."}),
    );
    properties.insert("content".into(), json!({"type": "string", "description": "Full UTF-8 text content to write."}));
    sandbox.extend_schema(&mut properties);
    let parameters = object_schema(properties, &["file_path", "content"]);
    let tool = MutationTool {
        env: Env { ctx: ctx.clone() },
        kind: Mutation::Write,
        parameters: parameters.clone(),
        sandbox: sandbox.clone(),
    };
    register(
        ctx,
        ToolDefinition {
            name: "write".into(),
            description: "Create or fully replace a UTF-8 text file.".into(),
            parameters,
            defer_loading: false,
        },
        Arc::new(Shared(Arc::new(tool))),
    )?;
    guidance(
        ctx,
        "write",
        "TOOL_WRITE",
        format!(
            "Read an existing file before overwriting it with write{}.",
            if with_edit { " and prefer edit for targeted changes" } else { "" }
        ),
    )
}

fn apply_edit_tool(ctx: &Context, sandbox: &Arc<FsSandboxController>) -> Result<(), String> {
    let mut properties = Map::new();
    properties.insert(
        "file_path".into(),
        json!({"type": "string", "description": "Path to edit, resolved by the filesystem backend. Provide `file_path` before `old_string` and `new_string` in the arguments."}),
    );
    properties.insert("old_string".into(), json!({"type": "string", "description": "Literal text to replace."}));
    properties.insert(
        "new_string".into(),
        json!({"type": "string", "description": "Literal replacement text. Use an empty string to delete the match."}),
    );
    properties.insert(
        "replace_all".into(),
        json!({"type": "boolean", "description": "Replace all matches. Defaults to false; when false, old_string must appear exactly once."}),
    );
    sandbox.extend_schema(&mut properties);
    let parameters = object_schema(properties, &["file_path", "old_string", "new_string"]);
    let tool = MutationTool {
        env: Env { ctx: ctx.clone() },
        kind: Mutation::Edit,
        parameters: parameters.clone(),
        sandbox: sandbox.clone(),
    };
    register(
        ctx,
        ToolDefinition {
            name: "edit".into(),
            description: "Edit an existing UTF-8 text file by replacing literal text.".into(),
            parameters,
            defer_loading: false,
        },
        Arc::new(Shared(Arc::new(tool))),
    )?;
    guidance(
        ctx,
        "edit",
        "TOOL_EDIT",
        "Read a file before editing it unless you just created or edited it in this session.".into(),
    )
}

// --- apply_patch ---

struct PatchTool {
    env: Env,
    parameters: Value,
    sandbox: Arc<FsSandboxController>,
}

impl PatchTool {
    async fn run(self: Arc<Self>, call: ToolInvocation) -> Result<ToolOutcome, ToolFailure> {
        let args = checked_arguments(&self.parameters, &call.arguments)?;
        let policy = self
            .sandbox
            .resolve_policy("apply_patch", &EscalationArgs::from_args(&args), &call.agent, &call.call_id, &call.signal)
            .await?;
        let input = args["input"].as_str().unwrap_or_default();
        let fs = OffFs(self.env.fs()?);
        let report = patch::execute_patch(&self.env, &fs, &self.sandbox, &call, input, policy.as_ref()).await?;
        let value = patch::patch_tool_value(report)?;
        Ok(text_outcome(patch::render_patch(&value), patch::presentation_meta(&value)))
    }
}

impl ToolHandler for Shared<PatchTool> {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("apply_patch")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = self.0.clone();
        Box::pin(async move { tool.run(call).await.unwrap_or_else(|failure| failure.outcome()) })
    }
}

fn apply_patch_tool(ctx: &Context, sandbox: &Arc<FsSandboxController>) -> Result<(), String> {
    let mut properties = Map::new();
    properties.insert(
        "input".into(),
        json!({"type": "string", "description": "Patch text: start with *** Begin Patch and end with *** End Patch. Use *** Add File: path with + lines; *** Update File: path, optionally followed by *** Move to: path, with @@ or @@ context and space-prefixed context, + added, or - removed lines; *** End of File anchors the last hunk to the file end. Use *** Delete File: path to delete. Paths are relative to the Session working directory."}),
    );
    sandbox.extend_schema(&mut properties);
    let parameters = object_schema(properties, &["input"]);
    let tool = PatchTool {
        env: Env { ctx: ctx.clone() },
        parameters: parameters.clone(),
        sandbox: sandbox.clone(),
    };
    register(
        ctx,
        ToolDefinition {
            name: "apply_patch".into(),
            description: "Create, update, delete, or move UTF-8 text files with one patch; prefer it over multiple edit calls when a change spans several files or separated regions.".into(),
            parameters,
            defer_loading: false,
        },
        Arc::new(Shared(Arc::new(tool))),
    )?;
    guidance(
        ctx,
        "apply_patch",
        "TOOL_APPLY_PATCH",
        "Prefer apply_patch over separate edit calls for changes across files or separated regions. Give every hunk enough surrounding context lines to match one place in the current file. The whole patch is checked first (syntax, hunk matching, missing files) and a rejected patch changes nothing; once applying starts, operations run in order, stop at the first failure, and are not rolled back, so re-read affected files before retrying when needed.".into(),
    )
}

/// `apply(ctx, config)`.
pub fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    let resolved = ToolFsConfig::parse(&config)?;
    if resolved.read {
        apply_read_tool(ctx, &resolved)?;
    }
    // read_image is composition-conditional: without a mounted attachment
    // store the tool never registers (`ctx.inject(['attachments'], …)`).
    if resolved.read_image {
        super::read_image::mount(ctx)?;
    }
    if resolved.write || resolved.edit || resolved.apply_patch {
        let fs = ctx.get::<FsService>("fs").ok_or("the fs service is unavailable")?;
        let sandbox = Arc::new(FsSandboxController::new(ctx, &fs)?);
        if resolved.write {
            apply_write_tool(ctx, &sandbox, resolved.edit)?;
        }
        if resolved.edit {
            apply_edit_tool(ctx, &sandbox)?;
        }
        if resolved.apply_patch {
            apply_patch_tool(ctx, &sandbox)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_defaults_and_checks() {
        let config = ToolFsConfig::parse(&json!({"edit": false})).unwrap();
        assert!(!config.apply_patch && config.read && config.write);
        assert_eq!(config.read_limit, 2000.0);
        assert_eq!(
            ToolFsConfig::parse(&json!({"readLimit": 0})).unwrap_err(),
            "tool-fs: readLimit must be a positive integer"
        );
        assert!(ToolFsConfig::parse(&json!({"edit": false, "applyPatch": true})).unwrap().apply_patch);
    }

    #[test]
    fn read_args_follow_the_original_checks() {
        let err = |args: Value| parse_read_args(&args, 2000.0).err().unwrap().message;
        assert_eq!(err(json!({"file_path": "  "})), "invalid arguments: file_path must be a non-empty string");
        assert_eq!(err(json!({"file_path": "a", "offset": 0})), "invalid arguments: offset must be a positive integer");
        assert_eq!(err(json!({"file_path": "a", "limit": 1.5})), "invalid arguments: limit must be a positive integer");
        assert_eq!(err(json!({"file_path": "a", "limit": 2001})), "invalid arguments: limit must be less than or equal to 2000");
    }
}
