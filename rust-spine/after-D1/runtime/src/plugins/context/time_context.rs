//! `@deepseek-ai/dsh-time-context` (packages/context/time-context): an
//! opt-in request clock. Eligible steps append a durable, source-attributed
//! time reading (`user/message` with source kind `time-context`) after the
//! claimed messages of the step.
//!
//! Design note (original 841f76d → Rust):
//! - `Intl.DateTimeFormat` with `timeZoneName: 'longOffset'` becomes the
//!   bundled tz database (`jiff` + `jiff-tzdb`) and [`format_timestamp`];
//!   zone names canonicalize through the Intl-recorded name table of
//!   `schedule_calendar` (`canonicalizeTimeZone` of dsh-util-time).
//! - The process zone is sampled once at load as ICU does: `TZ` when it
//!   reads as an Olson id (no digit or comma, or one of the four POSIX
//!   names), else the system zone (`/etc/localtime`; the Windows zone
//!   mapped through CLDR). A process zone the database does not know formats
//!   in UTC labelled `undefined`, as Node does.
//! - An explicit `timeZone` is resolved as `Intl.DateTimeFormat` does: a
//!   zone name (case-insensitive, canonicalized) or an offset zone
//!   (`+08`, `+0800`, `+08:00`, `−08:00`, normalized to `±HH:MM`). Browser
//!   reported zones keep their stricter grammar.
//! - The `timeContext` projection is the `sessionProjections` fold; its
//!   persisted checkpoints are not ported (the registry has none yet).
use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepDecision, PreStepNext};
use crate::plugin_host::registries::projections::{ProjectionDefinition, ProjectionHandle, SessionProjections};
use crate::plugin_host::Context;
use jiff::tz::TimeZone;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Cordis plugin name (also the injected message source kind).
pub const NAME: &str = "time-context";

/// The `timeContext` projection state (stateVersion 3).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimeContextState {
    /// Time of the latest model-visible event.
    pub last_message_time: Option<f64>,
    /// Time of this plugin's latest durable injection.
    pub last_injection_time: Option<f64>,
    /// Latest injection time in the open turn.
    pub last_turn_injection_time: Option<f64>,
    /// Latest entered turn.
    pub browser_turn: Option<f64>,
    /// Distinct reported zones in encounter order (validated at request time).
    pub browser_time_zones: Vec<String>,
}

/// `reportedBrowserTimeZone`: the raw `clientTimeZone` of a user source.
pub fn reported_browser_time_zone(message: &Value) -> Option<String> {
    let source = &message["source"];
    if source["kind"] != "user" {
        return None;
    }
    source["clientTimeZone"].as_str().map(str::to_owned)
}

struct Unit;

impl ProjectionDefinition for Unit {
    type State = TimeContextState;
    fn key(&self) -> &'static str {
        "timeContext"
    }
    fn state_version(&self) -> u32 {
        3
    }
    fn init(&self, _header: &Value, _inherited: u64) -> TimeContextState {
        TimeContextState::default()
    }
    fn apply(&self, state: &mut TimeContextState, event: &Value) {
        let time = event["time"].as_f64();
        match event["type"].as_str().unwrap_or_default() {
            "turn/start" => {
                state.last_turn_injection_time = None;
                state.browser_turn = event["data"]["turn"].as_f64();
                state.browser_time_zones.clear();
            }
            "turn/end" => state.last_turn_injection_time = None,
            "user/message" => {
                state.last_message_time = time;
                if let Some(zone) = reported_browser_time_zone(&event["data"]) {
                    if state.browser_turn.is_some() && !state.browser_time_zones.contains(&zone) {
                        state.browser_time_zones.push(zone);
                    }
                }
                if event["data"]["source"]["kind"] == NAME {
                    state.last_injection_time = time;
                    state.last_turn_injection_time = time;
                }
            }
            "assistant/message" | "tool/result" => state.last_message_time = time,
            _ => {}
        }
    }
}

