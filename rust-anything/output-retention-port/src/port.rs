//! Adapter from the recorded JS values to the product modules
//! `runtime/src/leaf_modules/output_retention.rs` and the generated
//! `runtime/src/scalar_functions/port_index_544e5c853a7d.rs`, used only by this comparison.

#![forbid(unsafe_code)]

use serde_json::Value;

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_data.rs"]
    pub mod js_data;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_ops.rs"]
    pub mod js_ops;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/output_retention.rs"]
    pub mod output_retention;
}

use leaf::js_data::Data;
use leaf::output_retention::{
    self as retention, Chunk, JsFailure, Omitted, PushDecision, RetainedText,
};

fn failure(error: JsFailure) -> String {
    format!("{}: {}", error.class, error.message)
}

fn unsupported() -> String {
    "TypeError: unsupported value for this comparison".to_string()
}

/// A bridged value as a [`Data`] for `ToNumber`: maps, sets and regular expressions are objects
/// whose `String` form is not numeric; a `Uint8Array` converts like the array of its bytes.
fn data(value: &Value) -> Result<Data, String> {
    Ok(match value {
        Value::Null => Data::Null,
        Value::Bool(b) => Data::Bool(*b),
        Value::Number(_) => Data::Number(crate::js::as_number(value).ok_or_else(unsupported)?),
        Value::String(s) => Data::String(s.encode_utf16().collect()),
        Value::Array(items) => Data::Array(items.iter().map(data).collect::<Result<_, _>>()?),
        Value::Object(object) => {
            let marker = (object.len() == 1).then(|| object.keys().next()).flatten();
            match marker.map(String::as_str) {
                Some("$undefined") => Data::Undefined,
                Some("$utf16") => {
                    Data::String(crate::js::string_units(value).ok_or_else(unsupported)?)
                }
                Some("$num") => Data::Number(crate::js::as_number(value).ok_or_else(unsupported)?),
                Some("$bigint") => Data::BigInt(
                    object["$bigint"]
                        .as_str()
                        .unwrap_or_default()
                        .encode_utf16()
                        .collect(),
                ),
                Some("$bytes") => data(&object["$bytes"])?,
                Some("$map" | "$set" | "$regexp") => Data::Object(Vec::new()),
                Some("$object") => own_keys(&object["$object"]),
                // `Number(date)` is its time value.
                Some("$date") => Data::Number(match object["$date"].as_str() {
                    Some("Invalid") => f64::NAN,
                    Some(iso) => iso_time_value(iso).ok_or_else(unsupported)?,
                    None => f64::NAN,
                }),
                Some("$buffer") => return Err(unsupported()),
                _ => own_keys(value),
            }
        }
    })
}

/// A plain object for `ToNumber`: only which own members it has matters (an own `toString`
/// makes the conversion throw), not their values.
fn own_keys(value: &Value) -> Data {
    let keys = value.as_object().into_iter().flat_map(|o| o.keys());
    Data::Object(
        keys.map(|k| (k.encode_utf16().collect(), Data::Undefined))
            .collect(),
    )
}

/// A pushed value as the original's `push` sees it.
fn chunk(value: &Value) -> Result<Chunk, String> {
    if value.is_null() {
        return Ok(Chunk::Nullish("null"));
    }
    if crate::js::is_undefined(value) {
        return Ok(Chunk::Nullish("undefined"));
    }
    if let Some(units) = crate::js::string_units(value) {
        return Ok(Chunk::Bytes(retention::encode_utf8(&units)));
    }
    if let Some(items) = get(value, "$bytes")
        .or_else(|| get(value, "$buffer"))
        .and_then(Value::as_array)
    {
        return Ok(Chunk::Bytes(
            items
                .iter()
                .map(|b| b.as_u64().unwrap_or(0) as u8)
                .collect(),
        ));
    }
    match value {
        Value::Array(items) => Ok(Chunk::Array {
            length: items.len() as f64,
            items: items.iter().map(data).collect::<Result<_, _>>()?,
        }),
        // A plain array-like (`{length: n, 0: ...}`) reads like an array of its indexed members up
        // to `ToLength(n)`; a non-numeric `length`, or one past 1e7 elements, is outside the
        // declared type.
        Value::Object(object) if object.contains_key("length") => {
            let length = crate::js::as_number(&object["length"]).ok_or_else(unsupported)?;
            let count = if length.is_nan() {
                0.0
            } else {
                length.trunc().max(0.0)
            };
            if count > 1e7 {
                return Err(unsupported());
            }
            let items = (0..count as usize)
                .map(|i| object.get(&i.to_string()).map_or(Ok(Data::Undefined), data))
                .collect::<Result<_, _>>()?;
            Ok(Chunk::Array { length, items })
        }
        _ => Ok(Chunk::Lengthless),
    }
}

fn null_read(value: &Value, key: &str) -> Option<String> {
    if value.is_null() {
        Some(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        ))
    } else if crate::js::is_undefined(value) {
        Some(format!(
            "TypeError: Cannot read properties of undefined (reading '{key}')"
        ))
    } else {
        None
    }
}

fn get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.as_object().and_then(|o| o.get(key))
}

