//! `@deepseek-ai/dsh-repeat-tool-reminder` (packages/guard/repeat-tool-reminder):
//! advisory per-agent detector of consecutive identical model-direct tool
//! calls. Executions are observed through `interim_host::ToolPostExecute`.
use super::interim_host::{ToolExecution, ToolPostExecute};
use super::{js_len, js_slice_to, text_block, user_message};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepNext};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugin_host::registries::agents::PreStepDecision;
use serde_json::{json, Map, Value};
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

fn sort_json_value(value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.iter().map(sort_json_value).collect()),
        Value::Object(record) => {
            let mut keys: Vec<&String> = record.keys().collect();
            keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            let mut sorted = Map::new();
            for key in keys {
                sorted.insert(key.clone(), sort_json_value(&record[key]));
            }
            Value::Object(sorted)
        }
        other => other.clone(),
    }
}

/// `canonicalize(arguments)`: deep key-sort, then stringify.
pub fn canonicalize(arguments: &Value) -> String {
    sort_json_value(arguments).to_string()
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
    chains: Mutex<HashMap<String, (String, u64)>>,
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

    /// `observe(exec, result)`: advance the chain, returning the reminder text.
    pub fn observe_text(&self, agent: &str, name: &str, arguments: &Value, is_error: bool) -> Option<String> {
        if !is_error && self.restart.iter().any(|pattern| pattern.is_match(name)) {
            self.chains.lock().unwrap().remove(agent);
            return None;
        }
        if !self.tracked(name) {
            return None;
        }
        let canonical = canonicalize(arguments);
        let key = json!([name, canonical]).to_string();
        let count = {
            let mut chains = self.chains.lock().unwrap();
            let count = match chains.get(agent) {
                Some((previous, count)) if *previous == key => count + 1,
                _ => 1,
            };
            chains.insert(agent.to_owned(), (key, count));
            count
        };
        if !self.thresholds.contains(&count) {
            return None;
        }
        Some(if count == self.thresholds[0] {
            GENTLE_REMINDER.to_owned()
        } else {
            detailed_reminder(name, count, &preview_arguments(&canonical, self.preview_chars))
        })
    }

    fn observe(&self, exec: &ToolExecution) -> Option<Value> {
        let text = self.observe_text(&exec.agent.id(), &exec.name, &exec.arguments, exec.is_error)?;
        let count = self
            .chains
            .lock()
            .unwrap()
            .get(&exec.agent.id())
            .map_or(0, |chain| chain.1);
        Some(user_message(
            vec![text_block(text)],
            json!({"kind": "repeat-tool-reminder", "form": "notice", "summary": format!("{} × {count}", exec.name)}),
        ))
    }

    /// The pre-step reset: a user interjection ends the chain.
    pub fn reset_on_user(&self, agent: &str, messages: &[Value]) {
        if messages
            .iter()
            .any(|message| message["source"]["kind"] == "user")
        {
            self.chains.lock().unwrap().remove(agent);
        }
    }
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
        ToolPostExecute::on(ctx, Arc::new(move |exec: &ToolExecution| observer.observe(exec)))?;
        ctx.on::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
            guard.reset_on_user(&input.agent.id(), &input.messages);
            next() as BoxFuture<'static, Result<PreStepDecision, String>>
        }))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-repeat-tool-reminder")
        .then(|| Arc::new(RepeatToolReminderPlugin) as Arc<dyn Plugin>)
}
