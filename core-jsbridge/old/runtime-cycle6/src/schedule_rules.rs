//! Shared construction and revision of authoritative Schedule timing records.
use crate::{
    js_text::trim,
    scalar_declarations::port_domain_451bc2d21071::{
        C_MAX_TITLE_LENGTH, C_MIN_EVERY_INTERVAL_SECONDS,
    },
    schedule_calendar::{canonical_clock, canonical_zone, parse_at, CalendarError, WallClockRule},
    schedule_cron::{CronError, CronRule},
    schedule_rrule::{RRule, RRuleError},
    schedule_time::ScheduleInstant,
    session_files::format_count,
    wire::{MaybeMissing, WireText},
    wire_records::port_types_dc26c652f488::{
        T_AtInput, T_CronInput, T_DailyInput, T_ScheduleId, T_SchedulePatch, T_ScheduleRecord,
        T_ScheduleTiming, T_WeeklyInput,
    },
};
use indexmap::IndexMap;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::value::{to_raw_value, RawValue};

type Fields = IndexMap<String, Box<RawValue>>;

#[derive(Debug)]
pub struct InputError {
    pub code: &'static str,
    pub message: String,
}

#[derive(Debug)]
pub enum RecordError {
    Input(InputError),
    Storage(String),
}

fn input(code: &'static str, message: impl Into<String>) -> RecordError {
    RecordError::Input(InputError {
        code,
        message: message.into(),
    })
}

fn storage(error: serde_json::Error) -> RecordError {
    RecordError::Storage(error.to_string())
}

#[derive(PartialEq, Eq)]
enum Rule {
    After(u64),
    At(i64),
    Every(u64),
    Daily {
        time: String,
        zone: &'static str,
    },
    Weekly {
        time: String,
        zone: &'static str,
        weekdays: Vec<u8>,
    },
    Cron {
        expression: String,
        zone: String,
    },
    Recurrence(String),
}

fn as_string(text: &WireText) -> String {
    String::from_utf16_lossy(&text.0)
}

fn clock(value: &WireText, field: &str) -> Result<String, RecordError> {
    canonical_clock(&as_string(value)).map_err(|_| input("invalid_rule", format!(
        "{field}.time must use HH:mm:ss with optional 1-3 fractional digits, without leap seconds or 24:00."
    )))
}

fn zone(value: &WireText) -> Result<&'static str, RecordError> {
    canonical_zone(&as_string(value)).map_err(|_| {
        input(
            "invalid_time_zone",
            "time_zone must be UTC or a valid IANA Area/Location name.",
        )
    })
}

fn cron_error(error: CronError) -> RecordError {
    match error {
        CronError::Syntax(message) => input("invalid_rule", message),
        CronError::InvalidZone => input(
            "invalid_time_zone",
            "Cron requires a valid UTC or IANA Area/Location zone.",
        ),
    }
}

fn recurrence_error(error: RRuleError) -> RecordError {
    match error {
        RRuleError::Syntax(message) => input("invalid_rule", message),
        RRuleError::Density(message) => input("frequency_too_high", message),
        RRuleError::InvalidZone => input(
            "invalid_time_zone",
            "TZID must be UTC or a valid IANA Area/Location name.",
        ),
    }
}

fn absolute_error(error: CalendarError, zoned: bool) -> RecordError {
    let message = match error {
        CalendarError::Malformed if zoned => "Local at requires date YYYY-MM-DD and time HH:mm:ss with optional one-to-three digit milliseconds.",
        CalendarError::Malformed => "at must use YYYY-MM-DDTHH:mm:ss with optional 1-3 digit fractional seconds and an explicit Z or numeric offset.",
        CalendarError::InvalidClock if zoned => "The local at value must be a real ISO calendar date and time.",
        CalendarError::InvalidClock | CalendarError::InvalidDate => "The at value must be a real ISO calendar date and time.",
        CalendarError::InvalidOffset => "The at numeric offset is invalid.",
        CalendarError::NonexistentLocalTime => "The local at time does not exist in the selected time zone.",
        CalendarError::InvalidZone => return input("invalid_time_zone", "time_zone must be UTC or a valid IANA Area/Location name."),
        CalendarError::InvalidWeekdays => unreachable!("absolute selectors have no weekdays"),
    };
    input("invalid_rule", message)
}

