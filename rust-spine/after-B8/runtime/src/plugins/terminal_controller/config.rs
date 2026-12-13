//! The controller's `Config` (deployment limits and an optional shell profile) and the request checks of `index.ts`.
use super::types::TerminalShell;
use serde_json::Value;

/// `TerminalController.Config`, with the Schemastery defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// Explicit shell profile; absent uses the execution environment's default shell.
    pub shell: Option<TerminalShell>,
    /// Executable names or paths checked for the new-terminal shell selector.
    pub shell_candidates: Vec<String>,
    pub max_terminals: f64,
    pub max_agent_terminals: f64,
    pub max_cols: f64,
    pub max_rows: f64,
    pub scrollback: f64,
    pub max_buffered_bytes: f64,
    pub max_input_bytes: f64,
    pub dispose_grace_ms: f64,
    pub unattended_timeout_ms: f64,
    pub activity_poll_interval_ms: f64,
    pub cleanup_retry_ms: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            shell: None,
            shell_candidates: ["zsh", "bash", "fish", "pwsh", "powershell", "cmd"]
                .map(String::from)
                .to_vec(),
            max_terminals: 8.0,
            max_agent_terminals: 4.0,
            max_cols: 500.0,
            max_rows: 200.0,
            scrollback: 1000.0,
            max_buffered_bytes: 2.0 * 1024.0 * 1024.0,
            max_input_bytes: 64.0 * 1024.0,
            dispose_grace_ms: 1000.0,
            unattended_timeout_ms: 7_200_000.0,
            activity_poll_interval_ms: 30_000.0,
            cleanup_retry_ms: 60_000.0,
        }
    }
}

const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

impl Config {
    /// Read a plugin configuration object: absent keys take their defaults; numbers must be integers within the
    /// Schemastery bounds (`step(1)`, `min`, `max`). Known difference: the failure texts are the port's own, not
    /// Schemastery's.
    pub fn from_value(value: &Value) -> Result<Self, String> {
        let defaults = Self::default();
        let number = |key: &str, fallback: f64, min: f64, max: f64| -> Result<f64, String> {
            match value.get(key) {
                None | Some(Value::Null) => Ok(fallback),
                Some(Value::Number(number)) => {
                    let n = number.as_f64().unwrap_or(f64::NAN);
                    if n.trunc() != n || n < min || n > max {
                        Err(format!(
                            "terminal-controller: {key} must be an integer from {min} to {max}"
                        ))
                    } else {
                        Ok(n)
                    }
                }
                Some(_) => Err(format!("terminal-controller: {key} must be a number")),
            }
        };
        let shell = match value.get("shell") {
            None | Some(Value::Null) => None,
            Some(Value::Object(shell)) => {
                let text = |key: &str| shell.get(key).and_then(Value::as_str).map(str::to_owned);
                let (Some(path), Some(name)) = (text("path"), text("name")) else {
                    return Err("terminal-controller: shell needs a path and a name".into());
                };
                let args = match shell.get("args") {
                    None | Some(Value::Null) => Vec::new(),
                    Some(Value::Array(args)) => args
                        .iter()
                        .map(|arg| {
                            arg.as_str()
                                .map(str::to_owned)
                                .ok_or("terminal-controller: shell args must be strings")
                        })
                        .collect::<Result<_, _>>()?,
                    Some(_) => return Err("terminal-controller: shell args must be strings".into()),
                };
                Some(TerminalShell { path, name, args })
            }
            Some(_) => return Err("terminal-controller: shell must be an object".into()),
        };
        let shell_candidates = match value.get("shellCandidates") {
            None | Some(Value::Null) => defaults.shell_candidates.clone(),
            Some(Value::Array(items)) => items
                .iter()
                .map(|item| match item.as_str() {
                    Some(text) if !text.is_empty() => Ok(text.to_owned()),
                    _ => Err(
                        "terminal-controller: shellCandidates must be non-empty strings"
                            .to_string(),
                    ),
                })
                .collect::<Result<_, _>>()?,
            Some(_) => return Err("terminal-controller: shellCandidates must be an array".into()),
        };
        Ok(Self {
            shell,
            shell_candidates,
            max_terminals: number("maxTerminals", defaults.max_terminals, 1.0, f64::INFINITY)?,
            max_agent_terminals: number(
                "maxAgentTerminals",
                defaults.max_agent_terminals,
                1.0,
                f64::INFINITY,
            )?,
            max_cols: number("maxCols", defaults.max_cols, 2.0, f64::INFINITY)?,
            max_rows: number("maxRows", defaults.max_rows, 1.0, f64::INFINITY)?,
            scrollback: number("scrollback", defaults.scrollback, 0.0, f64::INFINITY)?,
            max_buffered_bytes: number(
                "maxBufferedBytes",
                defaults.max_buffered_bytes,
                1024.0,
                f64::INFINITY,
            )?,
            max_input_bytes: number(
                "maxInputBytes",
                defaults.max_input_bytes,
                1.0,
                f64::INFINITY,
            )?,
            dispose_grace_ms: number(
                "disposeGraceMs",
                defaults.dispose_grace_ms,
                1.0,
                f64::INFINITY,
            )?,
            unattended_timeout_ms: number(
                "unattendedTimeoutMs",
                defaults.unattended_timeout_ms,
                0.0,
                MAX_SAFE,
            )?,
            activity_poll_interval_ms: number(
                "activityPollIntervalMs",
                defaults.activity_poll_interval_ms,
                1.0,
                MAX_SAFE,
            )?,
            cleanup_retry_ms: number("cleanupRetryMs", defaults.cleanup_retry_ms, 1.0, MAX_SAFE)?,
        })
    }

    /// The timing part handed to each terminal's retention owner.
    pub fn retention(&self) -> super::retention::RetentionPolicy {
        super::retention::RetentionPolicy {
            unattended_timeout_ms: self.unattended_timeout_ms,
            activity_poll_interval_ms: self.activity_poll_interval_ms,
            cleanup_retry_ms: self.cleanup_retry_ms,
        }
    }

    /// `dimensions(cols, rows)`: safe integers within `2..=maxCols` and `1..=maxRows`.
    pub fn dimensions(&self, cols: f64, rows: f64) -> Result<(), String> {
        if !safe_integer(cols)
            || cols < 2.0
            || cols > self.max_cols
            || !safe_integer(rows)
            || rows < 1.0
            || rows > self.max_rows
        {
            return Err("Terminal dimensions exceed the configured limits".into());
        }
        Ok(())
    }
}

/// `Number.isSafeInteger`.
pub fn safe_integer(value: f64) -> bool {
    value.is_finite() && value.trunc() == value && value.abs() <= MAX_SAFE
}

/// `terminalTitle(title)`: 1–120 UTF-16 code units before trimming, not blank; the trimmed title.
pub fn terminal_title(title: &str) -> Result<String, String> {
    let trimmed = js_trim(title);
    if trimmed.is_empty() || title.encode_utf16().count() > 120 {
        return Err("Terminal title must contain 1–120 characters".into());
    }
    Ok(trimmed.to_owned())
}

/// `/^[\w-]{1,128}$/u`: a caller-generated terminal identity.
pub fn valid_terminal_id(id: &str) -> bool {
    (1..=128).contains(&id.chars().count())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// `String.prototype.trim`: ECMAScript WhiteSpace and LineTerminator code points.
/// DEDUP at integration: copy of `plugins::fs::schema::js_trim` (not mounted yet).
pub fn js_trim(text: &str) -> &str {
    let js_space = |c: char| {
        matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
            | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
    };
    text.trim_matches(js_space)
}
