//! Adapter from the recorded JS values to the product module
//! `runtime/src/leaf_modules/plugin_detail_files.rs`, used only by this comparison.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_ops.rs"]
    pub mod js_ops;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/plugin_detail_files.rs"]
    pub mod plugin_detail_files;
}

use leaf::plugin_detail_files as files;

use serde_json::Value;

/// A string argument as UTF-16 code units, lone surrogates included.
fn units(value: &Value) -> Result<Vec<u16>, String> {
    crate::js::string_units(value).ok_or_else(|| "TypeError: expected a string".to_string())
}

/// A string-array argument.
fn unit_list(value: &Value) -> Result<Vec<Vec<u16>>, String> {
    value
        .as_array()
        .ok_or_else(|| "TypeError: expected an array".to_string())?
        .iter()
        .map(units)
        .collect()
}

/// Port of `joinPath`.
pub fn join_path(dir: Value, name: Value) -> Result<Value, String> {
    Ok(crate::js::utf16_string(&files::join_path(
        &units(&dir)?,
        &units(&name)?,
    )))
}

/// Port of `readmeName`.
pub fn readme_name(names: Value) -> Result<Option<Value>, String> {
    Ok(files::readme_name(&unit_list(&names)?).map(|n| crate::js::utf16_string(&n)))
}

/// Port of `npmFileSourceOrder`.
pub fn npm_file_source_order(
    configured: Vec<String>,
    preferred: Option<Vec<String>>,
) -> Result<Vec<String>, String> {
    let configured: Vec<&str> = configured.iter().map(String::as_str).collect();
    let preferred = preferred.unwrap_or_default();
    let preferred: Vec<&str> = preferred.iter().map(String::as_str).collect();
    Ok(files::npm_file_source_order(&configured, &preferred)
        .into_iter()
        .map(str::to_string)
        .collect())
}

/// Port of `encodePath`.
pub fn encode_path(path: Value) -> Result<String, String> {
    files::encode_path(&units(&path)?).ok_or_else(|| "URIError: URI malformed".to_string())
}
