//! `@deepseek-ai/dsh-repeat-tool-reminder` (packages/guard/repeat-tool-reminder):
//! advisory per-agent detector of consecutive identical model-direct tool
//! calls. Executions are observed through `interim_host::ToolPostExecute`.
use super::interim_host::{ToolExecution, ToolPostExecute};
use super::{js_len, js_slice_to, text_block, user_message};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentDisposed, AgentPreStep, PreStep, PreStepNext};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugin_host::registries::agents::PreStepDecision;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The gentle first-threshold reminder.
pub const GENTLE_REMINDER: &str = "You are repeating the exact same tool call with identical arguments. Carefully analyze the previous result before calling again: if the task is not complete, try a different approach or different arguments instead of repeating the call.";

/// `detailedReminder(toolName, count, canonicalArguments)`.
pub fn detailed_reminder(tool_name: &str, count: u64, canonical_arguments: &str) -> String {
    format!(
        "Repeated tool call detected:\n- tool: {tool_name}\n- consecutive_calls: {count}\n- arguments: {canonical_arguments}\nThe repeated calls are not making progress. Do not call this tool with these exact arguments again. Inspect the latest result and choose a different action, different arguments, or finish the task if enough evidence has been gathered."
    )
}

/// JavaScript `Number.prototype.toString()` (Number::toString, ECMA-262
/// 6.1.6.1.20) over the shortest round-trip digits.
pub fn js_number_string(value: f64) -> String {
    if value == 0.0 {
        return "0".into();
    }
    if !value.is_finite() {
        return "null".into();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let scientific = format!("{:e}", value.abs());
    let (mantissa, exponent) = scientific.split_once('e').expect("scientific form");
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let n = exponent.parse::<i64>().expect("exponent") + 1;
    let digits = ties_to_even(value.abs(), digits, n);
    let k = digits.len() as i64;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        let e = if e >= 0 { format!("+{e}") } else { e.to_string() };
        if k == 1 {
            format!("{digits}e{e}")
        } else {
            format!("{}.{}e{e}", &digits[..1], &digits[1..])
        }
    };
    format!("{sign}{body}")
}

/// Number::toString step 5: of two shortest digit strings equally close to
/// the value, the even one. Rust's shortest formatting rounds such a tie
/// up (78125 / 2^17 prints `…063`; JavaScript prints `…062`).
fn ties_to_even(x: f64, digits: String, n: i64) -> String {
    let exact = format!("{x:.800e}");
    let Some((mantissa, exponent)) = exact.split_once('e') else {
        return digits;
    };
    let exact_digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exact_digits = exact_digits.trim_end_matches('0');
    let k = digits.len();
    let tie = exponent.parse::<i64>().ok().map(|exponent| exponent + 1) == Some(n)
        && exact_digits.len() == k + 1
        && exact_digits.ends_with('5');
    let Some(lower) = tie.then(|| exact_digits[..k].parse::<u64>().ok()).flatten() else {
        return digits;
    };
    let even = if lower % 2 == 0 { lower } else { lower + 1 };
    let text = even.to_string();
    let round_trips = text.len() == k
        && format!("{text}e{}", n - k as i64).parse::<f64>().ok() == Some(x);
    if round_trips {
        text.trim_end_matches('0').to_owned()
    } else {
        digits
    }
}

/// An array-index key (`CanonicalNumericIndexString` below 2^32 - 1), which
/// JavaScript objects enumerate first, in ascending numeric order.
fn array_index(key: &str) -> Option<u32> {
    let index: u32 = key.parse().ok()?;
    (index != u32::MAX && index.to_string() == key).then_some(index)
}

