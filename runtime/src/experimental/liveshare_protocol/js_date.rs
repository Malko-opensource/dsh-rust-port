//! `Number.isFinite(Date.parse(text))` for the date-time strings the Liveshare wire carries.
//!
//! The original accepts any string V8's `Date.parse` maps to a finite time. This port reads the
//! ECMAScript date-time string format (what `Date.prototype.toISOString` and every Liveshare peer
//! write) with the leniencies V8 applies to it: lowercase `t`/`z`, more than three fraction digits,
//! `24:00:00`, `±HHMM` offsets and the ±8.64e15 ms time range. V8's legacy fallback grammar
//! (`Oct 9 2026`, `2026/10/09`, `2026-10-09 00:00`, a bare `1`) is not read: such a string is
//! refused here although the original accepts it.

const MAX_TIME_MS: f64 = 8.64e15;

/// Milliseconds since the epoch for `text`, or `None` where the port reads no finite time.
pub fn date_parse(text: &str) -> Option<f64> {
    let b = text.as_bytes();
    let mut at = 0usize;
    let digits = |at: &mut usize, n: usize| -> Option<i64> {
        if *at + n > b.len() || !b[*at..*at + n].iter().all(u8::is_ascii_digit) {
            return None;
        }
        let v = b[*at..*at + n]
            .iter()
            .fold(0i64, |acc, d| acc * 10 + i64::from(d - b'0'));
        *at += n;
        Some(v)
    };
    let year = match b.first()? {
        b'+' | b'-' => {
            let negative = b[0] == b'-';
            at = 1;
            let y = digits(&mut at, 6)?;
            if negative && y == 0 {
                return None;
            }
            if negative { -y } else { y }
        }
        _ => digits(&mut at, 4)?,
    };
    let (mut month, mut day) = (1i64, 1i64);
    if b.get(at) == Some(&b'-') {
        at += 1;
        month = digits(&mut at, 2)?;
        if !(1..=12).contains(&month) {
            return None;
        }
        if b.get(at) == Some(&b'-') {
            at += 1;
            day = digits(&mut at, 2)?;
            if !(1..=31).contains(&day) {
                return None;
            }
        }
    }
    let days = days_from_civil(year, month) + day - 1;
    if at == b.len() {
        return in_range(days as f64 * 86_400_000.0);
    }
    if b[at] != b'T' && b[at] != b't' {
        return None;
    }
    at += 1;
    let hour = digits(&mut at, 2)?;
    if b.get(at) != Some(&b':') {
        return None;
    }
    at += 1;
    let minute = digits(&mut at, 2)?;
    let mut second = 0i64;
    let mut millis = 0i64;
    if b.get(at) == Some(&b':') {
        at += 1;
        second = digits(&mut at, 2)?;
        if b.get(at) == Some(&b'.') {
            at += 1;
            let start = at;
            while at < b.len() && b[at].is_ascii_digit() {
                at += 1;
            }
            if at == start {
                return None;
            }
            let mut scale = 100;
            for &d in &b[start..at.min(start + 3)] {
                millis += i64::from(d - b'0') * scale;
                scale /= 10;
            }
        }
    }
    if hour > 24 || minute > 59 || second > 59 || (hour == 24 && (minute | second | millis) != 0) {
        return None;
    }
    let local = days as f64 * 86_400_000.0
        + ((hour * 60 + minute) * 60 + second) as f64 * 1000.0
        + millis as f64;
    if at == b.len() {
        return in_range(local - local_offset_ms(local));
    }
    match b[at] {
        b'Z' | b'z' if at + 1 == b.len() => in_range(local),
        sign @ (b'+' | b'-') => {
            at += 1;
            let tz_hour = digits(&mut at, 2)?;
            if b.get(at) == Some(&b':') {
                at += 1;
            }
            let tz_minute = digits(&mut at, 2)?;
            if at != b.len() || tz_hour > 23 || tz_minute > 59 {
                return None;
            }
            let offset = (tz_hour * 60 + tz_minute) as f64 * 60_000.0;
            in_range(if sign == b'+' {
                local - offset
            } else {
                local + offset
            })
        }
        _ => None,
    }
}

/// Whether `Date.parse(text)` is finite, as far as [`date_parse`] reads it.
pub fn is_finite_date(text: &str) -> bool {
    date_parse(text).is_some()
}

fn in_range(ms: f64) -> Option<f64> {
    (ms.abs() <= MAX_TIME_MS).then_some(ms)
}

/// Days from 1970-01-01 to the first of `month` in `year` (proleptic Gregorian).
fn days_from_civil(year: i64, month: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn local_offset_ms(local_ms: f64) -> f64 {
    use chrono::{Local, Offset, TimeZone};
    let secs = (local_ms / 1000.0).floor() as i64;
    match chrono::DateTime::from_timestamp(secs, 0) {
        Some(utc) => match Local
            .offset_from_local_datetime(&utc.naive_utc())
            .earliest()
        {
            Some(offset) => f64::from(offset.fix().local_minus_utc()) * 1000.0,
            None => 0.0,
        },
        None => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_iso_strings_like_v8() {
        assert_eq!(
            date_parse("2026-10-09T00:00:00Z"),
            Some(1_791_504_000_000.0)
        );
        assert_eq!(
            date_parse("2026-10-09T24:00:00Z"),
            Some(1_791_590_400_000.0)
        );
        assert_eq!(date_parse("2026-02-30"), Some(1_772_409_600_000.0));
        assert_eq!(date_parse("2026"), Some(1_767_225_600_000.0));
        assert_eq!(date_parse("2026-10"), Some(1_790_812_800_000.0));
        assert_eq!(date_parse("+002026-10-09"), Some(1_791_504_000_000.0));
        assert_eq!(
            date_parse("2026-10-09t00:00:00z"),
            Some(1_791_504_000_000.0)
        );
        assert_eq!(
            date_parse("2026-10-09T00:00:00.1234567Z"),
            Some(1_791_504_000_123.0)
        );
        assert_eq!(
            date_parse("2026-10-09T00:00:00+01:00"),
            Some(1_791_500_400_000.0)
        );
        assert_eq!(
            date_parse("2026-10-09T00:00:00+0100"),
            Some(1_791_500_400_000.0)
        );
        for bad in [
            "",
            "x",
            "not-a-time",
            "2026-13-01",
            "2026-10-09T24:00:01Z",
            "2026-10-09T23:60:00Z",
            "2026-10-09T00Z",
            "2026-10-09T00:00:00.Z",
            "2026-10-09T00:00:00ZZ",
            "+275760-09-13T00:00:00.001Z",
            "2026-10-09T00:00:00.000+24:00",
        ] {
            assert_eq!(date_parse(bad), None, "{bad}");
        }
    }
}
