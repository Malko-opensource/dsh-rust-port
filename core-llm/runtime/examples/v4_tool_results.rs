//! Compare both released validators and the read-only JSONL recovery boundary.
#[path = "support/v4_stored_row.rs"]
mod v4_stored_row;
use ported_runtime::{
    error_classes::NativeError,
    session_generation::tool_results::{assert_fork_result, assert_tool_result_message},
    wire::WireText,
    wire_json::WireJson,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io;

#[derive(Deserialize)]
struct Case {
    raw: Option<String>,
    stored: bool,
}

#[derive(Serialize)]
struct ErrorView {
    name: WireText,
    message: WireText,
}
#[derive(Serialize)]
struct Answer {
    message: Option<ErrorView>,
    fork: Option<ErrorView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stored: Option<Value>,
}
fn outcome(result: Result<(), NativeError>) -> Option<ErrorView> {
    result.err().map(|e| ErrorView {
        name: e.name(),
        message: e.message,
    })
}
fn run(case: Case) -> Answer {
    let doc: Option<WireJson> = case
        .raw
        .as_deref()
        .map(|raw| serde_json::from_str(raw).unwrap());
    let row = doc.as_ref().map(WireJson::root);
    Answer {
        message: outcome(assert_tool_result_message(row)),
        fork: outcome(assert_fork_result(row)),
        stored: case
            .stored
            .then(|| v4_stored_row::after_recoverable_gap(case.raw.as_deref().unwrap())),
    }
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    serde_json::to_writer(
        io::stdout().lock(),
        &cases.into_iter().map(run).collect::<Vec<_>>(),
    )
    .unwrap();
}
