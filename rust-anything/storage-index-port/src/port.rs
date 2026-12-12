//! Adapter from the recorded JS values to the product module
//! `runtime/src/leaf_modules/storage_hub.rs`, used only by this comparison.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/storage_hub.rs"]
    pub mod storage_hub;
}

/// Port of `storageBackendServiceKey` (`packages/storage/storage/src/index.ts`).
pub fn storage_backend_service_key(name: String) -> Result<String, String> {
    Ok(leaf::storage_hub::storage_backend_service_key(&name))
}
