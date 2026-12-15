//! Strict five-field Cron rules with Vixie day matching.
use crate::{
    js_text::space_char,
    scalar_declarations::port_cron_c37fbd9f6693::C_CRON_SEARCH_HORIZON_YEARS,
    schedule_calendar::{canonical_zone, load_zone, project_local, resolve_local},
    schedule_time::{Occurrence, ScheduleInstant},
};
use chrono::{Datelike, Months, NaiveDate, Timelike};
use jiff::tz::TimeZone;
use regex::Regex;
use std::sync::LazyLock;

const HORIZON: Months = Months::new(C_CRON_SEARCH_HORIZON_YEARS as u32 * 12);
const MIN_EPOCH: i64 = -62_135_596_800_000;
const MAX_EPOCH: i64 = 253_402_300_799_999;
const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

static FIELD_ELEMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A(?:\*(?:/(?<star_step>[0-9]+))?|(?<start>[0-9]+)(?:-(?<end>[0-9]+))?(?:/(?<step>[0-9]+))?)\z")
        .unwrap()
});

#[derive(Debug, PartialEq, Eq)]
pub enum CronError {
    Syntax(String),
    InvalidZone,
}

struct Spec {
    name: &'static str,
    min: u8,
    max: u8,
    canonical_max: u8,
}

const SPECS: [Spec; 5] = [
    Spec {
        name: "minute",
        min: 0,
        max: 59,
        canonical_max: 59,
    },
    Spec {
        name: "hour",
        min: 0,
        max: 23,
        canonical_max: 23,
    },
    Spec {
        name: "day-of-month",
        min: 1,
        max: 31,
        canonical_max: 31,
    },
    Spec {
        name: "month",
        min: 1,
        max: 12,
        canonical_max: 12,
    },
    Spec {
        name: "day-of-week",
        min: 0,
        max: 7,
        canonical_max: 6,
    },
];

#[derive(Default)]
struct Values(u64);

impl Values {
    fn insert(&mut self, value: u8) {
        self.0 |= 1_u64 << value;
    }

    fn contains(&self, value: u32) -> bool {
        self.0 & (1_u64 << value) != 0
    }

    fn ordered(&self, spec: &Spec) -> Vec<u8> {
        (spec.min..=spec.canonical_max)
            .filter(|&value| self.contains(value.into()))
            .collect()
    }
}

struct Field {
    values: Values,
    text: String,
    star: bool,
}

fn read_value(text: &str, spec: &Spec) -> Result<u8, CronError> {
    text.parse::<u8>()
        .ok()
        .filter(|value| (spec.min..=spec.max).contains(value))
        .ok_or_else(|| {
            CronError::Syntax(format!(
                "cron.expression {} field value {text} is outside {}-{}.",
                spec.name, spec.min, spec.max
            ))
        })
}

fn read_step(text: &str, spec: &Spec) -> Result<u64, CronError> {
    text.parse::<u64>()
        .ok()
        .filter(|step| (1..=MAX_SAFE_INTEGER).contains(step))
        .ok_or_else(|| {
            CronError::Syntax(format!(
                "cron.expression {} field step must be a positive integer.",
                spec.name
            ))
        })
}

fn fill(values: &mut Values, spec: &Spec, first: u8, last: u8, step: u64) {
    let mut value = u64::from(first);
    while value <= u64::from(last) {
        let folded = if value > u64::from(spec.canonical_max) {
            spec.min
        } else {
            value as u8
        };
        values.insert(folded);
        value += step;
    }
}

fn range(first: u8, last: u8) -> String {
    if first == last {
        first.to_string()
    } else {
        format!("{first}-{last}")
    }
}

