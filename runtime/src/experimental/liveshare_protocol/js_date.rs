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

/// The host time zone with its full rules, as Node's ICU (`TimeZone::detectHostTimeZone`) finds
/// it. See [`host_zone_from`] for Unix and [`windows_host_zone`] for Windows.
pub fn host_zone() -> TimeZone {
    let tz = std::env::var_os("TZ").map(|v| v.to_string_lossy().into_owned());
    #[cfg(windows)]
    {
        windows_host_zone(tz.as_deref())
    }
    #[cfg(not(windows))]
    {
        host_zone_from(
            tz.as_deref(),
            std::path::Path::new("/etc/localtime"),
            &libc_standard_offset,
        )
    }
}

/// ICU `isValidOlsonID`: non-digits up to a comma, then at most two digits, then the end (or one
/// of the four POSIX-style names the database carries).
fn is_valid_olson_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    let mut i = 0;
    while i < bytes.len() && !bytes[i].is_ascii_digit() && bytes[i] != b',' {
        i += 1;
    }
    let max = i + 2;
    while i < bytes.len() && bytes[i].is_ascii_digit() && i < max {
        i += 1;
    }
    i == bytes.len() || matches!(id, "PST8PDT" | "MST7MDT" | "CST6CDT" | "EST5EDT")
}

/// ICU `skipZoneIDPrefix`.
fn skip_zone_id_prefix(id: &str) -> &str {
    id.strip_prefix("posix/")
        .or_else(|| id.strip_prefix("right/"))
        .unwrap_or(id)
}

/// ICU `uprv_timezone()` on Unix: `U_TIMEZONE`, the C library's `timezone` after `tzset()`
/// (seconds west of UTC for standard time), as seconds east. Whatever `TZ` names (a zone-file
/// path, a POSIX rule, an unknown name read as UTC) is the C library's reading of it, and a
/// standard offset that is not a whole hour (Lord Howe's +10:30) stays exact.
#[cfg(unix)]
pub fn libc_standard_offset() -> i32 {
    extern "C" {
        fn tzset();
        static timezone: std::ffi::c_long;
    }
    // SAFETY: `tzset` reads the environment and sets `timezone`, which is then only read.
    unsafe {
        tzset();
        -(timezone as i32)
    }
}

/// The Unix host zone, given `TZ` and the `/etc/localtime` path, following ICU's `uprv_tzname`
/// and `detectHostTimeZone`:
/// - a set `TZ` that passes ICU's ID check (an empty one included) is the zone ID; a bundled zone
///   keeps its rules, an ID the database does not carry (a zone file path such as
///   `:/usr/share/zoneinfo/America/New_York` included) becomes a fixed zone at the C library's
///   standard offset for that `TZ` (`standard_offset`, [`libc_standard_offset`] in the host), and
///   an empty ID is ICU's unknown zone (UTC);
/// - otherwise (unset, or a POSIX rule string ICU refuses) the zone is the name under
///   `/zoneinfo/` that `/etc/localtime` resolves to, else that file's rules, else today's offset.
///
/// Three- and four-letter IDs ICU carries but the C library cannot read (`JST`, `PST`) keep the C
/// library's offset (UTC) as ICU does when the two disagree; such IDs are absent from the bundled
/// database, so they take the fixed-offset path.
pub fn host_zone_from(
    tz: Option<&str>,
    localtime: &std::path::Path,
    standard_offset: &dyn Fn() -> i32,
) -> TimeZone {
    if let Some(tz) = tz.filter(|tz| is_valid_olson_id(tz)) {
        let id = skip_zone_id_prefix(tz.strip_prefix(':').unwrap_or(tz));
        if id.is_empty() {
            return TimeZone::UTC;
        }
        if let Some(zone) = named_zone(id) {
            return zone;
        }
        return fixed_zone(standard_offset());
    }
    if let Ok(target) = std::fs::canonicalize(localtime) {
        let target = target.to_string_lossy().into_owned();
        if target != localtime.to_string_lossy() {
            if let Some(at) = target.find("/zoneinfo/") {
                let id = skip_zone_id_prefix(&target[at + "/zoneinfo/".len()..]);
                if is_valid_olson_id(id) {
                    if let Some(zone) = named_zone(id) {
                        return zone;
                    }
                }
            }
        }
    }
    if let Ok(data) = std::fs::read(localtime) {
        if let Ok(zone) = TimeZone::tzif("Local", &data) {
            return zone;
        }
    }
    fixed_zone(standard_offset())
}

