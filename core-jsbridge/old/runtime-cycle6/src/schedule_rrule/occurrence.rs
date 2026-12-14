//! DTSTART-aligned wall-clock periods and conversion into actual occurrences.
use super::{Frequency, NumericPart, RRule};
use crate::{
    schedule_calendar::{load_zone, project_local, resolve_local},
    schedule_time::{Occurrence, ScheduleInstant},
};
use chrono::{DateTime, Datelike, Days, Months, NaiveDate, NaiveDateTime, NaiveTime};
use jiff::tz::TimeZone;

const DAY_MS: i64 = 86_400_000;
const MAX_EPOCH: i64 = 253_402_300_799_999;

const fn cycle_periods(frequency: Frequency) -> u64 {
    match frequency {
        Frequency::Minutely => 210_379_680,
        Frequency::Hourly => 3_506_328,
        Frequency::Daily => 146_097,
        Frequency::Weekly => 20_871,
        Frequency::Monthly => 4_800,
        Frequency::Yearly => 400,
    }
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn wall(time: NaiveDateTime) -> i64 {
    time.and_utc().timestamp_millis()
}

fn week_start(date: NaiveDate, start: u8) -> NaiveDate {
    let offset = (date.weekday().num_days_from_monday() + 7 - u32::from(start)) % 7;
    date.checked_sub_days(Days::new(offset.into()))
        .expect("RRULE date has room for one week")
}

fn month_start(date: NaiveDate) -> NaiveDate {
    date.with_day(1).expect("first day of a month is valid")
}

fn year_start(year: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, 1, 1).expect("RRULE year is representable")
}

fn month_end(date: NaiveDate) -> NaiveDate {
    month_start(date)
        .checked_add_months(Months::new(1))
        .and_then(|date| date.pred_opt())
        .expect("RRULE month is representable")
}

fn weekday_offset(date: NaiveDate, start: u8) -> i32 {
    (i32::from(start) - date.weekday().num_days_from_monday() as i32).rem_euclid(7)
}

fn in_week_numbers(date: NaiveDate, start_weekday: u8, numbers: &[i16]) -> bool {
    let year = date.year();
    let first = year_start(year);
    let length = (year_start(year + 1) - first).num_days() as i32;
    let first_start = weekday_offset(first, start_weekday);
    let head = if first_start >= 4 { 0 } else { first_start };
    let remainder = if first_start >= 4 {
        length + 7 - first_start
    } else {
        length - head
    };
    let weeks = remainder / 7 + i32::from(remainder % 7 >= 4);
    let day = date.ordinal0() as i32;
    let spacing = if head == first_start {
        0
    } else {
        7 - first_start
    };
    for &week in numbers {
        let number = if week < 0 {
            i32::from(week) + weeks + 1
        } else {
            i32::from(week)
        };
        if (1..=weeks).contains(&number) {
            let offset = if number == 1 {
                head
            } else {
                head + (number - 1) * 7 - spacing
            };
            let end = offset
                + if number == 1 && head != first_start {
                    first_start
                } else {
                    7
                };
            if (offset..end).contains(&day) {
                return true;
            }
        }
    }
    if numbers.contains(&1) && day >= head + weeks * 7 - spacing {
        return true;
    }
    if day < head {
        // The source implementation includes the previous year's last partial
        // week when its negative or positive final week number was requested.
        let previous = year_start(year - 1);
        let previous_start = weekday_offset(previous, start_weekday);
        let previous_span = if previous_start >= 4 {
            (first - previous).num_days() as i32 + 7 - previous_start
        } else {
            length - head
        };
        let previous_last = 52 + i16::from(previous_span.rem_euclid(7) >= 4);
        return numbers.contains(&-1) || numbers.contains(&previous_last);
    }
    false
}

impl RRule {
    fn period_origin(&self, time: NaiveDateTime) -> NaiveDateTime {
        let date = time.date();
        let beginning = match self.frequency {
            Frequency::Minutely | Frequency::Hourly => return time,
            Frequency::Daily => date,
            Frequency::Weekly => week_start(date, self.week_start),
            Frequency::Monthly => month_start(date),
            Frequency::Yearly => year_start(date.year()),
        };
        beginning.and_time(NaiveTime::MIN)
    }

    fn period_index(&self, reference: NaiveDateTime) -> u64 {
        let elapsed = match self.frequency {
            Frequency::Minutely => (reference - self.start).num_minutes(),
            Frequency::Hourly => (reference - self.start).num_hours(),
            Frequency::Daily | Frequency::Weekly => {
                let days =
                    (self.period_origin(reference) - self.period_origin(self.start)).num_days();
                if self.frequency == Frequency::Weekly {
                    days / 7
                } else {
                    days
                }
            }
            Frequency::Monthly => i64::from(
                (reference.year() - self.start.year()) * 12 + reference.month0() as i32
                    - self.start.month0() as i32,
            ),
            Frequency::Yearly => i64::from(reference.year() - self.start.year()),
        };
        elapsed.max(0) as u64 / self.interval
    }