fn encode(values: &[u8]) -> String {
    let first = values[0];
    let last = values[values.len() - 1];
    if values.len() == 1 {
        return first.to_string();
    }
    let step = values[1] - first;
    if values.windows(2).all(|pair| pair[1] - pair[0] == step) {
        return if step == 1 {
            range(first, last)
        } else {
            format!("{first}-{last}/{step}")
        };
    }
    let mut pieces = Vec::new();
    let mut start = first;
    for pair in values.windows(2) {
        if pair[1] != pair[0] + 1 {
            pieces.push(range(start, pair[0]));
            start = pair[1];
        }
    }
    pieces.push(range(start, last));
    pieces.join(",")
}

fn encode_star(values: &Values, spec: &Spec) -> String {
    if values.0.count_ones() == u32::from(spec.canonical_max - spec.min + 1) {
        return "*".into();
    }
    let mut best = (0, Values::default());
    for step in 1..=u64::from(spec.max - spec.min + 1) {
        let mut walk = Values::default();
        fill(&mut walk, spec, spec.min, spec.max, step);
        if walk.0.count_ones() > best.1 .0.count_ones() && walk.0 & !values.0 == 0 {
            best = (step, walk);
        }
    }
    let remaining = Values(values.0 & !best.1 .0).ordered(spec);
    if remaining.is_empty() {
        format!("*/{}", best.0)
    } else {
        format!("*/{},{}", best.0, encode(&remaining))
    }
}

fn parse_field(raw: &str, spec: &Spec) -> Result<Field, CronError> {
    let mut values = Values::default();
    for token in raw.split(',') {
        if token.is_empty() {
            return Err(CronError::Syntax(format!(
                "cron.expression {} field must not contain an empty list element.",
                spec.name
            )));
        }
        let invalid = || {
            CronError::Syntax(format!(
            "cron.expression {} field element {} must be *, a value, a-b, */n, a-b/n, or a comma-separated list of those.",
            spec.name, serde_json::to_string(token).expect("a string serializes to JSON")
        ))
        };
        let parts = FIELD_ELEMENT.captures(token).ok_or_else(&invalid)?;
        if let Some(start) = parts.name("start") {
            let first = read_value(start.as_str(), spec)?;
            let step = parts.name("step");
            let Some(end) = parts.name("end") else {
                if step.is_some() {
                    return Err(invalid());
                }
                fill(&mut values, spec, first, first, 1);
                continue;
            };
            let last = read_value(end.as_str(), spec)?;
            if first > last {
                return Err(CronError::Syntax(format!(
                    "cron.expression {} field range {first}-{last} is inverted.",
                    spec.name
                )));
            }
            let step = step.map_or(Ok(1), |step| read_step(step.as_str(), spec))?;
            fill(&mut values, spec, first, last, step);
        } else {
            let step = parts
                .name("star_step")
                .map_or(Ok(1), |step| read_step(step.as_str(), spec))?;
            fill(&mut values, spec, spec.min, spec.max, step);
        }
    }
    let star = raw.starts_with('*');
    let text = if star {
        encode_star(&values, spec)
    } else {
        encode(&values.ordered(spec))
    };
    Ok(Field { values, text, star })
}

fn parse_expression(input: &str) -> Result<[Field; 5], CronError> {
    if input.is_empty() || input.trim_matches(space_char) != input {
        return Err(CronError::Syntax(
            "cron.expression must be a non-empty trimmed string.".into(),
        ));
    }
    let fields: Vec<_> = input
        .split(space_char)
        .filter(|field| !field.is_empty())
        .collect();
    let [minute, hour, day, month, weekday] = fields.as_slice() else {
        return Err(CronError::Syntax(
            "cron.expression must contain exactly five whitespace-separated fields: minute hour day-of-month month day-of-week.".into()
        ));
    };
    Ok([
        parse_field(minute, &SPECS[0])?,
        parse_field(hour, &SPECS[1])?,
        parse_field(day, &SPECS[2])?,
        parse_field(month, &SPECS[3])?,
        parse_field(weekday, &SPECS[4])?,
    ])
}