fn fixed_zone(seconds_east: i32) -> TimeZone {
    jiff::tz::Offset::from_seconds(seconds_east)
        .map(TimeZone::fixed)
        .unwrap_or(TimeZone::UTC)
}

/// ICU `TimeZone::createTimeZone(id)`: a bundled zone, a custom `GMT±h[h][[:]mm]` ID, else the
/// unknown zone (UTC).
pub fn create_time_zone(id: &str) -> TimeZone {
    if let Some(zone) = named_zone(id) {
        return zone;
    }
    custom_gmt_offset(id).map_or(TimeZone::UTC, fixed_zone)
}

fn custom_gmt_offset(id: &str) -> Option<i32> {
    let rest = id
        .get(..3)
        .filter(|p| p.eq_ignore_ascii_case("GMT"))
        .map(|_| &id[3..])?;
    let (sign, rest) = match rest.as_bytes().first()? {
        b'+' => (1, &rest[1..]),
        b'-' => (-1, &rest[1..]),
        _ => return None,
    };
    let all_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (hours, minutes) = match rest.split_once(':') {
        Some((h, m)) if all_digits(h) && h.len() <= 2 && all_digits(m) && m.len() == 2 => {
            (h.parse::<i32>().ok()?, m.parse::<i32>().ok()?)
        }
        None if all_digits(rest) && rest.len() <= 2 => (rest.parse().ok()?, 0),
        None if all_digits(rest) && (3..=4).contains(&rest.len()) => {
            let split = rest.len() - 2;
            (rest[..split].parse().ok()?, rest[split..].parse().ok()?)
        }
        _ => return None,
    };
    (hours <= 23 && minutes <= 59).then(|| sign * (hours * 3600 + minutes * 60))
}

/// The Windows host zone. Node applies a set, nonempty `TZ` through ICU `createTimeZone` (ICU's
/// own Windows detection ignores `TZ`); otherwise ICU's `uprv_detectWindowsTimeZone` (`wintz.cpp`,
/// ICU 79):
/// - with automatic DST turned off in the control panel the zone is `UTC` or `Etc/GMT±h` from the
///   bias;
/// - an empty zone key name (a redirected remote session) is recovered from the registry: the
///   first `Time Zones` subkey whose `TZI` has the reported bias and both transition dates;
/// - the key name maps to an IANA ID through CLDR `windowsZones`, the user's territory row
///   (`GetUserGeoID` + `GetGeoInfoW(GEO_ISO2)`) first, then `001`;
/// - anything else is the unknown zone (UTC).
#[cfg(windows)]
pub fn windows_host_zone(tz: Option<&str>) -> TimeZone {
    if let Some(tz) = tz.filter(|tz| !tz.is_empty()) {
        return create_time_zone(tz);
    }
    windows_zone::detect()
        .and_then(|id| named_zone(&id))
        .unwrap_or(TimeZone::UTC)
}

#[cfg(windows)]
#[path = "js_date_windows_zones.rs"]
mod windows_zones;

