//! `Date.parse(text)` as V8 computes it, for the date-time strings Liveshare stores and validates.
//!
//! This follows V8's `DateParser` (`src/date/dateparser-inl.h`): the ES5 date-time string format
//! first (with V8's leniencies: lowercase `t`/`z`, any number of fraction digits, `24:00`,
//! `±HHMM` offsets), then V8's legacy fallback grammar for whatever the ES5 reader leaves
//! (`2026/10/09`, `Oct 9 2026 10:00 PM GMT+0200`, `2026-10-09 00:00`, a bare `1`, ...).
//! Local times resolve through the host time zone the way V8's ICU date cache does: a time in a
//! spring-forward gap or an autumn fold takes the offset in force before the transition.
//! Checked against Node over `js_date_cases.json` (recorded in the checks copy).

use jiff::civil::DateTime as CivilDateTime;
use jiff::tz::{AmbiguousOffset, TimeZone};

const MAX_TIME_MS: f64 = 8.64e15;
/// `DateCache::kMaxTimeBeforeUTCInMs`: local times may exceed the range by ten days.
const MAX_LOCAL_MS: f64 = MAX_TIME_MS + 864_000_000.0;
/// `kNone` in V8's composers.
const NONE: i64 = i32::MAX as i64;
const MAX_SIGNIFICANT_DIGITS: usize = 9;

/// Milliseconds since the epoch for `text` (`Date.parse`), or `None` where V8 yields `NaN`.
/// Local times use the host time zone.
pub fn date_parse(text: &str) -> Option<f64> {
    date_parse_in(text, &host_zone())
}

/// [`date_parse`] with local times read in `zone`.
pub fn date_parse_in(text: &str, zone: &TimeZone) -> Option<f64> {
    // V8 reads a NUL unit as the end of input.
    let units: Vec<u16> = text.encode_utf16().take_while(|&unit| unit != 0).collect();
    let fields = parse(&units)?;
    let day = make_day(fields.year, fields.month0, fields.day)?;
    let time = ((fields.hour * 60 + fields.minute) * 60 + fields.second) as f64 * 1000.0
        + fields.millisecond as f64;
    let date = day * 86_400_000.0 + time;
    let utc = match fields.utc_offset_seconds {
        None => {
            if !(-MAX_LOCAL_MS..=MAX_LOCAL_MS).contains(&date) {
                return None;
            }
            date - local_offset_ms(date, zone)
        }
        Some(offset) => {
            let utc = date - offset as f64 * 1000.0;
            if !(-MAX_TIME_MS..=MAX_TIME_MS).contains(&utc) {
                return None;
            }
            utc
        }
    };
    // TimeClip
    if !utc.is_finite() || utc.abs() > MAX_TIME_MS {
        return None;
    }
    Some(utc.trunc() + 0.0)
}

/// Whether `Date.parse(text)` is finite.
pub fn is_finite_date(text: &str) -> bool {
    date_parse(text).is_some()
}

/// A bundled IANA zone by name (`UTC` included).
pub fn named_zone(name: &str) -> Option<TimeZone> {
    let name = name.trim_start_matches(':');
    if name == "UTC" || name == "Etc/UTC" {
        return Some(TimeZone::UTC);
    }
    let (canonical, data) = jiff_tzdb::get(name)?;
    TimeZone::tzif(canonical, data).ok()
}

/// The host time zone with its full rules, as ICU finds it: a `TZ` naming a bundled zone, else
/// the system zone's IANA name (on Windows mapped from the OS zone), else the `/etc/localtime`
/// rules, else the fixed offset the OS reports now.
pub fn host_zone() -> TimeZone {
    host_zone_from(std::env::var("TZ").ok().as_deref())
}

fn host_zone_from(tz: Option<&str>) -> TimeZone {
    if let Some(zone) = tz.and_then(named_zone) {
        return zone;
    }
    if let Some(zone) = iana_time_zone::get_timezone()
        .ok()
        .and_then(|name| named_zone(&name))
    {
        return zone;
    }
    #[cfg(unix)]
    if let Ok(data) = std::fs::read("/etc/localtime") {
        if let Ok(zone) = TimeZone::tzif("Local", &data) {
            return zone;
        }
    }
    use chrono::Offset;
    let seconds = chrono::Local::now().offset().fix().local_minus_utc();
    jiff::tz::Offset::from_seconds(seconds)
        .map(TimeZone::fixed)
        .unwrap_or(TimeZone::UTC)
}

