//! Poll cadence for watched change requests (`packages/experimental/forge/src/schedule.ts`).
//!
//! Self-contained: no `crate::` paths, so the rust-anything comparison crate can include it.

/// Lifecycle state of a change request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeRequestState {
    Open,
    Closed,
    Merged,
}

/// Whether the host would merge the change request without conflicts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mergeability {
    Mergeable,
    Conflicting,
    Unknown,
}

/// Combined outcome of a change request's checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChecksRollup {
    Pending,
    Success,
    Failure,
    None,
}

impl ChangeRequestState {
    /// Parse the wire name (`open`, `closed`, `merged`).
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "open" => Some(Self::Open),
            "closed" => Some(Self::Closed),
            "merged" => Some(Self::Merged),
            _ => None,
        }
    }
}

impl Mergeability {
    /// Parse the wire name (`mergeable`, `conflicting`, `unknown`).
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "mergeable" => Some(Self::Mergeable),
            "conflicting" => Some(Self::Conflicting),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

impl ChecksRollup {
    /// Parse the wire name (`pending`, `success`, `failure`, `none`).
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "success" => Some(Self::Success),
            "failure" => Some(Self::Failure),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

/// The part of a brief or snapshot that paces polling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PollStatus {
    pub state: ChangeRequestState,
    pub mergeability: Mergeability,
    pub checks_rollup: ChecksRollup,
}

/// Resolved intervals that pace polling, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PollIntervals {
    pub active_interval_ms: f64,
    pub idle_interval_ms: f64,
    pub max_backoff_ms: f64,
}

/// Delay before the poll after `status`, or `None` after a merge. An unknown mergeability earns
/// the active interval once; a repeated unknown waits the idle interval.
pub fn next_poll_delay(
    status: PollStatus,
    intervals: PollIntervals,
    unknown_before: bool,
) -> Option<f64> {
    if status.state == ChangeRequestState::Merged {
        return None;
    }
    if status.state == ChangeRequestState::Closed {
        return Some(intervals.idle_interval_ms);
    }
    let computing = status.mergeability == Mergeability::Unknown && !unknown_before;
    Some(
        if status.checks_rollup == ChecksRollup::Pending || computing {
            intervals.active_interval_ms
        } else {
            intervals.idle_interval_ms
        },
    )
}

/// Delay after a failed poll: the active interval doubled per consecutive failure, up to
/// `max_backoff_ms` (`Math.min(max, active * 2 ** failures)`).
pub fn backoff_delay(failures: f64, intervals: PollIntervals) -> f64 {
    let doubled = intervals.active_interval_ms * 2f64.powf(failures);
    // Math.min: NaN wins, and -0 is below +0.
    if doubled.is_nan() || intervals.max_backoff_ms.is_nan() {
        return f64::NAN;
    }
    if intervals.max_backoff_ms < doubled
        || (intervals.max_backoff_ms == 0.0
            && doubled == 0.0
            && intervals.max_backoff_ms.is_sign_negative())
    {
        intervals.max_backoff_ms
    } else {
        doubled
    }
}