/// `canonicalizeTimeZone` of a browser-reported zone, with the original's
/// refusals.
fn browser_time_zone(value: &str) -> Result<String, String> {
    let quoted = Value::String(value.to_owned());
    if value.is_empty() || crate::plugins::fs::schema::js_trim(value) != value {
        return Err(format!(
            "browser time zone must be canonical UTC or IANA Area/Location: {quoted}"
        ));
    }
    if value != "UTC" && !is_area_location(value) {
        return Err(format!(
            "browser time zone must be canonical UTC or IANA Area/Location: {quoted}"
        ));
    }
    match crate::schedule_calendar::canonical_zone(value) {
        Ok(canonical) if canonical == value => Ok(value.to_owned()),
        Ok(_) => Err(format!("browser time zone must be canonical: {quoted}")),
        Err(_) => Err(format!("browser time zone is unsupported: {quoted}")),
    }
}

/// `IANA_TIME_ZONE`: `^[A-Za-z][A-Za-z0-9_+.-]*(?:/[A-Za-z0-9_+.-]+)+$`.
fn is_area_location(value: &str) -> bool {
    let mut parts = value.split('/');
    let first = parts.next().unwrap_or_default();
    let allowed = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'+' | b'.' | b'-');
    let rest: Vec<&str> = parts.collect();
    first.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && first.bytes().all(allowed)
        && !rest.is_empty()
        && rest.iter().all(|part| !part.is_empty() && part.bytes().all(allowed))
}

/// Browser-zone facts of one request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrowserTimeZoneContext {
    Resolved(String),
    Mixed(Vec<String>),
    Missing,
}

/// `deriveBrowserTimeZoneContext`: committed zones plus those of the
/// proposed messages, validated, de-duplicated and sorted.
pub fn derive_browser_time_zone_context(
    messages: &[Value],
    entered: &[String],
) -> Result<BrowserTimeZoneContext, String> {
    let mut zones: Vec<String> = Vec::new();
    let reported = messages.iter().filter_map(reported_browser_time_zone);
    for zone in entered.iter().cloned().chain(reported) {
        let zone = browser_time_zone(&zone)?;
        if !zones.contains(&zone) {
            zones.push(zone);
        }
    }
    zones.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    Ok(match zones.len() {
        0 => BrowserTimeZoneContext::Missing,
        1 => BrowserTimeZoneContext::Resolved(zones.remove(0)),
        _ => BrowserTimeZoneContext::Mixed(zones),
    })
}

/// `renderBrowserTimeZoneContext`.
pub fn render_browser_time_zone_context(context: &BrowserTimeZoneContext) -> String {
    match context {
        BrowserTimeZoneContext::Resolved(zone) => format!(
            "Browser time zone for this request: {zone}. Interpret otherwise-unqualified dates and times in this zone."
        ),
        BrowserTimeZoneContext::Mixed(zones) => format!(
            "Browser time zone for this request: mixed {}. Ask the user to clarify otherwise-unqualified dates and times.",
            json!(zones)
        ),
        BrowserTimeZoneContext::Missing => "Browser time zone for this request: unavailable. Ask the user to clarify otherwise-unqualified dates and times.".to_owned(),
    }
}

/// A display zone: its resolved (Intl) name and rules.
#[derive(Clone)]
pub struct Zone {
    pub name: String,
    pub rules: TimeZone,
}

/// An ECMA-402 offset time zone (`±HH`, `±HHMM`, `±HH:MM`, sign `+`, `-` or
/// U+2212, hours 00–23, minutes 00–59), normalized as Intl reports it.
fn offset_zone(name: &str) -> Option<Zone> {
    let (negative, rest) = if let Some(rest) = name.strip_prefix('+') {
        (false, rest)
    } else if let Some(rest) = name.strip_prefix('-').or_else(|| name.strip_prefix('\u{2212}')) {
        (true, rest)
    } else {
        return None;
    };
    let digits = |text: &str| text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit());
    let (hours, minutes) = match rest.len() {
        2 => (rest, "00"),
        4 => (&rest[..2], &rest[2..]),
        5 if rest.as_bytes()[2] == b':' => (&rest[..2], &rest[3..]),
        _ => return None,
    };
    if !digits(hours) || !digits(minutes) {
        return None;
    }
    let (hours, minutes): (i32, i32) = (hours.parse().ok()?, minutes.parse().ok()?);
    if hours > 23 || minutes > 59 {
        return None;
    }
    let seconds = (hours * 3600 + minutes * 60) * if negative { -1 } else { 1 };
    let sign = if seconds < 0 { '-' } else { '+' };
    Some(Zone {
        name: format!("{sign}{hours:02}:{minutes:02}"),
        rules: TimeZone::fixed(jiff::tz::Offset::from_seconds(seconds).ok()?),
    })
}

