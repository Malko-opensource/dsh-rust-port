//! Port of `@deepseek-ai/dsh-hooks-claude-code` (`packages/experimental/hooks-claude-code`): runs Claude Code
//! `settings.json` command hooks at the agent's hook points. Ported: `config.ts` whole; from `index.ts` the plugin
//! configuration, config loading with its warnings, the per-point runner ([`Bridge::run_point`], shared with the
//! Codex bridge), the stdin payloads and the mapping from a merged outcome to each hook point's decision. The host
//! wires those to `agent/created`, `agent/pre-step`, `tools/pre-execute`, `tools/post-execute`,
//! `agent/turn-stopping` and `subagent/start|end`, which have no Rust event bus yet.

use crate::experimental::hook_protocol::{
    hook_invoked_event, hook_result_event, matcher_diagnostic, merge_hook_outputs, run_hook,
    select_hook_groups, stringify, CommandHook, HookInvocation, HookResultRecord, HookShell,
    MatcherGroup, MatcherMode, MergedDecision, MergedHookOutcome, RunHookOptions,
    DEFAULT_HOOK_TIMEOUT_MS, DEFAULT_STDERR_SUMMARY_MAX_CHARS, HOOK_BLOCKED, HOOK_DENIED,
    HOOK_ERROR_NAME,
};
use crate::experimental::webhook::AbortSignal;
use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

pub const NAME: &str = "hooks-claude-code";
pub const INJECT: [&str; 3] = ["shell", "agents", "workingDirectory"];
pub const CLAUDE_EVENTS: [&str; 7] = [
    "SessionStart",
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "Stop",
    "SubagentStart",
    "SubagentStop",
];
pub const SUBAGENT_TYPE: &str = "general-purpose";

/// Hook groups per event, in the dialect's event order.
pub type HookConfig = Vec<(String, Vec<MatcherGroup>)>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkippedHook {
    pub event: String,
    /// The hook `type` (Claude Code) or the skip reason (Codex).
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParsedConfig {
    pub config: HookConfig,
    pub skipped: Vec<SkippedHook>,
}

impl ParsedConfig {
    pub fn groups(&self, point: &str) -> Option<&[MatcherGroup]> {
        self.config
            .iter()
            .find(|(event, _)| event == point)
            .map(|(_, groups)| groups.as_slice())
    }
}

#[derive(Clone, Debug, Default)]
pub struct SubstitutionVars {
    pub plugin_root: Option<String>,
    pub project_dir: Option<String>,
}

/// `substituteCommand`: every `${CLAUDE_PLUGIN_ROOT}` and `${CLAUDE_PROJECT_DIR}` occurrence.
pub fn substitute_command(command: &str, vars: &SubstitutionVars) -> String {
    let mut out = command.to_string();
    if let Some(root) = &vars.plugin_root {
        out = out.replace("${CLAUDE_PLUGIN_ROOT}", root);
    }
    if let Some(dir) = &vars.project_dir {
        out = out.replace("${CLAUDE_PROJECT_DIR}", dir);
    }
    out
}

/// What a dialect does with one raw hook object: `Ok(Some)` keeps it, `Ok(None)` drops it, `Err` skips it with a
/// recorded detail.
pub type HookReader<'a> = &'a dyn Fn(&Map<String, Value>) -> Result<Option<CommandHook>, String>;

/// The matcher-group walk both dialects share; `SyntaxError` messages name the event.
pub fn parse_groups(
    raw: &Value,
    events: &[&str],
    mode: MatcherMode,
    read: HookReader<'_>,
) -> Result<ParsedConfig, String> {
    let mut parsed = ParsedConfig::default();
    let Some(root) = raw.as_object() else {
        return Ok(parsed);
    };
    let hooks_map = root.get("hooks").and_then(Value::as_object).unwrap_or(root);
    for event in events {
        let Some(raw_groups) = hooks_map.get(*event).and_then(Value::as_array) else {
            continue;
        };
        let mut groups = Vec::new();
        for raw_group in raw_groups {
            let Some(group) = raw_group.as_object() else {
                continue;
            };
            let Some(raw_hooks) = group.get("hooks").and_then(Value::as_array) else {
                continue;
            };
            let mut commands = Vec::new();
            for raw_hook in raw_hooks {
                let Some(hook) = raw_hook.as_object() else {
                    continue;
                };
                match read(hook) {
                    Ok(Some(command)) => commands.push(command),
                    Ok(None) => {}
                    Err(detail) => parsed.skipped.push(SkippedHook {
                        event: event.to_string(),
                        detail,
                    }),
                }
            }
            if commands.is_empty() {
                continue;
            }
            let matcher = if *event == "UserPromptSubmit" || *event == "Stop" {
                None
            } else {
                group
                    .get("matcher")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            };
            if let Some(diagnostic) = matcher_diagnostic(matcher.as_deref(), mode) {
                return Err(format!(
                    "{diagnostic} on event {}",
                    stringify(&json!(event))
                ));
            }
            groups.push(MatcherGroup {
                matcher,
                hooks: commands,
            });
        }
        if !groups.is_empty() {
            parsed.config.push((event.to_string(), groups));
        }
    }
    Ok(parsed)
}

/// `parseClaudeCodeConfig`.
pub fn parse_claude_code_config(
    raw: &Value,
    vars: &SubstitutionVars,
) -> Result<ParsedConfig, String> {
    parse_groups(raw, &CLAUDE_EVENTS, MatcherMode::ClaudeCode, &|hook| {
        let kind = hook
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("command");
        if kind != "command" {
            return Err(kind.to_string());
        }
        let Some(command) = hook.get("command").and_then(Value::as_str) else {
            return Ok(None);
        };
        Ok(Some(CommandHook {
            command: substitute_command(command, vars),
            timeout_sec: hook.get("timeout").and_then(Value::as_f64),
        }))
    })
}

/// Plugin configuration.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub config_path: String,
    pub plugin_root: Option<String>,
    pub project_dir: Option<String>,
    pub default_timeout_ms: f64,
    pub stderr_summary_max_chars: f64,
}

