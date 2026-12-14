//! Port of `src/read-budgets.ts`: read budgets shared by the owner host and the served viewer page.

/// Longest wait one `stream-next` poll holds before it reports a retryable wait.
pub const STREAM_POLL_HOLD_MS: u64 = 10_000;
/// Most stream values one `stream-next` answer carries.
pub const STREAM_BATCH_MAX: usize = 64;
/// How long one `stream-next` answer waits for a value already queued behind its first one.
pub const STREAM_BATCH_WINDOW_MS: u64 = 4;
/// Slack a held poll may spend beyond its own hold before the host calls itself the slow hop.
pub const STREAM_POLL_SLACK_MS: u64 = 2_000;
/// Per-read budget of the viewer page.
pub const VIEWER_READ_TIMEOUT_MS: u64 = 25_000;
