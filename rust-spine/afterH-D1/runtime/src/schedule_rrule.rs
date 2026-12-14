//! Parse the Schedule subset of RFC 5545 and bound a recurrence period's cost.
mod occurrence;
use crate::{
    js_text::space_char,
    schedule_calendar::{canonical_zone, load_zone, resolve_local},
    schedule_time::ScheduleInstant,
};
use chrono::{Datelike, NaiveDateTime, Timelike};
use indexmap::IndexMap;
use std::collections::HashSet;

const MAX_COUNT: u16 = 1_000;
const MAX_CANDIDATES: usize = 10_080;
const MAX_POSITIONS: usize = 31;
const WEEKDAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
const PARTS: [&str; 14] = [
    "FREQ",
    "INTERVAL",
    "COUNT",
    "UNTIL",
    "WKST",
    "BYSECOND",
    "BYMINUTE",
    "BYHOUR",
    "BYDAY",
    "BYMONTHDAY",
    "BYYEARDAY",
    "BYWEEKNO",
    "BYMONTH",
    "BYSETPOS",
];

#[derive(Debug, PartialEq, Eq)]
pub enum RRuleError {
    Syntax(String),
    InvalidZone,
    Density(String),
}

fn syntax(message: impl Into<String>) -> RRuleError {
    RRuleError::Syntax(message.into())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frequency {
    Minutely,
    Hourly,
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl Frequency {
    fn parse(value: Option<&str>) -> Result<Self, RRuleError> {
        match value {
            Some("MINUTELY") => Ok(Self::Minutely),
            Some("HOURLY") => Ok(Self::Hourly),
            Some("DAILY") => Ok(Self::Daily),
            Some("WEEKLY") => Ok(Self::Weekly),
            Some("MONTHLY") => Ok(Self::Monthly),
            Some("YEARLY") => Ok(Self::Yearly),
            Some("SECONDLY") => Err(RRuleError::Density(
                "FREQ=SECONDLY is not supported; occurrences must be at least 60 seconds apart."
                    .into(),
            )),
            None => Err(syntax("RRULE must contain FREQ.")),
            _ => Err(syntax(
                "FREQ must be MINUTELY, HOURLY, DAILY, WEEKLY, MONTHLY, or YEARLY.",
            )),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Minutely => "MINUTELY",
            Self::Hourly => "HOURLY",
            Self::Daily => "DAILY",
            Self::Weekly => "WEEKLY",
            Self::Monthly => "MONTHLY",
            Self::Yearly => "YEARLY",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NumericPart {
    Second,
    Minute,
    Hour,
    MonthDay,
    YearDay,
    WeekNumber,
    Month,
    SetPosition,
}

const LISTS: [(NumericPart, &str, i16, i16); 8] = [
    (NumericPart::Second, "BYSECOND", 0, 59),
    (NumericPart::Minute, "BYMINUTE", 0, 59),
    (NumericPart::Hour, "BYHOUR", 0, 23),
    (NumericPart::MonthDay, "BYMONTHDAY", -31, 31),
    (NumericPart::YearDay, "BYYEARDAY", -366, 366),
    (NumericPart::WeekNumber, "BYWEEKNO", -53, 53),
    (NumericPart::Month, "BYMONTH", 1, 12),
    (NumericPart::SetPosition, "BYSETPOS", -366, 366),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ByDay {
    pub weekday: u8,
    pub ordinal: i8,
}

#[derive(Debug)]
pub struct RRule {
    expression: String,
    pub time_zone: &'static str,
    pub start: NaiveDateTime,
    pub frequency: Frequency,
    pub interval: u64,
    pub count: Option<u16>,
    pub until: Option<ScheduleInstant>,
    pub week_start: u8,
    pub by_day: Vec<ByDay>,
    pub lists: IndexMap<NumericPart, Vec<i16>>,
}

fn digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn basic_shape(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 15
        && bytes[8] == b'T'
        && bytes[..8].iter().all(u8::is_ascii_digit)
        && bytes[9..].iter().all(u8::is_ascii_digit)
}

fn basic_time(field: &str, value: &str) -> Result<NaiveDateTime, RRuleError> {
    NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S")
        .ok()
        .filter(|time| time.year() >= 100 && time.nanosecond() < 1_000_000_000)
        .ok_or_else(|| {
            syntax(format!(
                "{field} must be a real calendar date and time in years 0100 through 9999."
            ))
        })
}

fn parse_start(line: &str) -> Result<(&'static str, NaiveDateTime), RRuleError> {
    if let Some(value) = line
        .strip_prefix("DTSTART:")
        .and_then(|line| line.strip_suffix('Z'))
        .filter(|value| basic_shape(value))
    {
        return Ok(("UTC", basic_time("DTSTART", value)?));
    }
    if let Some((zone, value)) = line
        .strip_prefix("DTSTART;TZID=")
        .and_then(|line| line.split_once(':'))
    {
        if !zone.is_empty() && !zone.contains(';') && basic_shape(value) {
            let zone = canonical_zone(zone).map_err(|_| RRuleError::InvalidZone)?;
            return Ok((zone, basic_time("DTSTART", value)?));
        }
    }
    Err(syntax(
        "DTSTART must use UTC with Z or a local date-time with an explicit TZID.",
    ))
}

fn parse_parts(line: &str) -> Result<IndexMap<&str, &str>, RRuleError> {
    let mut parts = IndexMap::new();
    for component in line.split(';') {
        let Some((key, value)) = component
            .split_once('=')
            .filter(|(key, value)| !key.is_empty() && !value.is_empty())
        else {
            return Err(syntax("RRULE fields must be non-empty and unique."));
        };
        if parts.contains_key(key) {
            return Err(syntax("RRULE fields must be non-empty and unique."));
        }
        if !PARTS.contains(&key) {
            return Err(syntax(format!("RRULE supports only {}.", PARTS.join(", "))));
        }
        parts.insert(key, value);
    }
    Ok(parts)
}

fn positive(value: Option<&str>, max: u64, message: &str) -> Result<Option<u64>, RRuleError> {
    value
        .map(|value| {
            if digits(value) {
                if let Ok(number) = value.parse::<u64>() {
                    if (1..=max).contains(&number) {
                        return Ok(number);
                    }
                }
            }
            Err(syntax(message))
        })
        .transpose()
}

fn until(value: &str) -> Result<ScheduleInstant, RRuleError> {
    let wall = value
        .strip_suffix('Z')
        .filter(|wall| basic_shape(wall))
        .ok_or_else(|| syntax("UNTIL must be an absolute UTC date-time ending in Z."))?;
    let timestamp = basic_time("UNTIL", wall)?.and_utc().timestamp_millis();
    Ok(ScheduleInstant::from_epoch_millis(timestamp).expect("validated four-digit year"))
}

fn weekday(value: &str) -> Option<u8> {
    WEEKDAYS
        .iter()
        .position(|&day| day == value)
        .map(|index| index as u8)
}

fn by_day(value: &str) -> Result<Vec<ByDay>, RRuleError> {
    let invalid = || syntax("BYDAY contains an invalid weekday selector.");
    let mut seen = HashSet::new();
    value
        .split(',')
        .map(|value| {
            let split = value.len().checked_sub(2).ok_or_else(&invalid)?;
            let (prefix, suffix) = value.split_at_checked(split).ok_or_else(&invalid)?;
            let weekday = weekday(suffix).ok_or_else(&invalid)?;
            let ordinal = if prefix.is_empty() {
                0
            } else {
                let numeral = prefix.strip_prefix(['+', '-']).unwrap_or(prefix);
                if !digits(numeral) || numeral.starts_with('0') {
                    return Err(invalid());
                }
                prefix
                    .parse::<i8>()
                    .ok()
                    .filter(|ordinal| (1..=53).contains(&ordinal.unsigned_abs()))
                    .ok_or_else(&invalid)?
            };
            let day = ByDay { weekday, ordinal };
            if !seen.insert(day) {
                return Err(syntax("BYDAY values must be unique."));
            }
            Ok(day)
        })
        .collect()
}

fn list(text: &str, key: &str, min: i16, max: i16) -> Result<Vec<i16>, RRuleError> {
    let signed = min < 0;
    let invalid = || {
        syntax(format!(
            "{key} values must be integers from {min} to {max}{}.",
            if signed { ", excluding 0" } else { "" }
        ))
    };
    let mut values = Vec::new();
    for value in text.split(',') {
        let numeral = if signed {
            value.strip_prefix(['+', '-']).unwrap_or(value)
        } else {
            value
        };
        if !digits(numeral) {
            return Err(invalid());
        }
        let number = value
            .parse::<i16>()
            .ok()
            .filter(|number| (min..=max).contains(number) && (!signed || *number != 0))
            .ok_or_else(&invalid)?;
        values.push(number);
    }
    let mut unique = HashSet::new();
    if values.iter().any(|&value| !unique.insert(value)) {
        return Err(syntax(format!("{key} values must be unique.")));
    }
    Ok(values)
}

impl RRule {
    pub fn parse(expression: &str, reject_ineffective_positions: bool) -> Result<Self, RRuleError> {
        let lines: Vec<_> = expression
            .lines()
            .map(|line| line.trim_matches(space_char))
            .filter(|line| !line.is_empty())
            .collect();
        let [start_line, rule_line] = lines.as_slice() else {
            return Err(syntax(
                "rrule must contain one DTSTART line followed by one RRULE line.",
            ));
        };
        let parts = rule_line
            .strip_prefix("RRULE:")
            .filter(|_| start_line.starts_with("DTSTART"))
            .ok_or_else(|| {
                syntax("rrule must contain one DTSTART line followed by one RRULE line.")
            })?;
        let (time_zone, start) = parse_start(start_line)?;
        let zone = load_zone(time_zone).map_err(|_| RRuleError::InvalidZone)?;
        if resolve_local(start, &zone).is_none() {
            return Err(syntax(
                "DTSTART must be a real local date and time in its time zone.",
            ));
        }
        let parts = parse_parts(parts)?;
        let frequency = Frequency::parse(parts.get("FREQ").copied())?;
        let interval = positive(
            parts.get("INTERVAL").copied(),
            9_007_199_254_740_991,
            "INTERVAL must be a positive safe integer.",
        )?
        .unwrap_or(1);
        let count = positive(parts.get("COUNT").copied(), MAX_COUNT.into(), &format!(
            "COUNT must be an integer from 1 to {MAX_COUNT}; use UNTIL for a longer finite recurrence."
        ))?.map(|count| count as u16);
        let until = parts.get("UNTIL").map(|text| until(text)).transpose()?;
        let week_start = weekday(parts.get("WKST").copied().unwrap_or("MO"))
            .ok_or_else(|| syntax("WKST must be MO, TU, WE, TH, FR, SA, or SU."))?;
        let mut lists = IndexMap::new();
        for (part, key, min, max) in LISTS {
            if let Some(text) = parts.get(key) {
                lists.insert(part, list(text, key, min, max)?);
            }
        }
        let by_day = parts
            .get("BYDAY")
            .map(|text| by_day(text))
            .transpose()?
            .unwrap_or_default();
        let mut rule = Self {
            expression: format!("{start_line}\n{rule_line}"),
            time_zone,
            start,
            frequency,
            interval,
            count,
            until,
            week_start,
            by_day,
            lists,
        };
        rule.check_combination()?;
        rule.apply_start_defaults();
        rule.check_cost(reject_ineffective_positions)?;
        Ok(rule)
    }

    pub fn expression(&self) -> &str {
        &self.expression
    }

    pub fn values(&self, part: NumericPart) -> &[i16] {
        self.lists.get(&part).map(Vec::as_slice).unwrap_or_default()
    }

    fn check_combination(&self) -> Result<(), RRuleError> {
        use Frequency::{Hourly, Minutely, Monthly, Yearly};
        use NumericPart::{MonthDay, Second, SetPosition, WeekNumber, YearDay};
        let lists = &self.lists;
        let ordinal = self.by_day.iter().any(|day| day.ordinal != 0);
        if self.count.is_some() && self.until.is_some() {
            return Err(syntax("RRULE must not contain both COUNT and UNTIL."));
        }
        if self.values(Second).len() > 1 {
            return Err(RRuleError::Density(
                "BYSECOND must contain one value; occurrences must be at least 60 seconds apart."
                    .into(),
            ));
        }
        if matches!(self.frequency, Minutely | Hourly)
            && (!lists.is_empty() || !self.by_day.is_empty())
        {
            return Err(syntax(format!("FREQ={} does not support BY rule parts; use FREQ=DAILY or FREQ=WEEKLY with BYHOUR and BYMINUTE.", self.frequency.name())));
        }
        for (part, name) in [(WeekNumber, "BYWEEKNO"), (YearDay, "BYYEARDAY")] {
            if lists.contains_key(&part) && self.frequency != Yearly {
                return Err(syntax(format!("{name} requires FREQ=YEARLY.")));
            }
        }
        if lists.contains_key(&MonthDay) && !matches!(self.frequency, Monthly | Yearly) {
            return Err(syntax("BYMONTHDAY requires FREQ=MONTHLY or FREQ=YEARLY."));
        }
        if ordinal && !matches!(self.frequency, Monthly | Yearly) {
            return Err(syntax(
                "BYDAY ordinals require FREQ=MONTHLY or FREQ=YEARLY.",
            ));
        }
        if ordinal && lists.contains_key(&WeekNumber) {
            return Err(syntax("BYDAY ordinals cannot be combined with BYWEEKNO."));
        }
        if lists.contains_key(&SetPosition) && lists.len() == 1 && self.by_day.is_empty() {
            return Err(syntax("BYSETPOS requires another BY rule part."));
        }
        Ok(())
    }

    fn apply_start_defaults(&mut self) {
        use Frequency::{Hourly, Minutely, Monthly, Weekly, Yearly};
        use NumericPart::{Hour, Minute, Month, MonthDay, Second, WeekNumber, YearDay};
        if matches!(self.frequency, Minutely | Hourly) {
            return;
        }
        for (part, value) in [
            (Hour, self.start.hour()),
            (Minute, self.start.minute()),
            (Second, self.start.second()),
        ] {
            self.lists
                .entry(part)
                .or_insert_with(|| vec![value as i16])
                .sort_unstable();
        }
        if !self.by_day.is_empty()
            || [MonthDay, YearDay, WeekNumber]
                .iter()
                .any(|part| self.lists.contains_key(part))
        {
            return;
        }
        if self.frequency == Weekly {
            self.by_day.push(ByDay {
                weekday: self.start.weekday().num_days_from_monday() as u8,
                ordinal: 0,
            });
        }
        if matches!(self.frequency, Monthly | Yearly) {
            self.lists.insert(MonthDay, vec![self.start.day() as i16]);
        }
        if self.frequency == Yearly {
            self.lists
                .entry(Month)
                .or_insert_with(|| vec![self.start.month() as i16]);
        }
    }

    fn period_days(&self) -> usize {
        use Frequency::{Daily, Hourly, Minutely, Monthly, Weekly, Yearly};
        use NumericPart::{Month, MonthDay, WeekNumber, YearDay};
        // A missing selector does not constrain any period with at most 366 days.
        let size = |part| self.lists.get(&part).map_or(366, Vec::len);
        let ordinals = self.by_day.iter().filter(|day| day.ordinal != 0).count();
        let by_day = |per_weekday| {
            if self.by_day.is_empty() {
                366
            } else {
                ordinals + per_weekday * (self.by_day.len() - ordinals)
            }
        };
        match self.frequency {
            Minutely | Hourly | Daily => 1,
            Weekly => 7.min(by_day(1)),
            Monthly => 31.min(size(MonthDay)).min(by_day(5)),
            Yearly => {
                let days = 366.min(size(YearDay)).min(9 * size(WeekNumber));
                if let Some(months) = self.lists.get(&Month) {
                    let count = months.len();
                    days.min(31 * count)
                        .min(count * size(MonthDay))
                        .min(count * by_day(5))
                } else {
                    days.min(12 * size(MonthDay)).min(by_day(53))
                }
            }
        }
    }

    fn check_cost(&self, reject_ineffective_positions: bool) -> Result<(), RRuleError> {
        use NumericPart::{Hour, Minute, Second, SetPosition};
        let times: usize = [Hour, Minute, Second]
            .iter()
            .map(|part| self.lists.get(part).map_or(1, Vec::len))
            .product();
        let candidates = self.period_days() * times;
        if candidates > MAX_CANDIDATES {
            return Err(RRuleError::Density(format!(
                "One FREQ period of this RRULE can contain up to {candidates} occurrences; the limit is {MAX_CANDIDATES}."
            )));
        }
        let positions = self.values(SetPosition);
        if reject_ineffective_positions && candidates == 1 && !positions.is_empty() {
            return Err(syntax(format!(
                "BYSETPOS has no effect because one FREQ={} period of this RRULE contains at most 1 occurrence. BYSETPOS selects among the occurrences of one period; for example, FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1 selects the last weekday of each month.",
                self.frequency.name()
            )));
        }
        if positions.len() > MAX_POSITIONS {
            return Err(syntax(format!(
                "BYSETPOS must contain at most {MAX_POSITIONS} values."
            )));
        }
        if positions
            .iter()
            .any(|position| usize::from(position.unsigned_abs()) > candidates)
        {
            return Err(syntax(format!(
                "BYSETPOS values must be from 1 to {candidates} or from -{candidates} to -1; one FREQ period of this RRULE contains at most {candidates} occurrences."
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "Schedule RRULE behavior is verified on Windows"
    )]
    fn preserves_stored_expression_and_applies_wall_clock_defaults() {
        let expression =
            "DTSTART;TZID=US/Eastern:20260105T120011\nRRULE:FREQ=WEEKLY;BYHOUR=18,9;COUNT=2";
        let rule = RRule::parse(
            &format!(" \r\n {}", expression.replace('\n', "\r\n\r\n ")),
            false,
        )
        .unwrap();
        assert_eq!(rule.expression(), expression);
        assert_eq!(rule.time_zone, "America/New_York");
        assert_eq!(
            rule.by_day,
            [ByDay {
                weekday: 0,
                ordinal: 0
            }]
        );
        assert_eq!(rule.values(NumericPart::Hour), [9, 18]);
        assert_eq!(rule.values(NumericPart::Minute), [0]);
        assert_eq!(rule.values(NumericPart::Second), [11]);
        assert_eq!(rule.count, Some(2));
    }

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "Schedule RRULE behavior is verified on Windows"
    )]
    fn enforces_dst_start_density_and_authoring_limits() {
        assert!(matches!(
            RRule::parse(
                "DTSTART;TZID=America/New_York:20240310T023000\nRRULE:FREQ=DAILY",
                false
            ),
            Err(RRuleError::Syntax(_))
        ));
        let parse =
            |rule, strict| RRule::parse(&format!("DTSTART:20260201T120000Z\nRRULE:{rule}"), strict);
        assert!(matches!(
            parse("FREQ=DAILY;BYSECOND=1,2", false),
            Err(RRuleError::Density(_))
        ));
        assert!(matches!(
            parse("FREQ=MONTHLY;BYDAY=+2TU,2TU", false),
            Err(RRuleError::Syntax(_))
        ));
        assert!(matches!(
            parse("FREQ=DAILY;COUNT=3;UNTIL=20260301T120000Z", false),
            Err(RRuleError::Syntax(_))
        ));
        assert!(parse("FREQ=DAILY;BYHOUR=6;BYSETPOS=1", false).is_ok());
        assert!(matches!(
            parse("FREQ=DAILY;BYHOUR=6;BYSETPOS=1", true),
            Err(RRuleError::Syntax(_))
        ));
    }
}