fn schema_string(
    object: &Map<String, Value>,
    key: &str,
    required: bool,
) -> Result<Option<String>, String> {
    match object.get(key) {
        None | Some(Value::Null) if required => {
            Err(format!("$.{key} expected string but got undefined"))
        }
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(other) => Err(format!(
            "$.{key} expected string but got {}",
            stringify(other)
        )),
    }
}

fn schema_number(object: &Map<String, Value>, key: &str, default: f64) -> Result<f64, String> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Number(n)) => Ok(n.as_f64().unwrap_or(default)),
        Some(other) => Err(format!(
            "$.{key} expected number but got {}",
            stringify(other)
        )),
    }
}

/// `Number.isInteger(value) && value >= 1`, with the plugin's message.
pub fn assert_positive_integer(plugin: &str, name: &str, value: f64) -> Result<(), String> {
    if value.fract() != 0.0 || !value.is_finite() || value < 1.0 {
        return Err(format!("{plugin}: {name} must be a positive integer"));
    }
    Ok(())
}

impl Config {
    pub fn parse(value: &Value) -> Result<Config, String> {
        let empty = Map::new();
        let object = value.as_object().unwrap_or(&empty);
        let config = Config {
            config_path: schema_string(object, "configPath", true)?.unwrap_or_default(),
            plugin_root: schema_string(object, "pluginRoot", false)?,
            project_dir: schema_string(object, "projectDir", false)?,
            default_timeout_ms: schema_number(object, "defaultTimeoutMs", DEFAULT_HOOK_TIMEOUT_MS)?,
            stderr_summary_max_chars: schema_number(
                object,
                "stderrSummaryMaxChars",
                DEFAULT_STDERR_SUMMARY_MAX_CHARS as f64,
            )?,
        };
        Ok(config)
    }
}

/// `String(error)` of a read or JSON parse failure.
pub fn read_json(path: &str) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        let detail = match e.kind() {
            std::io::ErrorKind::NotFound => {
                format!("ENOENT: no such file or directory, open '{path}'")
            }
            _ => format!("{e}, open '{path}'"),
        };
        format!("Error: {detail}")
    })?;
    serde_json::from_str(&text).map_err(|e| format!("SyntaxError: {e}"))
}

