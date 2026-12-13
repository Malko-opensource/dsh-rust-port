//! Port of `src/reports.ts`: the interval report decisions (due, end, drafts, rollup batches).
//!
//! The scheduler itself (minute timers, the concurrency slot pool, abort and timeout signals, the
//! `llm/stream` snapshot hook, retries after one minute, and the failure record) is host work; it
//! calls these functions with the per-agent [`Work`] watermarks and the projection state.

use std::collections::HashSet;

use super::json::{js_number_value, stringify};
use super::periods::{active_ranges, merge_ranges, report_ranges, TimeRange};
use super::policy::fixed_text;
use super::projection::TimelineState;
use super::records::{Report, Summary};

/// One admitted model request snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub tool_count: f64,
    pub seq: f64,
    pub time: f64,
    pub prefix_length: usize,
}

/// Per-agent report watermarks (`Work` without the timers and signals).
#[derive(Clone, Debug, PartialEq)]
pub struct Work {
    pub session_created_at: f64,
    pub snapshot: Option<Snapshot>,
    pub snapshot_current: bool,
    pub covered: f64,
    pub last_end: f64,
}

impl Work {
    /// `attach`: start from the saved coverage.
    pub fn attach(state: &TimelineState, session_created_at: f64) -> Self {
        Self {
            session_created_at,
            snapshot: None,
            snapshot_current: false,
            covered: state.covered,
            last_end: state.last_report_end,
        }
    }

    /// `flush` acknowledgement: a recovered flush adopts a durable report once.
    pub fn acknowledge(&mut self, state: &TimelineState) {
        if state.last_report_end > self.last_end {
            self.covered = state.covered;
            self.last_end = state.last_report_end;
        }
    }
}

fn max(a: f64, b: f64) -> f64 {
    crate::scalar_ops::max(&[a, b])
}

/// The report policy key: `JSON.stringify([intervalMs, ...rollupFactors])`.
pub fn policy_key(interval_ms: f64, rollup_factors: &[f64]) -> String {
    let values: Vec<serde_json::Value> = std::iter::once(interval_ms)
        .chain(rollup_factors.iter().copied())
        .map(js_number_value)
        .collect();
    stringify(&serde_json::Value::Array(values))
}

/// `rollupBatch`: unconsumed children once the level's elapsed-time threshold is reached.
pub fn rollup_batch(
    reports: &[Report],
    level: f64,
    period: f64,
    policy: &str,
    now: f64,
) -> Vec<Report> {
    let parents: Vec<&Report> = reports
        .iter()
        .filter(|r| r.level == level && r.policy == policy)
        .collect();
    let used: HashSet<&str> = parents
        .iter()
        .flat_map(|r| r.children.iter().map(String::as_str))
        .collect();
    let mut available: Vec<Report> = reports
        .iter()
        .filter(|r| {
            r.level == level - 1.0
                && r.policy == policy
                && max(r.end, r.created_at.unwrap_or(r.end)) <= now
                && !used.contains(r.id.as_str())
        })
        .cloned()
        .collect();
    available.sort_by(|a, b| a.end.total_cmp(&b.end));
    let start = if parents.is_empty() {
        available.first().map_or(now, |r| r.start)
    } else {
        parents.iter().fold(0.0, |end, r| {
            max(max(end, r.end), r.created_at.unwrap_or(r.end))
        })
    };
    if now - start >= period {
        available
    } else {
        Vec::new()
    }
}

/// `baseStart`.
pub fn base_start(work: &Work, state: &TimelineState, now: f64) -> f64 {
    if state.tool_count == 0.0 && state.last_report_end == work.session_created_at {
        state.activity.open.unwrap_or(now)
    } else {
        work.last_end
    }
}

/// `baseDue`: whether a level-0 report is due.
pub fn base_due(work: &Work, state: &TimelineState, now: f64, period: f64) -> bool {
    let start = base_start(work, state, now);
    let last = state.view.reports.iter().fold(start, |end, r| {
        if r.level == 0.0 {
            max(end, r.created_at.unwrap_or(r.end))
        } else {
            end
        }
    });
    if now - last < period {
        return false;
    }
    let activity = &state.activity;
    state.tool_count > work.covered
        || activity.older_work_ms > 0.0
        || !active_ranges(activity, start, now).is_empty()
        || activity.open == Some(now)
}

