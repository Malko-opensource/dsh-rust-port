//! The Rust port of `packages/storage/storage-json/src/format.ts`: an adapter over the product
//! module `runtime/src/leaf_modules/storage_json_format.rs`, which holds the code. Values cross
//! in the bridge's JSON form (markers for `undefined`, `-0`, lone surrogates, maps, ...).

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_data.rs"]
    pub mod js_data;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_ops.rs"]
    pub mod js_ops;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/storage_json_format.rs"]
    pub mod storage_json_format;
}

use leaf::storage_json_format::{
    self as format, Data, StorageError, StorageErrorCode, UnitDescriptor, UnitState,
};
use serde_json::{Map, Value};

const MARKERS: [&str; 11] = [
    "$undefined",
    "$utf16",
    "$num",
    "$bigint",
    "$date",
    "$regexp",
    "$bytes",
    "$buffer",
    "$map",
    "$set",
    "$object",
];

fn type_error(what: &str) -> String {
    format!("TypeError: expected {what}")
}

fn units(value: &Value) -> Result<Vec<u16>, String> {
    crate::js::string_units(value).ok_or_else(|| type_error("a string"))
}

fn number(value: &Value) -> Result<f64, String> {
    crate::js::as_number(value).ok_or_else(|| type_error("a number"))
}

/// The single marker key of a marker object, if `value` is one.
fn marker(value: &Map<String, Value>) -> Option<(&str, &Value)> {
    let (key, inner) = value.iter().next()?;
    (value.len() == 1 && MARKERS.contains(&key.as_str())).then_some((key.as_str(), inner))
}

fn entries(object: &Map<String, Value>) -> Result<Vec<(Vec<u16>, Data)>, String> {
    object
        .iter()
        .map(|(k, v)| Ok((k.encode_utf16().collect(), data(v)?)))
        .collect()
}

/// A bridged JavaScript value as the value `JSON.stringify` sees (after `toJSON`: a Date is
/// its ISO text or `null`, a Buffer `{ type, data }`; maps, sets and regular expressions have no
/// own enumerable properties; a `Uint8Array` has its indexes).
fn data(value: &Value) -> Result<Data, String> {
    Ok(match value {
        Value::Null => Data::Null,
        Value::Bool(b) => Data::Bool(*b),
        Value::Number(_) => Data::Number(number(value)?),
        Value::String(s) => Data::String(s.encode_utf16().collect()),
        Value::Array(items) => Data::Array(items.iter().map(data).collect::<Result<_, _>>()?),
        Value::Object(object) if entries_form(object).is_some() => {
            let entries = entries_form(object)
                .into_iter()
                .flatten()
                .map(|pair| match pair.as_array().map(Vec::as_slice) {
                    Some([k, v]) => Ok((units(k)?, data(v)?)),
                    _ => Err(type_error("an entry")),
                })
                .collect::<Result<Vec<_>, String>>()?;
            Data::object_from_entries(entries)
        }
        Value::Object(object) => match marker(object) {
            Some(("$undefined", _)) => Data::Undefined,
            Some(("$utf16", _)) => Data::String(units(value)?),
            Some(("$num", _)) => Data::Number(number(value)?),
            Some(("$bigint", digits)) => {
                Data::BigInt(digits.as_str().unwrap_or_default().encode_utf16().collect())
            }
            Some(("$date", Value::String(iso))) if iso != "Invalid" => {
                Data::String(iso.encode_utf16().collect())
            }
            Some(("$date", _)) => Data::Null,
            Some(("$map" | "$set" | "$regexp", _)) => Data::Object(Vec::new()),
            Some(("$bytes", Value::Array(bytes))) => Data::object_from_entries(
                bytes
                    .iter()
                    .enumerate()
                    .map(|(i, b)| Ok((i.to_string().encode_utf16().collect(), data(b)?)))
                    .collect::<Result<Vec<_>, String>>()?,
            ),
            Some(("$buffer", bytes)) => Data::object_from_entries([
                (
                    "type".encode_utf16().collect(),
                    Data::String("Buffer".encode_utf16().collect()),
                ),
                ("data".encode_utf16().collect(), data(bytes)?),
            ]),
            Some(("$object", Value::Object(inner))) => Data::object_from_entries(entries(inner)?),
            Some(_) => return Err(type_error("a bridged value")),
            None => Data::object_from_entries(entries(object)?),
        },
    })
}

