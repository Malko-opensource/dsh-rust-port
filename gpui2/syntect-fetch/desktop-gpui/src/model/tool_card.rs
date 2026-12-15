//! Tool-call cards (toolkit-free): the original's row model
//! (packages/client/ui-tool/src/client/tool/models/tool-call-model.ts
//! `toolRowModel`) — variant, title, one-line summary, the expandable body
//! and output, and the state machine preparing → running → ok | error |
//! stopped.
//!
//! The original desktop client titles cards by tool name (this table), not
//! by the Host's `presentCall` (that card vocabulary serves the ACP/CLI
//! bridges); the GPUI shell follows the client. Not ported: per-file links
//! of multi-file patches (`fileTargets`), the auto-review denial notice,
//! image labels in result text, keyed tool views (terminal, diff, search,
//! web, todo, ask-question cards) — every call renders the generic row.
use serde_json::Value;

/// Row variants of the generic renderer (`ToolRowVariant`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Search,
    Read,
    Bash,
    Write,
    Edit,
    Code,
    Others,
}

/// The row lifecycle (`ToolRowState`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowState {
    Preparing,
    Running,
    Ok,
    Error,
    Stopped,
}

/// `TOOL_VARIANTS`.
pub fn classify(tool: &str) -> Variant {
    match tool {
        "bash" | "pwsh" => Variant::Bash,
        "read" | "read_image" | "web_fetch" | "cordis_package_inspect" | "cordis_runtime_inspect" => Variant::Read,
        "web_search" | "grep" | "glob" => Variant::Search,
        "write" => Variant::Write,
        "edit" | "apply_patch" => Variant::Edit,
        "run_code" | "cua_run_code" => Variant::Code,
        _ => Variant::Others,
    }
}

/// The English title (`TOOL_TITLE_KEYS`, else the variant's key; the `en`
/// dictionary of ui-conversation/src/client/locales.ts).
pub fn title(tool: &str) -> &'static str {
    let owned = match tool {
        "apply_patch" => Some("Edit"),
        "cordis_package_inspect" | "cordis_runtime_inspect" | "cordis_inspect" => Some("Query Cordis environment"),
        "cordis_run" => Some("Run Cordis Plugin"),
        "cordis_stop" => Some("Stop Cordis Plugin"),
        "cordis_undefine" => Some("Remove Cordis Plugin"),
        "pwsh" => Some("Pwsh"),
        "read_image" => Some("Read image"),
        "todo_write" => Some("Update to-do list"),
        "ask_user_question" => Some("Ask question"),
        "create_goal" => Some("Create goal"),
        "get_goal" => Some("View goal"),
        "update_goal" => Some("Update goal"),
        "schedule_create" => Some("Create automation task"),
        "schedule_list" => Some("List automation tasks"),
        "schedule_view" => Some("View automation task"),
        "schedule_edit" => Some("Edit automation task"),
        "schedule_delete" => Some("Delete automation task"),
        "schedule_update" => Some("Update automation task"),
        "cordis_inspect_list" => Some("Inspect providers"),
        "cordis_inspect_query" => Some("Query runtime"),
        "cordis_inspect_self" => Some("Inspect plugins"),
        "workflow" => Some("Run workflow"),
        "ralph" => Some("Run ralph loop"),
        "session_event_read" => Some("Read event"),
        "session_event_search" => Some("Search events"),
        "session_event_trace" => Some("Trace event"),
        "session_search" => Some("Search sessions"),
        "session_trace" => Some("Trace session"),
        "list_subagent_models" => Some("List models"),
        "subagent" => Some("Create subagent"),
        "subagent_fork" => Some("Fork subagent"),
        "list_agents" => Some("List subagents"),
        "send_message" | "session_send_message" => Some("Send message"),
        "interrupt_agent" => Some("Interrupt agent"),
        "job_list" => Some("List background jobs"),
        "job_output" => Some("Read job output"),
        "job_kill" => Some("Cancel background job"),
        "terminal_open" => Some("Open terminal"),
        "terminal_read" => Some("Read terminal"),
        "terminal_list" => Some("List terminals"),
        "terminal_signal" => Some("Signal terminal"),
        "terminal_close" => Some("Close terminal"),
        "lsp" => Some("Query code symbols"),
        "spawn_teammate" => Some("Create teammate"),
        "team_task_create" => Some("Create team task"),
        "team_task_get" => Some("Read team task"),
        "team_task_update" => Some("Update team task"),
        "team_task_list" => Some("List team tasks"),
        "wait_agent" => Some("Waiting for messages…"),
        _ => None,
    };
    owned.unwrap_or(match classify(tool) {
        Variant::Search => "Search",
        Variant::Read => "Read",
        Variant::Bash => "Bash",
        Variant::Write => "Write",
        Variant::Edit => "Edit",
        Variant::Code => "Source code",
        Variant::Others => GENERIC_TITLE,
    })
}

