// Generated from the pinned SQLite compaction worker and store barrier.
pub(super) const BUSY_TIMEOUT_MS: u64 = 1000;
pub(super) const NOT_READY: &str = "Open the SQLite Session store before compacting it";
pub(super) const LOCKED: &str = "Another SQLite connection prevents compaction; close it and retry";
pub(super) const FAILED: &str = "SQLite compaction did not complete; check disk space and storage access";
pub(super) const IDENTITY_CHANGED: &str = "Database identity changed before compaction";

pub(super) fn is_busy(error: &rusqlite::Error) -> bool {
    error.sqlite_error().is_some_and(|error| error.extended_code & 0xff == 5)
}