fn normalize(timing: &T_ScheduleTiming) -> Result<Rule, RecordError> {
    Ok(match timing {
        T_ScheduleTiming::V0(after) => Rule::After(
            format_count(after.f_after_seconds.get())
                .filter(|&seconds| seconds > 0)
                .ok_or_else(|| {
                    input(
                        "invalid_rule",
                        "after_seconds must be a positive safe integer.",
                    )
                })?,
        ),
        T_ScheduleTiming::V1(at) => Rule::At(
            parse_at(&at.f_at)
                .map_err(|error| absolute_error(error, matches!(&at.f_at, T_AtInput::Object(_))))?,
        ),
        T_ScheduleTiming::V2(every) => {
            let seconds = every.f_every_seconds.get();
            if format_count(seconds.abs()).is_none() {
                return Err(input(
                    "invalid_rule",
                    "every_seconds must be a safe integer.",
                ));
            }
            if seconds < C_MIN_EVERY_INTERVAL_SECONDS {
                return Err(input(
                    "frequency_too_high",
                    format!("every_seconds must be at least {C_MIN_EVERY_INTERVAL_SECONDS}."),
                ));
            }
            Rule::Every(seconds as u64)
        }
        T_ScheduleTiming::V3(daily) => Rule::Daily {
            time: clock(&daily.f_daily.f_time, "daily")?,
            zone: zone(&daily.f_daily.f_time_zone)?,
        },
        T_ScheduleTiming::V4(weekly) => {
            let weekly = &weekly.f_weekly;
            let time = clock(&weekly.f_time, "weekly")?;
            let zone = zone(&weekly.f_time_zone)?;
            let mut weekdays = Vec::with_capacity(weekly.f_weekdays.len());
            if weekly.f_weekdays.is_empty() {
                return Err(input(
                    "invalid_rule",
                    "weekly.weekdays must be a non-empty array of ISO weekday numbers.",
                ));
            }
            for day in &weekly.f_weekdays {
                let day = format_count(day.get()).filter(|day| (1..=7).contains(day))
                    .ok_or_else(|| input("invalid_rule", "Each weekly.weekdays entry must be an integer from 1 (Monday) through 7 (Sunday)."))? as u8;
                if weekdays.contains(&day) {
                    return Err(input(
                        "invalid_rule",
                        format!("weekly.weekdays must not repeat weekday {day}."),
                    ));
                }
                weekdays.push(day);
            }
            weekdays.sort_unstable();
            Rule::Weekly {
                time,
                zone,
                weekdays,
            }
        }
        T_ScheduleTiming::V5(cron) => {
            let cron = &cron.f_cron;
            // The management parser canonicalizes the expression before validating the caller's zone.
            let expression =
                CronRule::parse(&as_string(&cron.f_expression), "UTC").map_err(cron_error)?;
            Rule::Cron {
                expression: expression.expression().into(),
                zone: zone(&cron.f_time_zone)?.into(),
            }
        }
        T_ScheduleTiming::V6(rrule) => {
            let rule = RRule::parse(&as_string(&rrule.f_rrule), false).map_err(recurrence_error)?;
            Rule::Recurrence(rule.expression().into())
        }
    })
}

fn timing_of(record: &T_ScheduleRecord) -> T_ScheduleTiming {
    match record {
        T_ScheduleRecord::V0(after) => {
            T_ScheduleTiming::from_at(T_AtInput::Text(after.f_scheduledAt.clone()))
        }
        T_ScheduleRecord::V1(at) => {
            T_ScheduleTiming::from_at(T_AtInput::Text(at.f_scheduledAt.clone()))
        }
        T_ScheduleRecord::V2(every) => T_ScheduleTiming::from_every(every.f_everySeconds),
        T_ScheduleRecord::V3(daily) => T_ScheduleTiming::from_daily(T_DailyInput {
            f_time: daily.f_time.clone(),
            f_time_zone: daily.f_timeZone.clone(),
        }),
        T_ScheduleRecord::V4(weekly) => T_ScheduleTiming::from_weekly(T_WeeklyInput {
            f_time: weekly.f_time.clone(),
            f_time_zone: weekly.f_timeZone.clone(),
            f_weekdays: weekly.f_weekdays.clone(),
        }),
        T_ScheduleRecord::V5(cron) => T_ScheduleTiming::from_cron(T_CronInput {
            f_expression: cron.f_expression.clone(),
            f_time_zone: cron.f_timeZone.clone(),
        }),
        T_ScheduleRecord::V6(rrule) => T_ScheduleTiming::from_rrule(rrule.f_rrule.clone()),
    }
}