/// `tool.title.generic`.
pub const GENERIC_TITLE: &str = "Tool call";

/// One call as the transcript knows it.
#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    /// The model is still streaming the call: the arguments so far.
    Preparing { partial: String },
    /// Dispatched (`tool/call`), not settled.
    Running { args_raw: String },
    /// Settled (`tool/result`); `args_raw` is `None` for a result whose call
    /// is outside the window.
    Done { args_raw: Option<String>, content: Vec<Value>, is_error: bool, error: Option<Value>, meta: Option<Value> },
}

/// What a card shows (`ToolRowModel` minus file targets and denial).
#[derive(Clone, Debug, PartialEq)]
pub struct ToolRow {
    pub variant: Variant,
    pub title: &'static str,
    pub summary: String,
    /// The openable path of a file row (shown, not opened, in this slice).
    pub file_path: Option<String>,
    /// The formatted input shown when the card expands (`formatToolBody`).
    pub body: Option<String>,
    /// Flattened result text; `None` while running or when empty.
    pub output: Option<String>,
    /// The first output line of an error row.
    pub error_summary: Option<String>,
    pub state: RowState,
}

impl RowState {
    /// The accessible status word (`row.*` in the `en` dictionary).
    pub fn label(self) -> &'static str {
        match self {
            RowState::Preparing => "Preparing tool call",
            RowState::Running => "Running",
            RowState::Ok => "Done",
            RowState::Error => "Failed",
            RowState::Stopped => "Stopped",
        }
    }
}

/// The argument view of streamed or complete argument text
/// (`PartialArguments`): a string member's text so far and whether it closed.
struct Args {
    parsed: Option<serde_json::Map<String, Value>>,
    raw: String,
}

impl Args {
    fn from_text(raw: &str) -> Self {
        let parsed = serde_json::from_str::<Value>(raw).ok().and_then(|value| match value {
            Value::Object(map) => Some(map),
            _ => None,
        });
        Args { parsed, raw: raw.to_owned() }
    }

    /// The decoded string of `key` so far and whether it is complete.
    fn string(&self, key: &str) -> Option<(String, bool)> {
        if let Some(map) = &self.parsed {
            return map.get(key).and_then(Value::as_str).map(|text| (text.to_owned(), true));
        }
        let needle = format!("\"{key}\"");
        let at = self.raw.find(&needle)? + needle.len();
        let rest = self.raw[at..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
        let mut out = String::new();
        let mut chars = rest.chars();
        while let Some(ch) = chars.next() {
            match ch {
                '"' => return Some((out, true)),
                '\\' => match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('u') => {
                        let hex: String = chars.by_ref().take(4).collect();
                        match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                            Some(ch) if hex.len() == 4 => out.push(ch),
                            // An incomplete escape (or a surrogate half): the text so far.
                            _ => return Some((out, false)),
                        }
                    }
                    Some(other) => out.push(other),
                    None => return Some((out, false)),
                },
                _ => out.push(ch),
            }
        }
        Some((out, false))
    }
}

fn first_line(text: &str) -> &str {
    text.split('\n').next().unwrap_or("")
}

fn is_windows_style(path: &str) -> bool {
    path.contains('\\') || (path.len() >= 2 && path.as_bytes()[0].is_ascii_alphabetic() && path.as_bytes()[1] == b':')
}

/// `relativizeToCwd`.
pub fn relativize(text: &str, cwd: Option<&str>) -> String {
    let Some(cwd) = cwd.filter(|cwd| !cwd.is_empty()) else { return text.to_owned() };
    let root = cwd.trim_end_matches(['/', '\\']);
    for separator in ['/', '\\'] {
        if let Some(rest) = text.strip_prefix(root).and_then(|rest| rest.strip_prefix(separator)) {
            return rest.to_owned();
        }
    }
    text.to_owned()
}

