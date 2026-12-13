//! Port of `src/periods.ts`: report periods and the active time ranges a report covers.

use serde_json::Value;

use super::js_number::{js_round, to_fixed};
use super::number_text;
use super::policy::{HISTORY_MS, MINUTE_MS};

/// `[start, end]` of one active range.
pub type TimeRange = (f64, f64);

/// Host-only turn timing retained for report generation.
#[derive(Clone, Debug, PartialEq)]
pub struct Activity {
    pub start: f64,
    pub older_work_ms: f64,
    pub ranges: Vec<TimeRange>,
    pub open: Option<f64>,
}

/// The fields of one saved interval or rollup report the period rules read.
#[derive(Clone, Debug, PartialEq)]
pub struct ReportCoverage {
    pub level: f64,
    pub start: f64,
    pub end: f64,
    pub policy: String,
    pub ranges: Option<Vec<TimeRange>>,
}

fn js_max(a: f64, b: f64) -> f64 {
    super::scalar_max(&[a, b])
}

fn js_min(a: f64, b: f64) -> f64 {
    super::scalar_min(&[a, b])
}

/// Merge overlapping or touching ranges and drop empty ones, ordered by start.
pub fn merge_ranges(ranges: &[TimeRange]) -> Vec<TimeRange> {
    let mut sorted = ranges.to_vec();
    // `sort((a, b) => a[0] - b[0])`: stable, a NaN difference compares as equal.
    sorted.sort_by(|a, b| {
        (a.0 - b.0)
            .partial_cmp(&0.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut result: Vec<TimeRange> = Vec::new();
    for (start, end) in sorted {
        if end <= start {
            continue;
        }
        match result.last_mut() {
            Some(last) if start <= last.1 => last.1 = js_max(last.1, end),
            _ => result.push((start, end)),
        }
    }
    result
}

/// Active ranges of one activity record clipped to `[start, end]`.
pub fn active_ranges(activity: &Activity, start: f64, end: f64) -> Vec<TimeRange> {
    let clipped: Vec<TimeRange> = activity
        .ranges
        .iter()
        .copied()
        .chain(activity.open.map(|open| (open, end)))
        .map(|(a, b)| (js_max(a, start), js_min(b, end)))
        .filter(|(a, b)| b > a)
        .collect();
    merge_ranges(&clipped)
}

/// The work ranges one report covers: its own, or those the activity record still holds.
pub fn report_ranges(
    report: &ReportCoverage,
    activity: Option<&Activity>,
) -> Option<Vec<TimeRange>> {
    if let Some(ranges) = &report.ranges {
        return Some(ranges.clone());
    }
    activity
        .filter(|activity| report.start >= activity.start)
        .map(|activity| active_ranges(activity, report.start, report.end))
}

/// The period a saved report was generated with, read from its stored policy JSON.
pub fn saved_period(report: &ReportCoverage) -> Option<f64> {
    // `JSON.parse` has no nesting limit; the held reader drops a deep value without recursion.
    let policy = crate::experimental::liveshare_protocol::js_json::parse(&report.policy)?;
    let values: Vec<f64> = match policy.as_held() {
        Value::Array(items) => items
            .iter()
            .map(|item| {
                item.as_f64()
                    .filter(|v| v.is_finite() && *v > 0.0 && *v <= 86_400_000.0)
            })
            .collect::<Option<Vec<f64>>>()?,
        _ => return None,
    };
    if values.is_empty() || values.len() > 5 {
        return None;
    }
    if report.level >= values.len() as f64 {
        return None;
    }
    // `slice(0, level + 1)`: ToIntegerOrInfinity, negative counts from the end.
    let end = report.level + 1.0;
    let end = if end.is_nan() { 0.0 } else { end.trunc() };
    let end = if end < 0.0 {
        (values.len() as f64 + end).max(0.0)
    } else {
        end.min(values.len() as f64)
    };
    let taken = &values[..end as usize];
    // `reduce` without an initial value throws on an empty array; the original catches it.
    let (first, rest) = taken.split_first()?;
    Some(
        rest.iter()
            .fold(*first, |period, factor| js_round(period * factor)),
    )
}

/// Every report period of one cadence: the interval, then each rollup.
pub fn report_periods(interval_ms: f64, rollup_factors: &[f64]) -> Vec<f64> {
    let mut periods = vec![interval_ms];
    let mut period = interval_ms;
    for factor in rollup_factors {
        period = js_round(period * factor);
        periods.push(period);
    }
    periods
}

/// Whether a period list is a usable cadence.
pub fn valid_report_periods(periods: &[f64]) -> bool {
    let Some(base) = periods.first() else {
        return false;
    };
    *base <= 86_400_000.0
        && periods.len() <= 5
        && periods.iter().enumerate().all(|(index, period)| {
            let previous = if index == 0 { 0.0 } else { periods[index - 1] };
            period.is_finite()
                && period.trunc() == *period
                && period.abs() <= 9_007_199_254_740_991.0
                && *period >= MINUTE_MS
                && *period <= HISTORY_MS
                && *period > previous
        })
}

/// A period as its largest whole unit with up to two decimals (`1.5h`).
pub fn format_period(ms: f64) -> String {
    let (unit, size) = if ms >= 86_400_000.0 {
        ("d", 86_400_000.0)
    } else if ms >= 3_600_000.0 {
        ("h", 3_600_000.0)
    } else if ms >= 60_000.0 {
        ("m", 60_000.0)
    } else {
        ("s", 1000.0)
    };
    let fixed: f64 = to_fixed(ms / size, 2).parse().unwrap_or(f64::NAN);
    format!("{}{unit}", number_text(fixed))
}

/// A duration as `Ns`, `Nm Ns` or `Nh Nm`.
pub fn format_duration(ms: f64) -> String {
    let seconds = js_max(0.0, (ms / 1000.0).floor());
    if seconds < 60.0 {
        return format!("{}s", number_text(seconds));
    }
    if seconds < 3600.0 {
        return format!(
            "{}m {}s",
            number_text((seconds / 60.0).floor()),
            number_text(seconds % 60.0)
        );
    }
    format!(
        "{}h {}m",
        number_text((seconds / 3600.0).floor()),
        number_text(((seconds % 3600.0) / 60.0).floor())
    )
}
