//! Port of `src/owner-gateway/retry-backoff.ts`: delay schedule for a connection that keeps failing.

/// Progress of one reconnect sequence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RetryBackoff {
    /// Delay to wait before the next attempt.
    pub delay_ms: f64,
    /// Attempts since the last stable connection.
    pub attempt: f64,
}

const INITIAL_RETRY_DELAY_MS: f64 = 500.0;

/// Schedule of a connection that has not (yet) proven itself stable.
pub const INITIAL_RETRY_BACKOFF: RetryBackoff = RetryBackoff {
    delay_ms: INITIAL_RETRY_DELAY_MS,
    attempt: 0.0,
};
/// Ceiling for the doubling delay of one share's Relay connection.
pub const RETRY_BACKOFF_MAX_MS: f64 = 180_000.0;
/// Ceiling for the supervisor's delay before it replaces a crashed worker.
pub const RESTART_BACKOFF_MAX_MS: f64 = 10_000.0;
/// A connection that stays up this long is healthy.
pub const RETRY_STABLE_MS: f64 = 30_000.0;

/// Advance the schedule after one failed attempt (`Math.min(delay * 2, max)`, NaN-propagating).
pub fn retry_backoff_next(state: RetryBackoff, max_delay_ms: f64) -> RetryBackoff {
    let doubled = state.delay_ms * 2.0;
    let delay_ms = if doubled.is_nan() || max_delay_ms.is_nan() {
        f64::NAN
    } else if doubled < max_delay_ms
        || (doubled == max_delay_ms && doubled == 0.0 && doubled.is_sign_negative())
    {
        doubled
    } else {
        max_delay_ms
    };
    RetryBackoff {
        delay_ms,
        attempt: state.attempt + 1.0,
    }
}

/// Schedule for a connection that has proven itself stable.
pub fn retry_backoff_settled() -> RetryBackoff {
    INITIAL_RETRY_BACKOFF
}
