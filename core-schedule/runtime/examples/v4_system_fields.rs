//! Windows differential runner for the released field guard and current JSONL admission.
#[path = "support/v4_stored_row.rs"]
mod v4_stored_row;
use ported_runtime::{
    session_generation::system_message_fields::assert_system_message_fields, wire_json::WireJson,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io;
#[derive(Deserialize)]
struct Case {
    raw: Option<String>,
    stored: bool,
}

fn run(case: Case) -> Value {
    let doc: Option<WireJson> = case
        .raw
        .as_ref()
        .map(|raw| serde_json::from_str(raw).unwrap());
    let error = assert_system_message_fields(doc.as_ref().map(WireJson::root))
        .err()
        .map(|e| json!({"name":e.name(),"message":e.message}));
    let mut result = json!({"direct":error});
    if case.stored {
        let stored = v4_stored_row::after_recoverable_gap(case.raw.as_deref().unwrap());
        result["stored"] = stored;
    }
    result
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    serde_json::to_writer(
        io::stdout().lock(),
        &cases.into_iter().map(run).collect::<Vec<_>>(),
    )
    .unwrap();
}
