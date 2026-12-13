//! `@deepseek-ai/dsh-tool-str-replace-editor`
//! (packages/fs/tool-str-replace-editor): the model-facing
//! `str_replace_editor` tool (`view`, `create`, `str_replace`, `insert`) over
//! `ctx.fs`. `presentCall` (the UI call card) has no slot in the port's tools
//! registry.
use super::schema::{checked_arguments, js_number, js_trim, ToolFailure};
use super::search::{config_number, js_string};
use super::service::*;
use super::tool_fs::{actor, object_schema, register, OffFs};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::permissions::sandbox::sandbox_denial_marker;
use crate::plugins::permissions::sandbox_policy::SandboxPolicyService;
use serde_json::{json, Map, Value};
use std::sync::Arc;

const TRUNCATED_MESSAGE: &str = "<response clipped><NOTE>To save on context only part of this file has been shown to you. You should retry this tool after you have searched inside the file with `grep -n` in order to find the line numbers of what you are looking for.</NOTE>";

pub const DEFAULT_DESCRIPTION: &str = "Custom editing tool for viewing, creating and editing files
* State is persistent across command calls and discussions with the user
* If `path` is a file, `view` displays the result of applying `cat -n`. If `path` is a directory, `view` lists non-hidden files and directories up to 2 levels deep
* The `create` command cannot be used if the specified `path` already exists as a file
* If a `command` generates a long output, it will be truncated and marked with `<response clipped>`
* A null placeholder for a parameter unused by the selected command is treated as omitted. Required parameters still need values; omit `str_replace.new_str` rather than setting it to null when deleting a match

Notes for using the `str_replace` command:
* The `old_str` parameter should match EXACTLY one or more consecutive lines from the original file. Be mindful of whitespaces!
* If the `old_str` parameter is not unique in the file, the replacement will not be performed. Make sure to include enough context in `old_str` to make it unique
* The `new_str` parameter should contain the edited lines that should replace the `old_str`";

/// `truncateWithoutSplittingSurrogatePair(text, maxChars)` + clip marker.
fn maybe_truncate(content: &str, max: usize) -> String {
    let units: Vec<u16> = content.encode_utf16().collect();
    if units.len() <= max {
        return content.to_owned();
    }
    let mut capped = &units[..max];
    if capped.last().is_some_and(|u| (0xD800..=0xDBFF).contains(u)) {
        capped = &capped[..max - 1];
    }
    format!("{}{TRUNCATED_MESSAGE}", String::from_utf16_lossy(capped))
}

/// `String.prototype.split('\n').length` and pieces.
fn split_lines(text: &str) -> Vec<&str> {
    text.split('\n').collect()
}

/// `MutationPolicy`.
struct MutationPolicy {
    policy: Option<Arc<SandboxPolicyService>>,
}

impl MutationPolicy {
    fn new(ctx: &Context, fs: &FsService) -> Result<Self, String> {
        let confines = fs.sandbox_mode().is_some();
        let policy = if confines { ctx.get::<SandboxPolicyService>("sandboxPolicy") } else { None };
        if confines && policy.is_none() {
            return Err("tool-str-replace-editor: the mounted filesystem confines but ctx.sandboxPolicy is missing".into());
        }
        Ok(Self { policy })
    }

    fn resolve(&self, call: &ToolInvocation) -> Result<Option<SandboxExecutionPolicy>, ToolFailure> {
        match &self.policy {
            None => Ok(None),
            Some(policy) => Ok(Some(policy.resolve(Some(&call.agent), None)?)),
        }
    }

    fn map_error(&self, error: FsError, policy: Option<&SandboxExecutionPolicy>) -> FsError {
        if error.code != FsErrorCode::SandboxDenied {
            return error;
        }
        let marker = match policy {
            Some(policy) => sandbox_denial_marker(policy.mode),
            None => "[sandbox: file access denied under undefined mode]".to_owned(),
        };
        FsError::new(marker, FsErrorCode::SandboxDenied)
    }
}