/// Years outside the zone database's civil range move by whole 400-year Gregorian cycles, which
/// keep month lengths and weekdays, so the zone's final rule (or its earliest offset) applies as
/// ICU applies it to any year.
fn local_offset_ms(local_ms: f64, zone: &TimeZone) -> f64 {
    const CYCLE_MS: f64 = 146_097.0 * 86_400_000.0;
    const HIGH: f64 = 2.0e14;
    const LOW: f64 = -3.0e14;
    let local_ms = if local_ms > HIGH {
        local_ms - ((local_ms - HIGH) / CYCLE_MS).ceil() * CYCLE_MS
    } else if local_ms < LOW {
        local_ms + ((LOW - local_ms) / CYCLE_MS).ceil() * CYCLE_MS
    } else {
        local_ms
    };
    let secs = (local_ms / 1000.0).floor() as i64;
    let Ok(ts) = jiff::Timestamp::from_second(secs) else {
        return 0.0;
    };
    let civil: CivilDateTime = ts.to_zoned(TimeZone::UTC).datetime();
    let offset = match zone.to_ambiguous_timestamp(civil).offset() {
        AmbiguousOffset::Unambiguous { offset } => offset,
        AmbiguousOffset::Gap { before, .. } | AmbiguousOffset::Fold { before, .. } => before,
    };
    f64::from(offset.seconds()) * 1000.0
}

/// `MakeDay(year, month, date)` with V8's year bounds.
fn make_day(year: i64, month0: i64, day: i64) -> Option<f64> {
    if !(-1_000_000..=1_000_000).contains(&year) {
        return None;
    }
    let mut y = year + month0.div_euclid(12);
    let m = month0.rem_euclid(12) + 1;
    if m <= 2 {
        y -= 1;
    }
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146_097 + doe - 719_468 + day - 1) as f64)
}

struct Fields {
    year: i64,
    month0: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
    millisecond: i64,
    utc_offset_seconds: Option<i64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kw {
    Invalid,
    MonthName,
    AmPm,
    TimeZoneName,
    TimeSeparator,
}

#[derive(Clone, Copy, Debug)]
enum Token {
    Invalid,
    Unknown,
    Number { value: i64, length: usize },
    Symbol(u16),
    WhiteSpace,
    Keyword { kind: Kw, value: i64, length: usize },
    End,
}

impl Token {
    fn is_number(self) -> bool {
        matches!(self, Token::Number { .. })
    }
    fn number(self) -> i64 {
        match self {
            Token::Number { value, .. } => value,
            _ => 0,
        }
    }
    fn is_fixed(self, n: usize) -> bool {
        matches!(self, Token::Number { length, .. } if length == n)
    }
    fn is_symbol(self, c: u8) -> bool {
        matches!(self, Token::Symbol(s) if s == u16::from(c))
    }
    fn is_sign(self) -> bool {
        self.is_symbol(b'+') || self.is_symbol(b'-')
    }
    fn sign(self) -> i64 {
        if self.is_symbol(b'-') {
            -1
        } else {
            1
        }
    }
    fn is_keyword_type(self, kind: Kw) -> bool {
        matches!(self, Token::Keyword { kind: k, .. } if k == kind)
    }
    fn is_keyword_z(self) -> bool {
        matches!(
            self,
            Token::Keyword {
                kind: Kw::TimeZoneName,
                value: 0,
                length: 1
            }
        )
    }
}

/// V8 `IsWhiteSpace` (no line terminators).
fn is_white_space(c: u16) -> bool {
    matches!(
        c,
        0x09 | 0x0b | 0x0c | 0x20 | 0xa0 | 0x1680 | 0x2000
            ..=0x200a | 0x202f | 0x205f | 0x3000 | 0xfeff
    )
}

fn is_line_terminator(c: u16) -> bool {
    matches!(c, 0x0a | 0x0d | 0x2028 | 0x2029)
}

const fn word(s: &[u8]) -> [u16; 3] {
    let mut out = [0u16; 3];
    let mut i = 0;
    while i < s.len() {
        out[i] = s[i] as u16;
        i += 1;
    }
    out
}

/// V8's `KeywordTable`, in lookup order.
const KEYWORDS: [([u16; 3], Kw, i64); 27] = [
    (word(b"jan"), Kw::MonthName, 1),
    (word(b"feb"), Kw::MonthName, 2),
    (word(b"mar"), Kw::MonthName, 3),
    (word(b"apr"), Kw::MonthName, 4),
    (word(b"may"), Kw::MonthName, 5),
    (word(b"jun"), Kw::MonthName, 6),
    (word(b"jul"), Kw::MonthName, 7),
    (word(b"aug"), Kw::MonthName, 8),
    (word(b"sep"), Kw::MonthName, 9),
    (word(b"oct"), Kw::MonthName, 10),
    (word(b"nov"), Kw::MonthName, 11),
    (word(b"dec"), Kw::MonthName, 12),
    (word(b"am"), Kw::AmPm, 0),
    (word(b"pm"), Kw::AmPm, 12),
    (word(b"ut"), Kw::TimeZoneName, 0),
    (word(b"utc"), Kw::TimeZoneName, 0),
    (word(b"z"), Kw::TimeZoneName, 0),
    (word(b"gmt"), Kw::TimeZoneName, 0),
    (word(b"cdt"), Kw::TimeZoneName, -5),
    (word(b"cst"), Kw::TimeZoneName, -6),
    (word(b"edt"), Kw::TimeZoneName, -4),
    (word(b"est"), Kw::TimeZoneName, -5),
    (word(b"mdt"), Kw::TimeZoneName, -6),
    (word(b"mst"), Kw::TimeZoneName, -7),
    (word(b"pdt"), Kw::TimeZoneName, -7),
    (word(b"pst"), Kw::TimeZoneName, -8),
    (word(b"t"), Kw::TimeSeparator, 0),
];

struct Scanner<'a> {
    text: &'a [u16],
    at: usize,
    next: Token,
}