/// `baseEnd`: where a level-0 report may end, or `None` while waiting for a complete request.
pub fn base_end(work: &Work, state: &TimelineState, now: f64) -> Option<f64> {
    let count = state.tool_count;
    if count == work.covered {
        return Some(now);
    }
    let snapshot = work.snapshot.as_ref()?;
    if snapshot.tool_count <= work.covered {
        return None;
    }
    if snapshot.tool_count == count {
        return work.snapshot_current.then_some(now);
    }
    (snapshot.time > work.last_end && snapshot.time <= now).then_some(snapshot.time)
}

/// The level-0 draft `check` builds (`end` is `baseEnd` or `now`).
#[allow(clippy::too_many_arguments)]
pub fn base_draft(
    work: &Work,
    state: &TimelineState,
    id: &str,
    policy: &str,
    end: Option<f64>,
    now: f64,
    language: &str,
    ui_language: &str,
) -> Report {
    let count = work
        .snapshot
        .as_ref()
        .map_or(state.tool_count, |s| s.tool_count);
    let start = base_start(work, state, now);
    let ranges = active_ranges(&state.activity, start, end.unwrap_or(now));
    let work_ms = ranges.iter().fold(
        if start == work.last_end {
            state.activity.older_work_ms
        } else {
            0.0
        },
        |sum, (from, to)| sum + to - from,
    );
    Report {
        id: id.into(),
        level: 0.0,
        start,
        end: end.unwrap_or(now),
        created_at: None,
        policy: policy.into(),
        children: Vec::new(),
        source: if count == work.covered {
            "no-activity"
        } else {
            "model"
        }
        .into(),
        tool_count: max(0.0, count - work.covered),
        covered: count,
        context_seq: work.snapshot.as_ref().map_or(0.0, |s| s.seq),
        work_ms: Some(work_ms),
        ranges: Some(ranges),
        summary: Summary {
            progress: vec![fixed_text(language, ui_language).no_activity.into()],
            uncertainties: Vec::new(),
            user_actions: Vec::new(),
        },
    }
}

/// The rollup draft for `level` over `children` (non-empty, sorted by end).
pub fn rollup_draft(
    base: &Report,
    id: &str,
    level: usize,
    child_period: f64,
    children: &[Report],
    state: &TimelineState,
) -> Report {
    let first = children.first().expect("non-empty batch");
    let last = children.last().expect("non-empty batch");
    let child_ranges: Vec<Option<Vec<TimeRange>>> = children
        .iter()
        .map(|c| report_ranges(&c.coverage(), Some(&state.activity)))
        .collect();
    let combined = if child_ranges.iter().all(Option::is_some) {
        Some(merge_ranges(
            &child_ranges
                .into_iter()
                .flatten()
                .flatten()
                .collect::<Vec<_>>(),
        ))
    } else {
        None
    };
    Report {
        id: id.into(),
        level: level as f64,
        start: first.start,
        end: last.end,
        source: if children.iter().all(|c| c.source == "no-activity") {
            "no-activity"
        } else {
            "model"
        }
        .into(),
        covered: last.covered,
        context_seq: last.context_seq,
        tool_count: children.iter().fold(0.0, |s, c| s + c.tool_count),
        children: children.iter().map(|c| c.id.clone()).collect(),
        work_ms: Some(
            children
                .iter()
                .fold(0.0, |s, c| s + c.work_ms.unwrap_or(child_period)),
        ),
        ranges: combined,
        ..base.clone()
    }
}

/// The previous level-0 summary a new model report compares with.
pub fn previous_summary<'a>(state: &'a TimelineState, report: &Report) -> Option<&'a Summary> {
    state
        .view
        .reports
        .iter()
        .rev()
        .find(|r| r.level == 0.0 && r.end <= report.start)
        .map(|r| &r.summary)
}
