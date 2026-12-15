#[path = "v4_jsonl.rs"]
mod v4_jsonl;
use ported_runtime::{session_files::Encoding, session_history::Window};
use serde_json::Value;

pub fn after_recoverable_gap(sample: &str) -> Value {
    let gap = r#"{"type":"extension/fixture","seq":9,"time":1,"data":{},"ignorable":true}"#;
    match v4_jsonl::read_rows(&format!("{gap}\n{sample}"), Encoding::Plain) {
        Ok(snapshot) => {
            assert_eq!(snapshot.page(&Window::default()).unwrap().cursor, -1);
            Value::Null
        }
        Err(message) => Value::String(message),
    }
}