/// Resolve a zone as `new Intl.DateTimeFormat(…, { timeZone })` does.
pub fn resolve_zone(name: &str) -> Option<Zone> {
    if let Some(zone) = offset_zone(name) {
        return Some(zone);
    }
    let canonical: &'static str = match crate::schedule_calendar::canonical_zone(name) {
        Ok(canonical) => canonical,
        Err(_) => jiff_tzdb::get(name)?.0,
    };
    let rules = if canonical == "UTC" {
        TimeZone::UTC
    } else {
        let (_, data) = jiff_tzdb::get(canonical)?;
        TimeZone::tzif(canonical, data).ok()?
    };
    Some(Zone {
        name: canonical.to_owned(),
        rules,
    })
}

/// The process zone ICU samples: `TZ`, else the system zone (the
/// `/etc/localtime` link; on Windows the configured zone from
/// `GetDynamicTimeZoneInformation`, mapped through CLDR `windowsZones`).
pub fn process_time_zone_name() -> Option<String> {
    let olson = |id: &str| {
        !id.bytes().any(|b| b.is_ascii_digit() || b == b',')
            || matches!(id, "PST8PDT" | "MST7MDT" | "CST6CDT" | "EST5EDT")
    };
    let tz = std::env::var("TZ").ok().map(|value| value.strip_prefix(':').map(str::to_owned).unwrap_or(value));
    let raw = match tz.filter(|id| olson(id)) {
        Some(value) => value,
        #[cfg(windows)]
        None => return windows_iana_name(&windows_time_zone_key()?).map(str::to_owned),
        #[cfg(not(windows))]
        None => std::fs::read_link("/etc/localtime")
            .ok()?
            .to_string_lossy()
            .into_owned(),
    };
    Some(match raw.find("zoneinfo/") {
        Some(index) => raw[index + "zoneinfo/".len()..].to_owned(),
        None => raw,
    })
}

/// The IANA name CLDR `windowsZones` (territory 001) gives a Windows zone key.
/// Known difference: ICU also consults the user's region (`GetGeoInfo`) for
/// territory-specific mappings; this uses the 001 default only.
pub fn windows_iana_name(key: &str) -> Option<&'static str> {
    let lower = |text: &str| text.bytes().map(|b| b.to_ascii_lowercase()).collect::<Vec<u8>>();
    let wanted = lower(key);
    super::windows_zones::WINDOWS_TO_IANA
        .binary_search_by(|(name, _)| lower(name).cmp(&wanted))
        .ok()
        .map(|index| super::windows_zones::WINDOWS_TO_IANA[index].1)
}

/// `DYNAMIC_TIME_ZONE_INFORMATION.TimeZoneKeyName` (kernel32, linked by std).
#[cfg(windows)]
fn windows_time_zone_key() -> Option<String> {
    #[repr(C)]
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
    #[link(name = "kernel32")]
    extern "system" {
        fn GetDynamicTimeZoneInformation(info: *mut DynamicTimeZoneInformation) -> u32;
    }
    let mut info = std::mem::MaybeUninit::<DynamicTimeZoneInformation>::zeroed();
    // SAFETY: a zeroed, correctly laid out buffer the call fills in.
    let result = unsafe { GetDynamicTimeZoneInformation(info.as_mut_ptr()) };
    if result == u32::MAX {
        return None;
    }
    // SAFETY: zero-initialized and (on success) filled by the call.
    let info = unsafe { info.assume_init() };
    let key = &info.time_zone_key_name;
    let end = key.iter().position(|&unit| unit == 0).unwrap_or(key.len());
    (end > 0).then(|| String::from_utf16_lossy(&key[..end]))
}

