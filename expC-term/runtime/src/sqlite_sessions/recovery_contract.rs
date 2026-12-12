// Generated from the pinned SQLite opening and recovery classifications.
pub(super) fn is_busy(error: &rusqlite::Error) -> bool {
    error.sqlite_error().is_some_and(|error| error.extended_code & 0xff == 5)
}

pub(super) fn is_unreadable(error: &rusqlite::Error) -> bool {
    error.sqlite_error().is_some_and(|error| matches!(error.extended_code & 0xff, 11 | 26))
}

pub(super) fn unreadable_message(path: &str) -> String {
    format!("{}{path}{}", "SQLite persistence database \"", "\" is unreadable")
}

pub(super) fn locked_message(path: &str) -> String {
    format!("{}{path}{}{}", "SQLite Session database \"", "\" is locked by another process, which may be writing it; ", "close every other DSH process that uses this storage root and open the Session again")
}
