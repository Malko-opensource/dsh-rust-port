//! Host Console replacement: runtime log lines published as `host/console` records and projected
//! as `Runtime.consoleAPICalled` in the default `Host` execution context. The ring bound matches
//! V8's console message storage (1000), which the original Host inherited from `node:inspector`.

use super::capture::installed_source;
use super::json::{monotonic_ms, wall_time_ms};
use super::network_store::IngestedRecord;
use serde_json::{json, Value};
use std::collections::VecDeque;

pub const CONSOLE_TOPIC: &str = "host/console";
pub const MAX_CONSOLE_MESSAGES: usize = 1_000;
/// The default Host execution context id announced by `Runtime.enable`.
pub const HOST_CONTEXT_ID: u64 = 1;

/// `Runtime.consoleAPICalled` `type` values used for log levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleLevel {
    Debug,
    Info,
    Log,
    Warning,
    Error,
}

impl ConsoleLevel {
    pub fn cdp_type(self) -> &'static str {
        match self {
            ConsoleLevel::Debug => "debug",
            ConsoleLevel::Info => "info",
            ConsoleLevel::Log => "log",
            ConsoleLevel::Warning => "warning",
            ConsoleLevel::Error => "error",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "debug" => ConsoleLevel::Debug,
            "info" => ConsoleLevel::Info,
            "log" => ConsoleLevel::Log,
            "warning" => ConsoleLevel::Warning,
            "error" => ConsoleLevel::Error,
            _ => return None,
        })
    }
}

/// The hook runtime logging calls (one atomic load when the inspector is stopped). Each argument
/// becomes one string `RemoteObject`, as `console.log(a, b)` did.
pub fn console_api(level: ConsoleLevel, args: &[&str]) {
    let Some(source) = installed_source() else { return };
    let payload = json!({ "type": level.cdp_type(), "args": args, "wallTimeMs": wall_time_ms() });
    let _ = source.publish(CONSOLE_TOPIC, payload, monotonic_ms());
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConsoleMessage {
    pub level: ConsoleLevel,
    pub args: Vec<String>,
    pub timestamp_ms: f64,
}

impl ConsoleMessage {
    /// `Runtime.consoleAPICalled` params; CDP's `timestamp` here is wall-clock milliseconds.
    pub fn to_cdp(&self, wall_time_ms: f64) -> Value {
        let args: Vec<Value> = self.args.iter().map(|a| json!({ "type": "string", "value": a })).collect();
        json!({
            "type": self.level.cdp_type(), "args": args, "executionContextId": HOST_CONTEXT_ID,
            "timestamp": wall_time_ms, "stackTrace": { "callFrames": [] },
        })
    }
}

/// Retained Host console lines.
#[derive(Default)]
pub struct ConsoleStore {
    messages: VecDeque<(ConsoleMessage, f64)>,
}

impl ConsoleStore {
    /// Ingest `host/console` records; malformed payloads are skipped. Returns the new messages.
    pub fn append(&mut self, records: &[IngestedRecord]) -> Vec<Value> {
        let mut added = Vec::new();
        for record in records.iter().filter(|r| r.topic == CONSOLE_TOPIC) {
            let level = record.payload.get("type").and_then(Value::as_str).and_then(ConsoleLevel::parse);
            let args = record.payload.get("args").and_then(Value::as_array);
            let wall = record.payload.get("wallTimeMs").and_then(Value::as_f64).filter(|f| f.is_finite());
            let (Some(level), Some(args), Some(wall)) = (level, args, wall) else { continue };
            let Some(args) = args.iter().map(|a| a.as_str().map(str::to_string)).collect::<Option<Vec<_>>>() else {
                continue;
            };
            let message = ConsoleMessage { level, args, timestamp_ms: record.monotonic_ms };
            added.push(message.to_cdp(wall));
            self.messages.push_back((message, wall));
            while self.messages.len() > MAX_CONSOLE_MESSAGES {
                self.messages.pop_front();
            }
        }
        added
    }

    pub fn replay(&self) -> Vec<Value> {
        self.messages.iter().map(|(m, wall)| m.to_cdp(*wall)).collect()
    }

    pub fn clear(&mut self) {
        self.messages.clear();
    }
}
