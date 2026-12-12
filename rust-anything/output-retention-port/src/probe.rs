//! `ItemRetainer<T>` (generic) and `formatRetentionNotice` (takes a function) stay in JavaScript
//! in the bridge. These probes run the product versions; `items-notice-check.mjs` runs the
//! original on the same inputs and compares.

use crate::port::leaf::output_retention as retention;
use napi_derive::napi;
use serde_json::Value;

fn omitted_json(omitted: retention::Omitted) -> Value {
    match omitted {
        retention::Omitted::None => serde_json::json!({ "kind": "none" }),
        retention::Omitted::Exact(count) => serde_json::json!({ "kind": "exact", "count": count }),
        retention::Omitted::Unknown => serde_json::json!({ "kind": "unknown" }),
    }
}

/// Runs `new ItemRetainer({ kind: 'head', maxItems })` and a script of `["push", item]` /
/// `["finish"]` steps; returns each step's result as JSON (`{"error": message}` when the
/// constructor throws). Items are JSON values.
#[napi]
pub fn item_retainer_probe(max_items: f64, steps: String) -> napi::Result<String> {
    let steps: Vec<Value> =
        serde_json::from_str(&steps).map_err(|e| napi::Error::from_reason(e.to_string()))?;
    let mut retainer = match retention::ItemRetainer::<Value>::new(max_items) {
        Ok(retainer) => retainer,
        Err(message) => return Ok(serde_json::json!({ "error": message }).to_string()),
    };
    let mut out = Vec::new();
    for step in steps {
        if step.get(0).and_then(Value::as_str) == Some("push") {
            let decision = retainer.push(step.get(1).cloned().unwrap_or(Value::Null));
            out.push(serde_json::json!({ "kept": decision.kept, "truncated": decision.truncated }));
        } else {
            let done = retainer.finish();
            out.push(serde_json::json!({
                "items": done.items,
                "truncated": done.truncated,
                "seen": done.seen,
                "kept": done.kept,
                "omitted": omitted_json(done.omitted),
            }));
        }
    }
    Ok(Value::Array(out).to_string())
}

/// `formatRetentionNotice(notice, recovery)` for a notice given as JSON text (its `omitted` is
/// `none`, `unknown` or `exact` with a finite count). `recovery` is the text the callback returns;
/// absent, it is `"R(" + JSON.stringify(notice) + ")"`, which shows the argument the original
/// passes to the callback.
#[napi]
pub fn format_retention_notice_probe(
    notice: String,
    recovery: Option<String>,
) -> napi::Result<String> {
    let parsed: Value =
        serde_json::from_str(&notice).map_err(|e| napi::Error::from_reason(e.to_string()))?;
    let omitted = &parsed["omitted"];
    let omitted = match omitted["kind"].as_str() {
        Some("exact") => retention::Omitted::Exact(omitted["count"].as_f64().unwrap_or(f64::NAN)),
        Some("unknown") => retention::Omitted::Unknown,
        _ => retention::Omitted::None,
    };
    let unit = parsed["unit"].as_str().unwrap_or_default();
    let clause = retention::describe_omitted(omitted, unit);
    let recovery = recovery.unwrap_or_else(|| format!("R({notice})"));
    Ok(retention::format_retention_notice(&clause, &recovery))
}
