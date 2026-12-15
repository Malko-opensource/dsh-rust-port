//! `formatScheduleLocalTime(record, instant)` (packages/schedule/schedule
//! domain.ts): the instant in the record's zone as Temporal prints a
//! `ZonedDateTime` with `{ timeZoneName: 'never', smallestUnit: 'second' }`.
use crate::schedule_calendar::{canonical_zone, load_zone};
use crate::schedule_rrule::RRule;
use crate::schedule_time::ScheduleInstant;
use serde_json::Value;

/// The zone of a record: an RRULE's DTSTART zone, a `timeZone` member, else UTC.
fn zone_of(record: &Value) -> Result<&'static str, String> {
    if record["kind"] == "rrule" {
        let rule = record["rrule"].as_str().ok_or("Schedule rrule record is missing its rule")?;
        return RRule::parse(rule, false)
            .map(|rule| rule.time_zone)
            .map_err(|error| format!("{error:?}"));
    }
    let zone = record["timeZone"].as_str().unwrap_or("UTC");
    canonical_zone(zone).map_err(|_| format!("Invalid time zone {zone}"))
}

/// Temporal's ISO year: four digits in 0..=9999, else a sign and six digits.
fn year(year: i32) -> String {
    if (0..=9999).contains(&year) {
        format!("{year:04}")
    } else {
        format!("{}{:06}", if year < 0 { '-' } else { '+' }, year.unsigned_abs())
    }
}

/// `formatScheduleLocalTime(record, instant)`.
pub fn format_schedule_local_time(record: &Value, instant: &str) -> Result<String, String> {
    let zone = load_zone(zone_of(record)?).map_err(|_| "Unavailable time zone".to_owned())?;
    let instant = ScheduleInstant::parse(instant)?;
    let millis = instant.epoch_millis();
    let timestamp = jiff::Timestamp::from_millisecond(millis).map_err(|error| error.to_string())?;
    let offset = i64::from(zone.to_offset(timestamp).seconds());
    let seconds = millis.div_euclid(1000) + offset;
    let local = chrono::DateTime::from_timestamp(seconds, 0)
        .ok_or("Schedule local time is out of range")?
        .naive_utc();
    // The offset prints rounded to the minute (half away from zero).
    let minutes = (offset as f64 / 60.0).round() as i64;
    let sign = if minutes < 0 { '-' } else { '+' };
    use chrono::{Datelike, Timelike};
    Ok(format!(
        "{}-{:02}-{:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}",
        year(local.year()),
        local.month(),
        local.day(),
        local.hour(),
        local.minute(),
        local.second(),
        minutes.abs() / 60,
        minutes.abs() % 60,
    ))
}