pub struct CronRule {
    expression: String,
    zone_name: &'static str,
    zone: TimeZone,
    minutes_of_day: Vec<u16>,
    day: Field,
    month: Field,
    weekday: Field,
}

impl CronRule {
    pub fn parse(input: &str, zone: &str) -> Result<Self, CronError> {
        let [minute, hour, day, month, weekday] = parse_expression(input)?;
        let expression = [&minute, &hour, &day, &month, &weekday]
            .map(|field| field.text.as_str())
            .join(" ");
        let zone_name = canonical_zone(zone).map_err(|_| CronError::InvalidZone)?;
        let zone = load_zone(zone_name).map_err(|_| CronError::InvalidZone)?;
        let minutes = minute.values.ordered(&SPECS[0]);
        let minutes_of_day = hour
            .values
            .ordered(&SPECS[1])
            .into_iter()
            .flat_map(|hour| {
                minutes
                    .iter()
                    .map(move |minute| u16::from(hour) * 60 + u16::from(*minute))
            })
            .collect();
        Ok(Self {
            expression,
            zone_name,
            zone,
            minutes_of_day,
            day,
            month,
            weekday,
        })
    }

    pub fn expression(&self) -> &str {
        &self.expression
    }

    pub fn time_zone(&self) -> &str {
        self.zone_name
    }

    fn matches_day(&self, date: NaiveDate) -> bool {
        let day = self.day.values.contains(date.day());
        let weekday = self
            .weekday
            .values
            .contains(date.weekday().num_days_from_sunday());
        if self.day.star || self.weekday.star {
            day && weekday
        } else {
            day || weekday
        }
    }

    fn epoch(&self, date: NaiveDate, minute: u16) -> Option<i64> {
        let local = date.and_hms_opt(u32::from(minute / 60), u32::from(minute % 60), 0)?;
        resolve_local(local, &self.zone)
    }

    pub fn next(&self, floor: ScheduleInstant) -> Option<ScheduleInstant> {
        let local = project_local(floor, &self.zone)?;
        let start = local.date();
        let local_minute = (local.hour() * 60 + local.minute()) as u16;
        let mut date = start;
        let ceiling = NaiveDate::from_ymd_opt(10_000, 1, 1)?;
        let end = start.checked_add_months(HORIZON)?.min(ceiling);
        while date <= end {
            if !self.month.values.contains(date.month()) {
                date = date.with_day(1)?.checked_add_months(Months::new(1))?;
                continue;
            }
            if self.matches_day(date) {
                let start_index = if date == start {
                    self.minutes_of_day
                        .partition_point(|&minute| minute < local_minute)
                } else {
                    0
                };
                for &minute in &self.minutes_of_day[start_index..] {
                    if let Some(target) = self.epoch(date, minute) {
                        if target > MAX_EPOCH {
                            return None;
                        }
                        if target >= MIN_EPOCH && target > floor.epoch_millis() {
                            return ScheduleInstant::from_epoch_millis(target);
                        }
                    }
                }
            }
            date = date.succ_opt()?;
        }
        None
    }

    fn latest(&self, now: ScheduleInstant) -> Option<ScheduleInstant> {
        let mut date = project_local(now, &TimeZone::UTC)?.date().succ_opt()?;
        let floor = ScheduleInstant::from_epoch_millis(MIN_EPOCH)?;
        let floor_date = project_local(floor, &self.zone)?.date();
        let first = date.checked_sub_months(HORIZON)?.max(floor_date);
        while date >= first {
            if !self.month.values.contains(date.month()) {
                date = date.with_day(1)?.pred_opt()?;
                continue;
            }
            if self.matches_day(date) {
                let earliest = self
                    .minutes_of_day
                    .iter()
                    .find_map(|&minute| self.epoch(date, minute));
                if earliest.is_some_and(|earliest| earliest <= now.epoch_millis()) {
                    let candidate = self
                        .minutes_of_day
                        .iter()
                        .rev()
                        .filter_map(|&minute| self.epoch(date, minute))
                        .find(|candidate| (MIN_EPOCH..=now.epoch_millis()).contains(candidate));
                    if let Some(candidate) = candidate {
                        return ScheduleInstant::from_epoch_millis(candidate);
                    }
                }
            }
            date = date.pred_opt()?;
        }
        None
    }