/// A value back in the bridge's JSON form, converted with a heap stack (no recursion), so a deep
/// parsed record reaches the bridge.
fn value(data: &Data) -> Value {
    enum Frame<'a> {
        Array(std::slice::Iter<'a, Data>, Vec<Value>),
        Object(&'a [(Vec<u16>, Data)], usize, Vec<Value>),
    }
    let scalar = |data: &Data| -> Option<Value> {
        Some(match data {
            Data::Undefined => crate::js::undefined(),
            Data::Null => Value::Null,
            Data::Bool(b) => Value::Bool(*b),
            Data::Number(n) => crate::js::number(*n),
            Data::BigInt(digits) => {
                serde_json::json!({ "$bigint": String::from_utf16_lossy(digits) })
            }
            Data::String(s) => crate::js::utf16_string(s),
            Data::Array(_) | Data::Object(_) => return None,
        })
    };
    fn open(data: &Data) -> Frame<'_> {
        match data {
            Data::Array(items) => Frame::Array(items.iter(), Vec::with_capacity(items.len())),
            Data::Object(entries) => Frame::Object(entries, 0, Vec::with_capacity(entries.len())),
            // INFALLIBLE: `value` converts scalars itself and opens only arrays and objects.
            _ => unreachable!("scalars are converted directly"),
        }
    }
    if let Some(done) = scalar(data) {
        return done;
    }
    let mut stack = vec![open(data)];
    loop {
        // INFALLIBLE: the loop returns when the last frame is popped.
        let top = stack.last_mut().expect("a frame is open");
        let next = match top {
            Frame::Array(items, _) => items.next(),
            Frame::Object(entries, at, _) => {
                let next = entries.get(*at).map(|(_, v)| v);
                *at += 1;
                next
            }
        };
        let finished = match next {
            Some(child) => match scalar(child) {
                Some(done) => done,
                None => {
                    stack.push(open(child));
                    continue;
                }
            },
            // INFALLIBLE: `top` above is this frame.
            None => match stack.pop().expect("a frame is open") {
                Frame::Array(_, out) => Value::Array(out),
                Frame::Object(entries, _, out) => object(entries, out),
            },
        };
        match stack.last_mut() {
            Some(Frame::Array(_, out) | Frame::Object(_, _, out)) => out.push(finished),
            None => return finished,
        }
    }
}

/// The `{"$entries": [[key, value], ...]}` form storage-error.cjs gives an object whose keys a
/// JSON object key cannot hold (a lone surrogate), or whose only key is `$entries` itself.
fn entries_form(object: &Map<String, Value>) -> Option<&Vec<Value>> {
    match object.iter().next() {
        Some((key, Value::Array(pairs))) if object.len() == 1 && key == "$entries" => Some(pairs),
        _ => None,
    }
}

/// An object from its entries and their already converted values.
fn object(entries: &[(Vec<u16>, Data)], values: Vec<Value>) -> Value {
    let lone = |k: &Vec<u16>| String::from_utf16(k).is_err();
    let only_entries_key =
        entries.len() == 1 && entries[0].0 == "$entries".encode_utf16().collect::<Vec<_>>();
    if only_entries_key || entries.iter().any(|(k, _)| lone(k)) {
        let pairs: Vec<Value> = entries
            .iter()
            .zip(values)
            .map(|((k, _), v)| serde_json::json!([crate::js::utf16_string(k), v]))
            .collect();
        return serde_json::json!({ "$entries": pairs });
    }
    let plain: Map<String, Value> = entries
        .iter()
        .zip(values)
        .map(|((k, _), v)| (String::from_utf16_lossy(k), v))
        .collect();
    if marker(&plain).is_some() {
        serde_json::json!({ "$object": plain })
    } else {
        Value::Object(plain)
    }
}

