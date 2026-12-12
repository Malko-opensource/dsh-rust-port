//! JS bindings for `src/delay.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `nextDelay`.
fn next_delay_inner(interval: f64, backoff: f64, jitter: f64, failures: f64, sample: f64) -> Result<f64, String> {
    let out = port::next_delay(interval, backoff, jitter, failures, sample)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "nextDelay")]
pub fn next_delay(interval: f64, backoff: f64, jitter: f64, failures: f64, sample: f64) -> Result<f64, JsError> {
    crate::next_delay_inner(interval, backoff, jitter, failures, sample).map_err(|e| JsError::new(&e))
}
