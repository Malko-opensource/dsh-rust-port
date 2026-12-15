//! `@deepseek-ai/dsh-experimental-claude-code-mods`: run Claude Code mods (a
//! `register(on, options)` hooks module) as chains over harness events.
//!
//! Ported here: the event names and matchers (`matcher.ts`), tool-name
//! aliases (`tool-names.ts`), the value helpers (`values.ts`), the element
//! trees a `ui.render` hook draws (`elements.ts`), the hook chain with its
//! budget clock and `.catch` handlers (`chain.ts`), `$` (`api.ts`), hook
//! registration (`module.ts`), the engine with `$.state`, `$.clock` and
//! per-mod timers (`engine.ts`), the band above the prompt (`surfaces.ts`),
//! `defineMod` (`define-mod.ts`) and the bridge's pure helpers (`index.ts`,
//! `host-ops.ts`) in [`host`].
//!
//! A mod is Rust code here: hooks are closures ([`chain::HookFn`]) that
//! receive `$` ([`api::ModsApi`]), the frozen input (a borrowed
//! [`serde_json::Value`]) and [`chain::Next`]. JavaScript's promises are
//! threads: a hook runs on its own thread so the dispatcher can enforce its
//! budget, and `next` runs the chain beneath on another thread so a hook may
//! start it without waiting ([`chain::Next::start`]).
//!
//! Not ported: the Cordis service (`ClaudeCodeMods` in `index.ts`), the
//! harness-bound op table (`createHostOps` in `host-ops.ts`: tools,
//! commands, sessions, fs/http/process through harness services, the store
//! domain), and the mod-author test kit (`testing.ts`).

pub mod api;
pub mod chain;
pub mod elements;
pub mod engine;
pub mod host;
pub mod module;
pub mod surfaces;

#[cfg(test)]
mod tests;

use std::collections::HashMap;

use serde_json::Value;

use crate::experimental::hook_protocol::js_regexp::JsRegExp;
use crate::scalar_ops::number_text;

// ---- values.ts ----

/// A value a hook, handler, op or callback threw.
#[derive(Clone, Debug, PartialEq)]
pub enum Thrown {
    /// An `Error` (or subclass) with its `name` and `message`.
    Error { name: String, message: String },
    /// A thrown non-`Error`, as `String(value)`.
    Value(String),
    /// `HookTimeoutError`: `ran past its <ms> ms limit`.
    Timeout(f64),
    /// `NoResultError`: `returned no result`.
    NoResult,
    /// `RewriteRefusedError` with its message.
    RewriteRefused(String),
}

impl Thrown {
    /// `new Error(message)`.
    pub fn error(message: impl Into<String>) -> Thrown {
        Thrown::Error {
            name: "Error".into(),
            message: message.into(),
        }
    }

    /// `new TypeError(message)`.
    pub fn type_error(message: impl Into<String>) -> Thrown {
        Thrown::Error {
            name: "TypeError".into(),
            message: message.into(),
        }
    }

    /// Whether this is an `Error` instance in JavaScript.
    pub fn is_error(&self) -> bool {
        !matches!(self, Thrown::Value(_))
    }

    /// `error instanceof Error ? error : new Error(messageOf(error))`.
    pub fn as_error(self) -> Thrown {
        match self {
            Thrown::Value(text) => Thrown::error(text),
            other => other,
        }
    }

    /// `messageOf(error)`.
    pub fn message(&self) -> String {
        match self {
            Thrown::Error { message, .. } => message.clone(),
            Thrown::Value(text) => text.clone(),
            Thrown::Timeout(ms) => format!("ran past its {} ms limit", number_text(*ms)),
            Thrown::NoResult => "returned no result".into(),
            Thrown::RewriteRefused(message) => message.clone(),
        }
    }

    /// The JavaScript `name` of an `Error`, `None` for a thrown non-`Error`.
    pub fn name(&self) -> Option<&str> {
        match self {
            Thrown::Error { name, .. } => Some(name),
            Thrown::Value(_) => None,
            Thrown::Timeout(_) => Some("HookTimeoutError"),
            Thrown::NoResult => Some("NoResultError"),
            Thrown::RewriteRefused(_) => Some("RewriteRefusedError"),
        }
    }
}

impl std::fmt::Display for Thrown {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message())
    }
}

/// `record(input)`: the object's fields, or none.
pub fn record(input: &Value) -> serde_json::Map<String, Value> {
    match input {
        Value::Object(map) => map.clone(),
        _ => serde_json::Map::new(),
    }
}

/// `requireString(value, what)`.
pub fn require_string(value: Option<&Value>, what: &str) -> Result<String, Thrown> {
    match value {
        Some(Value::String(text)) => Ok(text.clone()),
        _ => Err(Thrown::type_error(format!("{what} must be a string"))),
    }
}

/// A JSON number the way JavaScript holds it: integral values as integers.
pub fn js_number(n: f64) -> Value {
    if n.is_finite() && n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        Value::from(n as i64)
    } else {
        serde_json::Number::from_f64(n)
            .map(Value::Number)
            .unwrap_or(Value::Null)
    }
}

