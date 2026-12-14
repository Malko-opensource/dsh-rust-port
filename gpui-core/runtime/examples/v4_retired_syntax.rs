//! Compare the pinned V4 retirement guard directly and after a recoverable JSONL gap.
#[path = "support/v4_jsonl.rs"]
mod v4_jsonl;
use ported_runtime::{
    session_files::Encoding, session_generation::retired_syntax::assert_retired_syntax,
    session_history::Window, wire::WireText, wire_json::WireJson,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[derive(Deserialize)]
struct Case {
    raw: Option<String>,
    stored: bool,
}
#[derive(Serialize)]
struct Failure {
    name: WireText,
    message: WireText,
}
#[derive(Serialize)]
struct Outcome {
    direct: Option<Failure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stored: Option<Value>,
}
fn run(c: Case) -> Outcome {
    let parsed = c.raw.as_deref().map(|r| serde_json::from_str::<WireJson>(r).unwrap());
    let direct = assert_retired_syntax(parsed.as_ref().map(WireJson::root)).err().map(|e| Failure {
        name: e.name(), message: e.message,
    });
    let stored = c.stored.then(|| {
        let gap = r#"{"seq":9,"type":"extension/fixture","ignorable":true,"time":0,"data":{}}"#;
        match v4_jsonl::read_rows(&format!("{gap}\n{}", c.raw.unwrap()), Encoding::Plain) {
            Err(e) => Value::String(e),
            Ok(s) => {
                assert_eq!(s.page(&Window::default()).unwrap().cursor, -1);
                Value::Null
            }
        }
    });
    Outcome { direct, stored }
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    serde_json::to_writer(std::io::stdout().lock(), &cases.into_iter().map(run).collect::<Vec<_>>()).unwrap();
}