/// `formatTimestamp`: `YYYY-MM-DDTHH:MM:SS±HH:MM[zone]` in `zone`.
pub fn format_timestamp(now_ms: f64, zone: &TimeZone, label: &str) -> String {
    let Ok(stamp) = jiff::Timestamp::from_millisecond(now_ms as i64) else {
        return format!("Invalid Date[{label}]");
    };
    let zoned = stamp.to_zoned(zone.clone());
    let total = zoned.offset().seconds();
    let sign = if total < 0 { '-' } else { '+' };
    let magnitude = total.unsigned_abs();
    let (hours, minutes, seconds) = (magnitude / 3600, magnitude / 60 % 60, magnitude % 60);
    let offset = if seconds == 0 {
        format!("{sign}{hours:02}:{minutes:02}")
    } else {
        format!("{sign}{hours:02}:{minutes:02}:{seconds:02}")
    };
    format!(
        "{}-{:02}-{:02}T{:02}:{:02}:{:02}{offset}[{label}]",
        zoned.year(),
        zoned.month(),
        zoned.day(),
        zoned.hour(),
        zoned.minute(),
        zoned.second()
    )
}

/// `formatDuration`: compact whole-second units, a backward reading as `0s`.
pub fn format_duration(elapsed_ms: f64) -> String {
    let mut seconds = (elapsed_ms.max(0.0) / 1000.0).floor() as u64;
    let days = seconds / 86_400;
    seconds %= 86_400;
    let hours = seconds / 3600;
    seconds %= 3600;
    let minutes = seconds / 60;
    seconds %= 60;
    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{days}d"));
    }
    if hours > 0 {
        parts.push(format!("{hours}h"));
    }
    if minutes > 0 {
        parts.push(format!("{minutes}m"));
    }
    parts.push(format!("{seconds}s"));
    parts.join(" ")
}

/// `renderText`.
pub fn render_text(
    now: f64,
    turn: u64,
    step: u64,
    previous: Option<f64>,
    zone: &Zone,
    browser: &BrowserTimeZoneContext,
) -> String {
    let elapsed = previous.map_or_else(|| "unavailable".to_owned(), |previous| format_duration(now - previous));
    let baseline = if step == 1 { "model-visible message" } else { "step context" };
    format!(
        "Time sampled while preparing turn {turn}, step {step}: {}\n{}\nElapsed since the preceding {baseline}: {elapsed}.",
        format_timestamp(now, &zone.rules, &zone.name),
        render_browser_time_zone_context(browser)
    )
}

/// Resolved configuration.
#[derive(Clone)]
pub struct TimeContextConfig {
    pub fallback: Zone,
    pub refresh_interval_ms: f64,
}

fn js_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => crate::plugins::fs::schema::js_number(number.as_f64().unwrap_or(f64::NAN)),
        other => other.to_string(),
    }
}

impl TimeContextConfig {
    /// Validate `{ timeZone?, refreshIntervalMs? }` and resolve the display zone.
    pub fn parse(config: &Value, process_zone: Option<String>) -> Result<Self, String> {
        let time_zone = match config.get("timeZone") {
            None | Some(Value::Null) => None,
            Some(Value::String(zone)) => Some(zone.clone()),
            Some(other) => return Err(format!("$.timeZone expected string but got {}", js_text(other))),
        };
        let refresh = match config.get("refreshIntervalMs") {
            None | Some(Value::Null) => 600_000.0,
            Some(Value::Number(number)) => number.as_f64().unwrap_or(f64::NAN),
            Some(other) => {
                return Err(format!("$.refreshIntervalMs expected number but got {}", js_text(other)))
            }
        };
        validate_refresh_interval(refresh)?;
        let fallback = match &time_zone {
            Some(zone) => resolve_zone(zone).ok_or_else(|| {
                format!("time-context: invalid IANA timeZone {}", Value::String(zone.clone()))
            })?,
            None => match process_zone {
                Some(zone) => resolve_zone(&zone).unwrap_or_else(|| Zone {
                    name: "undefined".into(),
                    rules: TimeZone::UTC,
                }),
                None => utc_zone(),
            },
        };
        Ok(Self {
            fallback,
            refresh_interval_ms: refresh,
        })
    }
}