fn set(fields: &mut Fields, key: &str, value: impl Serialize) -> Result<(), RecordError> {
    fields.insert(key.into(), to_raw_value(&value).map_err(storage)?);
    Ok(())
}

fn get<T: DeserializeOwned>(fields: &Fields, key: &str) -> Result<T, RecordError> {
    let value = fields
        .get(key)
        .ok_or_else(|| RecordError::Storage(format!("Schedule record is missing {key}")))?;
    serde_json::from_str(value.get()).map_err(storage)
}

fn encode(fields: &Fields) -> Result<T_ScheduleRecord, RecordError> {
    let raw = to_raw_value(fields).map_err(storage)?;
    serde_json::from_str(raw.get()).map_err(storage)
}

fn text(value: &WireText, title: bool) -> Result<WireText, RecordError> {
    let value = trim(&value.0);
    if value.is_empty() {
        return Err(input(
            "invalid_prompt",
            if title {
                "title is required and must be non-empty after trimming."
            } else {
                "prompt must be non-empty after trimming."
            },
        ));
    }
    if title && value.len() > C_MAX_TITLE_LENGTH as usize {
        return Err(input(
            "invalid_prompt",
            format!("title must be at most {C_MAX_TITLE_LENGTH} characters."),
        ));
    }
    Ok(WireText(value.to_vec()))
}

fn future(epoch: Option<i64>, now: i64) -> Result<ScheduleInstant, RecordError> {
    let stamp = epoch.and_then(ScheduleInstant::from_epoch_millis).ok_or_else(|| input(
        "time_out_of_range", "The scheduled time must be representable as a four-digit-year RFC 3339 UTC instant.",
    ))?;
    if stamp.epoch_millis() <= now {
        return Err(input(
            "not_future",
            "The scheduled time must be strictly in the future.",
        ));
    }
    Ok(stamp)
}

fn elapsed(now: i64, seconds: u64) -> Option<i64> {
    now.checked_add(i64::try_from(seconds.checked_mul(1_000)?).ok()?)
}

fn calendar_target(
    now: i64,
    label: &str,
    rule: &WallClockRule,
) -> Result<ScheduleInstant, RecordError> {
    let reference = ScheduleInstant::from_epoch_millis(now).ok_or_else(|| {
        input(
            "time_out_of_range",
            format!("{label} creation time must be a representable four-digit-year UTC instant."),
        )
    })?;
    rule.next(reference).ok_or_else(|| {
        input(
            "time_out_of_range",
            format!(
                "No future {} occurrence is representable as a four-digit-year UTC instant.",
                label.to_ascii_lowercase()
            ),
        )
    })
}

