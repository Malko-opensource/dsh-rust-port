//! Port of `src/config.ts`: Timeline settings, their defaults, and the loader's validation.
//!
//! Live (`volatile`) settings are a host concern: the host re-reads [`Config`] on each use.

use serde_json::{Map, Value};

use super::json::stringify;
use crate::scalar_ops::number_text;

use super::defaults::{SUMMARY_PROMPT, TASK_PROMPT};
use super::periods::{report_periods, valid_report_periods};
use super::policy::{
    app_language, DEFAULT_REPORT_INTERVAL_MS, DEFAULT_ROLLUP_FACTORS, LANGUAGES, MINUTE_MS,
    PROMPT_LIMIT,
};

/// Profile-owned task tracking, report cadence, and summarization settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub reports_enabled: bool,
    pub interval_ms: f64,
    pub rollup_factors: Vec<f64>,
    pub language: String,
    /// Host display language (`appLanguage` of the locale preference).
    pub ui_language: String,
    pub progress_decimals: u8,
    pub segmented_progress: bool,
    pub allow_todo: bool,
    pub auto_open_sidebar: bool,
    pub reminder_iterations: f64,
    pub max_tasks: usize,
    pub max_trees: usize,
    pub max_concurrent: usize,
    pub timeout_ms: f64,
    pub max_response_bytes: usize,
    pub task_prompt: String,
    pub summary_prompt: String,
    pub level_prompts: Vec<String>,
    pub report_max_tokens: u32,
    pub report_reasoning_effort: Option<String>,
}

impl Config {
    /// Every default, with the UI language read from `locale`.
    pub fn defaults(locale: &str) -> Self {
        Self {
            reports_enabled: true,
            interval_ms: DEFAULT_REPORT_INTERVAL_MS,
            rollup_factors: DEFAULT_ROLLUP_FACTORS.to_vec(),
            language: "ui".into(),
            ui_language: app_language(locale).into(),
            progress_decimals: 2,
            segmented_progress: true,
            allow_todo: false,
            auto_open_sidebar: true,
            reminder_iterations: 24.0,
            max_tasks: 500,
            max_trees: 30,
            max_concurrent: 2,
            timeout_ms: 120_000.0,
            max_response_bytes: 65_536,
            task_prompt: TASK_PROMPT.into(),
            summary_prompt: SUMMARY_PROMPT.into(),
            level_prompts: Vec::new(),
            report_max_tokens: 4096,
            report_reasoning_effort: None,
        }
    }
}

/// One refused setting: its key path (names and array indexes) and the loader's message.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfigIssue {
    pub path: Vec<Value>,
    pub message: String,
}

/// Array nesting at which V8's recursive `Array.prototype.join` (inside `String(value)`)
/// overflows. An APPROXIMATION (the limit depends on the engine and the stack in use): measured
/// on this machine with Node 26.13.1, `String(JSON.parse("[[...1...]]"))` last passed at 4,435
/// levels (Codex a8: 4,436 threw) and at 4,437 in another fresh `node -e` process; the port uses
/// the lower figure.
const JOIN_STACK_LEVELS: usize = 4_435;

/// `${value}` in a template literal (`String(value)`) for a JSON value, without recursion. Past
/// [`JOIN_STACK_LEVELS`] the original's validator throws V8's `RangeError` instead of a
/// `ValidationError`; the port reports it as an issue with no path and V8's message.
fn js_string(value: &Value) -> Result<String, ConfigIssue> {
    let scalar = |value: &Value, out: &mut String| match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(&b.to_string()),
        Value::Number(n) => out.push_str(&number_text(n.as_f64().unwrap_or(f64::NAN))),
        Value::String(s) => out.push_str(s),
        Value::Object(_) => out.push_str("[object Object]"),
        Value::Array(_) => {}
    };
    let mut out = String::new();
    let Value::Array(items) = value else {
        scalar(value, &mut out);
        return Ok(out);
    };
    // `Array.prototype.join(',')`: null and undefined elements read as empty.
    let mut stack = vec![(items.iter(), true)];
    while let Some((items, first)) = stack.last_mut() {
        let Some(item) = items.next() else {
            stack.pop();
            continue;
        };
        if !*first {
            out.push(',');
        }
        *first = false;
        match item {
            Value::Null => {}
            Value::Array(inner) => {
                if stack.len() >= JOIN_STACK_LEVELS {
                    return Err(ConfigIssue {
                        path: Vec::new(),
                        message: super::storage::STACK_OVERFLOW.into(),
                    });
                }
                stack.push((inner.iter(), true));
            }
            item => scalar(item, &mut out),
        }
    }
    Ok(out)
}