async fn resolve_target(fs: &OffFs, path: &str, call: &ToolInvocation) -> Result<FsTarget, ToolFailure> {
    if js_trim(path).is_empty() {
        return Err(ToolFailure::arg("path must be a non-empty string"));
    }
    if !super::paths::is_absolute(path) {
        return Err(ToolFailure::arg(format!(
            "The path {path} is not an absolute path, it should start with `/`. Maybe you meant /{path}?"
        )));
    }
    Ok(fs.resolve(path, None, Some(&call.signal)).await?)
}

async fn stat_existing(
    ctx: &Context,
    fs: &OffFs,
    target: &FsTarget,
    command: &str,
    call: &ToolInvocation,
) -> Result<FsInfo, ToolFailure> {
    let Some(info) = fs.stat(target, Some(&call.signal)).await? else {
        observed(ctx, target, &FsObservation::Absent, &actor(call))?;
        return Err(FsError::new(
            format!("The path {} does not exist. Please provide a valid path.", target.display_path),
            FsErrorCode::NotFound,
        )
        .into());
    };
    if info.file_type == FileType::Directory && command != "view" {
        return Err(FsError::new(
            format!(
                "The path {} is a directory and only the `view` command can be used on directories",
                target.display_path
            ),
            FsErrorCode::NotRegularFile,
        )
        .into());
    }
    Ok(info)
}

fn required_for_command<'a>(value: Option<&'a str>, parameter: &str, command: &str, allow_empty: bool) -> Result<&'a str, ToolFailure> {
    let Some(value) = value else {
        return Err(ToolFailure::arg(format!("Parameter `{parameter}` is required for command: {command}")));
    };
    if !allow_empty && value.is_empty() {
        return Err(ToolFailure::arg(format!("Parameter `{parameter}` is empty for command: {command}")));
    }
    Ok(value)
}

/// `formatFileView(path, content, maxOutputChars, viewRange?)`.
fn format_file_view(path: &str, content: &str, max: usize, view_range: Option<&[f64]>) -> Result<String, ToolFailure> {
    let all = split_lines(content);
    let mut lines: &[&str] = &all;
    let mut initial = 1.0;
    let mut prompt = format!(
        "Here's the content of {path} with line numbers (which has a total of {} lines)",
        all.len()
    );
    if let Some(range) = view_range {
        if range.len() != 2 || !range.iter().all(|n| n.is_finite() && n.fract() == 0.0) {
            return Err(ToolFailure::arg("Invalid `view_range`. It should be a list of two integers."));
        }
        let joined = range.iter().map(|n| js_number(*n)).collect::<Vec<_>>().join(", ");
        let (first, last) = (range[0], range[1]);
        let count = all.len() as f64;
        initial = first;
        if first < 1.0 || first > count {
            return Err(ToolFailure::arg(format!(
                "Invalid `view_range`: [{joined}]. Its first element `{}` should be within the range of lines of the file: [1, {}]",
                js_number(first),
                all.len()
            )));
        }
        if last > count {
            return Err(ToolFailure::arg(format!(
                "Invalid `view_range`: [{joined}]. Its second element `{}` should be smaller than the number of lines in the file: `{}`",
                js_number(last),
                all.len()
            )));
        }
        if last != -1.0 && last < first {
            return Err(ToolFailure::arg(format!(
                "Invalid `view_range`: [{joined}]. Its second element `{}` should be larger or equal than its first `{}`",
                js_number(last),
                js_number(first)
            )));
        }
        let start = first as usize - 1;
        lines = if last == -1.0 {
            &all[start..]
        } else {
            // `slice(initial - 1, final)`; a negative end counts from the end.
            let end = if last < 0.0 {
                (all.len() as f64 + last).max(0.0) as usize
            } else {
                last as usize
            };
            if end <= start {
                &[]
            } else {
                &all[start..end]
            }
        };
        prompt.push_str(&format!(" with view_range=[{}, {}]", js_number(first), js_number(last)));
    }
    let numbered: Vec<String> = lines
        .iter()
        .enumerate()
        .map(|(index, line)| format!("{:>6}  {line}", js_number(initial + index as f64)))
        .collect();
    Ok(maybe_truncate(&format!("{prompt}:\n{}\n", numbered.join("\n")), max))
}