impl<'a> Scanner<'a> {
    fn new(text: &'a [u16]) -> Self {
        let mut s = Scanner {
            text,
            at: 0,
            next: Token::End,
        };
        s.next = s.scan();
        s
    }
    /// The current character, `0` at the end (V8's `ch_`).
    fn ch(&self) -> u16 {
        self.text.get(self.at).copied().unwrap_or(0)
    }
    fn is_end(&self) -> bool {
        self.at >= self.text.len()
    }
    fn digit(&self) -> bool {
        (u16::from(b'0')..=u16::from(b'9')).contains(&self.ch())
    }
    fn scan(&mut self) -> Token {
        let start = self.at;
        if self.is_end() {
            return Token::End;
        }
        if self.digit() {
            while self.ch() == u16::from(b'0') {
                self.at += 1;
            }
            let (mut n, mut i) = (0i64, 0usize);
            while self.digit() {
                if i < MAX_SIGNIFICANT_DIGITS {
                    n = n * 10 + i64::from(self.ch() - u16::from(b'0'));
                }
                i += 1;
                self.at += 1;
            }
            return Token::Number {
                value: n,
                length: self.at - start,
            };
        }
        let c = self.ch();
        for s in [b':', b'-', b'+', b'.', b')'] {
            if c == u16::from(s) {
                self.at += 1;
                return Token::Symbol(c);
            }
        }
        if c >= u16::from(b'A') && !is_white_space(c) {
            let mut prefix = [0u16; 3];
            let mut length = 0;
            while self.ch() >= u16::from(b'A') && !is_white_space(self.ch()) {
                if length < 3 {
                    prefix[length] = self.ch() | 0x20;
                }
                length += 1;
                self.at += 1;
            }
            let (kind, value) = KEYWORDS
                .iter()
                .find(|(w, kind, _)| *w == prefix && (length <= 3 || *kind == Kw::MonthName))
                .map_or((Kw::Invalid, 0), |(_, kind, value)| (*kind, *value));
            return Token::Keyword {
                kind,
                value,
                length,
            };
        }
        if is_white_space(c) || is_line_terminator(c) {
            self.at += 1;
            return Token::WhiteSpace;
        }
        if c == u16::from(b'(') {
            let mut balance = 0i64;
            loop {
                let ch = self.ch();
                if ch == u16::from(b')') {
                    balance -= 1;
                } else if ch == u16::from(b'(') {
                    balance += 1;
                }
                self.at += 1;
                if !(balance > 0 && self.ch() != 0) {
                    break;
                }
            }
            return Token::Unknown;
        }
        self.at += 1;
        Token::Unknown
    }
    fn next(&mut self) -> Token {
        let token = self.next;
        self.next = self.scan();
        token
    }
    fn peek(&self) -> Token {
        self.next
    }
    fn skip_symbol(&mut self, c: u8) -> bool {
        if self.next.is_symbol(c) {
            self.next();
            true
        } else {
            false
        }
    }
}