/// schemastery's `ValidationError`: `$.key[index] message`, or the bare message at the root.
fn issue(path: Vec<Value>, message: String) -> ConfigIssue {
    let mut prefix = String::from("$");
    for segment in &path {
        match segment {
            Value::String(key) => {
                prefix.push('.');
                prefix.push_str(key);
            }
            index => prefix.push_str(&format!("[{index}]")),
        }
    }
    let message = if prefix == "$" {
        message
    } else {
        format!("{prefix} {message}")
    };
    ConfigIssue { path, message }
}

fn at(key: &str) -> Vec<Value> {
    vec![Value::from(key)]
}

/// `checkWithinRange`: the upper bound first.
fn range(path: &[Value], what: &str, n: f64, min: f64, max: f64) -> Result<(), ConfigIssue> {
    if n > max {
        return Err(issue(
            path.to_vec(),
            format!(
                "expected {what} <= {} but got {}",
                number_text(max),
                number_text(n)
            ),
        ));
    }
    if n < min {
        return Err(issue(
            path.to_vec(),
            format!(
                "expected {what} >= {} but got {}",
                number_text(min),
                number_text(n)
            ),
        ));
    }
    Ok(())
}

/// `Schema.number()` with bounds and an optional step of 1 (`(data - min) % 1 === 0`).
fn number_at(
    path: &[Value],
    value: &Value,
    min: f64,
    max: f64,
    step: bool,
) -> Result<f64, ConfigIssue> {
    let Some(n) = value.as_f64().filter(|_| value.is_number()) else {
        return Err(issue(
            path.to_vec(),
            format!("expected number but got {}", js_string(value)?),
        ));
    };
    range(path, "number", n, min, max)?;
    if step && (n - min) % 1.0 != 0.0 {
        return Err(issue(
            path.to_vec(),
            format!("expected number multiple of 1 but got {}", number_text(n)),
        ));
    }
    Ok(n)
}

/// A setting that is absent or `null` takes its default.
fn given<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    map.get(key).filter(|value| !value.is_null())
}

fn number(
    map: &Map<String, Value>,
    key: &str,
    min: f64,
    max: f64,
    default: f64,
) -> Result<f64, ConfigIssue> {
    match given(map, key) {
        None => Ok(default),
        Some(value) => number_at(&at(key), value, min, max, true),
    }
}

fn boolean(map: &Map<String, Value>, key: &str, default: bool) -> Result<bool, ConfigIssue> {
    match given(map, key) {
        None => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(value) => Err(issue(
            at(key),
            format!("expected boolean but got {}", js_string(value)?),
        )),
    }
}

fn string_at(path: &[Value], value: &Value, min: usize, max: usize) -> Result<String, ConfigIssue> {
    let Value::String(s) = value else {
        return Err(issue(
            path.to_vec(),
            format!("expected string but got {}", js_string(value)?),
        ));
    };
    range(
        path,
        "string length",
        crate::experimental::liveshare_protocol::js_string::len(s) as f64,
        min as f64,
        max as f64,
    )?;
    Ok(s.clone())
}

fn text(
    map: &Map<String, Value>,
    key: &str,
    min: usize,
    max: usize,
    default: &str,
) -> Result<String, ConfigIssue> {
    match given(map, key) {
        None => Ok(default.into()),
        Some(value) => string_at(&at(key), value, min, max),
    }
}

fn array<'a>(
    map: &'a Map<String, Value>,
    key: &str,
    max: usize,
) -> Result<Option<&'a Vec<Value>>, ConfigIssue> {
    match given(map, key) {
        None => Ok(None),
        Some(Value::Array(items)) => {
            range(
                &at(key),
                "array length",
                items.len() as f64,
                f64::NEG_INFINITY,
                max as f64,
            )?;
            Ok(Some(items))
        }
        Some(value) => Err(issue(
            at(key),
            format!("expected array but got {}", js_string(value)?),
        )),
    }
}

/// `===` between a constant and the data: numbers by value (`1.0`, `1` and `1e0` are one number).
fn strict_equals(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (a, b) => a == b,
    }
}

/// `Schema.union` of constants: `expected "a" | "b" but got <JSON.stringify(data)>`.
fn one_of(
    map: &Map<String, Value>,
    key: &str,
    choices: &[Value],
) -> Result<Option<Value>, ConfigIssue> {
    match given(map, key) {
        None => Ok(None),
        Some(value) if choices.iter().any(|choice| strict_equals(choice, value)) => {
            Ok(Some(value.clone()))
        }
        Some(value) => Err(issue(
            at(key),
            format!(
                "expected {} but got {}",
                choices
                    .iter()
                    .map(stringify)
                    .collect::<Vec<_>>()
                    .join(" | "),
                stringify(value)
            ),
        )),
    }
}