    fn period_at(&self, index: u64) -> Option<NaiveDateTime> {
        let units = index.checked_mul(self.interval)?;
        let origin = self.period_origin(self.start);
        let time = match self.frequency {
            Frequency::Minutely | Frequency::Hourly => {
                let unit_ms = if self.frequency == Frequency::Minutely {
                    60_000
                } else {
                    3_600_000
                };
                let delta = i64::try_from(units.checked_mul(unit_ms)?).ok()?;
                DateTime::from_timestamp_millis(wall(origin).checked_add(delta)?)?.naive_utc()
            }
            Frequency::Daily | Frequency::Weekly => {
                let days = if self.frequency == Frequency::Weekly {
                    units.checked_mul(7)?
                } else {
                    units
                };
                origin.checked_add_days(Days::new(days))?
            }
            Frequency::Monthly | Frequency::Yearly => {
                let months = if self.frequency == Frequency::Yearly {
                    units.checked_mul(12)?
                } else {
                    units
                };
                origin.checked_add_months(Months::new(u32::try_from(months).ok()?))?
            }
        };
        (time.year() <= 9999).then_some(time)
    }

    fn matches_day(&self, date: NaiveDate) -> bool {
        use NumericPart::{Month, MonthDay, WeekNumber, YearDay};
        let months = self.values(Month);
        let month_days = self.values(MonthDay);
        let year_days = self.values(YearDay);
        let weeks = self.values(WeekNumber);
        if !months.is_empty() && !months.contains(&(date.month() as i16)) {
            return false;
        }
        if !month_days.is_empty() {
            let day = date.day() as i16;
            let negative = day - month_end(date).day() as i16 - 1;
            if !month_days.contains(&day) && !month_days.contains(&negative) {
                return false;
            }
        }
        if !year_days.is_empty() {
            let day = date.ordinal() as i16;
            let length = (year_start(date.year() + 1) - year_start(date.year())).num_days() as i16;
            if !year_days.contains(&day) && !year_days.contains(&(day - length - 1)) {
                return false;
            }
        }
        if !weeks.is_empty() && !in_week_numbers(date, self.week_start, weeks) {
            return false;
        }
        let weekday = date.weekday().num_days_from_monday() as u8;
        let has_plain = self.by_day.iter().any(|day| day.ordinal == 0);
        if has_plain
            && !self
                .by_day
                .iter()
                .any(|day| day.ordinal == 0 && day.weekday == weekday)
        {
            return false;
        }
        if self.by_day.iter().any(|day| day.ordinal != 0) {
            let (first, last) = if self.frequency == Frequency::Yearly && months.is_empty() {
                (
                    year_start(date.year()),
                    year_start(date.year() + 1).pred_opt().unwrap(),
                )
            } else {
                (month_start(date), month_end(date))
            };
            let forward = ((date - first).num_days() / 7 + 1) as i8;
            let reverse = -(((last - date).num_days() / 7 + 1) as i8);
            return self.by_day.iter().any(|day| {
                day.weekday == weekday && (day.ordinal == forward || day.ordinal == reverse)
            });
        }
        true
    }

    fn period_candidates(&self, period: NaiveDateTime) -> Vec<NaiveDateTime> {
        use Frequency::{Daily, Hourly, Minutely, Monthly, Weekly, Yearly};
        use NumericPart::{Hour, Minute, Second, SetPosition};
        if matches!(self.frequency, Minutely | Hourly) {
            return vec![period];
        }
        let beginning = period.date();
        let first = if self.frequency == Weekly {
            beginning.max(self.start.date())
        } else {
            beginning
        };
        let last = match self.frequency {
            Daily => beginning,
            Weekly => beginning.checked_add_days(Days::new(6)).unwrap(),
            Monthly => month_end(beginning),
            Yearly => year_start(beginning.year() + 1).pred_opt().unwrap(),
            Minutely | Hourly => unreachable!(),
        };
        let mut days = Vec::new();
        let mut day = first;
        while day <= last {
            if self.matches_day(day) {
                days.push(day);
            }
            day = day.succ_opt().unwrap();
        }
        let clock = self
            .values(Hour)
            .iter()
            .flat_map(|&hour| {
                self.values(Minute).iter().flat_map(move |&minute| {
                    self.values(Second).iter().map(move |&second| {
                        NaiveTime::from_hms_opt(hour as u32, minute as u32, second as u32).unwrap()
                    })
                })
            })
            .collect::<Vec<_>>();
        let positions = self.values(SetPosition);
        let mut candidates = if positions.is_empty() {
            days.into_iter()
                .flat_map(|day| clock.iter().map(move |&time| day.and_time(time)))
                .collect()
        } else {
            let width = clock.len() as i32;
            let mut selected: Vec<_> = positions
                .iter()
                .filter_map(|&position| {
                    let offset = if position < 0 {
                        i32::from(position)
                    } else {
                        i32::from(position) - 1
                    };
                    let day = offset.div_euclid(width);
                    // The reference library uses slice(day)[0] for a negative day.
                    let day = if day < 0 {
                        (days.len() as i32 + day).max(0)
                    } else {
                        day
                    };
                    days.get(day as usize)
                        .map(|date| date.and_time(clock[offset.rem_euclid(width) as usize]))
                })
                .collect();
            selected.sort_unstable();
            selected.dedup();
            selected
        };
        candidates.retain(|candidate| *candidate >= self.start && candidate.year() <= 9999);
        candidates
    }