/// `apply`'s load step: the positive-integer check (which throws), then the hook file; a load failure becomes the
/// returned warning and no hooks.
pub fn load(config: &Config) -> Result<(Bridge, Vec<String>), String> {
    assert_positive_integer(
        NAME,
        "stderrSummaryMaxChars",
        config.stderr_summary_max_chars,
    )?;
    let vars = SubstitutionVars {
        plugin_root: config.plugin_root.clone(),
        project_dir: config.project_dir.clone(),
    };
    let mut warnings = Vec::new();
    let parsed = match read_json(&config.config_path).and_then(|raw| {
        parse_claude_code_config(&raw, &vars).map_err(|e| format!("SyntaxError: {e}"))
    }) {
        Ok(parsed) => {
            for s in &parsed.skipped {
                warnings.push(format!(
                    "{NAME}: skipping unsupported \"{}\" hook on {} (only command hooks run)",
                    s.detail, s.event
                ));
            }
            parsed
        }
        Err(error) => {
            warnings.push(format!(
                "{NAME}: could not load hook config \"{}\": {error} — no hooks registered",
                config.config_path
            ));
            ParsedConfig::default()
        }
    };
    let bridge = Bridge {
        dialect: MatcherMode::ClaudeCode,
        parsed,
        default_timeout_ms: config.default_timeout_ms,
        stderr_summary_max_chars: config.stderr_summary_max_chars as usize,
        project_dir: config.project_dir.clone(),
        updated_input_warning: true,
    };
    Ok((bridge, warnings))
}

static CLAUDE_HANDLERS: AtomicU64 = AtomicU64::new(0);
static CODEX_HANDLERS: AtomicU64 = AtomicU64::new(0);

/// `nextHandlerId`: a process-wide counter per dialect.
pub fn next_handler_id(dialect: MatcherMode, point: &str) -> String {
    let counter = match dialect {
        MatcherMode::ClaudeCode => &CLAUDE_HANDLERS,
        MatcherMode::Codex => &CODEX_HANDLERS,
    };
    format!(
        "{}:{point}:{}",
        dialect.as_str(),
        counter.fetch_add(1, Ordering::SeqCst) + 1
    )
}

/// What `runPoint` writes: session events (only with a session and a turn) and logger warnings.
#[derive(Clone, Debug, PartialEq)]
pub enum BridgeEvent {
    Invoked(Value),
    Result(Value),
    Warn(String),
}

/// One hook point run's inputs besides the payload.
#[derive(Clone, Debug, Default)]
pub struct PointOptions {
    /// The agent's working directory (`ensure`d or `committed`), when there is an agent.
    pub workdir: Option<String>,
    /// The turn, when there is a session to append to.
    pub turn: Option<u64>,
    pub signal: AbortSignal,
    /// Codex: plain stdout of a clean exit becomes additional context.
    pub plain_stdout_as_context: bool,
}

/// A loaded bridge: the parsed hooks and the run settings.
#[derive(Clone, Debug)]
pub struct Bridge {
    pub dialect: MatcherMode,
    pub parsed: ParsedConfig,
    pub default_timeout_ms: f64,
    pub stderr_summary_max_chars: usize,
    /// Claude Code's `CLAUDE_PROJECT_DIR` override.
    pub project_dir: Option<String>,
    /// Claude Code warns about `updatedInput`; Codex does not.
    pub updated_input_warning: bool,
}

