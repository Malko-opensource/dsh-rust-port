//! Small leaf modules of the original's `util`, `storage`, `spill`, `settings`, `plan`, `todo`
//! and `preset` packages, each checked case by case against the original with rust-anything.
//! A module here depends only on `std`, `serde_json` and its siblings (through `super::`).

pub mod js_ops;
pub mod crypto;
pub mod desktop_entry;