fn utf16_cmp(left: &str, right: &str) -> std::cmp::Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

/// The listing walks the provider only, so it runs as one blocking job.
async fn list_directory(fs: &OffFs, target: &FsTarget, max: usize, call: &ToolInvocation) -> Result<String, ToolFailure> {
    fn visit(fs: &FsService, dir: &FsTarget, depth: u32, signal: &Signal, rows: &mut Vec<String>) -> Result<(), FsError> {
        for entry in fs.list_dir(dir, Some(signal))? {
            if entry.name.starts_with('.') || entry.name == "node_modules" || entry.name == "__pycache__" {
                continue;
            }
            let kind = match entry.file_type {
                FileType::Directory => 'd',
                FileType::File => 'f',
                _ => '?',
            };
            rows.push(format!("{kind}\t{}", entry.target.display_path));
            if entry.file_type == FileType::Directory && depth < 2 {
                visit(fs, &entry.target, depth + 1, signal, rows)?;
            }
        }
        Ok(())
    }
    let (root, signal) = (target.clone(), call.signal.clone());
    let mut rows = fs
        .run(move |fs| {
            let mut rows = vec![format!("d\t{}", root.display_path)];
            visit(fs, &root, 1, &signal, &mut rows).map(|()| rows)
        })
        .await?;
    rows.sort_by(|left, right| {
        let l = &left[left.find('\t').map_or(0, |i| i + 1)..];
        let r = &right[right.find('\t').map_or(0, |i| i + 1)..];
        utf16_cmp(l, r)
    });
    let listing = maybe_truncate(&format!("{}\n", rows.join("\n")), max);
    Ok(format!(
        "Here're the files and directories up to 2 levels deep in {}, excluding hidden items, node_modules, and Python cache directories:\n{listing}\n",
        target.display_path
    ))
}

struct Editor {
    ctx: Context,
    max_output_chars: usize,
    policy: MutationPolicy,
    parameters: Value,
}

/// `args.x ?? undefined` for an optional string.
fn opt_str<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

impl Editor {
    fn fs(&self) -> Result<OffFs, ToolFailure> {
        self.ctx
            .get::<FsService>("fs")
            .map(OffFs)
            .ok_or_else(|| ToolFailure::plain("the fs service is unavailable"))
    }

    async fn run(&self, call: &ToolInvocation) -> Result<ToolOutcome, ToolFailure> {
        let args = checked_arguments(&self.parameters, &call.arguments)?;
        let path = args["path"].as_str().unwrap_or_default();
        let text = match args["command"].as_str().unwrap_or_default() {
            "view" => {
                let range: Option<Vec<f64>> = args
                    .get("view_range")
                    .and_then(Value::as_array)
                    .map(|items| items.iter().map(|n| n.as_f64().unwrap_or(f64::NAN)).collect());
                self.view(path, range.as_deref(), call).await?
            }
            "create" => self.create(path, opt_str(&args, "file_text"), call).await?,
            "str_replace" => {
                let new_str = match args.get("new_str") {
                    Some(Value::Null) => {
                        return Err(ToolFailure::arg(
                            "Parameter `new_str` must be omitted or contain a string for command: str_replace",
                        ))
                    }
                    other => other.and_then(Value::as_str),
                };
                self.replace(path, opt_str(&args, "old_str"), new_str, call).await?
            }
            _ => {
                let line = args.get("insert_line").and_then(Value::as_f64);
                self.insert(path, line, opt_str(&args, "new_str"), call).await?
            }
        };
        Ok(ToolOutcome {
            content: vec![json!({"type": "text", "text": text})],
            is_error: false,
            meta: None,
            ..ToolOutcome::default()
        })
    }

