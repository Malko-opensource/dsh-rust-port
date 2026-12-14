//! fs-patch's own cases: every input of the original parse.spec.ts and
//! apply.spec.ts, plus CR-around-heredoc inputs, with the results the
//! original `parsePatch`/`applyHunks` return under Node (recorded by
//! dsh-rust-port-checks/core-fs/node/fs-patch-cases.mts into cases.json;
//! `{{S32000}}` stands for 32,000 spaces).
use super::*;
use serde_json::Value;

const CASES: &str = include_str!("cases.json");

fn units(text: &str) -> Vec<u16> {
    text.replace("{{S32000}}", &" ".repeat(32_000)).encode_utf16().collect()
}

/// `JSON.stringify` writes integral numbers without a fraction; the shared
/// `WireNumber` serializes as `f64`, so compare through JavaScript's view.
fn js(value: Value) -> Value {
    match value {
        Value::Number(number) if number.is_f64() => {
            let float = number.as_f64().unwrap();
            if float.fract() == 0.0 && float.abs() <= 9_007_199_254_740_991.0 { Value::from(float as i64) } else { Value::Number(number) }
        }
        Value::String(text) => Value::String(text.replace(&" ".repeat(32_000), "{{S32000}}")),
        Value::Array(items) => Value::Array(items.into_iter().map(js).collect()),
        Value::Object(map) => Value::Object(map.into_iter().map(|(key, item)| (key, js(item))).collect()),
        other => other,
    }
}

fn cases() -> Value {
    serde_json::from_str(CASES).unwrap()
}

#[test]
fn parse_follows_the_original() {
    let cases = cases();
    let parses = cases["parses"].as_array().unwrap();
    assert_eq!(parses.len(), 69);
    for case in parses {
        let input = case["input"].as_str().unwrap();
        match parse_patch(&units(input)) {
            Ok(operations) => {
                assert!(case.get("error").is_none(), "{input:?} parsed but the original rejects it: {}", case["error"]);
                assert_eq!(js(serde_json::to_value(&operations).unwrap()), case["ok"], "{input:?}");
            }
            Err(error) => {
                assert_eq!(Some(error.line_number as u64), case["lineNumber"].as_u64(), "{input:?}");
                assert_eq!(String::from_utf16(&error.message().0).unwrap(), case["error"].as_str().unwrap_or("<parsed>"), "{input:?}");
            }
        }
    }
}

#[test]
fn apply_follows_the_original() {
    let cases = cases();
    let applies = cases["applies"].as_array().unwrap();
    assert_eq!(applies.len(), 112);
    for case in applies {
        let before = case["before"].as_str().unwrap();
        let body: Vec<&str> = case["body"].as_array().unwrap().iter().map(|line| line.as_str().unwrap()).collect();
        let text = ["*** Begin Patch", "*** Update File: a"].into_iter().chain(body.iter().copied()).chain(["*** End Patch"]).collect::<Vec<_>>().join("\n");
        let hunks = match parse_patch(&units(&text)).unwrap().remove(0) {
            PatchOperation::V2(update) => update.f_hunks,
            _ => unreachable!("an update"),
        };
        let recorded = serde_json::to_value(&hunks).unwrap();
        let result = apply_hunks(&units(before), &hunks);
        assert_eq!(js(serde_json::to_value(&result).unwrap()), case["result"], "{before:?} {body:?}");
        // The hunks are not mutated.
        assert_eq!(serde_json::to_value(&hunks).unwrap(), recorded);
    }
    for case in cases["empty"].as_array().unwrap() {
        let before = case["before"].as_str().unwrap();
        assert_eq!(js(serde_json::to_value(apply_hunks(&units(before), &[])).unwrap()), case["result"], "{before:?}");
    }
}