    pub fn resolve(&self, committed: ScheduleInstant, now: ScheduleInstant) -> Option<Occurrence> {
        if now < committed {
            return None;
        }
        let due = self
            .latest(now)
            .map_or(committed, |latest| latest.max(committed));
        Some(Occurrence {
            due,
            next: self.next(now),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(not(windows), ignore = "Schedule Cron behavior is verified on Windows")]
    fn resolves_the_utc_floor_in_the_previous_local_year_and_exhausts_at_the_ceiling() {
        let at = |text| ScheduleInstant::parse(text).unwrap();
        let floor = CronRule::parse("* * * * *", "Etc/GMT+1").unwrap();
        let now = at("0001-01-01T00:30:00.000Z");
        assert_eq!(
            floor.resolve(at("0001-01-01T00:02:00.000Z"), now),
            Some(Occurrence {
                due: now,
                next: Some(at("0001-01-01T00:31:00.000Z")),
            }),
        );
        let ceiling = CronRule::parse("* * * * *", "UTC").unwrap();
        assert_eq!(
            ceiling.resolve(
                at("9999-12-31T23:00:00.000Z"),
                at("9999-12-31T23:59:59.999Z"),
            ),
            Some(Occurrence {
                due: at("9999-12-31T23:59:00.000Z"),
                next: None,
            }),
        );
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Schedule Cron behavior is verified on Windows")]
    fn preserves_vixie_star_flags_and_the_bounded_due_decision() {
        let at = |text| ScheduleInstant::parse(text).unwrap();
        let rule = CronRule::parse("0 0 */2,4 * 0,7", "Etc/UTC").unwrap();
        assert_eq!(rule.expression(), "0 0 */2,4 * 0");
        assert_eq!(rule.time_zone(), "UTC");
        assert_eq!(
            rule.next(at("2024-01-01T00:00:00.000Z")),
            Some(at("2024-01-07T00:00:00.000Z"))
        );
        let union = CronRule::parse("0 0 2 * 0", "UTC").unwrap();
        assert_eq!(
            union.next(at("2024-01-01T00:00:00.000Z")),
            Some(at("2024-01-02T00:00:00.000Z"))
        );
        let impossible = CronRule::parse("0 0 30 2 *", "UTC").unwrap();
        let committed = at("2000-01-01T00:00:00.000Z");
        assert_eq!(
            impossible.resolve(committed, at("2600-01-01T00:00:00.000Z")),
            Some(Occurrence {
                due: committed,
                next: None,
            })
        );
        assert!(matches!(
            CronRule::parse("0/2 0 * * *", "UTC"),
            Err(CronError::Syntax(_))
        ));
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Schedule Cron behavior is verified on Windows")]
    fn skips_nonexistent_minutes_and_selects_only_the_earlier_fold() {
        let at = |text| ScheduleInstant::parse(text).unwrap();
        let rule = CronRule::parse("30 2 * * *", "America/New_York").unwrap();
        assert_eq!(
            rule.next(at("2024-03-10T00:00:00.000Z")),
            Some(at("2024-03-11T06:30:00.000Z"))
        );
        let rule = CronRule::parse("30 1 * * *", "America/New_York").unwrap();
        let committed = at("2024-11-03T05:30:00.000Z");
        assert_eq!(
            rule.resolve(committed, at("2024-11-03T06:45:00.000Z")),
            Some(Occurrence {
                due: committed,
                next: Some(at("2024-11-04T06:30:00.000Z")),
            })
        );
    }
}