fn utc_zone() -> Zone {
    Zone {
        name: "UTC".into(),
        rules: TimeZone::UTC,
    }
}

/// Reject refresh intervals that are not non-negative safe integers.
pub fn validate_refresh_interval(value: f64) -> Result<(), String> {
    if !value.is_finite() || value.fract() != 0.0 || value.abs() > 9_007_199_254_740_991.0 || value < 0.0 {
        return Err(format!(
            "time-context: refreshIntervalMs must be a non-negative safe integer, got {}",
            crate::plugins::fs::schema::js_number(value)
        ));
    }
    Ok(())
}

/// Request-time state shared by the listener.
pub struct TimeContext {
    pub config: TimeContextConfig,
    zones: Mutex<HashMap<String, Zone>>,
    pub clock: Arc<dyn Fn() -> f64 + Send + Sync>,
}

impl TimeContext {
    pub fn new(config: TimeContextConfig, clock: Arc<dyn Fn() -> f64 + Send + Sync>) -> Self {
        Self {
            config,
            zones: Mutex::default(),
            clock,
        }
    }

    fn zone(&self, name: &str) -> Zone {
        if name == self.config.fallback.name {
            return self.config.fallback.clone();
        }
        let mut zones = self.zones.lock().unwrap();
        zones
            .entry(name.to_owned())
            .or_insert_with(|| resolve_zone(name).unwrap_or_else(utc_zone))
            .clone()
    }

    /// The reading message for an entered step, or `None` when the refresh
    /// interval suppresses it. The error is a browser-zone refusal.
    pub fn reading(
        &self,
        state: &TimeContextState,
        turn: u64,
        step: u64,
        messages: &[Value],
    ) -> Result<Option<Value>, String> {
        let now = (self.clock)();
        let interval = self.config.refresh_interval_ms;
        if interval > 0.0 {
            if let Some(last) = state.last_injection_time {
                if now >= last && now - last < interval {
                    return Ok(None);
                }
            }
        }
        let previous = if step == 1 {
            state.last_message_time
        } else {
            state.last_turn_injection_time
        };
        let browser = derive_browser_time_zone_context(messages, &state.browser_time_zones)?;
        let zone = match &browser {
            BrowserTimeZoneContext::Resolved(zone) => self.zone(zone),
            _ => self.config.fallback.clone(),
        };
        let text = render_text(now, turn, step, previous, &zone, &browser);
        Ok(Some(crate::plugins::agentflow::user_message(
            vec![json!({"type": "text", "text": format!("<system-reminder>\n{text}\n</system-reminder>")})],
            json!({"kind": NAME, "form": "snapshot", "sections": [{"name": NAME, "text": text}]}),
        )))
    }
}

/// Mount the plugin with an explicit clock and process zone (test seam).
pub fn mount(
    ctx: &Context,
    config: &Value,
    process_zone: Option<String>,
    clock: Arc<dyn Fn() -> f64 + Send + Sync>,
) -> Result<(), String> {
    let config = TimeContextConfig::parse(config, process_zone)?;
    let projections = ctx
        .get::<SessionProjections>("sessionProjections")
        .ok_or("the sessionProjections service is unavailable")?;
    let handle: ProjectionHandle<Unit> = projections.register(ctx, Unit)?;
    let state = Arc::new(TimeContext::new(config, clock));
    ctx.on_prepend::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
        let handle = handle.clone();
        let state = state.clone();
        Box::pin(async move {
            let decision = next().await?;
            let PreStepDecision::Enter { mut messages } = decision else {
                return Ok(decision);
            };
            if *input.signal.borrow() {
                return Ok(PreStepDecision::Enter { messages });
            }
            let folded = handle.state_of(input.agent.as_ref());
            if let Some(reading) = state.reading(&folded, input.turn, input.step, &messages)? {
                messages.push(reading);
            }
            Ok(PreStepDecision::Enter { messages })
        })
    }))?;
    Ok(())
}

/// `apply` of `@deepseek-ai/dsh-time-context`.
pub fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    mount(
        ctx,
        &config,
        process_time_zone_name(),
        Arc::new(|| crate::plugins::now_ms() as f64),
    )
}
