//! Compare the two released V4 message owners in isolation and through the JSONL reader.
#[path = "support/v4_jsonl.rs"]
mod v4_jsonl;
use ported_runtime::{
    error_classes::NativeError,
    session_files::Encoding,
    session_generation::message_owners::{
        assert_developer_data, assert_message_sources, assert_source_row_admission,
    },
    session_history::Window,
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
    accepted: bool,
    next: Option<String>,
}
#[derive(Serialize)]
struct Failure {
    name: WireText,
    message: WireText,
}
#[derive(Serialize)]
struct Outcome {
    developer: Option<Failure>,
    source: Option<Failure>,
    logical: Option<Failure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stored: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    accepted: Option<Value>,
}
fn failure(r: Result<(), NativeError>) -> Option<Failure> {
    r.err().map(|e| Failure {
        name: e.name(),
        message: e.message,
    })
}
fn run(c: Case) -> Outcome {
    let doc = c
        .raw
        .as_deref()
        .map(|s| serde_json::from_str::<WireJson>(s).unwrap());
    let row = doc.as_ref().map(WireJson::root);
    let stored = c.stored.then(|| {
        let gap = r#"{"type":"extension/fixture","seq":9,"time":1,"data":{},"ignorable":true}"#;
        match v4_jsonl::read_rows(
            &format!("{gap}\n{}", c.raw.as_deref().unwrap()),
            Encoding::Plain,
        ) {
            Ok(s) => {
                assert_eq!(s.page(&Window::default()).unwrap().cursor, -1);
                Value::Null
            }
            Err(e) => Value::String(e),
        }
    });
    let accepted = c.accepted.then(|| {
        let mut raw = c.raw.unwrap();
        if let Some(next) = c.next {
            raw.push('\n');
            raw.push_str(&next);
        }
        v4_jsonl::read_rows(&raw, Encoding::Plain)
            .err()
            .map_or(Value::Null, Value::String)
    });
    Outcome {
        developer: failure(assert_developer_data(row)),
        source: failure(assert_source_row_admission(row)),
        logical: failure(assert_message_sources(row)),
        stored,
        accepted,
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