#[cfg(windows)]
mod windows_zone {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy, PartialEq, Eq, Default)]
    struct SystemTime([u16; 8]);

    #[repr(C)]
    struct DynamicTimeZoneInformation {
        bias: i32,
        standard_name: [u16; 32],
        standard_date: SystemTime,
        standard_bias: i32,
        daylight_name: [u16; 32],
        daylight_date: SystemTime,
        daylight_bias: i32,
        time_zone_key_name: [u16; 128],
        dynamic_daylight_time_disabled: u8,
    }

    type Hkey = *mut c_void;
    /// The predefined handle, sign-extended on 64-bit targets as the Windows headers define it
    /// (`(HKEY)(ULONG_PTR)((LONG)0x80000002)`).
    const HKEY_LOCAL_MACHINE: Hkey = 0x8000_0002_u32 as i32 as isize as Hkey;
    const RRF_RT_REG_SZ: u32 = 0x0000_0002;
    const RRF_RT_REG_BINARY: u32 = 0x0000_0008;
    const KEY_READ: u32 = 0x20019;
    const ERROR_SUCCESS: i32 = 0;
    const GEOCLASS_NATION: u32 = 16;
    const GEO_ISO2: u32 = 4;
    const TIME_ZONE_ID_INVALID: u32 = 0xffff_ffff;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetDynamicTimeZoneInformation(info: *mut DynamicTimeZoneInformation) -> u32;
        fn GetUserGeoID(class: u32) -> i32;
        fn GetGeoInfoW(location: i32, kind: u32, data: *mut u16, len: i32, lang: u16) -> i32;
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(key: Hkey, sub: *const u16, options: u32, sam: u32, out: *mut Hkey)
            -> i32;
        fn RegQueryInfoKeyW(
            key: Hkey,
            class: *mut u16,
            class_len: *mut u32,
            reserved: *mut u32,
            sub_keys: *mut u32,
            max_sub_key_len: *mut u32,
            max_class_len: *mut u32,
            values: *mut u32,
            max_value_name_len: *mut u32,
            max_value_len: *mut u32,
            security: *mut u32,
            last_write: *mut c_void,
        ) -> i32;
        fn RegEnumKeyExW(
            key: Hkey,
            index: u32,
            name: *mut u16,
            name_len: *mut u32,
            reserved: *mut u32,
            class: *mut u16,
            class_len: *mut u32,
            last_write: *mut c_void,
        ) -> i32;
        fn RegGetValueW(
            key: Hkey,
            sub_key: *const u16,
            value: *const u16,
            flags: u32,
            kind: *mut u32,
            data: *mut c_void,
            len: *mut u32,
        ) -> i32;
        fn RegCloseKey(key: Hkey) -> i32;
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn until_nul(units: &[u16]) -> &[u16] {
        let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
        &units[..end]
    }

    /// The registry's `TZI` value (`REG_TZI_FORMAT`), as ICU reads it.
    #[repr(C)]
    #[derive(Default)]
    struct Tzi {
        bias: i32,
        standard_bias: i32,
        daylight_bias: i32,
        standard_date: SystemTime,
        daylight_date: SystemTime,
    }

    /// ICU `wintz.cpp` for an empty key name: the first `Time Zones` subkey whose `Std` name is
    /// ordinally the reported `StandardName` and whose `TZI` then has the reported bias and both
    /// transition dates. A failed enumeration abandons the search, as ICU's does.
    fn key_from_registry(info: &DynamicTimeZoneInformation) -> Option<Vec<u16>> {
        let path = wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Time Zones");
        let std_value = wide("Std");
        let tzi_value = wide("TZI");
        let mut all: Hkey = std::ptr::null_mut();
        // SAFETY: every pointer argument is a live local, or null where the API allows it.
        unsafe {
            if RegOpenKeyExW(HKEY_LOCAL_MACHINE, path.as_ptr(), 0, KEY_READ, &mut all)
                != ERROR_SUCCESS
            {
                return None;
            }
            let mut count = 0u32;
            if RegQueryInfoKeyW(
                all,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut count,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ) != ERROR_SUCCESS
            {
                RegCloseKey(all);
                return None;
            }
            let mut found = None;
            for index in 0..count {
                let mut name = [0u16; 128];
                let mut len = name.len() as u32;
                if RegEnumKeyExW(
                    all,
                    index,
                    name.as_mut_ptr(),
                    &mut len,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                ) != ERROR_SUCCESS
                {
                    RegCloseKey(all);
                    return None;
                }
                // `wcscmp(timezoneStdName, dynamicTZI.StandardName)`.
                let mut std_name = [0u16; 128];
                let mut std_size = std::mem::size_of_val(&std_name) as u32;
                let read = RegGetValueW(
                    all,
                    name.as_ptr(),
                    std_value.as_ptr(),
                    RRF_RT_REG_SZ,
                    std::ptr::null_mut(),
                    std_name.as_mut_ptr().cast(),
                    &mut std_size,
                );
                if read != ERROR_SUCCESS || until_nul(&std_name) != until_nul(&info.standard_name) {
                    continue;
                }
                let mut tzi = Tzi::default();
                let mut size = std::mem::size_of::<Tzi>() as u32;
                let read = RegGetValueW(
                    all,
                    name.as_ptr(),
                    tzi_value.as_ptr(),
                    RRF_RT_REG_BINARY,
                    std::ptr::null_mut(),
                    (&mut tzi as *mut Tzi).cast(),
                    &mut size,
                );
                if read == ERROR_SUCCESS
                    && tzi.bias == info.bias
                    && tzi.standard_date == info.standard_date
                    && tzi.daylight_date == info.daylight_date
                {
                    found = Some(until_nul(&name).to_vec());
                    break;
                }
            }
            RegCloseKey(all);
            found
        }
    }

    /// The user's ISO 3166 territory (`GetGeoInfoW(GetUserGeoID(GEOCLASS_NATION), GEO_ISO2)`).
    fn user_region() -> Option<String> {
        let mut code = [0u16; 3];
        // SAFETY: the buffer length passed matches the buffer.
        let len = unsafe {
            GetGeoInfoW(
                GetUserGeoID(GEOCLASS_NATION),
                GEO_ISO2,
                code.as_mut_ptr(),
                3,
                0,
            )
        };
        (len != 0).then(|| String::from_utf16_lossy(until_nul(&code)))
    }

    /// `uprv_detectWindowsTimeZone`.
    pub(super) fn detect() -> Option<String> {
        let mut info = std::mem::MaybeUninit::<DynamicTimeZoneInformation>::zeroed();
        // SAFETY: the structure matches `DYNAMIC_TIME_ZONE_INFORMATION` and is zeroed first.
        if unsafe { GetDynamicTimeZoneInformation(info.as_mut_ptr()) } == TIME_ZONE_ID_INVALID {
            return None;
        }
        // SAFETY: zero-initialized and filled by the call above.
        let info = unsafe { info.assume_init() };
        let zero = SystemTime::default();
        let has_key = info.time_zone_key_name[0] != 0;
        if info.dynamic_daylight_time_disabled != 0
            && info.standard_date == info.daylight_date
            && ((has_key && info.standard_date == zero) || (!has_key && info.standard_date != zero))
        {
            let bias = info.bias;
            if bias == 0 {
                return Some("UTC".into());
            }
            if bias % 60 == 0 {
                // `Etc/GMT%+ld` of bias / 60: the bias already has the POSIX sign.
                return Some(format!("Etc/GMT{:+}", bias / 60));
            }
        }
        let key = if has_key {
            until_nul(&info.time_zone_key_name).to_vec()
        } else {
            // A missing registry match leaves the key empty, which no `windowsZones` row names.
            key_from_registry(&info).unwrap_or_default()
        };
        let key = String::from_utf16(&key).ok()?;
        super::windows_zones::windows_zone(&key, user_region().as_deref()).map(str::to_owned)
    }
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

    /// Node-recorded zones (`record-host-zone.mjs`): each `TZ` (or none) with four local times
    /// parsed in that process.
    const CHILD: &str = "JS_DATE_HOST_ZONE_LOCALTIME";
    const CHILD_OUT: &str = "JS_DATE_HOST_ZONE_OUT";

    /// Each recorded `TZ` runs in a child of this test binary, so the C library reads that `TZ`
    /// from the environment as Node's did. The child parses the four recorded local times in
    /// the host zone and writes them to a file; the parent compares them with Node's.
    #[cfg(unix)]
    #[test]
    fn host_zone_follows_node_for_set_invalid_and_unset_tz() {
        let texts = [
            "2026-01-15T12:00:00",
            "2026-07-15T12:00:00",
            "Jan 15 2026 12:00",
            "Jul 15 2026 12:00",
        ];
        if let Some(localtime) = std::env::var_os(CHILD) {
            let tz = std::env::var("TZ").ok();
            let zone = host_zone_from(
                tz.as_deref(),
                std::path::Path::new(&localtime),
                &libc_standard_offset,
            );
            let parsed: Vec<_> = texts.iter().map(|t| date_parse_in(t, &zone)).collect();
            let out = std::env::var_os(CHILD_OUT).unwrap();
            std::fs::write(out, serde_json::to_string(&parsed).unwrap()).unwrap();
            return;
        }
        let recorded: serde_json::Value =
            serde_json::from_str(include_str!("test_frames/host_zone_cases.json")).unwrap();
        let recorded_link = recorded["localtime"].as_str().unwrap();
        let link_zone = recorded_link.split("/zoneinfo/").nth(1).unwrap().to_owned();
        // A private `/etc/localtime` that resolves the way the recording machine's did.
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("zoneinfo").join(&link_zone);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(&target, jiff_tzdb::get(&link_zone).unwrap().1).unwrap();
        let localtime = dir.path().join("localtime");
        std::os::unix::fs::symlink(&target, &localtime).unwrap();
        let name = "experimental::liveshare_protocol::js_date::tests::host_zone_follows_node_for_set_invalid_and_unset_tz";
        let mut checked = 0;
        for case in recorded["cases"].as_array().unwrap() {
            let tz = case["tz"].as_str();
            let mut child = std::process::Command::new(std::env::current_exe().unwrap());
            let answer = dir.path().join("answer.json");
            child.args([name, "--exact", "--test-threads=1"]);
            child.env(CHILD, &localtime).env(CHILD_OUT, &answer);
            match tz {
                Some(tz) => child.env("TZ", tz),
                None => child.env_remove("TZ"),
            };
            let out = child.output().unwrap();
            assert!(out.status.success(), "TZ={tz:?}: {out:?}");
            let line = std::fs::read_to_string(&answer)
                .unwrap_or_else(|_| panic!("TZ={tz:?}: no child answer"));
            std::fs::remove_file(&answer).unwrap();
            let parsed: Vec<Option<f64>> = serde_json::from_str(&line).unwrap();
            for (pair, got) in case["parsed"].as_array().unwrap().iter().zip(parsed) {
                assert_eq!(got, pair[1].as_f64(), "TZ={tz:?} {}", pair[0]);
                checked += 1;
            }
        }
        assert!(checked >= 116, "{checked}");
    }

    #[test]
    fn create_time_zone_reads_icu_custom_ids() {
        let at = jiff::Timestamp::from_millisecond(1_783_000_000_000).unwrap();
        let offset = |id: &str| create_time_zone(id).to_offset(at).seconds();
        assert_eq!(offset("Europe/Berlin"), 7200);
        assert_eq!(offset("GMT+5"), 18_000);
        assert_eq!(offset("GMT-03:30"), -12_600);
        assert_eq!(offset("GMT+0530"), 19_800);
        assert_eq!(offset("Invalid/Zone"), 0);
        assert_eq!(offset("GMT+24"), 0);
    }

    #[test]
    fn icu_olson_id_check() {
        for valid in [
            "Asia/Seoul",
            "UTC+3",
            "GMT+11",
            "",
            "EST5EDT",
            "Invalid/Zone",
        ] {
            assert!(is_valid_olson_id(valid), "{valid}");
        }
        for invalid in ["ABC-4:30", "<+05>-5", "CST6CDT5,J129,J131/19:30", "GMT+123"] {
            assert!(!is_valid_olson_id(invalid), "{invalid}");
        }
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
