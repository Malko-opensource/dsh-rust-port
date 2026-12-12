//! Adapter from the recorded JS values to the product module
//! `runtime/src/leaf_modules/preset_display.rs`, used only by this comparison.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/preset_display.rs"]
    pub mod preset_display;
}

use serde_json::Value;

/// JavaScript `ToPropertyKey` of the values a recording carries, for an id used as a key.
fn property_key(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Number(n) => n.to_string(),
        Value::Array(items) => items.iter().map(property_key).collect::<Vec<_>>().join(","),
        v if crate::js::is_undefined(v) => "undefined".into(),
        _ => "[object Object]".into(),
    }
}

/// Port of `isBuiltInPreset` (`packages/preset/agent-preset-registry/src/display.ts:30`).
pub fn is_built_in_preset(preset: serde_json::Value) -> Result<bool, String> {
    let read = |key: &str| -> Result<Option<&Value>, String> {
        match &preset {
            Value::Null => Err(format!(
                "TypeError: Cannot read properties of null (reading '{key}')"
            )),
            v if crate::js::is_undefined(v) => Err(format!(
                "TypeError: Cannot read properties of undefined (reading '{key}')"
            )),
            Value::Object(o) => Ok(o.get(key).filter(|v| !crate::js::is_undefined(v))),
            _ => Ok(None),
        }
    };
    let name_published = read("name")?.is_some();
    if name_published {
        return Ok(false);
    }
    let id: Vec<u16> = match read("id")? {
        Some(id) => {
            crate::js::string_units(id).unwrap_or_else(|| property_key(id).encode_utf16().collect())
        }
        None => "undefined".encode_utf16().collect(),
    };
    Ok(leaf::preset_display::is_built_in_preset(&id, false))
}
