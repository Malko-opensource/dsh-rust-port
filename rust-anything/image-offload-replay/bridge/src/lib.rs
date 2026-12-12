//! JS bindings for `src/compare.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `selectImageIndexes`.
fn select_image_indexes_inner(message_json: String, count: f64) -> Result<String, String> {
    let out = port::select_image_indexes(message_json, count)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "selectImageIndexes")]
pub fn select_image_indexes(message_json: String, count: f64) -> Result<String, JsError> {
    crate::select_image_indexes_inner(message_json, count).map_err(|e| JsError::new(&e))
}