    async fn view(&self, path: &str, range: Option<&[f64]>, call: &ToolInvocation) -> Result<String, ToolFailure> {
        let fs = self.fs()?;
        let target = resolve_target(&fs, path, call).await?;
        let info = stat_existing(&self.ctx, &fs, &target, "view", call).await?;
        if info.file_type == FileType::Directory {
            if range.is_some() {
                return Err(ToolFailure::arg(
                    "The `view_range` parameter is not allowed when `path` points to a directory.",
                ));
            }
            return list_directory(&fs, &target, self.max_output_chars, call).await;
        }
        if info.file_type != FileType::File {
            return Err(FsError::new(
                format!("cannot view \"{}\": not a regular file or directory", target.display_path),
                FsErrorCode::NotRegularFile,
            )
            .into());
        }
        let content = fs.read_text(&target, Some(&call.signal)).await?;
        observed(&self.ctx, &target, &FsObservation::Present(info.version), &actor(call))?;
        format_file_view(&target.display_path, &content, self.max_output_chars, range)
    }

    async fn create(&self, path: &str, file_text: Option<&str>, call: &ToolInvocation) -> Result<String, ToolFailure> {
        let content = required_for_command(file_text, "file_text", "create", true)?;
        let policy = self.policy.resolve(call)?;
        let fs = self.fs()?;
        let target = resolve_target(&fs, path, call).await?;
        let already_exists = || {
            FsError::new(
                format!(
                    "File already exists at: {}. Cannot overwrite files using command `create`.",
                    target.display_path
                ),
                FsErrorCode::AlreadyExists,
            )
        };
        if fs.stat(&target, Some(&call.signal)).await?.is_some() {
            return Err(already_exists().into());
        }
        let intent = write_intent(&self.ctx, &target, &actor(call), Some(FsWriteIntent::CreateIfAbsent)).await?;
        let outcome = fs
            .write_text(&target, content, intent.as_ref(), Some(&call.signal), policy.as_ref())
            .await
            .map_err(|error| {
                if error.code == FsErrorCode::NotObserved {
                    already_exists()
                } else {
                    self.policy.map_error(error, policy.as_ref())
                }
            })?;
        observed(&self.ctx, &target, &FsObservation::Present(outcome.version), &actor(call))?;
        Ok(format!("New file created successfully at: {}", target.display_path))
    }

    async fn replace(&self, path: &str, old_str: Option<&str>, new_str: Option<&str>, call: &ToolInvocation) -> Result<String, ToolFailure> {
        let policy = self.policy.resolve(call)?;
        let fs = self.fs()?;
        let target = resolve_target(&fs, path, call).await?;
        let intent = edit_intent(&self.ctx, &target, &actor(call)).await?;
        let old = required_for_command(old_str, "old_str", "str_replace", false)?;
        let new = new_str.unwrap_or("");
        let info = stat_existing(&self.ctx, &fs, &target, "str_replace", call).await?;
        if info.file_type != FileType::File {
            return Err(FsError::new(
                format!("cannot edit \"{}\": not a regular file", target.display_path),
                FsErrorCode::NotRegularFile,
            )
            .into());
        }
        let before = fs.read_text(&target, Some(&call.signal)).await?;
        let offsets: Vec<usize> = before.match_indices(old).map(|(offset, _)| offset).collect();
        let Some(&offset) = offsets.first() else {
            return Err(FsError::new(
                format!(
                    "No replacement was performed, old_str `{old}` did not appear verbatim in {}.",
                    target.display_path
                ),
                FsErrorCode::EditNotFound,
            )
            .into());
        };
        if offsets.len() > 1 {
            // One cursor over the text: offsets ascend.
            let (mut cursor, mut line) = (0usize, 1usize);
            let lines: Vec<String> = offsets
                .iter()
                .map(|&at| {
                    line += before[cursor..at].matches('\n').count();
                    cursor = at;
                    line.to_string()
                })
                .collect();
            return Err(FsError::new(
                format!(
                    "No replacement was performed. Multiple occurrences of old_str `{old}` in lines [{}]. Please ensure it is unique",
                    lines.join(", ")
                ),
                FsErrorCode::AmbiguousEdit,
            )
            .into());
        }
        let after = format!("{}{new}{}", &before[..offset], &before[offset + old.len()..]);
        let expected = FsWriteIntent::ReplaceIfVersion(intent.unwrap_or(info.version));
        let outcome = fs
            .write_text(&target, &after, Some(&expected), Some(&call.signal), policy.as_ref())
            .await
            .map_err(|error| self.policy.map_error(error, policy.as_ref()))?;
        observed(&self.ctx, &target, &FsObservation::Present(outcome.version), &actor(call))?;
        Ok(format!("The file {} has been edited successfully.", target.display_path))
    }

