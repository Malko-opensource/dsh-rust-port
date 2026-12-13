//! Offset and local wall-clock calculations used by Schedule rules.
use crate::schedule_time::{Occurrence, ScheduleInstant};
use crate::wire_records::port_types_dc26c652f488::T_AtInput;
use chrono::{Datelike, Days, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use jiff::{
    civil::DateTime as CivilDateTime,
    tz::{AmbiguousOffset, TimeZone},
    Timestamp,
};
use regex::{Captures, Regex};
use std::{collections::HashMap, sync::LazyLock};

static CLOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A(?<hour>[0-9]{2}):(?<minute>[0-9]{2}):(?<second>[0-9]{2})(?:\.(?<fraction>[0-9]{1,3}))?\z").unwrap()
});
static DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[0-9]{4}-[0-9]{2}-[0-9]{2}\z").unwrap());
static OFFSET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A(?<date>[0-9]{4}-[0-9]{2}-[0-9]{2})T(?<time>[0-9]{2}:[0-9]{2}:[0-9]{2}(?:\.[0-9]{1,3})?)(?:Z|(?<sign>[+-])(?<hours>[0-9]{2}):(?<minutes>[0-9]{2}))\z").unwrap()
});
static AREA_LOCATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[A-Za-z][A-Za-z0-9_+.-]*(?:/[A-Za-z0-9_+.-]+)+\z").unwrap());
static ZONE_NAMES: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    include_str!("schedule_zone_names.tsv")
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .collect()
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarError {
    Malformed,
    InvalidDate,
    InvalidClock,
    InvalidOffset,
    InvalidZone,
    InvalidWeekdays,
    NonexistentLocalTime,
}

fn number(parts: &Captures<'_>, name: &str) -> u32 {
    parts[name]
        .parse()
        .expect("clock pattern captures an ASCII number")
}

fn clock(time: &str) -> Result<NaiveTime, CalendarError> {
    let parts = CLOCK.captures(time).ok_or(CalendarError::Malformed)?;
    let millis = parts.name("fraction").map_or(0, |fraction| {
        let fraction = fraction.as_str();
        fraction.parse::<u32>().unwrap() * 10_u32.pow(3 - fraction.len() as u32)
    });
    let second = number(&parts, "second");
    if second > 59 {
        return Err(CalendarError::InvalidClock);
    }
    NaiveTime::from_hms_milli_opt(
        number(&parts, "hour"),
        number(&parts, "minute"),
        second,
        millis,
    )
    .ok_or(CalendarError::InvalidClock)
}

pub(crate) fn canonical_clock(time: &str) -> Result<String, CalendarError> {
    clock(time).map(|time| time.format("%H:%M:%S%.3f").to_string())
}

pub fn parse_local_calendar(date: &str, time: &str) -> Result<NaiveDateTime, CalendarError> {
    if !DATE.is_match(date) || !CLOCK.is_match(time) {
        return Err(CalendarError::Malformed);
    }
    let time = clock(time)?;
    if date.starts_with("0000") {
        return Err(CalendarError::InvalidClock);
    }
    let date =
        NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| CalendarError::InvalidDate)?;
    Ok(date.and_time(time))
}

/// The original parser permits year-boundary crossings. The Schedule writer checks
/// the four-digit UTC range afterwards, when it commits an occurrence.
pub fn parse_offset_instant(value: &str) -> Result<i64, CalendarError> {
    let parts = OFFSET.captures(value).ok_or(CalendarError::Malformed)?;
    let local = parse_local_calendar(&parts["date"], &parts["time"])?
        .and_utc()
        .timestamp_millis();
    let Some(sign) = parts.name("sign") else {
        return Ok(local);
    };
    let hours = number(&parts, "hours");
    let minutes = number(&parts, "minutes");
    let negative = sign.as_str() == "-";
    if hours > 23 || minutes > 59 || (negative && hours == 0 && minutes == 0) {
        return Err(CalendarError::InvalidOffset);
    }
    let offset = i64::from(hours * 60 + minutes) * 60_000;
    Ok(if negative {
        local + offset
    } else {
        local - offset
    })
}

