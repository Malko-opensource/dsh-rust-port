//! Port of `@deepseek-ai/dsh-hooks-codex` (`packages/experimental/hooks-codex`): runs Codex `hooks.json` command
//! hooks. Ported: `config.ts` whole; from `index.ts` the plugin configuration, loading, the Codex payloads and the
//! hook-point decisions. The per-point runner is `hooks_claude_code::Bridge` with the Codex dialect (no trailing
//! stdin newline, no `CLAUDE_PROJECT_DIR`, plain stdout as context for `SessionStart`/`UserPromptSubmit`, no `ask`).

use crate::experimental::hook_protocol::{CommandHook, MatcherMode};
use crate::experimental::hooks_claude_code::{
    assert_positive_integer, extract_text_content, parse_groups, read_json, Bridge, ParsedConfig,
};
use serde_json::{json, Map, Value};

pub const NAME: &str = "hooks-codex";
pub const INJECT: [&str; 3] = ["shell", "agents", "workingDirectory"];
pub const CODEX_EVENTS: [&str; 5] = [
    "PreToolUse",
    "PostToolUse",
    "SessionStart",
    "UserPromptSubmit",
    "Stop",
];

/// `parseCodexConfig`; skipped entries carry the reason (`unsupported "<type>" hook` or `async hook`).
pub fn parse_codex_config(raw: &Value) -> Result<ParsedConfig, String> {
    parse_groups(raw, &CODEX_EVENTS, MatcherMode::Codex, &|hook| {
        let kind = hook
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("command");
        if kind != "command" {
            return Err(format!("unsupported \"{kind}\" hook"));
        }
        if hook.get("async") == Some(&Value::Bool(true)) {
            return Err("async hook".into());
        }
        let Some(command) = hook.get("command").and_then(Value::as_str) else {
            return Ok(None);
        };
        let timeout = hook
            .get("timeout")
            .and_then(Value::as_f64)
            .or_else(|| hook.get("timeoutSec").and_then(Value::as_f64));
        Ok(Some(CommandHook {
            command: command.to_string(),
            timeout_sec: timeout,
        }))
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub config_path: String,
    pub model: String,
    pub default_timeout_ms: f64,
    pub stderr_summary_max_chars: f64,
}

impl Config {
    pub fn parse(value: &Value) -> Result<Config, String> {
        let mut base = value.clone();
        let model = match base.as_object_mut().and_then(|o| o.remove("model")) {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(s)) => s,
            Some(other) => {
                return Err(format!(
                    "$.model expected string but got {}",
                    crate::experimental::hook_protocol::stringify(&other)
                ))
            }
        };
        let shared = crate::experimental::hooks_claude_code::Config::parse(&base)?;
        Ok(Config {
            config_path: shared.config_path,
            model,
            default_timeout_ms: shared.default_timeout_ms,
            stderr_summary_max_chars: shared.stderr_summary_max_chars,
        })
    }
}

/// `apply`'s load step with the Codex warnings.
pub fn load(config: &Config) -> Result<(Bridge, Vec<String>), String> {
    assert_positive_integer(
        NAME,
        "stderrSummaryMaxChars",
        config.stderr_summary_max_chars,
    )?;
    let mut warnings = Vec::new();
    let parsed = match read_json(&config.config_path)
        .and_then(|raw| parse_codex_config(&raw).map_err(|e| format!("SyntaxError: {e}")))
    {
        Ok(parsed) => {
            for s in &parsed.skipped {
                warnings.push(format!(
                    "{NAME}: skipping {} on {} (only sync command hooks run)",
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
    Ok((
        Bridge {
            dialect: MatcherMode::Codex,
            parsed,
            default_timeout_ms: config.default_timeout_ms,
            stderr_summary_max_chars: config.stderr_summary_max_chars as usize,
            project_dir: None,
            updated_input_warning: false,
        },
        warnings,
    ))
}

fn base(session_id: Option<&str>, event: &str, model: &str) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("session_id".into(), json!(session_id.unwrap_or("")));
    map.insert("transcript_path".into(), Value::Null);
    map.insert("hook_event_name".into(), json!(event));
    map.insert("model".into(), json!(model));
    map.insert("permission_mode".into(), json!("default"));
    map
}

/// `turnBase`: `turn_id` is the session's last turn (`0` without an agent) as a string.
fn turn_base(
    session_id: Option<&str>,
    event: &str,
    model: &str,
    last_turn: u64,
) -> Map<String, Value> {
    let mut map = base(session_id, event, model);
    map.insert("turn_id".into(), json!(last_turn.to_string()));
    map
}

pub fn session_start_payload(session_id: &str, source: &str, model: &str) -> Map<String, Value> {
    let mut map = base(Some(session_id), "SessionStart", model);
    map.insert("source".into(), json!(source));
    map
}

pub fn prompt_payload(
    session_id: &str,
    turn: u64,
    content: &[Value],
    model: &str,
) -> Map<String, Value> {
    let mut map = base(Some(session_id), "UserPromptSubmit", model);
    map.insert("turn_id".into(), json!(turn.to_string()));
    map.insert("prompt".into(), json!(extract_text_content(content)));
    map
}

/// `commandOf`: the string `command` argument, or `""`.
pub fn command_of(arguments: &Value) -> String {
    arguments
        .get("command")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

pub fn pre_tool_payload(
    session_id: Option<&str>,
    last_turn: u64,
    name: &str,
    arguments: &Value,
    call_id: &str,
    model: &str,
) -> Map<String, Value> {
    let mut map = turn_base(session_id, "PreToolUse", model, last_turn);
    map.insert("tool_name".into(), json!(name));
    map.insert(
        "tool_input".into(),
        json!({ "command": command_of(arguments) }),
    );
    map.insert("tool_use_id".into(), json!(call_id));
    map
}

pub fn post_tool_payload(
    session_id: Option<&str>,
    last_turn: u64,
    name: &str,
    arguments: &Value,
    call_id: &str,
    result: &[Value],
    model: &str,
) -> Map<String, Value> {
    let mut map = pre_tool_payload(session_id, last_turn, name, arguments, call_id, model);
    map.insert("hook_event_name".into(), json!("PostToolUse"));
    map.insert("tool_response".into(), json!(extract_text_content(result)));
    map
}

pub fn stop_payload(session_id: &str, last_turn: u64, model: &str) -> Map<String, Value> {
    let mut map = turn_base(Some(session_id), "Stop", model, last_turn);
    map.insert("stop_hook_active".into(), json!(false));
    map.insert("last_assistant_message".into(), Value::Null);
    map
}

#[cfg(test)]
mod tests;
