//! JS bindings for `src/switches.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `errnoCode`.
fn errno_code_inner(win32_code: f64) -> Result<String, String> {
    let out = port::errno_code(win32_code)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "errnoCode")]
pub fn errno_code(win32_code: f64) -> Result<String, JsError> {
    crate::errno_code_inner(win32_code).map_err(|e| JsError::new(&e))
}

/// `sdkFailureCategory`.
fn sdk_failure_category_inner(subtype: String) -> Result<String, String> {
    let out = port::sdk_failure_category(subtype)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "sdkFailureCategory")]
pub fn sdk_failure_category(subtype: String) -> Result<String, JsError> {
    crate::sdk_failure_category_inner(subtype).map_err(|e| JsError::new(&e))
}