impl Bridge {
    fn label(&self) -> &'static str {
        match self.dialect {
            MatcherMode::ClaudeCode => NAME,
            MatcherMode::Codex => "hooks-codex",
        }
    }

    /// `runPoint`: run every hook of every matching group in order and merge the outputs.
    pub fn run_point(
        &self,
        shell: &dyn HookShell,
        point: &str,
        query: &str,
        payload: &Map<String, Value>,
        options: &PointOptions,
        sink: &mut dyn FnMut(BridgeEvent),
    ) -> MergedHookOutcome {
        let groups = select_hook_groups(self.parsed.groups(point), query, self.dialect);
        if groups.is_empty() {
            return merge_hook_outputs(&[]);
        }
        let claude = self.dialect == MatcherMode::ClaudeCode;
        let env = if claude {
            self.project_dir
                .clone()
                .or_else(|| options.workdir.clone())
                .map(|dir| vec![("CLAUDE_PROJECT_DIR".to_string(), dir)])
        } else {
            None
        };
        let cwd = options.workdir.clone().unwrap_or_else(|| {
            std::env::current_dir()
                .map(|d| d.to_string_lossy().into_owned())
                .unwrap_or_default()
        });
        let mut payload = payload.clone();
        payload.insert("cwd".into(), json!(cwd));
        let payload = Value::Object(payload);
        let started = Instant::now();
        let mut now = move || started.elapsed().as_secs_f64() * 1000.0;
        let mut outputs = Vec::new();
        for group in groups {
            for hook in &group.hooks {
                let handler_id = next_handler_id(self.dialect, point);
                if let Some(turn) = options.turn {
                    sink(BridgeEvent::Invoked(hook_invoked_event(&HookInvocation {
                        turn,
                        point: point.to_string(),
                        dialect: self.dialect,
                        handler_id: handler_id.clone(),
                        matcher: group.matcher.clone(),
                    })));
                }
                let result = run_hook(
                    shell,
                    hook,
                    RunHookOptions {
                        payload: &payload,
                        env: env.clone(),
                        cwd: options.workdir.clone(),
                        signal: options.signal.clone(),
                        trailing_newline: claude,
                        default_timeout_ms: self.default_timeout_ms,
                        expected_event_name: Some(point),
                    },
                    &mut now,
                );
                let mut output = result.output;
                if options.plain_stdout_as_context
                    && output.exit_code == Some(0)
                    && output.additional_context.is_none()
                    && !output.stdout.is_empty()
                    && !output.stdout.starts_with('{')
                {
                    output.additional_context = Some(output.stdout.clone());
                }
                if self.updated_input_warning && output.updated_input.is_some() {
                    sink(BridgeEvent::Warn(format!(
                        "{}: {point} hook requested updatedInput, which is not yet honored (ignored)",
                        self.label()
                    )));
                }
                if output.system_message.is_some() {
                    sink(BridgeEvent::Warn(format!(
                        "{}: {point} hook emitted a systemMessage, which is not yet surfaced (ignored)",
                        self.label()
                    )));
                }
                if let Some(turn) = options.turn {
                    sink(BridgeEvent::Result(hook_result_event(&HookResultRecord {
                        turn,
                        point,
                        handler_id: &handler_id,
                        output: &output,
                        stderr_summary_max_chars: self.stderr_summary_max_chars,
                        duration_ms: result.duration_ms,
                    })));
                }
                outputs.push(output);
            }
        }
        merge_hook_outputs(&outputs)
    }
}

/// `contextFrom`: the text blocks of the user message (source `{ kind: <plugin> }`) to inject, if any.
pub fn context_from(merged: &MergedHookOutcome) -> Option<Vec<Value>> {
    (!merged.additional_context.is_empty()).then(|| {
        merged
            .additional_context
            .iter()
            .map(|text| json!({ "type": "text", "text": text }))
            .collect()
    })
}

/// `UserPromptSubmit`: reject, or delegate and append the context to a downstream `enter`.
#[derive(Clone, Debug, PartialEq)]
pub enum PromptDecision {
    Reject,
    Next { context: Option<Vec<Value>> },
}

pub fn prompt_decision(merged: &MergedHookOutcome) -> PromptDecision {
    if merged.decision == MergedDecision::Deny {
        return PromptDecision::Reject;
    }
    PromptDecision::Next {
        context: context_from(merged),
    }
}

/// `PreToolUse`.
#[derive(Clone, Debug, PartialEq)]
pub enum PreToolDecision {
    /// `{ kind: 'deny', reason, info: { name: HookError, code: HOOK_DENIED } }`.
    Deny {
        reason: String,
        info: Value,
    },
    Ask {
        reason: Option<String>,
    },
    Next,
}

