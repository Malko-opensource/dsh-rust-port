// Generated from the desktop report job, worker, and main process.
pub(super) const TIMEOUT_MS: u64 = 500;
pub(super) const CLEANUP_MS: u64 = 100;
pub(super) const SHUTDOWN_WAIT_MS: u64 = 500;
pub(super) const OLD_MB: usize = 32;
pub(super) const YOUNG_MB: usize = 8;
pub(super) const STACK_MB: usize = 2;
pub(super) const BYTES: f64 = 65536.0;
pub(super) const RECORDS: f64 = 100.0;
pub(super) const RECORD_BYTES: f64 = 4096.0;
pub(super) const OUTPUT_BYTES: f64 = 65536.0;
pub(super) const INVALID_DEADLINES: &str = "Invalid operation report deadlines";
pub(super) const SHUTDOWN_WARNING: &str =
    "dsh desktop: operation report Worker has not exited; continuing shutdown";
pub(crate) const JOURNAL_DIRECTORY: &str = "plugin-operations";
