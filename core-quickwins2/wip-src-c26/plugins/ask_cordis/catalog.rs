//! `queryServiceApi` and `queryEventApi` (packages/extensions/
//! cordis-host-runner/src/api-catalog.ts) over the generated Service, Event
//! and type catalogs (`literal_initializers::port_api_catalog_41a1ed3b601d`).
use crate::data_values::Value as DataValue;
use crate::literal_initializers::port_api_catalog_41a1ed3b601d as generated;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::sync::LazyLock;

/// A catalog literal as JSON (numbers as JavaScript prints them: integral
/// values without a fraction).
fn to_json(value: &DataValue) -> Value {
    match value {
        DataValue::Null => Value::Null,
        DataValue::Bool(flag) => Value::Bool(*flag),
        DataValue::Number(number) => {
            if number.fract() == 0.0 && number.abs() < 9_007_199_254_740_992.0 {
                json!(*number as i64)
            } else {
                serde_json::Number::from_f64(*number).map_or(Value::Null, Value::Number)
            }
        }
        DataValue::Text(units) => Value::String(String::from_utf16_lossy(units)),
        DataValue::Array(items) => Value::Array(items.borrow().iter().map(to_json).collect()),
        DataValue::Object(object) => {
            let object = object.borrow();
            let mut out = Map::new();
            for key in object.own_keys() {
                if let Some(entry) = object.get(key) {
                    out.insert(String::from_utf16_lossy(key), to_json(entry));
                }
            }
            Value::Object(out)
        }
    }
}

fn entries(value: DataValue) -> Vec<Value> {
    match to_json(&value) {
        Value::Array(items) => items,
        _ => Vec::new(),
    }
}

/// `SERVICE_API`: every harness `ctx.<key>` Service, sorted by key.
pub static SERVICE_API: LazyLock<Vec<Value>> = LazyLock::new(|| entries(generated::init_SERVICE_API()));
/// `EVENT_API`: every harness Event.
pub static EVENT_API: LazyLock<Vec<Value>> = LazyLock::new(|| entries(generated::init_EVENT_API()));

/// `TYPE_API` with each name's `\bName\b` pattern.
static TYPE_API: LazyLock<Vec<(Regex, Value)>> = LazyLock::new(|| {
    entries(generated::init_TYPE_API())
        .into_iter()
        .filter_map(|entry| {
            let name = entry["name"].as_str()?.to_owned();
            // JavaScript `\b` is the ASCII word boundary.
            let pattern = Regex::new(&format!(r"(?-u:\b){}(?-u:\b)", regex::escape(&name))).ok()?;
            Some((pattern, entry))
        })
        .collect()
});

/// `HOST_EVENTS`: the Event catalog without the `cordis/` Client-routing events.
pub static HOST_EVENTS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    EVENT_API.iter().filter(|event| !event["name"].as_str().unwrap_or_default().starts_with("cordis/")).cloned().collect()
});

/// `referencedTypeClosure(seeds)`: the type declarations the seeds name,
/// transitively, in catalog order.
fn referenced_type_closure(seeds: Vec<String>) -> Vec<Value> {
    let mut included = vec![false; TYPE_API.len()];
    let mut frontier = seeds;
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for (index, (pattern, entry)) in TYPE_API.iter().enumerate() {
            if included[index] || !frontier.iter().any(|text| pattern.is_match(text)) {
                continue;
            }
            included[index] = true;
            next.push(entry["declaration"].as_str().unwrap_or_default().to_owned());
        }
        frontier = next;
    }
    TYPE_API.iter().zip(included).filter(|(_, included)| *included).map(|((_, entry), _)| entry.clone()).collect()
}

static IDENTIFIER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z_$][A-Za-z0-9_$]*$").unwrap());

/// `contextProperty(key)`.
fn context_property(key: &str) -> String {
    if IDENTIFIER.is_match(key) {
        format!("ctx.{key}")
    } else {
        format!("ctx[{}]", Value::String(key.into()))
    }
}

/// `queryServiceApi(key)`: the compact directory, or one exact Service
/// contract with its referenced type declarations.
pub fn query_service_api(key: Option<&str>) -> Result<Value, String> {
    let Some(key) = key else {
        let services: Vec<Value> = SERVICE_API
            .iter()
            .map(|service| {
                let methods: Vec<Value> = service["methods"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|method| json!({ "signature": method["signature"] }))
                    .collect();
                json!({ "key": service["key"], "description": service["summary"], "methods": methods })
            })
            .collect();
        return Ok(json!({ "mode": "catalog", "services": services }));
    };
    let service = SERVICE_API
        .iter()
        .find(|candidate| candidate["key"] == key)
        .ok_or_else(|| format!("no catalogued Service named {}", Value::String(key.into())))?;
    let signatures = service["methods"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|method| method["signature"].as_str().unwrap_or_default().to_owned())
        .collect();
    Ok(json!({
        "mode": "service",
        "service": {
            "key": service["key"],
            "description": service["description"],
            "access": {
                "optional": { "expression": format!("ctx.get({})", Value::String(key.into())), "requiresUndefinedCheck": true },
                "hardDependency": { "inject": [key], "expression": context_property(key) }
            },
            "methods": service["methods"]
        },
        "referencedTypes": referenced_type_closure(signatures)
    }))
}

/// `queryEventApi(name, events)`.
pub fn query_event_api(name: Option<&str>, events: &[Value]) -> Result<Value, String> {
    let Some(name) = name else {
        let events: Vec<Value> = events
            .iter()
            .map(|event| {
                json!({
                    "name": event["name"],
                    "description": event["summary"],
                    "mode": event["mode"],
                    "signature": event["signature"]
                })
            })
            .collect();
        return Ok(json!({ "mode": "catalog", "events": events }));
    };
    let event = events
        .iter()
        .find(|candidate| candidate["name"] == name)
        .ok_or_else(|| format!("no catalogued Event named {}", Value::String(name.into())))?;
    Ok(json!({
        "mode": "event",
        "event": {
            "name": event["name"],
            "description": event["description"],
            "mode": event["mode"],
            "signature": event["signature"],
            "parameters": event["parameters"]
        },
        "referencedTypes": referenced_type_closure(vec![event["signature"].as_str().unwrap_or_default().to_owned()])
    }))
}
