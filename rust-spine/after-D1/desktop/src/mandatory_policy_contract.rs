// Generated from the pinned desktop mandatory-update policy.
pub(super) const MIN_DURATION: u64 = 1000;
pub(super) const MAX_DURATION: u64 = 2147483647;
pub(super) const INTERVAL: u64 = 600000;
pub(super) const TIMEOUT: u64 = 15000;
pub(super) const BACKOFF: u64 = 3600000;
pub(super) const JITTER: f64 = 0.2;
pub(super) const URL_LIMIT: usize = 2048;
pub(super) const BLOCKED_CODE: u64 = 40005;
pub(super) const TITLE_LIMIT: usize = 256;
pub(super) const DETAIL_LIMIT: usize = 16384;
pub(super) const ENDPOINT: &str = "/api/v0/check_client_update";
pub(super) fn next_delay(interval: u64, backoff: u64, jitter: f64, failures: u32, sample: f64) -> u64 {
    let base = interval.saturating_mul(1 << failures.min(20)).min(backoff);
    ((base as f64 * (1.0 + sample * jitter)).round() as u64).min(backoff)
}