// ---- tool-names.ts ----

/// `DEFAULT_TOOL_ALIASES`: Claude Code tool name → harness tool name.
pub const DEFAULT_TOOL_ALIASES: &[(&str, &str)] = &[
    ("Bash", "bash"),
    ("Read", "read"),
    ("Edit", "edit"),
    ("Write", "write"),
    ("Glob", "glob"),
    ("Grep", "grep"),
    ("WebFetch", "web_fetch"),
    ("WebSearch", "web_search"),
    ("Task", "subagent"),
    ("TodoWrite", "todo_write"),
    ("AskUserQuestion", "ask_user_question"),
    ("ExitPlanMode", "exit_plan_mode"),
    ("Skill", "skill"),
];

/// `createToolNameAliases(overrides)`: both directions, falling back to the name itself.
#[derive(Clone, Debug)]
pub struct ToolNameAliases {
    forward: HashMap<String, String>,
    reverse: HashMap<String, String>,
}

impl ToolNameAliases {
    /// Overrides replace a default of the same mod name or add one; later
    /// entries win the reverse direction, as `Map` iteration in insertion order does.
    pub fn new(overrides: &[(&str, &str)]) -> ToolNameAliases {
        let mut order: Vec<String> = Vec::new();
        let mut forward: HashMap<String, String> = HashMap::new();
        for (mod_name, harness) in DEFAULT_TOOL_ALIASES.iter().chain(overrides.iter()) {
            if !forward.contains_key(*mod_name) {
                order.push((*mod_name).to_string());
            }
            forward.insert((*mod_name).to_string(), (*harness).to_string());
        }
        let mut reverse = HashMap::new();
        for mod_name in &order {
            reverse.insert(forward[mod_name].clone(), mod_name.clone());
        }
        ToolNameAliases { forward, reverse }
    }

    pub fn to_mod(&self, harness_name: &str) -> String {
        self.reverse
            .get(harness_name)
            .cloned()
            .unwrap_or_else(|| harness_name.to_string())
    }

    pub fn to_harness(&self, mod_name: &str) -> String {
        self.forward
            .get(mod_name)
            .cloned()
            .unwrap_or_else(|| mod_name.to_string())
    }
}

// ---- matcher.ts ----

/// `ENGINE_EVENTS`.
pub const ENGINE_EVENTS: &[&str] = &[
    "tool.call",
    "tool.check",
    "tool.describe",
    "prompt.submit",
    "prompt.fill",
    "prompt.suggest",
    "prompt.edit",
    "prompt.compose",
    "prompt.section",
    "prompt.context",
    "prompt.attachment",
    "skill.prompt",
    "attribution.text",
    "command.run",
    "command.describe",
    "config.set",
    "config.describe",
    "turn.start",
    "turn.step",
    "turn.complete",
    "session.start",
    "session.end",
    "session.compact",
    "session.receive",
    "session.send",
    "session.append",
    "session.attach",
    "session.detach",
    "session.measure",
    "agent.offer",
    "agent.spawn",
    "ui.render",
    "ui.resolve",
    "ui.press",
    "ui.input",
    "ui.select",
    "ui.focus",
    "ui.scroll",
    "ui.close",
    "ui.message",
    "plugin.register",
    "engine.create",
    "telemetry.log",
    "telemetry.mark",
];

/// The mods API calls that `KNOWN_EVENTS` adds to [`ENGINE_EVENTS`].
pub const API_EVENTS: &[&str] = &[
    "ui.log",
    "ui.toast",
    "ui.status",
    "ui.notice",
    "ui.invalidate",
    "ui.open",
    "ui.panes",
    "ui.blit",
    "ui.ask",
    "ui.copy",
    "command.register",
    "command.list",
    "tool.register",
    "tool.list",
    "agent.register",
    "agent.list",
    "model.complete",
    "model.fork",
    "model.classify",
    "prompt.read",
    "turn.abort",
    "session.messages",
    "session.cwd",
    "session.root",
    "session.model",
    "session.turns",
    "session.id",
    "session.repo",
    "session.surface",
    "session.surfaces",
    "session.usage",
    "session.version",
    "session.authorize",
    "config.list",
    "settings.read",
    "env.get",
    "env.set",
    "fs.read",
    "fs.write",
    "fs.list",
    "fs.exists",
    "fs.stat",
    "fs.ancestors",
    "store.get",
    "store.set",
    "store.delete",
    "store.keys",
    "state.get",
    "state.set",
    "clock.now",
    "clock.sleep",
    "clock.after",
    "clock.every",
    "http.fetch",
    "process.run",
    "process.spawn",
    "mcp.call",
    "mcp.connect",
    "audio.play",
    "audio.speak",
];

/// `KNOWN_EVENTS.has(event)`.
pub fn is_known_event(event: &str) -> bool {
    ENGINE_EVENTS.contains(&event) || API_EVENTS.contains(&event)
}