fn map(pairs: Vec<Value>) -> Value {
    serde_json::json!({ "$map": pairs })
}

/// A `Map` argument (`{"$map": [[key, value], ...]}`) as its entries.
fn map_entries(value: &Value) -> Result<Vec<(&Value, &Value)>, String> {
    let pairs = value
        .get("$map")
        .and_then(Value::as_array)
        .ok_or_else(|| type_error("a Map"))?;
    pairs
        .iter()
        .map(|pair| match pair.as_array().map(Vec::as_slice) {
            Some([k, v]) => Ok((k, v)),
            _ => Err(type_error("a Map entry")),
        })
        .collect()
}

/// `TypeError` for reading `key` of `null` / `undefined`, as V8 words it.
fn read_of_nothing(value: &Value, key: &str) -> Option<String> {
    let nothing = if value.is_null() {
        "null"
    } else if crate::js::is_undefined(value) {
        "undefined"
    } else {
        return None;
    };
    Some(format!(
        "TypeError: Cannot read properties of {nothing} (reading '{key}')"
    ))
}

/// A named property of a bridged plain object (`undefined` for anything else: the argument
/// shapes here have no such keys on primitives or arrays).
fn property<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(object) if marker(object).is_none() => {
            object.get(key).filter(|v| !crate::js::is_undefined(v))
        }
        _ => None,
    }
}

fn unit_state(state: &Value) -> Result<UnitState, String> {
    if let Some(error) = read_of_nothing(state, "tables") {
        return Err(error);
    }
    let tables = state.get("tables").filter(|t| t.get("$map").is_some());
    let tables = tables.ok_or_else(|| match property(state, "tables") {
        Some(Value::Array(_) | Value::String(_)) => type_error("a Map of tables"),
        Some(Value::Object(o)) if marker(o).is_some() => type_error("a Map of tables"),
        _ => "TypeError: state.tables is not iterable".to_string(),
    })?;
    let tables = map_entries(tables)?
        .into_iter()
        .map(|(table, records)| {
            let records = map_entries(records)?
                .into_iter()
                .map(|(k, v)| Ok((units(k)?, data(v)?)))
                .collect::<Result<_, String>>()?;
            Ok((units(table)?, records))
        })
        .collect::<Result<_, String>>()?;
    Ok(UnitState {
        version: number(state.get("version").unwrap_or(&Value::Null))?,
        global: data(state.get("global").unwrap_or(&crate::js::undefined()))?,
        tables,
    })
}

/// UTF-16 text as a JSON string literal, lone surrogates as `\uXXXX` escapes.
fn json_units(units: &[u16]) -> String {
    let mut out = String::from("\"");
    for &unit in units {
        match unit {
            0x22 => out.push_str("\\\""),
            0x5c => out.push_str("\\\\"),
            0x20..=0x7e => out.push(char::from(unit as u8)),
            _ => out.push_str(&format!("\\u{unit:04x}")),
        }
    }
    out.push('"');
    out
}

/// A `StorageError` as `StorageError(<code>): <message as a JSON string>`, which
/// storage-error.cjs throws as its `StorageError`.
/// A `StorageError` as `StorageError(<code>): {"message": ..., "cause": ...}`, which
/// storage-error.cjs throws as the pinned `StorageError` (with a `SyntaxError` cause).
fn storage_error(error: StorageError) -> String {
    let cause = error
        .cause
        .as_deref()
        .map_or_else(|| "null".to_string(), json_units);
    format!(
        "StorageError({}): {{\"message\":{},\"cause\":{cause}}}",
        error.code.as_str(),
        json_units(&error.message)
    )
}