    async fn insert(&self, path: &str, insert_line: Option<f64>, new_str: Option<&str>, call: &ToolInvocation) -> Result<String, ToolFailure> {
        let Some(insert_line) = insert_line else {
            return Err(ToolFailure::arg("Parameter `insert_line` is required for command: insert"));
        };
        let value = required_for_command(new_str, "new_str", "insert", true)?;
        let policy = self.policy.resolve(call)?;
        let fs = self.fs()?;
        let target = resolve_target(&fs, path, call).await?;
        let intent = edit_intent(&self.ctx, &target, &actor(call)).await?;
        let info = stat_existing(&self.ctx, &fs, &target, "insert", call).await?;
        if info.file_type != FileType::File {
            return Err(FsError::new(
                format!("cannot insert into \"{}\": not a regular file", target.display_path),
                FsErrorCode::NotRegularFile,
            )
            .into());
        }
        let before = fs.read_text(&target, Some(&call.signal)).await?;
        let lines = split_lines(&before);
        if !insert_line.is_finite() || insert_line.fract() != 0.0 || insert_line < 0.0 || insert_line > lines.len() as f64 {
            return Err(ToolFailure::arg(format!(
                "Invalid `insert_line` parameter: {}. It should be within the range of lines of the file: [0, {}]",
                js_number(insert_line),
                lines.len()
            )));
        }
        let at = insert_line as usize;
        let mut joined: Vec<&str> = lines[..at].to_vec();
        joined.extend(value.split('\n'));
        joined.extend_from_slice(&lines[at..]);
        let after = joined.join("\n");
        let expected = FsWriteIntent::ReplaceIfVersion(intent.unwrap_or(info.version));
        let outcome = fs
            .write_text(&target, &after, Some(&expected), Some(&call.signal), policy.as_ref())
            .await
            .map_err(|error| self.policy.map_error(error, policy.as_ref()))?;
        observed(&self.ctx, &target, &FsObservation::Present(outcome.version), &actor(call))?;
        Ok(format!("The file {} has been edited successfully.", target.display_path))
    }
}

struct Handler(Arc<Editor>);

impl ToolHandler for Handler {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let editor = self.0.clone();
        Box::pin(async move { editor.run(&call).await.unwrap_or_else(|f| f.outcome()) })
    }
}

fn nullable(kind: Value, description: &str) -> Value {
    json!({"oneOf": [kind, {"type": "null"}], "description": description})
}

