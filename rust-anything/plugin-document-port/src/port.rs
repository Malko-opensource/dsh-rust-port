//! Adapter from the recorded JS values to the product module
//! `runtime/src/leaf_modules/plugin_detail_document.rs`, used only by this comparison.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_ops.rs"]
    pub mod js_ops;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/plugin_detail_document.rs"]
    pub mod plugin_detail_document;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/plugin_detail_files.rs"]
    pub mod plugin_detail_files;
}

use leaf::plugin_detail_document as doc;
use serde_json::Value;

/// Port of `languageChain`.
pub fn language_chain(language: String) -> Result<Vec<String>, String> {
    doc::language_chain(&language).map_err(|e| format!("Error: {e}"))
}

/// UTF-16 text as a JSON string literal, lone surrogates as `\uXXXX` escapes.
fn json_units(units: &[u16]) -> String {
    let mut out = String::from("\"");
    for &unit in units {
        match unit {
            0x22 => out.push_str("\\\""),
            0x5c => out.push_str("\\\\"),
            0x20..=0x7e => out.push(char::from(unit as u8)),
            _ => out.push_str(&format!("\\u{unit:04x}")),
        }
    }
    out.push('"');
    out
}

/// Port of `detailPath`. A failure crosses as `DetailFailure(<reason>): <message as a JSON
/// string>`, which detail-failure.cjs throws as its `DetailFailure`, message decoded.
pub fn detail_path(value: Value, label: Value) -> Result<Option<Value>, String> {
    let label = crate::js::string_units(&label)
        .ok_or_else(|| "TypeError: expected a string".to_string())?;
    let units = crate::js::string_units(&value);
    let value = if crate::js::is_undefined(&value) {
        doc::DetailValue::Absent
    } else if let Some(units) = units.as_deref() {
        doc::DetailValue::Text(units)
    } else {
        doc::DetailValue::Other
    };
    doc::detail_path(value, &label)
        .map(|path| path.map(|p| crate::js::utf16_string(&p)))
        .map_err(|e| {
            format!(
                "DetailFailure({}): {}",
                e.reason.as_str(),
                json_units(&e.message)
            )
        })
}

/// Port of `markdownOf`: `TextDecoder.decode` takes bytes, and nothing as no bytes.
pub fn markdown_of(bytes: Value) -> Result<String, String> {
    let data: Vec<u8> = match &bytes {
        v if crate::js::is_undefined(v) => Vec::new(),
        Value::Object(o) if o.len() == 1 => match o.get("$bytes").or_else(|| o.get("$buffer")) {
            Some(Value::Array(items)) => items
                .iter()
                .map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()).unwrap_or(0))
                .collect(),
            _ => return Err(not_a_buffer()),
        },
        _ => return Err(not_a_buffer()),
    };
    Ok(String::from_utf16_lossy(&doc::markdown_of(&data)))
}

fn not_a_buffer() -> String {
    "TypeError: The \"list\" argument must be an instance of SharedArrayBuffer, ArrayBuffer or ArrayBufferView.".into()
}

/// Port of `detailImage`, UTF-16 code units preserved both ways.
pub fn detail_image(document: Value, authored: Value) -> Result<Option<Value>, String> {
    let units = |value: &Value| {
        crate::js::string_units(value)
            .ok_or_else(|| "TypeError: detailImage takes strings".to_string())
    };
    let (document, authored) = (units(&document)?, units(&authored)?);
    Ok(doc::detail_image(&document, &authored).map(|(path, media)| {
        serde_json::json!({ "path": crate::js::utf16_string(&path), "mediaType": media })
    }))
}