struct DayComposer {
    comp: [i64; 3],
    index: usize,
    named_month: i64,
    iso: bool,
}

impl DayComposer {
    fn add(&mut self, n: i64) -> bool {
        if self.index < 3 {
            self.comp[self.index] = n;
            self.index += 1;
            true
        } else {
            false
        }
    }
    fn write(&mut self) -> Option<(i64, i64, i64)> {
        if self.index < 1 {
            return None;
        }
        // Day and month default to 1; V8 then reads the filled slots (index is 3 below).
        while self.index < 3 {
            self.comp[self.index] = 1;
            self.index += 1;
        }
        let (mut year, month, day);
        if self.named_month == NONE {
            if self.iso || !is_day(self.comp[0]) {
                year = self.comp[0];
                month = self.comp[1];
                day = self.comp[2];
            } else {
                month = self.comp[0];
                day = self.comp[1];
                year = self.comp[2];
            }
        } else {
            month = self.named_month;
            if !is_day(self.comp[0]) {
                year = self.comp[0];
                day = self.comp[1];
            } else {
                day = self.comp[0];
                year = self.comp[1];
            }
        }
        if !self.iso {
            if (0..=49).contains(&year) {
                year += 2000;
            } else if (50..=99).contains(&year) {
                year += 1900;
            }
        }
        if !is_month(month) || !is_day(day) {
            return None;
        }
        Some((year, month - 1, day))
    }
}

struct TimeComposer {
    comp: [i64; 4],
    index: usize,
    hour_offset: i64,
}

impl TimeComposer {
    fn is_empty(&self) -> bool {
        self.index == 0
    }
    fn is_expecting(&self, n: i64) -> bool {
        (self.index == 1 && is_minute(n))
            || (self.index == 2 && is_second(n))
            || (self.index == 3 && is_millisecond(n))
    }
    fn add(&mut self, n: i64) -> bool {
        if self.index < 4 {
            self.comp[self.index] = n;
            self.index += 1;
            true
        } else {
            false
        }
    }
    fn add_final(&mut self, n: i64) -> bool {
        if !self.add(n) {
            return false;
        }
        while self.index < 4 {
            self.comp[self.index] = 0;
            self.index += 1;
        }
        true
    }
    fn write(&mut self) -> Option<[i64; 4]> {
        while self.index < 4 {
            self.comp[self.index] = 0;
            self.index += 1;
        }
        let [mut hour, minute, second, ms] = self.comp;
        if self.hour_offset != NONE {
            if !(0..=12).contains(&hour) {
                return None;
            }
            hour %= 12;
            hour += self.hour_offset;
        }
        if (!is_hour(hour) || !is_minute(minute) || !is_second(second) || !is_millisecond(ms))
            && (hour != 24 || minute != 0 || second != 0 || ms != 0)
        {
            return None;
        }
        Some([hour, minute, second, ms])
    }
}

struct TzComposer {
    sign: i64,
    hour: i64,
    minute: i64,
}

