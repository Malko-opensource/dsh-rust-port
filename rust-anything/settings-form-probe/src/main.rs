//! One JSON request per stdin line, one JSON reply per stdout line:
//! `{"fn":"redact","schema":S,"value":V?}`, `{"fn":"volatileForm","schema":S}`,
//! `{"fn":"isVolatilePath","schema":S,"path":[..]}`, `{"fn":"projectForm","schema":S,"value":V}`.
//! `{"fn":"edit","schema":S,"raw":R,"inherited":I,"op":"update"|"replace"|"mutate","input":X}`.
//! An absent `value` is JavaScript `undefined`.

use ported_runtime::settings_form;
use serde_json::{json, Value};
use std::io::{BufRead, Write};

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(request) => answer(&request),
            Err(error) => json!({ "probeError": error.to_string() }),
        };
        let _ = writeln!(out, "{reply}");
    }
}

fn answer(request: &Value) -> Value {
    let schema = &request["schema"];
    let value = request.get("value");
    match request["fn"].as_str() {
        Some("redact") => {
            let redacted = settings_form::redact(schema, value);
            json!({ "ok": serde_json::to_value(redacted).unwrap_or(Value::Null) })
        }
        Some("volatileForm") => match settings_form::volatile_form(schema) {
            Some(form) => json!({ "ok": form }),
            None => json!({ "undefined": true }),
        },
        Some("isVolatilePath") => {
            let path: Vec<String> = request["path"]
                .as_array()
                .map(|p| p.iter().filter_map(|k| k.as_str().map(str::to_owned)).collect())
                .unwrap_or_default();
            match settings_form::is_volatile_path(schema, &path) {
                Ok(volatile) => json!({ "ok": volatile }),
                Err(message) => json!({ "error": format!("TypeError: {message}") }),
            }
        }
        // `undefined` is outside `project_form`'s `&Value` signature: reported, not compared.
        Some("projectForm") => match value {
            Some(value) => json!({ "ok": settings_form::project_form(schema, value) }),
            None => json!({ "outsideSignature": true }),
        },
        Some("edit") => {
            let ops: Vec<settings_form::PathOp>;
            let operation = match request["op"].as_str() {
                Some("update") => settings_form::Edit::Update(&request["input"]),
                Some("replace") => settings_form::Edit::Replace(&request["input"]),
                _ => match serde_json::from_value(request["input"].clone()) {
                    Ok(parsed) => {
                        ops = parsed;
                        settings_form::Edit::Mutate(&ops)
                    }
                    Err(error) => return json!({ "probeError": error.to_string() }),
                },
            };
            match settings_form::edit(schema, "p", &request["raw"], &request["inherited"], operation) {
                Ok(next) => json!({ "ok": next }),
                Err(message) => json!({ "error": message }),
            }
        }
        other => json!({ "probeError": format!("unknown fn {other:?}") }),
    }
}