fn build(
    id: T_ScheduleId,
    title: WireText,
    prompt: WireText,
    rule: Rule,
    now: i64,
    strict: bool,
) -> Result<Fields, RecordError> {
    let mut fields = Fields::new();
    set(&mut fields, "id", id)?;
    set(&mut fields, "title", title)?;
    set(&mut fields, "prompt", prompt)?;
    let (kind, target) = match rule {
        Rule::After(seconds) => {
            set(&mut fields, "afterSeconds", seconds)?;
            ("after", future(elapsed(now, seconds), now)?)
        }
        Rule::At(epoch) => ("at", future(Some(epoch), now)?),
        Rule::Every(seconds) => {
            set(&mut fields, "everySeconds", seconds)?;
            ("every", future(elapsed(now, seconds), now)?)
        }
        Rule::Daily { time, zone } => {
            let rule = WallClockRule::daily(&time, zone).map_err(|_| {
                input(
                    "invalid_time_zone",
                    "time_zone must be UTC or a valid IANA Area/Location name.",
                )
            })?;
            set(&mut fields, "time", time)?;
            set(&mut fields, "timeZone", zone)?;
            ("daily", calendar_target(now, "Daily", &rule)?)
        }
        Rule::Weekly {
            time,
            zone,
            weekdays,
        } => {
            let rule = WallClockRule::weekly(&time, zone, &weekdays).map_err(|_| {
                input(
                    "invalid_time_zone",
                    "time_zone must be UTC or a valid IANA Area/Location name.",
                )
            })?;
            set(&mut fields, "time", time)?;
            set(&mut fields, "timeZone", zone)?;
            set(&mut fields, "weekdays", weekdays)?;
            ("weekly", calendar_target(now, "Weekly", &rule)?)
        }
        Rule::Cron { expression, zone } => {
            let rule = CronRule::parse(&expression, &zone).map_err(cron_error)?;
            let reference = ScheduleInstant::from_epoch_millis(now).ok_or_else(|| {
                input(
                    "time_out_of_range",
                    "Cron creation time must be a representable four-digit-year UTC instant.",
                )
            })?;
            let target = rule.next(reference).ok_or_else(|| {
                input(
                    "time_out_of_range",
                    "No future cron occurrence is representable as a four-digit-year UTC instant.",
                )
            })?;
            set(&mut fields, "expression", expression)?;
            set(&mut fields, "timeZone", zone)?;
            ("cron", target)
        }
        Rule::Recurrence(expression) => {
            let rule = RRule::parse(&expression, strict).map_err(recurrence_error)?;
            let reference = ScheduleInstant::from_epoch_millis(now).ok_or_else(|| {
                input(
                    "time_out_of_range",
                    "The recurrence reference time is outside the supported range.",
                )
            })?;
            let target = rule.next(reference).ok_or_else(|| {
                input(
                    "not_future",
                    "rrule must contain an occurrence strictly in the future.",
                )
            })?;
            set(&mut fields, "rrule", expression)?;
            ("rrule", target)
        }
    };
    set(&mut fields, "kind", kind)?;
    set(&mut fields, "scheduledAt", target.to_iso_string())?;
    Ok(fields)
}

pub fn create_record(
    id: T_ScheduleId,
    title: WireText,
    prompt: WireText,
    timing: &T_ScheduleTiming,
    now: i64,
) -> Result<T_ScheduleRecord, RecordError> {
    if matches!(timing, T_ScheduleTiming::V6(_)) {
        let title = text(&title, true)?;
        let prompt = text(&prompt, false)?;
        return encode(&build(id, title, prompt, normalize(timing)?, now, true)?);
    }
    let prompt = text(&prompt, false)?;
    if matches!(timing, T_ScheduleTiming::V1(_)) {
        let title = text(&title, true)?;
        return encode(&build(id, title, prompt, normalize(timing)?, now, true)?);
    }
    let rule = normalize(timing)?;
    if matches!(
        rule,
        Rule::Daily { .. } | Rule::Weekly { .. } | Rule::Cron { .. }
    ) {
        let mut fields = build(id, title.clone(), prompt, rule, now, true)?;
        set(&mut fields, "title", text(&title, true)?)?;
        return encode(&fields);
    }
    encode(&build(id, text(&title, true)?, prompt, rule, now, true)?)
}

pub struct RecordEdit {
    pub record: T_ScheduleRecord,
    pub changed_timing: bool,
}