/// `parameters` of the tool, as `parameterSchemaSpecToJsonSchema` compiles them.
pub fn parameters() -> Value {
    let mut properties = Map::new();
    properties.insert(
        "command".into(),
        json!({"type": "string", "description": "The commands to run. Allowed options are: `view`, `create`, `str_replace`, `insert`.", "enum": ["view", "create", "str_replace", "insert"]}),
    );
    properties.insert(
        "path".into(),
        json!({"type": "string", "description": "Absolute path to file or directory, e.g. `/repo/file.py` or `/repo`."}),
    );
    properties.insert("file_text".into(), nullable(json!({"type": "string"}), "Required string parameter of `create` command, with the content of the file to be created. A null placeholder is treated as omitted by commands that do not use this parameter."));
    properties.insert("insert_line".into(), nullable(json!({"type": "integer"}), "Required integer parameter of `insert` command. The `new_str` will be inserted AFTER the line `insert_line` of `path`. A null placeholder is treated as omitted by commands that do not use this parameter."));
    properties.insert("new_str".into(), nullable(json!({"type": "string"}), "Optional string parameter of `str_replace` command containing the new string (if omitted, no string will be added). Required string parameter of `insert` command containing the string to insert. A null placeholder is accepted only by commands that do not use this parameter."));
    properties.insert("old_str".into(), nullable(json!({"type": "string"}), "Required string parameter of `str_replace` command containing the string in `path` to replace. A null placeholder is treated as omitted by commands that do not use this parameter."));
    properties.insert("view_range".into(), nullable(json!({"type": "array", "items": {"type": "integer"}}), "Optional parameter of `view` command when `path` points to a file. If omitted or null, the full file is shown. If provided, the file will be shown in the indicated line number range, e.g. [11, 12] will show lines 11 and 12. Indexing at 1 to start. Setting `[start_line, -1]` shows all lines from `start_line` to the end of the file."));
    object_schema(properties, &["command", "path"])
}

/// `apply(ctx, config)`.
pub fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    let config = super::search::config_object(&config)?;
    let max_output_chars = config_number(&config, "maxOutputChars", 16_000.0)?;
    let description = match config.get("description") {
        None | Some(Value::Null) => DEFAULT_DESCRIPTION.to_owned(),
        Some(Value::String(text)) => text.clone(),
        Some(other) => return Err(format!("$.description expected string but got {}", js_string(other))),
    };
    if !(max_output_chars.is_finite()
        && max_output_chars.fract() == 0.0
        && max_output_chars.abs() <= 9_007_199_254_740_991.0
        && max_output_chars > 0.0)
    {
        return Err("tool-str-replace-editor: maxOutputChars must be a positive safe integer".into());
    }
    if js_trim(&description).is_empty() {
        return Err("tool-str-replace-editor: description must be non-empty".into());
    }
    let fs = ctx.get::<FsService>("fs").ok_or("the fs service is unavailable")?;
    let parameters = parameters();
    let editor = Editor {
        ctx: ctx.clone(),
        max_output_chars: max_output_chars as usize,
        policy: MutationPolicy::new(ctx, &fs)?,
        parameters: parameters.clone(),
    };
    register(
        ctx,
        ToolDefinition {
            name: "str_replace_editor".into(),
            description,
            parameters,
            defer_loading: false,
        },
        Arc::new(Handler(Arc::new(editor))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_formats_and_checks_ranges() {
        let view = format_file_view("/f", "a\nb\nc", 16000, None).unwrap();
        assert_eq!(
            view,
            "Here's the content of /f with line numbers (which has a total of 3 lines):\n     1  a\n     2  b\n     3  c\n"
        );
        let ranged = format_file_view("/f", "a\nb\nc", 16000, Some(&[2.0, -1.0])).unwrap();
        assert!(ranged.starts_with("Here's the content of /f with line numbers (which has a total of 3 lines) with view_range=[2, -1]:\n     2  b\n"));
        assert_eq!(
            format_file_view("/f", "a", 16000, Some(&[2.0, 2.0])).unwrap_err().message,
            "invalid arguments: Invalid `view_range`: [2, 2]. Its first element `2` should be within the range of lines of the file: [1, 1]"
        );
        assert_eq!(maybe_truncate("abcdef", 3), format!("abc{TRUNCATED_MESSAGE}"));
        assert_eq!(maybe_truncate("a\u{1F600}", 2), format!("a{TRUNCATED_MESSAGE}"));
    }
}