/// Validate one profile's Timeline settings as the loader does (`Config['~standard'].validate`):
/// settings in schema order, the first refusal wins, then the cadence check.
pub fn parse_config(input: &Value, locale: &str) -> Result<Config, ConfigIssue> {
    let empty = Map::new();
    let map = match input {
        Value::Null => &empty,
        Value::Object(map) => map,
        other => {
            return Err(issue(
                Vec::new(),
                format!("expected object but got {}", js_string(other)?),
            ))
        }
    };
    let d = Config::defaults(locale);
    let reports_enabled = boolean(map, "reportsEnabled", true)?;
    let interval_ms = number(map, "intervalMs", MINUTE_MS, 86_400_000.0, d.interval_ms)?;
    let rollup_factors = match array(map, "rollupFactors", 4)? {
        None => d.rollup_factors.clone(),
        Some(items) => items
            .iter()
            .enumerate()
            .map(|(i, item)| match item {
                // A missing element stays; the cadence check refuses it.
                Value::Null => Ok(f64::NAN),
                item => number_at(
                    &[Value::from("rollupFactors"), Value::from(i)],
                    item,
                    1.0 + f64::EPSILON,
                    10080.0,
                    false,
                ),
            })
            .collect::<Result<_, _>>()?,
    };
    let languages: Vec<Value> = LANGUAGES.iter().map(|&l| Value::from(l)).collect();
    let language = match one_of(map, "language", &languages)? {
        Some(Value::String(language)) => language,
        _ => d.language.clone(),
    };
    let decimals: Vec<Value> = (0..4).map(Value::from).collect();
    let progress_decimals = match one_of(map, "progressDecimals", &decimals)? {
        Some(value) => value.as_f64().map_or(2, |n| n as u8),
        None => 2,
    };
    let segmented_progress = boolean(map, "segmentedProgress", true)?;
    let allow_todo = boolean(map, "allowTodo", false)?;
    let auto_open_sidebar = boolean(map, "autoOpenSidebar", true)?;
    let reminder_iterations = number(
        map,
        "reminderIterations",
        1.0,
        9_007_199_254_740_991.0,
        24.0,
    )?;
    let max_tasks = number(map, "maxTasks", 1.0, 1000.0, 500.0)? as usize;
    let max_trees = number(map, "maxTrees", 1.0, 100.0, 30.0)? as usize;
    let max_concurrent = number(map, "maxConcurrent", 1.0, 8.0, 2.0)? as usize;
    let timeout_ms = number(map, "timeoutMs", 1.0, 600_000.0, 120_000.0)?;
    let max_response_bytes = number(map, "maxResponseBytes", 1.0, 1_048_576.0, 65_536.0)? as usize;
    let report_max_tokens = number(map, "reportMaxTokens", 1.0, 32_768.0, 4096.0)? as u32;
    let report_reasoning_effort = match given(map, "reportReasoningEffort") {
        None => None,
        Some(value) => Some(string_at(&at("reportReasoningEffort"), value, 0, 64)?),
    };
    let task_prompt = text(map, "taskPrompt", 0, PROMPT_LIMIT, TASK_PROMPT)?;
    let summary_prompt = text(map, "summaryPrompt", 1, PROMPT_LIMIT, SUMMARY_PROMPT)?;
    let level_prompts = match array(map, "levelPrompts", 5)? {
        None => Vec::new(),
        Some(items) => items
            .iter()
            .enumerate()
            .map(|(i, item)| match item {
                // `levelPrompts[level]?.trim()` reads a missing entry as no guidance.
                Value::Null => Ok(String::new()),
                item => string_at(
                    &[Value::from("levelPrompts"), Value::from(i)],
                    item,
                    0,
                    PROMPT_LIMIT,
                ),
            })
            .collect::<Result<_, _>>()?,
    };
    let config = Config {
        reports_enabled,
        interval_ms,
        rollup_factors,
        language,
        ui_language: d.ui_language.clone(),
        progress_decimals,
        segmented_progress,
        allow_todo,
        auto_open_sidebar,
        reminder_iterations,
        max_tasks,
        max_trees,
        max_concurrent,
        timeout_ms,
        max_response_bytes,
        task_prompt,
        summary_prompt,
        level_prompts,
        report_max_tokens,
        report_reasoning_effort,
    };
    if !valid_report_periods(&report_periods(config.interval_ms, &config.rollup_factors)) {
        return Err(ConfigIssue {
            path: at("rollupFactors"),
            message: "Timeline report periods must increase and stay within seven days.".into(),
        });
    }
    Ok(config)
}
