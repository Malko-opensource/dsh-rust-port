// Generated from the pinned atomic file writer.
pub(super) const WINDOWS_RENAME_RETRY_INITIAL_MS: u64 = 20;
pub(super) const WINDOWS_RENAME_RETRY_MAX_MS: u64 = 200;
pub(super) const WINDOWS_RENAME_RETRY_LIMIT: u64 = 8;
pub(super) const LOCK_RETRY_INITIAL_MS: u64 = 20;
pub(super) const LOCK_RETRY_MAX_MS: u64 = 200;
pub(super) const DEFAULT_LOCK_WAIT_MS: u64 = 2000;
#[cfg(windows)]
pub(super) const WINDOWS_TRANSIENT_RENAME_ERRORS: &[&str] = &["EACCES", "EBUSY", "EPERM"];