/// `isEventPattern(pattern)`: a known event, `*`, or `<namespace>.*` naming a known namespace.
pub fn is_event_pattern(pattern: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    if let Some(namespace) = pattern.strip_suffix(".*") {
        let prefix = format!("{namespace}.");
        return !namespace.is_empty()
            && ENGINE_EVENTS
                .iter()
                .chain(API_EVENTS.iter())
                .any(|event| event.starts_with(&prefix));
    }
    is_known_event(pattern)
}

/// `eventMatches(pattern, event)`: `*` leaves out `telemetry.*`.
pub fn event_matches(pattern: &str, event: &str) -> bool {
    if pattern == event {
        return true;
    }
    if pattern == "*" {
        return !event.starts_with("telemetry.");
    }
    match pattern.strip_suffix('*') {
        Some(prefix) if pattern.ends_with(".*") => event.starts_with(prefix),
        _ => false,
    }
}

/// One matcher field's expected value.
#[derive(Clone, Debug)]
pub enum MatcherValue {
    /// A string, number, boolean or null, compared with `===`.
    Scalar(Value),
    /// Membership by `===`.
    OneOf(Vec<Value>),
    /// A regular expression tested against a string or a number's `String(n)`.
    Pattern {
        source: String,
        flags: String,
        regexp: JsRegExp,
    },
}

impl MatcherValue {
    /// A regular expression literal `/source/flags`. Only `g` is accepted
    /// besides no flags: the lookup resets `lastIndex`, so `g` changes
    /// nothing, while `i`, `m`, `s`, `u`, `v`, `y` and `d` are not served by
    /// the port's matcher.
    pub fn pattern(source: &str, flags: &str) -> Result<MatcherValue, String> {
        if flags.chars().any(|flag| flag != 'g') {
            return Err(format!(
                "regular expression flags \"{flags}\" are not supported in a matcher"
            ));
        }
        Ok(MatcherValue::Pattern {
            source: source.to_string(),
            flags: flags.to_string(),
            regexp: JsRegExp::new(source)?,
        })
    }
}

/// A hook matcher: fields in their written order.
pub type HookMatcher = Vec<(String, MatcherValue)>;

/// `===` between JSON values: objects and arrays are never the same object here.
pub fn strict_equals(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::String(a), Value::String(b)) => a == b,
        (Value::Number(a), Value::Number(b)) => match (a.as_f64(), b.as_f64()) {
            (Some(a), Some(b)) => a == b,
            _ => false,
        },
        _ => false,
    }
}

fn value_matches(expected: &MatcherValue, actual: Option<&Value>) -> bool {
    match expected {
        MatcherValue::Pattern { regexp, .. } => match actual {
            Some(Value::String(text)) => regexp.test(text),
            Some(Value::Number(n)) => regexp.test(&number_text(n.as_f64().unwrap_or(f64::NAN))),
            _ => false,
        },
        MatcherValue::OneOf(candidates) => match actual {
            Some(actual) => candidates
                .iter()
                .any(|candidate| strict_equals(candidate, actual)),
            None => false,
        },
        MatcherValue::Scalar(expected) => match actual {
            Some(actual) => strict_equals(expected, actual),
            None => false,
        },
    }
}

fn field_of<'v>(input: &'v Value, field: &str) -> Option<&'v Value> {
    match input {
        Value::Object(map) => map.get(field),
        Value::Array(items) => {
            let index: usize = field.parse().ok()?;
            if index.to_string() != field {
                return None;
            }
            items.get(index)
        }
        _ => None,
    }
}

/// `matcherMatches(matcher, input)`: every field matches; a non-object input matches nothing.
pub fn matcher_matches(matcher: &HookMatcher, input: &Value) -> bool {
    if !matches!(input, Value::Object(_) | Value::Array(_)) {
        return false;
    }
    matcher
        .iter()
        .all(|(field, expected)| value_matches(expected, field_of(input, field)))
}

fn scalar_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(n) => number_text(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(flag) => flag.to_string(),
        Value::Null => "null".into(),
        Value::Array(items) => items.iter().map(join_text).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// `Array.prototype.join` element text: null and undefined become empty.
fn join_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        other => scalar_text(other),
    }
}

/// `describeMatcher(matcher)`, as `claude plugin validate` prints it.
pub fn describe_matcher(matcher: Option<&HookMatcher>) -> String {
    let Some(matcher) = matcher else {
        return String::new();
    };
    let fields: Vec<String> = matcher
        .iter()
        .map(|(field, value)| {
            let rendered = match value {
                MatcherValue::Pattern { source, flags, .. } => format!("/{source}/{flags}"),
                MatcherValue::OneOf(items) => {
                    items.iter().map(join_text).collect::<Vec<_>>().join("|")
                }
                MatcherValue::Scalar(value) => scalar_text(value),
            };
            format!("{field}={rendered}")
        })
        .collect();
    format!("{{{}}}", fields.join(","))
}

/// Options a mod receives: `userConfig` defaults overlaid with the plugin config.
pub type PluginOptions = serde_json::Map<String, Value>;