    fn invalid_run_ms(&self) -> i128 {
        let repeats = self.interval / gcd(self.interval, cycle_periods(self.frequency));
        i128::from(repeats) * 146_097 * i128::from(DAY_MS)
    }

    fn bound(&self) -> i64 {
        self.until.map_or(MAX_EPOCH, ScheduleInstant::epoch_millis)
    }

    fn scan(
        &self,
        zone: &TimeZone,
        from: NaiveDateTime,
        bound_wall: NaiveDateTime,
        decision: i64,
        mut remaining: Option<u16>,
    ) -> Window {
        let mut result = Window::default();
        let cutoff = self.bound();
        let bound = decision.min(cutoff);
        let mut last_valid_wall = if remaining.is_some() {
            wall(self.start)
        } else {
            wall(bound_wall)
        };
        for local in Candidates::new(self, from) {
            let local_ms = wall(local);
            if local_ms >= cutoff + DAY_MS {
                break;
            }
            let Some(instant) = resolve_local(local, zone) else {
                if i128::from(local_ms - last_valid_wall) > self.invalid_run_ms() {
                    break;
                }
                continue;
            };
            last_valid_wall = last_valid_wall.max(local_ms);
            if instant > cutoff {
                break;
            }
            let Some(instant) = ScheduleInstant::from_epoch_millis(instant) else {
                continue;
            };
            if instant.epoch_millis() > bound {
                result.next = Some(instant);
                break;
            }
            if result.latest != Some(instant) {
                result.latest = Some(instant);
                if let Some(count) = &mut remaining {
                    *count -= 1;
                    if *count == 0 {
                        break;
                    }
                }
            }
        }
        result
    }

    pub fn next(&self, after: ScheduleInstant) -> Option<ScheduleInstant> {
        if after.epoch_millis() >= self.bound() {
            return None;
        }
        let zone = load_zone(self.time_zone).ok()?;
        let bound_wall = project_local(after, &zone)?;
        let from = if self.count.is_some() {
            self.start
        } else {
            bound_wall
        };
        self.scan(&zone, from, bound_wall, after.epoch_millis(), self.count)
            .next
    }

    pub fn resolve(&self, committed: ScheduleInstant, now: ScheduleInstant) -> Option<Occurrence> {
        if now < committed {
            return None;
        }
        let zone = load_zone(self.time_zone).ok()?;
        let bound = ScheduleInstant::from_epoch_millis(now.epoch_millis().min(self.bound()))?;
        let bound_wall = project_local(bound, &zone)?;
        let decision = now.epoch_millis();
        let window = if self.count.is_some() {
            self.scan(&zone, self.start, bound_wall, decision, self.count)
        } else {
            let saved = wall(project_local(committed, &zone)?);
            let end = wall(bound_wall);
            let mut span = 2 * DAY_MS;
            loop {
                let from = (end - span).max(saved);
                let from_wall = DateTime::from_timestamp_millis(from)?.naive_utc();
                let window = self.scan(&zone, from_wall, bound_wall, decision, None);
                if window.latest.is_some() || from == saved {
                    break window;
                }
                span *= 2;
            }
        };
        Some(Occurrence {
            due: window
                .latest
                .map_or(committed, |latest| latest.max(committed)),
            next: window.next,
        })
    }
}

#[derive(Default)]
struct Window {
    latest: Option<ScheduleInstant>,
    next: Option<ScheduleInstant>,
}

struct Candidates<'a> {
    rule: &'a RRule,
    from: NaiveDateTime,
    index: u64,
    cycle: u64,
    empty_periods: u64,
    current: std::vec::IntoIter<NaiveDateTime>,
}