/// `JSON.stringify(value)` (or, `sorted`, `JSON.stringify(sortJsonValue(value))`)
/// with JavaScript's number text and own-property order: array-index keys
/// first in ascending order, then the other keys in insertion order (sorted
/// by UTF-16 code units when `sorted`).
fn stringify_js(value: &Value, sorted: bool, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Value::Number(number) => out.push_str(&js_number_string(number.as_f64().unwrap_or(f64::NAN))),
        Value::String(text) => out.push_str(&super::json_string(text)),
        Value::Array(items) => {
            out.push('[');
            for (position, item) in items.iter().enumerate() {
                if position > 0 {
                    out.push(',');
                }
                stringify_js(item, sorted, out);
            }
            out.push(']');
        }
        Value::Object(record) => {
            let mut indexes: Vec<(u32, &String)> = Vec::new();
            let mut names: Vec<&String> = Vec::new();
            for key in record.keys() {
                // `sorted[key] = …` on `{}` never makes an own `__proto__`
                // (JSON.parse does, so an unsorted object keeps it).
                if sorted && key == "__proto__" {
                    continue;
                }
                match array_index(key) {
                    Some(index) => indexes.push((index, key)),
                    None => names.push(key),
                }
            }
            indexes.sort_by_key(|(index, _)| *index);
            if sorted {
                names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            }
            out.push('{');
            let keys = indexes.into_iter().map(|(_, key)| key).chain(names);
            for (position, key) in keys.enumerate() {
                if position > 0 {
                    out.push(',');
                }
                out.push_str(&super::json_string(key));
                out.push(':');
                stringify_js(&record[key], sorted, out);
            }
            out.push('}');
        }
    }
}

/// `canonicalize(arguments)`: deep key-sort, then stringify.
pub fn canonicalize(arguments: &Value) -> String {
    let mut out = String::new();
    stringify_js(arguments, true, &mut out);
    out
}

/// `JSON.stringify(value)` of a JSON-parsed value.
pub fn js_stringify(value: &Value) -> String {
    let mut out = String::new();
    stringify_js(value, false, &mut out);
    out
}

/// `wildcardToRegExp(pattern)`.
pub fn wildcard(pattern: &str) -> regex::Regex {
    let escaped: Vec<String> = pattern.split('*').map(regex::escape).collect();
    regex::Regex::new(&format!("^{}$", escaped.join(".*"))).expect("escaped wildcard")
}

/// `previewArguments(canonical, cap)`.
pub fn preview_arguments(canonical: &str, cap: usize) -> String {
    let length = js_len(canonical);
    if length <= cap {
        return canonical.to_owned();
    }
    format!(
        "{}… (+{} more chars)",
        js_slice_to(canonical, cap),
        length - cap
    )
}

fn js_number_text(value: &Value) -> String {
    match value {
        Value::Number(number) => super::js_number(number.as_f64().unwrap_or(f64::NAN)),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// `validateThresholds(values)`: sorted ascending.
pub fn validate_thresholds(values: &[Value]) -> Result<Vec<u64>, String> {
    if values.is_empty() {
        return Err("repeat-tool-reminder: `thresholds` must not be empty".into());
    }
    let mut out = Vec::new();
    for value in values {
        match value.as_f64() {
            Some(number) if number.fract() == 0.0 && number >= 2.0 => out.push(number as u64),
            _ => {
                return Err(format!(
                    "repeat-tool-reminder: invalid threshold {} — every threshold must be an integer >= 2",
                    js_number_text(value)
                ))
            }
        }
    }
    let mut unique = out.clone();
    unique.sort_unstable();
    unique.dedup();
    if unique.len() != out.len() {
        return Err("repeat-tool-reminder: `thresholds` must not contain duplicates".into());
    }
    Ok(unique)
}

/// Resolved guard configuration and per-agent chains.
pub struct Guard {
    thresholds: Vec<u64>,
    include: Vec<regex::Regex>,
    exclude: Vec<regex::Regex>,
    restart: Vec<regex::Regex>,
    preview_chars: usize,
    /// Chains keyed by agent id and agent instance (the original's
    /// `WeakMap<Agent, Chain>`): a later agent with the same id has its own
    /// chain, and a late result of the old instance never touches it.
    chains: Mutex<HashMap<(String, usize), (String, u64)>>,
}

fn patterns(config: &Value, key: &str, default: &[&str]) -> Result<Vec<regex::Regex>, String> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(default.iter().map(|pattern| wildcard(pattern)).collect()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map(wildcard)
                    .ok_or_else(|| format!("repeat-tool-reminder: `{key}` must be a list of strings"))
            })
            .collect(),
        Some(_) => Err(format!("repeat-tool-reminder: `{key}` must be a list of strings")),
    }
}

