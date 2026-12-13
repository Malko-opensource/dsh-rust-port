// Generated from the pinned desktop backend controller and its regression cases.
pub(super) const STARTING_PHASE: &str = "starting";
pub(super) const READY_PHASE: &str = "ready";
pub(super) const ERROR_PHASE: &str = "error";
pub(super) const CLOSED: &str = "desktop backend is closed";
pub(super) const STOPPING: &str = "desktop backend is stopping";
pub(super) const STARTUP_AND_CLEANUP: &str = "desktop backend startup and cleanup failed";
pub(super) const FAILED_AND_COULD_NOT_STOP: &str = "Desktop backend failed and could not stop";
pub(super) const LISTENER_FAILED: &str = "desktop backend state listener failed";
#[cfg(test)]
#[rustfmt::skip]
pub(super) const SOURCE_CASES: &[&str] = &[
    "shares preparation and startup between concurrent retries",
    "waits for pending preparation on close and never spawns afterward",
    "stops a pending child once and waits for startup and child exit on close",
    "publishes preparation errors and permits retry",
    "cleans up a failed startup before rejecting and displays the actual failure",
    "waits for failed ready child cleanup before preparing a retry",
    "does not publish ready when the child fails as readiness settles",
    "ignores failure callbacks caused by intentional stop and permits subsequent start",
    "propagates cleanup failure and prevents retry from overlapping the remaining child",
];
