//! Windows flavour (recorded with leaf-shared/win32-path.mjs): Adapter from the recorded JS values to the product module
//! `runtime/src/leaf_modules/spill_store.rs`, used only by this comparison.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_ops.rs"]
    pub mod js_ops;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/spill_store.rs"]
    pub mod spill_store;
}

/// A string argument as UTF-16 code units, lone surrogates included.
fn units(value: &serde_json::Value) -> Result<Vec<u16>, String> {
    crate::js::string_units(value).ok_or_else(|| "TypeError: expected a string".to_string())
}

/// Port of `encodeSegment` (`packages/spill/spill-local/src/store.ts:56`).
pub fn encode_segment(raw: serde_json::Value) -> Result<String, String> {
    Ok(leaf::spill_store::encode_segment(&units(&raw)?))
}

/// Port of `sessionDir` (`packages/spill/spill-local/src/store.ts:79`).
pub fn session_dir(
    root: serde_json::Value,
    session_id: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Ok(crate::js::utf16_string(&leaf::spill_store::session_dir_in(
        crate::node_path::Flavor::Windows,
        &units(&root)?,
        &units(&session_id)?,
    )))
}