pub fn update_record(
    record: &T_ScheduleRecord,
    patch: &T_SchedulePatch,
    now: i64,
) -> Result<RecordEdit, RecordError> {
    let raw = to_raw_value(record).map_err(storage)?;
    let current: Fields = serde_json::from_str(raw.get()).map_err(storage)?;
    let edited_text = |patch: &MaybeMissing<WireText>, key, title| match patch {
        MaybeMissing::Missing => text(&get::<WireText>(&current, key)?, title),
        MaybeMissing::Present(value) => text(value, title),
    };
    let title = edited_text(&patch.f_title, "title", true)?;
    let prompt = edited_text(&patch.f_prompt, "prompt", false)?;
    let resume = matches!(patch.f_active, MaybeMissing::Present(true));
    let current_rule = if resume || !patch.f_timing.is_missing() {
        Some(normalize(&timing_of(record))?)
    } else {
        None
    };
    let replacement = match &patch.f_timing {
        MaybeMissing::Missing => None,
        MaybeMissing::Present(timing) => Some(normalize(timing)?),
    };
    let changed = replacement.is_some() && replacement != current_rule;
    let mut fields = if changed || resume {
        let rule = replacement
            .or(current_rule)
            .expect("timing normalized before rebuilding");
        match build(get(&current, "id")?, title, prompt, rule, now, changed) {
            Err(RecordError::Input(error)) if resume && !changed && error.code == "not_future" => {
                return Err(input(
                    "not_future",
                    "This task has no future occurrence. Set a future schedule before resuming it.",
                ));
            }
            result => result?,
        }
    } else {
        let mut fields = current.clone();
        set(&mut fields, "title", title)?;
        set(&mut fields, "prompt", prompt)?;
        fields
    };
    let record = encode(&fields)?;
    // Compare the typed, re-encoded forms so JSON number spelling and field
    // order do not invalidate a pending delivery for an otherwise equal edit.
    fields =
        serde_json::from_str(to_raw_value(&record).map_err(storage)?.get()).map_err(storage)?;
    let changed_timing = fields.len() != current.len()
        || fields.iter().any(|(key, value)| {
            !matches!(key.as_str(), "title" | "prompt")
                && current
                    .get(key)
                    .is_none_or(|previous| previous.get() != value.get())
        });
    Ok(RecordEdit {
        record,
        changed_timing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(value: &str) -> i64 {
        ScheduleInstant::parse(value).unwrap().epoch_millis()
    }

    fn create(timing: &str) -> Result<T_ScheduleRecord, RecordError> {
        create_record(
            WireText::from("record-id").into(),
            WireText::from("  Title\u{feff}"),
            WireText::from("  Prompt  "),
            &serde_json::from_str(timing).unwrap(),
            at("2026-01-01T00:00:00.000Z"),
        )
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Schedule timing edits are verified on Windows")]
    fn retains_the_anchor_for_equivalent_timing_and_reanchors_on_resume() {
        let record = create(r#"{"kind":"every","every_seconds":120}"#).unwrap();
        let T_ScheduleRecord::V2(original) = &record else {
            panic!("fixed-rate record expected");
        };
        assert_eq!(original.f_title, WireText::from("Title"));
        assert_eq!(original.f_prompt, WireText::from("Prompt"));
        let now = at("2026-02-02T00:00:00.000Z");
        let same =
            serde_json::from_str(r#"{"timing":{"kind":"every","every_seconds":120}}"#).unwrap();
        let unchanged = update_record(&record, &same, now).unwrap();
        assert!(!unchanged.changed_timing);
        let T_ScheduleRecord::V2(unchanged) = unchanged.record else {
            panic!("fixed-rate record expected");
        };
        assert_eq!(unchanged.f_scheduledAt, original.f_scheduledAt);
        let resume = serde_json::from_str(r#"{"active":true}"#).unwrap();
        let updated = update_record(&record, &resume, now).unwrap();
        assert!(updated.changed_timing);
        let T_ScheduleRecord::V2(updated) = updated.record else {
            panic!("fixed-rate record expected");
        };
        assert_eq!(
            updated.f_scheduledAt,
            WireText::from("2026-02-02T00:02:00.000Z")
        );
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Schedule timing edits are verified on Windows")]
    fn treats_an_equivalent_offset_as_the_same_one_shot_rule() {
        let record = create(r#"{"kind":"after","after_seconds":3600}"#).unwrap();
        let patch =
            serde_json::from_str(r#"{"timing":{"kind":"at","at":"2026-01-01T10:00:00+09:00"}}"#)
                .unwrap();
        let now = at("2026-01-01T02:00:00.000Z");
        let unchanged = update_record(&record, &patch, now).unwrap();
        assert!(!unchanged.changed_timing);
        assert!(matches!(unchanged.record, T_ScheduleRecord::V0(_)));
        let resume = serde_json::from_str(r#"{"active":true}"#).unwrap();
        assert!(matches!(
            update_record(&record, &resume, now),
            Err(RecordError::Input(InputError { code: "not_future", message }))
                if message.starts_with("This task has no future occurrence.")
        ));
    }
}
