//! Small leaf modules of the original's `util`, `storage`, `spill`, `settings`, `plan`, `todo`
//! and `preset` packages, each checked case by case against the original with rust-anything.
//! A module here depends on `std`, `serde_json`, its siblings (through `super::`) and a few
//! shared runtime modules (`crate::scalar_ops`, `crate::node_path`).

pub mod crypto;
pub mod desktop_entry;
pub mod js_data;
pub mod js_ops;
pub mod native_file_applications;
pub mod output_retention;
pub mod plugin_detail_document;
pub mod plugin_detail_files;
pub mod preset_definition;
pub mod preset_display;
pub mod spill_notice;
pub mod spill_store;
pub mod storage_hub;
pub mod storage_json_format;
pub mod workspace_path;
