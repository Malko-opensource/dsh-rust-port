use ported_runtime::error_classes::NativeError;
use ported_runtime::session_format_json as format;
use ported_runtime::wire::WireText;
use ported_runtime::wire_json::WireJson;
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Deserialize)]
struct Case {
    op: String,
    raw: String,
    other: Option<String>,
    label: Option<WireText>,
}

#[derive(Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
enum Outcome {
    Number(i64),
    Boolean(bool),
    Document(String),
    Error { name: WireText, message: WireText },
}

fn document(value: WireJson) -> Outcome {
    Outcome::Document(serde_json::to_string(&value).unwrap())
}

fn evaluate(case: Case) -> Result<Outcome, NativeError> {
    let value: WireJson = serde_json::from_str(&case.raw).unwrap();
    let root = value.root();
    let label = case.label.as_ref().map(|text| text.0.as_slice());
    let count_label = label.unwrap_or_default();
    Ok(match case.op.as_str() {
        "count" => Outcome::Number(format::count(Some(root), count_label)? as i64),
        "signed" => Outcome::Number(format::safe_integer(Some(root), count_label)?),
        "version" => Outcome::Number(format::version(Some(root), label)? as i64),
        "inspect" => Outcome::Number(format::inspect_version(root)? as i64),
        "object" => Outcome::Boolean(format::is_object(root)),
        "valid" => Outcome::Boolean(value.is_lossless()),
        "snapshot" => document(format::snapshot(&value, label)?),
        "header" => document(format::snapshot_header(&value, label)?),
        "equal" => {
            let other = serde_json::from_str(case.other.as_ref().unwrap()).unwrap();
            Outcome::Boolean(value.deep_equal(&other))
        }
        _ => panic!("unknown fixture operation"),
    })
}

fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let output: Vec<_> = cases
        .into_iter()
        .map(|case| {
            evaluate(case).unwrap_or_else(|error| Outcome::Error {
                name: error.name(),
                message: error.message,
            })
        })
        .collect();
    serde_json::to_writer(io::stdout().lock(), &output).unwrap();
}