/// `abbreviateHomePath`.
pub fn abbreviate_home(path: &str, home: Option<&str>) -> String {
    let Some(home) = home.filter(|home| !home.is_empty()) else { return path.to_owned() };
    if is_windows_style(path) || is_windows_style(home) {
        return path.to_owned();
    }
    let root = home.trim_end_matches('/');
    if root.is_empty() {
        return path.to_owned();
    }
    if path.trim_end_matches('/') == root {
        return "~".into();
    }
    match path.strip_prefix(root).filter(|rest| rest.starts_with('/')) {
        Some(rest) => format!("~{rest}"),
        None => path.to_owned(),
    }
}

fn summary_keys(variant: Variant) -> &'static [&'static str] {
    match variant {
        Variant::Bash => &["description", "command"],
        Variant::Read => &["path", "file_path", "url"],
        Variant::Search => &["query", "pattern", "url"],
        Variant::Write | Variant::Edit => &["path", "file_path"],
        Variant::Code => &["description"],
        Variant::Others => &[],
    }
}

fn is_file_variant(variant: Variant) -> bool {
    matches!(variant, Variant::Read | Variant::Write | Variant::Edit)
}

/// `deriveSummary` over complete argument text.
fn derive_summary(variant: Variant, args_raw: &str) -> String {
    let Ok(Value::Object(args)) = serde_json::from_str::<Value>(args_raw) else {
        return first_line(args_raw).to_owned();
    };
    if variant == Variant::Search {
        if let Some(Value::Array(queries)) = args.get("queries") {
            let queries: Vec<&str> = queries.iter().filter_map(Value::as_str).filter(|q| !q.is_empty()).map(first_line).collect();
            if !queries.is_empty() {
                return queries.join(", ");
            }
        }
    }
    let picked = summary_keys(variant).iter().find_map(|key| args.get(*key).and_then(Value::as_str).filter(|v| !v.is_empty()));
    if let Some(picked) = picked {
        return first_line(picked).to_owned();
    }
    args.values()
        .find_map(|value| value.as_str().filter(|v| !v.is_empty()))
        .map_or_else(|| first_line(args_raw).to_owned(), |value| first_line(value).to_owned())
}

/// `argumentSummary`: a complete `file_path` for file rows, else the
/// `description` so far.
fn argument_summary(variant: Variant, args: &Args, cwd: Option<&str>, home: Option<&str>) -> (String, Option<String>) {
    if is_file_variant(variant) {
        return match args.string("file_path") {
            Some((path, true)) if !path.is_empty() => {
                let path = first_line(&path).to_owned();
                (abbreviate_home(&relativize(&path, cwd), home), Some(path))
            }
            _ => (String::new(), None),
        };
    }
    match args.string("description") {
        Some((text, _)) => (first_line(&text).to_owned(), None),
        None => (String::new(), None),
    }
}

/// The files a complete `apply_patch` input names (its `*** Add/Update/
/// Delete File:` headers and `*** Move to:` lines).
fn patch_summary(args: &Args, cwd: Option<&str>, home: Option<&str>) -> (String, Option<String>) {
    let Some((patch, true)) = args.string("input") else { return (String::new(), None) };
    let mut targets: Vec<(Option<String>, String, bool)> = Vec::new();
    for line in patch.lines() {
        if let Some(path) = line.strip_prefix("*** Add File: ").or_else(|| line.strip_prefix("*** Update File: ")) {
            targets.push((None, path.trim().to_owned(), true));
        } else if let Some(path) = line.strip_prefix("*** Delete File: ") {
            targets.push((None, path.trim().to_owned(), false));
        } else if let Some(to) = line.strip_prefix("*** Move to: ") {
            if let Some(last) = targets.last_mut() {
                let from = std::mem::replace(&mut last.1, to.trim().to_owned());
                last.0 = Some(from);
            }
        }
    }
    let display = |path: &str| abbreviate_home(&relativize(path, cwd), home);
    let summary = targets
        .iter()
        .map(|(from, to, _)| match from {
            Some(from) => format!("{} → {}", display(from), display(to)),
            None => display(to),
        })
        .collect::<Vec<_>>()
        .join(", ");
    let file = match targets.as_slice() {
        [(None, path, true)] => Some(path.clone()),
        _ => None,
    };
    (summary, file)
}

/// `formatToolBody`.
pub fn format_body(variant: Variant, args_raw: &str) -> Option<String> {
    if args_raw.is_empty() {
        return None;
    }
    let Ok(parsed) = serde_json::from_str::<Value>(args_raw) else { return Some(args_raw.to_owned()) };
    if variant == Variant::Code {
        if let Some(code) = parsed.get("code").and_then(Value::as_str).filter(|code| !code.is_empty()) {
            return Some(code.to_owned());
        }
    }
    serde_json::to_string_pretty(&parsed).ok()
}