fn stringify_error(error: format::StringifyError) -> String {
    format!("TypeError: {}", error.0)
}

/// Port of `serialize` (`packages/storage/storage-json/src/format.ts:28`).
pub fn serialize(name: Value, state: Value) -> Result<Value, String> {
    let text = format::serialize(&units(&name)?, &unit_state(&state)?).map_err(stringify_error)?;
    Ok(crate::js::utf16_string(&text))
}

/// Port of `parse` (`packages/storage/storage-json/src/format.ts:47`). The descriptor's
/// fields are read as the original reads them: `name` and `version` as JavaScript values; a
/// `tables` or `compatibleVersions` that is not an array fails only where the original first
/// iterates or calls it.
pub fn parse(text: Value, descriptor: Value) -> Result<Value, String> {
    if let Some(error) = read_of_nothing(&descriptor, "name") {
        return Err(error);
    }
    let field = |key: &str| property(&descriptor, key);
    let numbers = |v: &Value| -> Option<Vec<f64>> {
        v.as_array()?.iter().map(crate::js::as_number).collect()
    };
    let names = |v: &Value| -> Option<Vec<Vec<u16>>> {
        v.as_array()?.iter().map(crate::js::string_units).collect()
    };
    let tables = field("tables").map(|t| names(t).ok_or(t));
    let compatible = field("compatibleVersions").map(|v| numbers(v).ok_or(v));
    let typed = UnitDescriptor {
        name: field("name").map_or(Ok(Data::Undefined), data)?,
        version: field("version").map_or(Ok(Data::Undefined), data)?,
        tables: match &tables {
            Some(Ok(tables)) => tables.clone(),
            _ => Vec::new(),
        },
        compatible_versions: match &compatible {
            Some(Ok(versions)) => Some(versions.clone()),
            _ => None,
        },
    };
    let state =
        format::parse(&units(&text)?, &typed).map_err(|error| match (&compatible, error.code) {
            (Some(Err(Value::Array(_) | Value::String(_))), StorageErrorCode::VersionMismatch) => {
                type_error("numeric compatibleVersions")
            }
            (Some(Err(_)), StorageErrorCode::VersionMismatch) => {
                "TypeError: descriptor.compatibleVersions?.includes is not a function".to_string()
            }
            _ => storage_error(error),
        })?;
    match &tables {
        None => return Err("TypeError: descriptor.tables is not iterable".to_string()),
        Some(Err(Value::Array(_) | Value::String(_))) => return Err(type_error("table names")),
        Some(Err(Value::Object(o))) if marker(o).is_some() => {
            return Err(type_error("table names"));
        }
        Some(Err(_)) => return Err("TypeError: descriptor.tables is not iterable".to_string()),
        Some(Ok(_)) => {}
    }
    let tables = state
        .tables
        .iter()
        .map(|(table, records)| {
            let records = records
                .iter()
                .map(|(k, v)| serde_json::json!([crate::js::utf16_string(k), value(v)]))
                .collect();
            serde_json::json!([crate::js::utf16_string(table), map(records)])
        })
        .collect();
    Ok(serde_json::json!({
        "version": crate::js::number(state.version),
        "global": value(&state.global),
        "tables": map(tables),
    }))
}

/// Port of `serializeRecord` (`packages/storage/storage-json/src/format.ts:100`).
pub fn serialize_record(version: f64, record: Value) -> Result<Value, String> {
    let text = format::serialize_record(version, &data(&record)?).map_err(stringify_error)?;
    Ok(crate::js::utf16_string(&text))
}

/// Port of `parseRecord` (`packages/storage/storage-json/src/format.ts:117`).
pub fn parse_record(text: Value, versions: Vec<f64>) -> Result<Value, String> {
    Ok(value(&format::parse_record(&units(&text)?, &versions)))
}
