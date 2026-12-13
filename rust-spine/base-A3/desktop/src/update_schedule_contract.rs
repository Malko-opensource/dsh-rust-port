// Generated from the pinned desktop update schedule and duration validator.
pub(super) const INTERVAL_ENV: &str = "DSH_DESKTOP_UPDATE_CHECK_INTERVAL_MS";
pub(super) const BACKOFF_ENV: &str = "DSH_DESKTOP_UPDATE_CHECK_MAX_BACKOFF_MS";
pub(super) const JITTER_ENV: &str = "DSH_DESKTOP_UPDATE_CHECK_JITTER";
pub(super) const DEFAULT_INTERVAL: u64 = 600000;
pub(super) const DEFAULT_BACKOFF: u64 = 3600000;
pub(super) const DEFAULT_JITTER: f64 = 0.2;
pub(super) const MIN_DURATION: u64 = 1000;
pub(super) const MAX_DURATION: u64 = 2147483647;
pub(super) fn next_delay(previous: u64, failed: bool, interval: u64, backoff: u64, jitter: f64, sample: f64) -> (u64, u64) {
    let delay = if failed { previous.saturating_mul(2).min(backoff) } else { interval };
    let lower = (1000.0_f64).max(delay as f64 * (1.0 - jitter));
    let upper = (backoff as f64).min(delay as f64 * (1.0 + jitter));
    (delay, (lower + (upper - lower) * sample).round() as u64)
}
