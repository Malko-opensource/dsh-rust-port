//! Toolkit-free desktop platform logic (gpui-migration.md step 1): the
//! Backend controller and its Host mount, the host thread, the owner
//! Session commands, raw uploads, startup readiness, the quit roster check,
//! the client identity and the fatal-startup path. The Tauri shell
//! (`desktop/`) and the GPUI shell both link it; neither toolkit is named here.
pub mod backend;
pub mod client_metadata;
pub mod host_thread;
pub mod main_failure;
pub mod native_session;
pub mod native_upload;
pub mod quit;
pub mod startup;
