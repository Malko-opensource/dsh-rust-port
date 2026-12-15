//! The GPUI desktop shell (integrator/briefs/gpui-migration.md step 2).
//!
//! - `host`, `loopback`, `model` and `platform` are toolkit-free: no GPUI
//!   type appears in them, and their logic is tested with plain `cargo test`
//!   against the original's recorded values.
//! - `ui` is the GPUI side: the app (start, quit, single instance), the main
//!   window (sidebar, dock), the Workspace picker and the Settings shell.
pub mod host;
pub mod loopback;
pub mod model;
pub mod platform;
pub mod update;
pub mod ui;
