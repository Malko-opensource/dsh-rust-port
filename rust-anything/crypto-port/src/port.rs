//! Adapter from the recorded JS values to the product module
//! `runtime/src/leaf_modules/crypto.rs`, used only by this comparison.

#![forbid(unsafe_code)]

#[path = "."] // nested #[path]s below are relative to this file's folder
mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/crypto.rs"]
    pub mod crypto;
}

use serde_json::Value;

/// Port of `bytesToBase64` (`packages/util/crypto/src/index.ts:19`): the original reads
/// `data.length`, then `data.subarray` for each chunk.
pub fn bytes_to_base64(data: Value) -> Result<String, String> {
    let bytes = match &data {
        Value::Null => {
            return Err("TypeError: Cannot read properties of null (reading 'length')".into());
        }
        Value::Object(o)
            if o.len() == 1 && (o.contains_key("$bytes") || o.contains_key("$buffer")) =>
        {
            o.values()
                .next()
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|b| b.as_u64().unwrap_or(0) as u8)
                        .collect::<Vec<u8>>()
                })
                .unwrap_or_default()
        }
        v if crate::js::is_undefined(v) => {
            return Err("TypeError: Cannot read properties of undefined (reading 'length')".into());
        }
        Value::Array(items) if !items.is_empty() => {
            return Err("TypeError: data.subarray is not a function".into());
        }
        Value::String(s) if !s.is_empty() => {
            return Err("TypeError: data.subarray is not a function".into());
        }
        Value::Object(o)
            if o.get("length")
                .and_then(crate::js::as_number)
                .is_some_and(|n| n > 0.0) =>
        {
            return Err("TypeError: data.subarray is not a function".into());
        }
        _ => Vec::new(),
    };
    Ok(leaf::crypto::bytes_to_base64(&bytes))
}