/// JavaScript `String(value)` for the values a recording carries.
fn js_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(items) => items
            .iter()
            .map(|v| {
                if v.is_null() || crate::js::is_undefined(v) {
                    String::new()
                } else {
                    js_string(v)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        v if crate::js::is_undefined(v) => "undefined".into(),
        v => match crate::js::as_number(v) {
            Some(n) => crate::scalar_ops::number_text(n),
            None => match crate::js::string_units(v) {
                Some(units) => String::from_utf16_lossy(&units),
                None => "[object Object]".into(),
            },
        },
    }
}

fn omitted_value(omitted: Omitted) -> Value {
    match omitted {
        Omitted::None => serde_json::json!({ "kind": "none" }),
        Omitted::Exact(count) => {
            serde_json::json!({ "kind": "exact", "count": crate::js::number(count) })
        }
        Omitted::Unknown => serde_json::json!({ "kind": "unknown" }),
    }
}

/// Port of `describeOmitted`.
pub fn describe_omitted(omitted: Value, unit: Value) -> Result<Value, String> {
    if let Some(error) = null_read(&omitted, "kind") {
        return Err(error);
    }
    let parsed = match get(&omitted, "kind").and_then(Value::as_str) {
        Some("none") => Omitted::None,
        Some("exact") => {
            let count = get(&omitted, "count")
                .cloned()
                .unwrap_or_else(crate::js::undefined);
            if crate::js::as_number(&count).is_none() {
                // A count that is not a number interpolates as its own string form.
                return Ok(Value::String(format!(
                    "Omitted {} {}.",
                    js_string(&count),
                    js_string(&unit)
                )));
            }
            Omitted::Exact(crate::js::as_number(&count).unwrap_or(f64::NAN))
        }
        Some("unknown") => Omitted::Unknown,
        _ => return Ok(crate::js::undefined()),
    };
    Ok(Value::String(retention::describe_omitted(
        parsed,
        &js_string(&unit),
    )))
}

/// Port of `truncateWithoutSplittingSurrogatePair`, through the generated product function.
pub fn truncate_without_splitting_surrogate_pair(
    text: String,
    max_chars: f64,
) -> Result<Value, String> {
    let units: Vec<u16> = text.encode_utf16().collect();
    Ok(crate::js::utf16_string(
        &crate::truncate_generated::f_truncateWithoutSplittingSurrogatePair(&units, max_chars),
    ))
}

fn decision(d: PushDecision) -> Value {
    serde_json::json!({ "kept": d.kept, "truncated": d.truncated })
}

fn budget(strategy: &Value, key: &str) -> f64 {
    get(strategy, key)
        .and_then(crate::js::as_number)
        .unwrap_or(f64::NAN)
}

pub struct TextRetainer {
    inner: retention::TextRetainer,
}

impl TextRetainer {
    pub fn new(strategy: serde_json::Value) -> Result<Self, String> {
        if let Some(error) = null_read(&strategy, "kind") {
            return Err(error);
        }
        let parsed = match get(&strategy, "kind").and_then(Value::as_str) {
            Some("head") => retention::TextRetentionStrategy::Head {
                max_bytes: budget(&strategy, "maxBytes"),
            },
            Some("tail") => retention::TextRetentionStrategy::Tail {
                max_bytes: budget(&strategy, "maxBytes"),
            },
            Some("headTail") => retention::TextRetentionStrategy::HeadTail {
                head_bytes: budget(&strategy, "headBytes"),
                tail_bytes: budget(&strategy, "tailBytes"),
            },
            _ => retention::TextRetentionStrategy::Unknown,
        };
        let inner = retention::TextRetainer::new(parsed).map_err(|e| format!("Error: {e}"))?;
        Ok(Self { inner })
    }

    pub fn push(&mut self, value: serde_json::Value) -> Result<serde_json::Value, String> {
        let chunk = chunk(&value)?;
        self.inner.push(chunk).map(decision).map_err(failure)
    }

    pub fn finish(&mut self) -> Result<serde_json::Value, String> {
        let RetainedText {
            text,
            truncated,
            omitted_bytes,
        } = self.inner.finish().map_err(failure)?;
        Ok(serde_json::json!({
            "text": crate::js::utf16_string(&text),
            "truncated": truncated,
            "omittedBytes": omitted_value(omitted_bytes),
        }))
    }
}

/// The time value of a `Date.prototype.toISOString` text (`YYYY-MM-DDTHH:mm:ss.sssZ`, years
/// outside 0..=9999 as `±YYYYYY`).
fn iso_time_value(iso: &str) -> Option<f64> {
    let (sign, rest) = match iso.as_bytes().first()? {
        b'+' => (1i64, &iso[1..]),
        b'-' => (-1, &iso[1..]),
        _ => (1, iso),
    };
    let (date, time) = rest.split_once('T')?;
    let mut d = date.split('-');
    let year = sign * d.next()?.parse::<i64>().ok()?;
    let month: i64 = d.next()?.parse().ok()?;
    let day: i64 = d.next()?.parse().ok()?;
    let time = time.strip_suffix('Z')?;
    let (hms, millis) = time.split_once('.')?;
    let mut t = hms.split(':');
    let (h, m, sec): (i64, i64, i64) = (
        t.next()?.parse().ok()?,
        t.next()?.parse().ok()?,
        t.next()?.parse().ok()?,
    );
    let millis: i64 = millis.parse().ok()?;
    // Days from the civil date (proleptic Gregorian), as ECMAScript MakeDay does.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some((((days * 24 + h) * 60 + m) * 60 + sec) as f64 * 1000.0 + millis as f64)
}
