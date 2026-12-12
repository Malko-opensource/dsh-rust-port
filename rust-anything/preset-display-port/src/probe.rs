//! `presetDisplayText` takes a function, so the bridge keeps it in JavaScript. This probe runs
//! the product version with a lookup that records `[typeof key, String(key)]` for every call and
//! returns `t#<call number>`; `display-text-check.mjs` runs the original with the same lookup and
//! compares both the result and the recorded calls.

use napi_derive::napi;
use serde_json::Value;

/// One roster row in the bridge's JSON form (strings with lone surrogates as `{"$utf16": [...]}`;
/// `id` a string, optional string `name` / `description`) to the product's display copy and the
/// recorded `t` calls, in the same form.
#[napi]
pub fn preset_display_text_probe(preset: String) -> napi::Result<String> {
    let preset: Value =
        serde_json::from_str(&preset).map_err(|e| napi::Error::from_reason(e.to_string()))?;
    let field = |key: &str| preset.get(key).and_then(crate::js::string_units);
    let id = field("id").unwrap_or_default();
    let (name, description) = (field("name"), field("description"));
    let calls = std::cell::RefCell::new(Vec::<Value>::new());
    let text = crate::port::leaf::preset_display::preset_display_text(
        &id,
        name.as_deref(),
        description.as_deref(),
        |key| {
            let mut calls = calls.borrow_mut();
            calls.push(match key {
                Some(key) => serde_json::json!(["string", key]),
                None => serde_json::json!(["undefined", "undefined"]),
            });
            format!("t#{}", calls.len()).encode_utf16().collect()
        },
    );
    let mut out = serde_json::Map::new();
    out.insert("name".into(), crate::js::utf16_string(&text.name));
    if let Some(description) = text.description {
        out.insert("description".into(), crate::js::utf16_string(&description));
    }
    Ok(
        serde_json::json!({ "result": Value::Object(out), "calls": calls.into_inner() })
            .to_string(),
    )
}
