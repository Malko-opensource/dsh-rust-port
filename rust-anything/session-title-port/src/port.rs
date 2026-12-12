//! Adapter from the recorded JS values to the product module `runtime/src/session_title.rs`,
//! used only by this comparison.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_ops.rs"]
    pub mod js_ops;
}

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn text(result: Result<Vec<u16>, String>) -> Result<serde_json::Value, String> {
    result
        .map(|units| crate::js::utf16_string(&units))
        .map_err(|e| format!("Error: {e}"))
}

/// Port of `truncateTitleUtf8`.
pub fn truncate_title_utf8(input: String, max_bytes: f64) -> Result<serde_json::Value, String> {
    text(crate::session_title::truncate_title_utf8(
        &units(&input),
        max_bytes,
    ))
}

/// Port of `normalizeSessionTitle`.
pub fn normalize_session_title(input: String, max_bytes: f64) -> Result<serde_json::Value, String> {
    text(crate::session_title::normalize_session_title(
        &units(&input),
        max_bytes,
    ))
}

/// Port of `fallbackSessionTitle`.
pub fn fallback_session_title(
    input: String,
    max_words: f64,
    max_bytes: f64,
) -> Result<serde_json::Value, String> {
    text(crate::session_title::fallback_session_title(
        &units(&input),
        max_words,
        max_bytes,
    ))
}