impl TzComposer {
    fn set(&mut self, hours: i64) {
        self.sign = if hours < 0 { -1 } else { 1 };
        self.hour = hours * self.sign;
        self.minute = 0;
    }
    fn is_expecting(&self, n: i64) -> bool {
        self.hour != NONE && self.minute == NONE && is_minute(n)
    }
    fn is_utc(&self) -> bool {
        self.hour == 0 && self.minute == 0
    }
    fn is_empty(&self) -> bool {
        self.hour == NONE
    }
    fn write(&mut self) -> Option<Option<i64>> {
        if self.sign == NONE {
            return Some(None);
        }
        if self.hour == NONE {
            self.hour = 0;
        }
        if self.minute == NONE {
            self.minute = 0;
        }
        // Unsigned 32-bit arithmetic, refused above Smi::kMaxValue (2^31 - 1 in Node's 64-bit
        // build without pointer compression).
        let total = (self.hour as u32)
            .wrapping_mul(3600)
            .wrapping_add((self.minute as u32).wrapping_mul(60));
        if total > i32::MAX as u32 {
            return None;
        }
        let total = i64::from(total);
        Some(Some(if self.sign < 0 { -total } else { total }))
    }
}

fn is_month(n: i64) -> bool {
    (1..=12).contains(&n)
}
fn is_day(n: i64) -> bool {
    (1..=31).contains(&n)
}
fn is_minute(n: i64) -> bool {
    (0..=59).contains(&n)
}
fn is_second(n: i64) -> bool {
    (0..=59).contains(&n)
}
fn is_millisecond(n: i64) -> bool {
    (0..=999).contains(&n)
}
fn is_hour(n: i64) -> bool {
    (0..=23).contains(&n)
}

/// The first three significant digits of a fraction, from its value and written length.
fn read_milliseconds(token: Token) -> i64 {
    let Token::Number { value, length } = token else {
        return 0;
    };
    let mut number = value;
    let mut length = length;
    if length == 1 {
        number *= 100;
    } else if length == 2 {
        number *= 10;
    } else if length > 3 {
        if length > MAX_SIGNIFICANT_DIGITS {
            length = MAX_SIGNIFICANT_DIGITS;
        }
        let mut factor = 1;
        while length > 3 {
            factor *= 10;
            length -= 1;
        }
        number /= factor;
    }
    number
}

/// `ParseES5DateTime`: returns the first token it did not handle, `End` or `Invalid`.
fn parse_es5(
    s: &mut Scanner,
    day: &mut DayComposer,
    time: &mut TimeComposer,
    tz: &mut TzComposer,
) -> Token {
    if s.peek().is_sign() {
        let sign_token = s.next();
        if !s.peek().is_fixed(6) {
            return sign_token;
        }
        let sign = sign_token.sign();
        let year = s.next().number();
        if sign < 0 && year == 0 {
            return sign_token;
        }
        day.add(sign * year);
    } else if s.peek().is_fixed(4) {
        let year = s.next().number();
        day.add(year);
    } else {
        return s.next();
    }
    if s.skip_symbol(b'-') {
        if !s.peek().is_fixed(2) || !is_month(s.peek().number()) {
            return s.next();
        }
        let month = s.next().number();
        day.add(month);
        if s.skip_symbol(b'-') {
            if !s.peek().is_fixed(2) || !is_day(s.peek().number()) {
                return s.next();
            }
            let d = s.next().number();
            day.add(d);
        }
    }
    if !s.peek().is_keyword_type(Kw::TimeSeparator) {
        if !matches!(s.peek(), Token::End) {
            return s.next();
        }
    } else {
        s.next();
        if !s.peek().is_fixed(2) || !(0..=24).contains(&s.peek().number()) {
            return Token::Invalid;
        }
        let hour_is_24 = s.peek().number() == 24;
        let hour = s.next().number();
        time.add(hour);
        if !s.skip_symbol(b':') {
            return Token::Invalid;
        }
        if !s.peek().is_fixed(2)
            || !is_minute(s.peek().number())
            || (hour_is_24 && s.peek().number() > 0)
        {
            return Token::Invalid;
        }
        let minute = s.next().number();
        time.add(minute);
        if s.skip_symbol(b':') {
            if !s.peek().is_fixed(2)
                || !is_second(s.peek().number())
                || (hour_is_24 && s.peek().number() > 0)
            {
                return Token::Invalid;
            }
            let second = s.next().number();
            time.add(second);
            if s.skip_symbol(b'.') {
                if !s.peek().is_number() || (hour_is_24 && s.peek().number() > 0) {
                    return Token::Invalid;
                }
                let ms = read_milliseconds(s.next());
                time.add(ms);
            }
        }
        if s.peek().is_keyword_z() {
            s.next();
            tz.set(0);
        } else if s.peek().is_sign() {
            tz.sign = if s.next().is_symbol(b'+') { 1 } else { -1 };
            if s.peek().is_fixed(4) {
                let hourmin = s.next().number();
                let (h, m) = (hourmin / 100, hourmin % 100);
                if !is_hour(h) || !is_minute(m) {
                    return Token::Invalid;
                }
                tz.hour = h;
                tz.minute = m;
            } else {
                if !s.peek().is_fixed(2) || !is_hour(s.peek().number()) {
                    return Token::Invalid;
                }
                tz.hour = s.next().number();
                if !s.skip_symbol(b':') {
                    return Token::Invalid;
                }
                if !s.peek().is_fixed(2) || !is_minute(s.peek().number()) {
                    return Token::Invalid;
                }
                tz.minute = s.next().number();
            }
        }
        if !matches!(s.peek(), Token::End) {
            return Token::Invalid;
        }
    }
    // Date-only forms are UTC; date-time forms without an offset are local.
    if tz.is_empty() && time.is_empty() {
        tz.set(0);
    }
    day.iso = true;
    Token::End
}