/// `resultText`: text blocks verbatim, other blocks as pretty JSON; empty
/// failure content falls back to `name: code`.
pub fn result_text(content: &[Value], error: Option<&Value>) -> String {
    let mut parts: Vec<String> = content
        .iter()
        .map(|block| match (block["type"].as_str(), block["text"].as_str()) {
            (Some("text"), Some(text)) => text.to_owned(),
            _ => serde_json::to_string_pretty(block).unwrap_or_default(),
        })
        .collect();
    if parts.is_empty() {
        if let Some(error) = error {
            parts.push(format!("{}: {}", error["name"].as_str().unwrap_or(""), error["code"].as_str().unwrap_or("")));
        }
    }
    let mut text = String::new();
    for (index, part) in parts.iter().enumerate() {
        if index > 0 && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(part);
    }
    text
}

/// `toolRowModel` for one call.
pub fn tool_row(tool: &str, call_id: &str, phase: &Phase, cwd: Option<&str>, home: Option<&str>) -> ToolRow {
    let variant = classify(tool);
    let title = title(tool);
    let (args_raw, args) = match phase {
        Phase::Preparing { partial } => (None, Args::from_text(partial)),
        Phase::Running { args_raw } => (Some(args_raw.as_str()), Args::from_text(args_raw)),
        Phase::Done { args_raw, .. } => (Some(args_raw.as_deref().unwrap_or("")), Args::from_text(args_raw.as_deref().unwrap_or(""))),
    };
    let (primary, primary_path) =
        if tool == "apply_patch" { patch_summary(&args, cwd, home) } else { argument_summary(variant, &args, cwd, home) };
    let argument_path = primary_path.or_else(|| {
        let raw = args_raw?;
        if !is_file_variant(variant) {
            return None;
        }
        let Ok(Value::Object(map)) = serde_json::from_str::<Value>(raw) else { return None };
        ["path", "file_path"].iter().find_map(|key| map.get(*key).and_then(Value::as_str).filter(|v| !v.is_empty())).map(|v| first_line(v).to_owned())
    });
    let (state, file_path, output) = match phase {
        Phase::Preparing { .. } => (RowState::Preparing, argument_path.filter(|path| path.starts_with('/')), None),
        Phase::Running { .. } => (RowState::Running, argument_path.filter(|path| path.starts_with('/')), None),
        Phase::Done { content, is_error, error, meta, .. } => {
            let stopped_meta = meta.as_ref().and_then(|meta| meta.get("stopped")) == Some(&Value::Bool(true));
            let interrupted = error.as_ref().and_then(|error| error["code"].as_str()) == Some("interrupted");
            let state = if interrupted {
                RowState::Stopped
            } else if *is_error || stopped_meta {
                RowState::Error
            } else {
                RowState::Ok
            };
            let recorded = meta.as_ref().and_then(|meta| meta["path"].as_str()).filter(|path| path.starts_with('/')).map(str::to_owned);
            let file_path = argument_path.and_then(|path| recorded.or_else(|| (path.starts_with('/') || !*is_error).then_some(path)));
            let output = Some(result_text(content, error.as_ref())).filter(|text| !text.is_empty());
            (state, file_path, output)
        }
    };
    let base = if tool == "apply_patch" || !primary.is_empty() || args_raw.is_none() {
        primary
    } else if args_raw == Some("") {
        call_id.to_owned()
    } else {
        abbreviate_home(&relativize(&derive_summary(variant, args_raw.unwrap_or("")), cwd), home)
    };
    let prefix = if title == GENERIC_TITLE { tool } else { "" };
    let summary = [prefix, base.as_str()].iter().filter(|part| !part.is_empty()).copied().collect::<Vec<_>>().join(" · ");
    let error_summary = (state == RowState::Error).then(|| output.as_deref().map(|text| first_line(text).to_owned())).flatten();
    ToolRow {
        variant,
        title,
        summary,
        file_path,
        body: args_raw.and_then(|raw| format_body(variant, raw)),
        output,
        error_summary,
        state,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const BASH_ARGS: &str = r#"{"command":"ls -la","description":"List files"}"#;

    fn running(args: &str) -> Phase {
        Phase::Running { args_raw: args.into() }
    }

    fn result(args: &str, content: Value, is_error: bool, error: Option<Value>) -> Phase {
        Phase::Done { args_raw: Some(args.into()), content: content.as_array().cloned().unwrap_or_default(), is_error, error, meta: None }
    }

    // ui-tool/tests/tool-row.client.spec.tsx (recorded values; English titles).
    #[test]
    fn classifies_and_titles() {
        for (tool, variant) in [
            ("bash", Variant::Bash), ("pwsh", Variant::Bash), ("read", Variant::Read), ("web_fetch", Variant::Read),
            ("web_search", Variant::Search), ("grep", Variant::Search), ("write", Variant::Write), ("edit", Variant::Edit),
            ("run_code", Variant::Code), ("cua_run_code", Variant::Code), ("cua_run_code_extra", Variant::Others),
            ("cordis_runtime_inspect", Variant::Read), ("cordis_run", Variant::Others), ("todo_write", Variant::Others),
        ] {
            assert_eq!(classify(tool), variant, "{tool}");
        }
        assert_eq!(title("bash"), "Bash");
        assert_eq!(title("pwsh"), "Pwsh");
        assert_eq!(title("cordis_run"), "Run Cordis Plugin");
        assert_eq!(title("cordis_mount"), "Tool call");
        assert_eq!(tool_row("cordis_run", "c1", &running(r#"{"id":"dyn-1"}"#), None, None).summary, "dyn-1");
    }

    #[test]
    fn state_machine() {
        assert_eq!(tool_row("bash", "c1", &Phase::Preparing { partial: "{\"comm".into() }, None, None).state, RowState::Preparing);
        assert_eq!(tool_row("bash", "c1", &running(BASH_ARGS), None, None).state, RowState::Running);
        assert_eq!(tool_row("bash", "c1", &result(BASH_ARGS, json!([]), false, None), None, None).state, RowState::Ok);
        assert_eq!(tool_row("bash", "c1", &result(BASH_ARGS, json!([]), true, None), None, None).state, RowState::Error);
        let interrupted = result(BASH_ARGS, json!([]), true, Some(json!({"name": "E", "code": "interrupted"})));
        assert_eq!(tool_row("bash", "c1", &interrupted, None, None).state, RowState::Stopped);
        let stopped = Phase::Done { args_raw: Some(BASH_ARGS.into()), content: vec![], is_error: false, error: None, meta: Some(json!({"stopped": true})) };
        assert_eq!(tool_row("bash", "c1", &stopped, None, None).state, RowState::Error);
    }

    #[test]
    fn summaries() {
        let row = |tool: &str, args: &str| tool_row(tool, "c1", &running(args), None, None).summary;
        assert_eq!(row("bash", BASH_ARGS), "List files");
        assert_eq!(row("bash", r#"{"command":"pwd"}"#), "pwd");
        assert_eq!(row("bash", r#"{"command":"a\nb"}"#), "a");
        assert_eq!(row("read", r#"{"path":"/tmp/x.ts"}"#), "/tmp/x.ts");
        assert_eq!(row("write", r#"{"file_path":"src/x.ts"}"#), "src/x.ts");
        assert_eq!(row("edit", r#"{"file_path":"src/x.ts"}"#), "src/x.ts");
        assert_eq!(row("x", r#"{"n":1}"#), r#"x · {"n":1}"#);
        assert_eq!(row("x", "not json"), "x · not json");
        assert_eq!(row("x", ""), "x · c1");
        assert_eq!(row("", ""), "c1");
        assert_eq!(row("web_search", r#"{"queries":["first query","second\nquery"]}"#), "first query, second");
        for (tool, prefix) in [("web_search", ""), ("custom-tool", "custom-tool · ")] {
            for with_description in [true, false] {
                let mut args = json!({"query": "First argument"});
                if with_description {
                    args["description"] = json!("Preferred description\nSecond line");
                }
                let args = args.to_string();
                let expected = format!("{prefix}{}", if with_description { "Preferred description" } else { "First argument" });
                assert_eq!(tool_row(tool, "c1", &running(&args), None, None).summary, expected);
                assert_eq!(tool_row(tool, "c1", &result(&args, json!([]), false, None), None, None).summary, expected);
            }
        }
    }

    #[test]
    fn paths_relative_to_the_session() {
        let cwd = Some("/Users/u/ws/");
        let row = |tool: &str, args: &str, cwd: Option<&str>| tool_row(tool, "c1", &running(args), cwd, None).summary;
        assert_eq!(row("edit", r#"{"file_path":"/Users/u/ws/src/x.ts"}"#, cwd), "src/x.ts");
        assert_eq!(row("read", r#"{"path":"/Users/u/ws/a.md"}"#, cwd), "a.md");
        assert_eq!(row("read", r#"{"path":"/etc/hosts"}"#, cwd), "/etc/hosts");
        assert_eq!(row("bash", r#"{"command":"pwd"}"#, cwd), "pwd");
        assert_eq!(row("read", r#"{"path":"/Users/u/ws/a.md"}"#, Some("")), "/Users/u/ws/a.md");
        assert_eq!(abbreviate_home("/Users/u/x", Some("/Users/u")), "~/x");
        assert_eq!(abbreviate_home("/Users/u/", Some("/Users/u")), "~");
        assert_eq!(abbreviate_home("C:\\x", Some("C:\\")), "C:\\x");
        // filePath: a relative argument path opens only after a clean root result.
        let read = r#"{"file_path":"note.txt"}"#;
        assert_eq!(tool_row("read", "c1", &result(read, json!([]), false, None), None, None).file_path.as_deref(), Some("note.txt"));
        assert_eq!(tool_row("read", "c1", &running(read), None, None).file_path, None);
        assert_eq!(tool_row("read", "c1", &result(read, json!([]), true, None), None, None).file_path, None);
        assert_eq!(tool_row("web_fetch", "c1", &running(r#"{"url":"https://example.com"}"#), None, None).file_path, None);
    }

    #[test]
    fn streamed_arguments_summarise_as_they_arrive() {
        let partial = |text: &str| tool_row("bash", "c1", &Phase::Preparing { partial: text.into() }, None, None).summary;
        assert_eq!(partial(r#"{"description":"Run te"#), "Run te");
        assert_eq!(partial(r#"{"command":"ls"#), "");
        // File rows wait for a complete path.
        let file = |text: &str| tool_row("edit", "c1", &Phase::Preparing { partial: text.into() }, None, None).summary;
        assert_eq!(file(r#"{"file_path":"src/ma"#), "");
        assert_eq!(file(r#"{"file_path":"src/main.rs","#), "src/main.rs");
    }

    #[test]
    fn output_and_error_summary() {
        assert_eq!(result_text(&[json!({"type": "text", "text": "a\nb"})], None), "a\nb");
        let image = json!({"type": "image", "attachment": {"attachmentId": "x"}});
        assert_eq!(result_text(&[image.clone()], None), serde_json::to_string_pretty(&image).unwrap());
        assert_eq!(result_text(&[], Some(&json!({"name": "ToolError", "code": "denied"}))), "ToolError: denied");
        assert_eq!(result_text(&[], None), "");
        let out = |content: Value, is_error: bool| tool_row("bash", "c1", &result(BASH_ARGS, content, is_error, None), None, None);
        assert_eq!(out(json!([{"type": "text", "text": "out"}]), false).output.as_deref(), Some("out"));
        assert_eq!(tool_row("bash", "c1", &running(BASH_ARGS), None, None).output, None);
        assert_eq!(out(json!([]), false).output, None);
        assert_eq!(out(json!([{"type": "text", "text": "boom\nmore"}]), true).error_summary.as_deref(), Some("boom"));
        assert_eq!(out(json!([{"type": "text", "text": "boom"}]), false).error_summary, None);
        assert_eq!(out(json!([]), true).error_summary, None);
        assert_eq!(format_body(Variant::Code, r#"{"code":"print(1)"}"#).as_deref(), Some("print(1)"));
        assert_eq!(format_body(Variant::Bash, r#"{"a":1}"#).as_deref(), Some("{\n  \"a\": 1\n}"));
        assert_eq!(format_body(Variant::Bash, "raw"), Some("raw".into()));
        assert_eq!(format_body(Variant::Bash, ""), None);
    }

    #[test]
    fn patch_rows_name_their_files() {
        let args = json!({"input": "*** Begin Patch\n*** Update File: /ws/a.rs\n*** Move to: /ws/b.rs\n*** Add File: /ws/c.rs\n*** End Patch"}).to_string();
        assert_eq!(tool_row("apply_patch", "c1", &running(&args), Some("/ws"), None).summary, "a.rs → b.rs, c.rs");
        let one = json!({"input": "*** Begin Patch\n*** Add File: /ws/c.rs\n*** End Patch"}).to_string();
        assert_eq!(tool_row("apply_patch", "c1", &running(&one), Some("/ws"), None).file_path.as_deref(), Some("/ws/c.rs"));
        // An incomplete patch keeps an empty summary.
        assert_eq!(tool_row("apply_patch", "c1", &Phase::Preparing { partial: r#"{"input":"*** Add"#.into() }, None, None).summary, "");
    }
}
