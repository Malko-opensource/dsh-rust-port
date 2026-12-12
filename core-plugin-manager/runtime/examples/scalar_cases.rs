use ported_runtime::{scalar_ops, scalar_pattern};
use serde::Deserialize;
use serde_json::Value;
use std::io;

#[path = "../src/scalar_functions/mod.rs"]
mod scalar_functions;

#[derive(Deserialize)]
struct Case {
    module: String,
    item: String,
    args: Vec<Value>,
}

fn bits(value: f64) -> String {
    if value.is_nan() { "nan".into() } else { format!("{:016x}", value.to_bits()) }
}

fn number(input: &Value) -> Result<f64, String> {
    let text = input.as_str().ok_or("expected floating-point bits")?;
    if text == "nan" { return Ok(f64::NAN); }
    u64::from_str_radix(text,16).map(f64::from_bits).map_err(|e|e.to_string())
}

fn text(input: &Value) -> Result<Vec<u16>, String> {
    input.as_array().ok_or("expected UTF-16 units")?.iter().map(|u|
        u.as_u64().and_then(|n|u16::try_from(n).ok()).ok_or_else(||"invalid UTF-16 unit".to_string())
    ).collect()
}

fn flag(input: &Value) -> Result<bool, String> {
    input.as_bool().ok_or_else(||"expected boolean".into())
}

include!("scalar_cases/dispatch.rs");

fn main() -> Result<(), String> {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).map_err(|e|e.to_string())?;
    let results: Vec<Value> = cases.iter().map(evaluate).collect::<Result<_,_>>()?;
    serde_json::to_writer(io::stdout().lock(), &results).map_err(|e|e.to_string())
}