impl<'a> Candidates<'a> {
    fn new(rule: &'a RRule, from: NaiveDateTime) -> Self {
        let periods = cycle_periods(rule.frequency);
        Self {
            rule,
            from,
            index: rule.period_index(from),
            cycle: periods / gcd(rule.interval, periods),
            empty_periods: 0,
            current: Vec::new().into_iter(),
        }
    }
}

impl Iterator for Candidates<'_> {
    type Item = NaiveDateTime;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(candidate) = self.current.find(|candidate| *candidate >= self.from) {
                return Some(candidate);
            }
            if self.empty_periods > self.cycle {
                return None;
            }
            let period = self.rule.period_at(self.index)?;
            self.index += 1;
            let candidates = self.rule.period_candidates(period);
            self.empty_periods = if candidates.is_empty() {
                self.empty_periods + 1
            } else {
                0
            };
            self.current = candidates.into_iter();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> ScheduleInstant {
        ScheduleInstant::parse(text).unwrap()
    }

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "Schedule RRULE behavior is verified on Windows"
    )]
    fn respects_month_end_interval_week_start_and_distinct_positions() {
        let monthly = RRule::parse("DTSTART:20260131T010000Z\nRRULE:FREQ=MONTHLY", false).unwrap();
        assert_eq!(
            monthly.next(at("2026-01-31T01:00:00.000Z")),
            Some(at("2026-03-31T01:00:00.000Z"))
        );
        let weekly = RRule::parse("DTSTART;TZID=America/New_York:19970805T090000\nRRULE:FREQ=WEEKLY;INTERVAL=2;BYDAY=TU,SU;WKST=SU;COUNT=4", false).unwrap();
        assert_eq!(
            weekly.next(at("1997-08-05T13:00:00.000Z")),
            Some(at("1997-08-17T13:00:00.000Z"))
        );
        let positioned = RRule::parse("DTSTART:20260107T020000Z\nRRULE:FREQ=WEEKLY;BYHOUR=2,3;BYDAY=WE,SA;BYSETPOS=2,-3;COUNT=4", false).unwrap();
        assert_eq!(
            positioned.resolve(
                at("2026-01-07T03:00:00.000Z"),
                at("2026-01-21T12:00:00.000Z")
            ),
            Some(Occurrence {
                due: at("2026-01-21T03:00:00.000Z"),
                next: Some(at("2026-01-28T03:00:00.000Z")),
            }),
        );
    }

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "Schedule RRULE behavior is verified on Windows"
    )]
    fn counts_real_instants_and_stops_at_an_inclusive_utc_until() {
        let rule = RRule::parse(
            "DTSTART;TZID=America/New_York:20260307T023000\nRRULE:FREQ=DAILY;COUNT=3",
            false,
        )
        .unwrap();
        let committed = at("2026-03-07T07:30:00.000Z");
        assert_eq!(
            rule.resolve(committed, at("2026-03-08T12:00:00.000Z")),
            Some(Occurrence {
                due: committed,
                next: Some(at("2026-03-09T06:30:00.000Z")),
            })
        );
        assert_eq!(rule.next(at("2026-03-10T06:30:00.000Z")), None);

        let until = RRule::parse(
            "DTSTART;TZID=Asia/Singapore:20260916T090000\nRRULE:FREQ=DAILY;UNTIL=20260917T010000Z",
            false,
        )
        .unwrap();
        let first = at("2026-09-16T01:00:00.000Z");
        let last = at("2026-09-17T01:00:00.000Z");
        assert_eq!(until.next(first), Some(last));
        assert_eq!(until.next(last), None);
    }

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "Schedule RRULE behavior is verified on Windows"
    )]
    fn jumps_to_an_aligned_period_and_bounds_impossible_rules() {
        let minutely =
            RRule::parse("DTSTART:01000101T000000Z\nRRULE:FREQ=MINUTELY", false).unwrap();
        assert_eq!(
            minutely.next(at("2026-10-09T00:00:30.000Z")),
            Some(at("2026-10-09T00:01:00.000Z"))
        );
        let rule = RRule::parse(
            "DTSTART:01000101T000000Z\nRRULE:FREQ=MONTHLY;BYMONTH=2;BYMONTHDAY=30",
            false,
        )
        .unwrap();
        assert_eq!(rule.next(at("2026-10-09T00:00:30.000Z")), None);
        let once = RRule::parse(
            "DTSTART:20260916T010000Z\nRRULE:FREQ=YEARLY;INTERVAL=9007199254740991",
            false,
        )
        .unwrap();
        assert_eq!(once.next(at("2026-09-16T01:00:00.000Z")), None);
    }
}
