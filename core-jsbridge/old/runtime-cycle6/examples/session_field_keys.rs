//! Windows source comparison for Session readback and V3 message-extension ownership.
#[path = "support/v4_jsonl.rs"]
mod v4_jsonl;
use ported_runtime::{
    session_files::Encoding, session_generation::convert_v3_rows, session_history::Window,
};
use serde::Deserialize;
use serde_json::value::RawValue;
use std::io;

#[derive(Deserialize)]
struct Case {
    kind: String,
    raw: String,
    reject: bool,
}
#[derive(Deserialize)]
struct Record {
    event: Box<RawValue>,
}
fn run(case: Case) -> Result<String, String> {
    if case.kind == "lift" {
        let output = convert_v3_rows(&v4_jsonl::fixture_header(3), Some(0), &[case.raw], &[])?;
        return Ok(format!("[{}]", output.events.join(",")));
    }
    let encoding = match case.kind.as_str() {
        "plain" => Encoding::Plain,
        "zstd" => Encoding::Zstd,
        _ => return Err("unrecognized fixture mode".into()),
    };
    let snapshot = v4_jsonl::read_rows(&case.raw, encoding)?;
    let page = snapshot.page(&Window::default())?;
    assert_eq!(page.cursor, if case.reject { -1 } else { 0 });
    let rows = serde_json::to_string(&page.records).map_err(|e| e.to_string())?;
    let records: Vec<Record> = serde_json::from_str(&rows).map_err(|e| e.to_string())?;
    serde_json::to_string(&records.into_iter().map(|r| r.event).collect::<Vec<_>>())
        .map_err(|e| e.to_string())
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let output = cases
        .into_iter()
        .map(run)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    serde_json::to_writer(io::stdout().lock(), &output).unwrap();
}
