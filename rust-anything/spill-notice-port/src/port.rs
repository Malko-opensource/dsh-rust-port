//! Adapter from the recorded JS values to the product module
//! `runtime/src/leaf_modules/spill_notice.rs`, used only by this comparison.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_data.rs"]
    pub mod js_data;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_ops.rs"]
    pub mod js_ops;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/output_retention.rs"]
    pub mod output_retention;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/spill_notice.rs"]
    pub mod spill_notice;
}

/// Port of `hasSpillNotice` (`packages/spill/spill-policy/src/notice.ts`).
pub fn has_spill_notice(text: String) -> Result<bool, String> {
    let units: Vec<u16> = text.encode_utf16().collect();
    Ok(leaf::spill_notice::has_spill_notice(&units))
}
