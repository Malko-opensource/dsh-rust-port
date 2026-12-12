//! JS bindings for `src/switches.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `fsErrnoCode`.
fn fs_errno_code_inner(value: f64) -> Result<String, String> {
    let out = port::fs_errno_code(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "fsErrnoCode")]
pub fn fs_errno_code(value: f64) -> Result<String, JsError> {
    crate::fs_errno_code_inner(value).map_err(|e| JsError::new(&e))
}

/// `jsonlErrnoCode`.
fn jsonl_errno_code_inner(value: f64) -> Result<String, String> {
    let out = port::jsonl_errno_code(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "jsonlErrnoCode")]
pub fn jsonl_errno_code(value: f64) -> Result<String, JsError> {
    crate::jsonl_errno_code_inner(value).map_err(|e| JsError::new(&e))
}

/// `decisionForRank`.
fn decision_for_rank_inner(value: f64) -> Result<String, String> {
    let out = port::decision_for_rank(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "decisionForRank")]
pub fn decision_for_rank(value: f64) -> Result<String, JsError> {
    crate::decision_for_rank_inner(value).map_err(|e| JsError::new(&e))
}

/// `sqliteErrnoCode`.
fn sqlite_errno_code_inner(value: f64) -> Result<String, String> {
    let out = port::sqlite_errno_code(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "sqliteErrnoCode")]
pub fn sqlite_errno_code(value: f64) -> Result<String, JsError> {
    crate::sqlite_errno_code_inner(value).map_err(|e| JsError::new(&e))
}

/// `sdkFailureCategory`.
fn sdk_failure_category_inner(value: String) -> Result<String, String> {
    let out = port::sdk_failure_category(value)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "sdkFailureCategory")]
pub fn sdk_failure_category(value: String) -> Result<String, JsError> {
    crate::sdk_failure_category_inner(value).map_err(|e| JsError::new(&e))
}
