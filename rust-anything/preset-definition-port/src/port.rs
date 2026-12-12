//! Adapter from the recorded JS values to the product module
//! `runtime/src/leaf_modules/preset_definition.rs`, used only by this comparison.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/preset_definition.rs"]
    pub mod preset_definition;
}

use serde_json::{Map, Value};

/// Recorded JS values as the parsed YAML the product reads: `undefined` as `null`, numbers and
/// bigints as numbers, lone-surrogate strings as (non-empty) strings, other objects
/// (`Map`, `Date`, bytes, ...) as maps without a `name`, escaped plain objects unwrapped.
fn plain(value: Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.into_iter().map(plain).collect()),
        Value::Object(mut o) => {
            if o.len() == 1 {
                let key = o.keys().next().cloned().unwrap_or_default();
                match key.as_str() {
                    "$undefined" => return Value::Null,
                    "$num" | "$bigint" => return Value::from(0),
                    "$utf16" => return Value::String("\u{fffd}".into()),
                    "$object" => {
                        if let Some(Value::Object(inner)) = o.remove("$object") {
                            return Value::Object(
                                inner.into_iter().map(|(k, v)| (k, plain(v))).collect(),
                            );
                        }
                        return Value::Object(Map::new());
                    }
                    "$bytes" | "$buffer" | "$map" | "$set" | "$date" | "$regexp" => {
                        return Value::Object(Map::new());
                    }
                    _ => {}
                }
            }
            Value::Object(o.into_iter().map(|(k, v)| (k, plain(v))).collect())
        }
        other => other,
    }
}

/// Port of `entryListProblem` (`packages/preset/agent-preset-registry/src/definition.ts`).
pub fn entry_list_problem(rows: Value, at: Option<String>) -> Result<Option<String>, String> {
    let rows = plain(rows);
    Ok(leaf::preset_definition::entry_list_problem(
        &rows,
        at.as_deref().unwrap_or(""),
    ))
}
