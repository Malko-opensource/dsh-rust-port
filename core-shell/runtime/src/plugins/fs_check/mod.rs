//! Check-crate stub: the shared tree's `read_tool/native.rs` uses
//! `crate::plugins::fs::service` before the shared `plugins/mod.rs` declares
//! the fs module. Only the service file is included; nothing here ships.
#[path = "../../../../../../dsh-rust-port/runtime/src/plugins/fs/service.rs"]
pub mod service;

#[cfg(test)]
pub(crate) fn test_scratch() -> std::path::PathBuf {
    std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
}