pub fn canonical_zone(value: &str) -> Result<&'static str, CalendarError> {
    if value != "UTC" && !AREA_LOCATION.is_match(value) {
        return Err(CalendarError::InvalidZone);
    }
    ZONE_NAMES
        .get(value.to_ascii_lowercase().as_str())
        .copied()
        .ok_or(CalendarError::InvalidZone)
}

static ZONES: LazyLock<std::sync::Mutex<HashMap<&'static str, TimeZone>>> =
    LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

pub(crate) fn load_zone(canonical: &'static str) -> Result<TimeZone, CalendarError> {
    if canonical == "UTC" {
        return Ok(TimeZone::UTC);
    }
    let mut zones = ZONES.lock().unwrap_or_else(|poison| poison.into_inner());
    if let Some(zone) = zones.get(canonical) {
        return Ok(zone.clone());
    }
    let (_, data) = jiff_tzdb::get(canonical).ok_or(CalendarError::InvalidZone)?;
    let zone = TimeZone::tzif(canonical, data).map_err(|_| CalendarError::InvalidZone)?;
    zones.insert(canonical, zone.clone());
    Ok(zone)
}

pub(crate) fn resolve_local(time: NaiveDateTime, zone: &TimeZone) -> Option<i64> {
    // Future POSIX zone rules repeat in the 400-year Gregorian cycle.
    let year = if time.year() == 10_000 {
        9600
    } else {
        time.year()
    };
    let civil = CivilDateTime::new(
        year as i16,
        time.month() as i8,
        time.day() as i8,
        time.hour() as i8,
        time.minute() as i8,
        time.second() as i8,
        time.nanosecond() as i32,
    )
    .ok()?;
    let offset = match zone.to_ambiguous_timestamp(civil).offset() {
        AmbiguousOffset::Gap { .. } => return None,
        AmbiguousOffset::Fold { before: offset, .. } | AmbiguousOffset::Unambiguous { offset } => {
            offset
        }
    };
    Some(time.and_utc().timestamp_millis() - i64::from(offset.seconds()) * 1000)
}

pub fn local_at(date: &str, time: &str, time_zone: &str) -> Result<i64, CalendarError> {
    let time = parse_local_calendar(date, time)?;
    let zone = load_zone(canonical_zone(time_zone)?)?;
    resolve_local(time, &zone).ok_or(CalendarError::NonexistentLocalTime)
}

pub fn parse_at(input: &T_AtInput) -> Result<i64, CalendarError> {
    match input {
        T_AtInput::Text(value) => parse_offset_instant(&String::from_utf16_lossy(&value.0)),
        T_AtInput::Object(local) => local_at(
            &String::from_utf16_lossy(&local.f_date.0),
            &String::from_utf16_lossy(&local.f_time.0),
            &String::from_utf16_lossy(&local.f_time_zone.0),
        ),
    }
}

pub(crate) fn project_local(instant: ScheduleInstant, zone: &TimeZone) -> Option<NaiveDateTime> {
    let utc = chrono::DateTime::from_timestamp_millis(instant.epoch_millis())?;
    let sample = Timestamp::from_millisecond(instant.epoch_millis())
        .or_else(|_| {
            // Jiff reserves room at its ceiling for large offsets. Sample the
            // equivalent future POSIX rule one Gregorian cycle earlier.
            let shifted = utc.with_year(utc.year() - 400).ok_or(())?;
            Timestamp::from_millisecond(shifted.timestamp_millis()).map_err(|_| ())
        })
        .ok()?;
    let offset = i64::from(zone.to_offset(sample).seconds());
    utc.checked_add_signed(chrono::Duration::seconds(offset))
        .map(|local| local.naive_utc())
}

fn local_date(instant: ScheduleInstant, zone: &TimeZone) -> Option<NaiveDate> {
    project_local(instant, zone).map(|local| local.date())
}

pub struct WallClockRule {
    time: NaiveTime,
    zone: TimeZone,
    weekdays: u8,
}