impl Guard {
    /// Validate the plugin config (`apply` load-time checks).
    pub fn new(config: &Value) -> Result<Self, String> {
        let thresholds = match config.get("thresholds") {
            None | Some(Value::Null) => validate_thresholds(&[json!(3), json!(5), json!(8)])?,
            Some(Value::Array(values)) => validate_thresholds(values)?,
            Some(_) => return Err("repeat-tool-reminder: `thresholds` must be a list".into()),
        };
        let preview = config
            .get("argumentsPreviewChars")
            .cloned()
            .unwrap_or(json!(500));
        let preview_chars = match preview.as_f64() {
            Some(number) if number.fract() == 0.0 && number >= 1.0 => number as usize,
            _ => {
                return Err(format!(
                    "repeat-tool-reminder: invalid argumentsPreviewChars {} — must be an integer >= 1",
                    js_number_text(&preview)
                ))
            }
        };
        Ok(Self {
            thresholds,
            include: patterns(config, "include", &[])?,
            exclude: patterns(config, "exclude", &[])?,
            restart: patterns(config, "restartCountAfter", &[])?,
            preview_chars,
            chains: Mutex::default(),
        })
    }

    fn tracked(&self, name: &str) -> bool {
        if !self.include.is_empty() && !self.include.iter().any(|pattern| pattern.is_match(name)) {
            return false;
        }
        !self.exclude.iter().any(|pattern| pattern.is_match(name))
    }

    /// `observe(exec, result)`: advance the chain, returning the reminder
    /// text and the chain count.
    pub fn observe_text(
        &self,
        agent: &str,
        instance: usize,
        name: &str,
        arguments: &Value,
        is_error: bool,
    ) -> Option<(String, u64)> {
        if !is_error && self.restart.iter().any(|pattern| pattern.is_match(name)) {
            self.forget(agent, instance);
            return None;
        }
        if !self.tracked(name) {
            return None;
        }
        let canonical = canonicalize(arguments);
        let key = format!("[{},{}]", super::json_string(name), super::json_string(&canonical));
        let count = {
            let mut chains = self.chains.lock().unwrap();
            let chain = (agent.to_owned(), instance);
            let count = match chains.get(&chain) {
                Some((previous, count)) if *previous == key => count + 1,
                _ => 1,
            };
            chains.insert(chain, (key, count));
            count
        };
        if !self.thresholds.contains(&count) {
            return None;
        }
        let text = if count == self.thresholds[0] {
            GENTLE_REMINDER.to_owned()
        } else {
            detailed_reminder(name, count, &preview_arguments(&canonical, self.preview_chars))
        };
        Some((text, count))
    }

    fn observe(&self, exec: &ToolExecution) -> Option<Value> {
        // Model-direct executions only (index.ts:206).
        if exec.parent.is_some() {
            return None;
        }
        let (text, count) = self.observe_text(
            &exec.agent.id(),
            instance_of(&exec.agent),
            &exec.name,
            &exec.arguments,
            exec.is_error,
        )?;
        Some(user_message(
            vec![text_block(text)],
            json!({"kind": "repeat-tool-reminder", "form": "notice", "summary": format!("{} × {count}", exec.name)}),
        ))
    }

    /// The pre-step reset: a user interjection ends the chain.
    pub fn reset_on_user(&self, agent: &str, instance: usize, messages: &[Value]) {
        if messages
            .iter()
            .any(|message| message["source"]["kind"] == "user")
        {
            self.forget(agent, instance);
        }
    }

    /// Delete the chain of exactly this agent instance (`chains.delete(agent)`).
    fn forget(&self, agent: &str, instance: usize) {
        self.chains.lock().unwrap().remove(&(agent.to_owned(), instance));
    }
}

/// The identity of one agent instance.
pub(super) fn instance_of(agent: &AgentRef) -> usize {
    Arc::as_ptr(agent) as *const () as usize
}

struct RepeatToolReminderPlugin;

impl Plugin for RepeatToolReminderPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-repeat-tool-reminder"
    }
    fn inject(&self) -> Inject {
        Inject::required(&[])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let guard = Arc::new(Guard::new(&config)?);
        let observer = guard.clone();
        let reset = guard.clone();
        ToolPostExecute::on(ctx, Arc::new(move |exec: &ToolExecution| observer.observe(exec)))?;
        ctx.on::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
            reset.reset_on_user(&input.agent.id(), instance_of(&input.agent), &input.messages);
            next() as BoxFuture<'static, Result<PreStepDecision, String>>
        }))?;
        ctx.on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| {
            guard.forget(&agent.id(), instance_of(agent));
        }))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-repeat-tool-reminder")
        .then(|| Arc::new(RepeatToolReminderPlugin) as Arc<dyn Plugin>)
}
