//! Adapter from the recorded JS values to the product module
//! `runtime/src/leaf_modules/native_file_applications.rs`, used only by this comparison: the
//! recorded value is written back as the JSON text `JSON.stringify` would give for it (lone
//! surrogates as `\uXXXX` escapes), and the product reads that text.

#![forbid(unsafe_code)]

#[path = "."] // nested #[path]s below are relative to this file's folder
mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/native_file_applications.rs"]
    pub mod native_file_applications;
}

use serde_json::Value;
use serde_json::value::RawValue;

/// JSON text standing for a recorded value. Values JSON cannot carry become a JSON value of the
/// same standing for the parser: `undefined`, numbers and bigints a number (neither a string, a
/// boolean, `null` nor an object), class instances (`Map`, bytes, dates, ...) an empty object
/// (an object without the four fields).
fn json_text(value: &Value, out: &mut String) -> Result<(), String> {
    if let Some(units) = crate::js::string_units(value) {
        let raw = crate::js_text::to_json(&units).map_err(|e| e.to_string())?;
        out.push_str(raw.get());
        return Ok(());
    }
    match value {
        Value::Null | Value::Bool(_) | Value::Number(_) => out.push_str(&value.to_string()),
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                json_text(item, out)?;
            }
            out.push(']');
        }
        Value::Object(o) if o.len() == 1 && o.keys().all(|k| k.starts_with('$')) => {
            match o.keys().next().map(String::as_str) {
                Some("$undefined" | "$num" | "$bigint") => out.push('0'),
                Some("$object") => match o.get("$object") {
                    Some(Value::Object(inner)) => members(inner, out)?,
                    _ => out.push_str("{}"),
                },
                _ => out.push_str("{}"),
            }
        }
        Value::Object(o) => members(o, out)?,
        Value::String(s) => out.push_str(&serde_json::to_string(s).map_err(|e| e.to_string())?),
    }
    Ok(())
}

fn members(o: &serde_json::Map<String, Value>, out: &mut String) -> Result<(), String> {
    out.push('{');
    for (index, (key, item)) in o.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&serde_json::to_string(key).map_err(|e| e.to_string())?);
        out.push(':');
        json_text(item, out)?;
    }
    out.push('}');
    Ok(())
}

/// Port of `parseNativeFileApplications` (`packages/util/native-command/src/types.ts`).
pub fn parse_native_file_applications(value: Value) -> Result<Vec<Value>, String> {
    let mut text = String::new();
    json_text(&value, &mut text)?;
    let raw = RawValue::from_string(text).map_err(|e| e.to_string())?;
    leaf::native_file_applications::parse_native_file_applications(&raw)
        .map(|apps| {
            apps.into_iter()
                .map(|app| {
                    serde_json::json!({
                        "id": crate::js::utf16_string(&app.id),
                        "name": crate::js::utf16_string(&app.name),
                        "default": app.default,
                        "icon": app.icon,
                    })
                })
                .collect()
        })
        .map_err(|e| format!("Error: {e}"))
}