/// `DateParser::Parse`.
fn parse(text: &[u16]) -> Option<Fields> {
    let mut s = Scanner::new(text);
    let mut day = DayComposer {
        comp: [0; 3],
        index: 0,
        named_month: NONE,
        iso: false,
    };
    let mut time = TimeComposer {
        comp: [0; 4],
        index: 0,
        hour_offset: NONE,
    };
    let mut tz = TzComposer {
        sign: NONE,
        hour: NONE,
        minute: NONE,
    };
    let mut token = parse_es5(&mut s, &mut day, &mut time, &mut tz);
    if matches!(token, Token::Invalid) {
        return None;
    }
    let mut has_read_number = day.index != 0;
    while !matches!(token, Token::End) {
        match token {
            Token::Number { value: n, .. } => {
                has_read_number = true;
                if s.skip_symbol(b':') {
                    if s.skip_symbol(b':') {
                        if !time.is_empty() {
                            return None;
                        }
                        time.add(n);
                        time.add(0);
                    } else {
                        if !time.add(n) {
                            return None;
                        }
                        if s.peek().is_symbol(b'.') {
                            s.next();
                        }
                    }
                } else if s.skip_symbol(b'.') && time.is_expecting(n) {
                    time.add(n);
                    if !s.peek().is_number() {
                        return None;
                    }
                    let ms = read_milliseconds(s.next());
                    if ms < 0 {
                        return None;
                    }
                    time.add_final(ms);
                } else if tz.is_expecting(n) {
                    tz.minute = n;
                } else if time.is_expecting(n) {
                    time.add_final(n);
                    // Require end, white space, "Z", "+" or "-" right after the time.
                    let peek = s.peek();
                    if !matches!(peek, Token::End | Token::WhiteSpace)
                        && !peek.is_keyword_z()
                        && !peek.is_sign()
                    {
                        return None;
                    }
                } else {
                    if !day.add(n) {
                        return None;
                    }
                    s.skip_symbol(b'-');
                }
            }
            Token::Keyword { kind, value, .. } => {
                if kind == Kw::AmPm && !time.is_empty() {
                    time.hour_offset = value;
                } else if kind == Kw::MonthName {
                    day.named_month = value;
                    s.skip_symbol(b'-');
                } else if kind == Kw::TimeZoneName && has_read_number {
                    tz.set(value);
                } else {
                    // Garbage words are illegal once a number has been read, and must be
                    // separated from the first number.
                    if has_read_number || s.peek().is_number() {
                        return None;
                    }
                }
            }
            t if t.is_sign() && (tz.is_utc() || !time.is_empty()) => {
                tz.sign = t.sign();
                let (mut n, mut length) = (0, 0);
                if let Token::Number { value, length: l } = s.peek() {
                    s.next();
                    n = value;
                    length = l;
                }
                has_read_number = true;
                if s.peek().is_symbol(b':') {
                    tz.hour = n;
                    tz.minute = NONE;
                } else if length == 1 || length == 2 {
                    tz.hour = n;
                    tz.minute = 0;
                } else if length == 3 || length == 4 {
                    tz.hour = n / 100;
                    tz.minute = n % 100;
                } else {
                    return None;
                }
            }
            t if (t.is_sign() || t.is_symbol(b')')) && has_read_number => return None,
            _ => {}
        }
        token = s.next();
    }
    let (year, month0, d) = day.write()?;
    let [hour, minute, second, millisecond] = time.write()?;
    let utc_offset_seconds = tz.write()?;
    Some(Fields {
        year,
        month0,
        day: d,
        hour,
        minute,
        second,
        millisecond,
        utc_offset_seconds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Node's `Date.parse` over `js_date_cases.json`, recorded per time zone in the checks copy
    /// (`rust-port/js-date-record.mjs`).
    #[test]
    fn matches_node_date_parse_over_recorded_cases() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("test_frames/js_date_cases.json")).unwrap();
        let mut checked = 0;
        for (zone_name, rows) in cases.as_object().unwrap() {
            let zone = named_zone(zone_name).unwrap();
            for row in rows.as_array().unwrap() {
                let text = row[0].as_str().unwrap();
                let expected = row[1].as_f64();
                assert_eq!(
                    date_parse_in(text, &zone),
                    expected,
                    "{zone_name}: {text:?}"
                );
                checked += 1;
            }
        }
        assert!(checked > 8000, "{checked}");
    }

    #[test]
    fn berlin_spring_gap_takes_the_pre_transition_offset() {
        let berlin = named_zone("Europe/Berlin").unwrap();
        // Node: Date.parse('2026-03-29T02:30:00') === Date.UTC(2026, 2, 29, 1, 30) in Berlin.
        let at = date_parse_in("2026-03-29T02:30:00", &berlin).unwrap();
        assert_eq!(at, 1_774_747_800_000.0);
        assert!(crate::experimental::liveshare::fork_policy::is_expired_in(
            Some("2026-03-29T02:30:00"),
            1_774_747_800_000.0,
            &berlin
        ));
        assert!(!crate::experimental::liveshare::fork_policy::is_expired_in(
            Some("2026-03-29T02:30:00"),
            1_774_747_799_999.0,
            &berlin
        ));
    }

    #[test]
    fn legacy_deadlines_are_read() {
        let utc = TimeZone::UTC;
        assert_eq!(date_parse_in("2026/01/01", &utc), Some(1_767_225_600_000.0));
        assert_eq!(date_parse_in("x", &utc), None);
    }

    #[test]
    fn host_zone_keeps_the_system_rules_in_both_seasons() {
        use chrono::{Offset, TimeZone as _};
        // With no usable TZ the zone comes from the OS; its rules must match the OS in winter and
        // summer, not only today's offset.
        let zone = host_zone_from(None);
        for ms in [1_767_225_600_000_i64, 1_783_000_000_000] {
            let os = chrono::Local
                .timestamp_millis_opt(ms)
                .unwrap()
                .offset()
                .fix()
                .local_minus_utc();
            let ours = zone
                .to_offset(jiff::Timestamp::from_millisecond(ms).unwrap())
                .seconds();
            assert_eq!(ours, os, "offset at {ms}");
        }
        assert_eq!(
            host_zone_from(Some("Europe/Berlin"))
                .to_offset(jiff::Timestamp::from_millisecond(1_783_000_000_000).unwrap())
                .seconds(),
            7200
        );
    }

    #[test]
    fn a_nul_unit_ends_the_input() {
        let utc = TimeZone::UTC;
        assert_eq!(
            date_parse_in("2020\u{0}garbage", &utc),
            Some(1_577_836_800_000.0)
        );
        assert_eq!(
            date_parse_in("Jan 1 2020\u{0} 12:00", &utc),
            Some(1_577_836_800_000.0)
        );
        assert_eq!(date_parse_in("\u{0}2020", &utc), None);
        assert_eq!(
            date_parse_in("2020-01-01T00:00:00Z\u{0}x", &utc),
            Some(1_577_836_800_000.0)
        );
    }
}