/// `honor_ask` is Claude Code's behavior; Codex never asks.
pub fn pre_tool_decision(merged: &MergedHookOutcome, honor_ask: bool) -> PreToolDecision {
    match merged.decision {
        MergedDecision::Deny => PreToolDecision::Deny {
            reason: merged
                .reason
                .clone()
                .unwrap_or_else(|| "blocked by PreToolUse hook".into()),
            info: json!({ "name": HOOK_ERROR_NAME, "code": HOOK_DENIED }),
        },
        MergedDecision::Ask if honor_ask => PreToolDecision::Ask {
            reason: merged.reason.clone(),
        },
        _ => PreToolDecision::Next,
    }
}

/// `PostToolUse`: block with feedback, or delegate and prepend the context to the downstream decision's
/// `additionalContexts`.
#[derive(Clone, Debug, PartialEq)]
pub enum PostToolDecision {
    Block {
        feedback: Vec<Value>,
        info: Value,
        context: Option<Vec<Value>>,
    },
    Next {
        context: Option<Vec<Value>>,
    },
}

pub fn post_tool_decision(merged: &MergedHookOutcome) -> PostToolDecision {
    let context = context_from(merged);
    if merged.decision == MergedDecision::Deny {
        let text = merged
            .reason
            .clone()
            .unwrap_or_else(|| "blocked by PostToolUse hook".into());
        return PostToolDecision::Block {
            feedback: vec![json!({ "type": "text", "text": text })],
            info: json!({ "name": HOOK_ERROR_NAME, "code": HOOK_BLOCKED }),
            context,
        };
    }
    PostToolDecision::Next { context }
}

/// `Stop`: the text to steer with when a hook blocks the stop.
pub fn stop_steer(merged: &MergedHookOutcome) -> Option<String> {
    (merged.decision == MergedDecision::Deny).then(|| {
        merged
            .reason
            .clone()
            .unwrap_or_else(|| "continue: blocked by Stop hook".into())
    })
}

/// `extractTextContent(content)`: the text blocks joined without a separator.
pub fn extract_text_content(content: &[Value]) -> String {
    content
        .iter()
        .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|b| b.get("text").and_then(Value::as_str))
        .collect()
}

fn base(session_id: Option<&str>, event: &str) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("session_id".into(), json!(session_id.unwrap_or("")));
    map.insert("transcript_path".into(), json!(""));
    map.insert("hook_event_name".into(), json!(event));
    map
}

pub fn session_start_payload(session_id: &str, source: &str) -> Map<String, Value> {
    let mut map = base(Some(session_id), "SessionStart");
    map.insert("source".into(), json!(source));
    map
}

pub fn prompt_payload(session_id: &str, content: &[Value]) -> Map<String, Value> {
    let mut map = base(Some(session_id), "UserPromptSubmit");
    map.insert("prompt".into(), json!(extract_text_content(content)));
    map
}

pub fn pre_tool_payload(
    session_id: Option<&str>,
    name: &str,
    arguments: &Value,
    call_id: &str,
) -> Map<String, Value> {
    let mut map = base(session_id, "PreToolUse");
    map.insert("tool_name".into(), json!(name));
    map.insert("tool_input".into(), arguments.clone());
    map.insert("tool_use_id".into(), json!(call_id));
    map
}

pub fn post_tool_payload(
    session_id: Option<&str>,
    name: &str,
    arguments: &Value,
    call_id: &str,
    result: &[Value],
) -> Map<String, Value> {
    let mut map = pre_tool_payload(session_id, name, arguments, call_id);
    map.insert("hook_event_name".into(), json!("PostToolUse"));
    map.insert("tool_response".into(), json!(extract_text_content(result)));
    map
}

pub fn stop_payload(session_id: &str) -> Map<String, Value> {
    let mut map = base(Some(session_id), "Stop");
    map.insert("stop_hook_active".into(), json!(false));
    map
}

/// `SubagentStart`/`SubagentStop`; `session_id` is the child's, when the child is known.
pub fn subagent_payload(
    event: &str,
    agent_id: &str,
    child_session_id: Option<&str>,
) -> Map<String, Value> {
    let mut map = base(child_session_id, event);
    map.insert("agent_id".into(), json!(agent_id));
    map.insert("agent_type".into(), json!(SUBAGENT_TYPE));
    if event == "SubagentStop" {
        map.insert("stop_hook_active".into(), json!(false));
    }
    map
}

#[cfg(test)]
mod tests;
