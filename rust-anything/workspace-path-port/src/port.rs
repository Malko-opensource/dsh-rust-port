//! Adapter from the recorded JS values to the product modules
//! `runtime/src/leaf_modules/workspace_path.rs` and `runtime/src/file_address.rs`, used only by
//! this comparison.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_ops.rs"]
    pub mod js_ops;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/workspace_path.rs"]
    pub mod workspace_path;
}

use leaf::workspace_path as wp;
use serde_json::Value;

/// A string argument as UTF-16 code units, lone surrogates included.
fn units(value: &Value) -> Result<Vec<u16>, String> {
    crate::js::string_units(value).ok_or_else(|| "TypeError: expected a string".to_string())
}

/// An optional string argument: `undefined` is `None`.
fn optional(value: Option<Value>) -> Result<Option<Vec<u16>>, String> {
    match value {
        None => Ok(None),
        Some(v) if crate::js::is_undefined(&v) => Ok(None),
        Some(v) => units(&v).map(Some),
    }
}

fn text(units: &[u16]) -> Value {
    crate::js::utf16_string(units)
}

pub fn is_absolute_workspace_path(path: Value) -> Result<bool, String> {
    Ok(wp::is_absolute_workspace_path(&units(&path)?))
}

pub fn resolve_workspace_path(cwd: Option<Value>, path: Value) -> Result<Value, String> {
    let cwd = optional(cwd)?;
    Ok(text(&wp::resolve_workspace_path(
        cwd.as_deref(),
        &units(&path)?,
    )))
}

pub fn abbreviate_home_path(path: Value, home: Option<Value>) -> Result<Value, String> {
    let home = optional(home)?;
    Ok(text(&wp::abbreviate_home_path(
        &units(&path)?,
        home.as_deref(),
    )))
}

pub fn workspace_title_of(path: Value) -> Result<Value, String> {
    Ok(text(&wp::workspace_title_of(&units(&path)?)))
}

pub fn path_parts_of(path: Value) -> Result<Value, String> {
    let (directory, name) = wp::path_parts_of(&units(&path)?);
    Ok(serde_json::json!({ "directory": text(&directory), "name": text(&name) }))
}

pub fn file_address_for(
    session_id: Value,
    cwd: Option<Value>,
    path: Value,
) -> Result<String, String> {
    let cwd = optional(cwd)?;
    wp::file_address_for(&units(&session_id)?, cwd.as_deref(), &units(&path)?)
        .map_err(|e| format!("URIError: {e}"))
}

pub fn relativize_to_cwd(text_in: Value, cwd: Option<Value>) -> Result<Value, String> {
    let cwd = optional(cwd)?;
    Ok(text(&wp::relativize_to_cwd(
        &units(&text_in)?,
        cwd.as_deref(),
    )))
}

pub fn file_media_url(base: Value, path: Value) -> Result<Option<String>, String> {
    wp::file_media_url(&units(&base)?, &units(&path)?).map_err(|e| match e {
        wp::MediaUrlError::Malformed => "URIError: URI malformed".to_string(),
        wp::MediaUrlError::InvalidBase => "TypeError: Invalid URL".to_string(),
    })
}