impl WallClockRule {
    pub fn daily(time: &str, zone: &str) -> Result<Self, CalendarError> {
        let time = clock(time)?;
        let zone = load_zone(canonical_zone(zone)?)?;
        Ok(Self {
            time,
            zone,
            weekdays: 0b1111111,
        })
    }

    pub fn weekly(time: &str, zone: &str, days: &[u8]) -> Result<Self, CalendarError> {
        let mut rule = Self::daily(time, zone)?;
        let mut weekdays = 0;
        if days.is_empty() {
            return Err(CalendarError::InvalidWeekdays);
        }
        for &day in days {
            if !(1..=7).contains(&day) || weekdays & (1 << (day - 1)) != 0 {
                return Err(CalendarError::InvalidWeekdays);
            }
            weekdays |= 1 << (day - 1);
        }
        rule.weekdays = weekdays;
        Ok(rule)
    }

    fn on(&self, date: NaiveDate) -> Option<i64> {
        if self.weekdays & (1 << date.weekday().num_days_from_monday()) == 0 {
            return None;
        }
        resolve_local(date.and_time(self.time), &self.zone)
    }

    fn next_after_date(
        &self,
        now: ScheduleInstant,
        served: Option<NaiveDate>,
    ) -> Option<ScheduleInstant> {
        let mut date = local_date(now, &self.zone)?;
        if let Some(served) = served.filter(|served| *served >= date) {
            date = served.succ_opt()?;
        }
        let last = NaiveDate::from_ymd_opt(10_000, 1, 1)?;
        while date <= last {
            if let Some(target) = self.on(date).filter(|target| *target > now.epoch_millis()) {
                return ScheduleInstant::from_epoch_millis(target);
            }
            date = date.succ_opt()?;
        }
        None
    }

    pub fn next(&self, now: ScheduleInstant) -> Option<ScheduleInstant> {
        self.next_after_date(now, None)
    }

    pub fn resolve(&self, committed: ScheduleInstant, now: ScheduleInstant) -> Option<Occurrence> {
        if now < committed {
            return None;
        }
        // After date-line rollbacks, the local date of a due event can be
        // ahead of the local date at the time of the decision.
        let mut date = local_date(now, &TimeZone::UTC)?.checked_add_days(Days::new(1))?;
        let due = loop {
            if let Some(candidate) = self
                .on(date)
                .filter(|candidate| *candidate <= now.epoch_millis())
            {
                break ScheduleInstant::from_epoch_millis(candidate.max(committed.epoch_millis()))?;
            }
            date = date.pred_opt()?;
        };
        let next = self.next_after_date(now, Some(local_date(due, &self.zone)?));
        Some(Occurrence { due, next })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(not(windows), ignore = "Schedule time behavior is verified on Windows")]
    fn parses_offsets_and_resolves_gaps_folds_and_weekdays() {
        assert_eq!(canonical_zone("US/eastern"), Ok("America/New_York"));
        assert_eq!(canonical_zone(" Etc/UTC"), Err(CalendarError::InvalidZone));
        assert_eq!(
            parse_offset_instant("2024-01-01T00:00:00-00:00"),
            Err(CalendarError::InvalidOffset)
        );
        assert_eq!(
            parse_offset_instant("2024-02-30T00:00:00Z"),
            Err(CalendarError::InvalidDate)
        );
        assert_eq!(
            local_at("2024-03-10", "02:30:00", "America/New_York"),
            Err(CalendarError::NonexistentLocalTime)
        );
        assert_eq!(
            local_at("2024-11-03", "01:30:00.1", "America/New_York"),
            parse_offset_instant("2024-11-03T01:30:00.100-04:00"),
        );
        let at = |text| ScheduleInstant::parse(text).unwrap();
        let rule = WallClockRule::weekly("02:30:00", "America/New_York", &[7]).unwrap();
        let committed = at("2024-03-03T07:30:00.000Z");
        let now = at("2024-03-10T11:00:00.000Z");
        assert_eq!(
            rule.resolve(committed, now),
            Some(Occurrence {
                due: committed,
                next: Some(at("2024-03-17T06:30:00.000Z")),
            })
        );
        assert_eq!(rule.next(now), Some(at("2024-03-17T06:30:00.000Z")));
    }
}
