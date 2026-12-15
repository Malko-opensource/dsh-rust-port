use ported_runtime::native_json_schema::{lookup, speech};
use serde::Deserialize;
use serde_json::value::{to_raw_value, RawValue};

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Case {
    Schema {
        path: String,
        binding: String,
        input: String,
    },
    Recognition {
        status: u16,
        bytes: Vec<u8>,
    },
    Synthesis {
        bytes: Vec<u8>,
    },
}

fn main() {
    let cases: Vec<Case> = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    let result: Vec<_> = cases
        .into_iter()
        .map(|case| match case {
            Case::Recognition { status, bytes } => {
                to_raw_value(&speech::classify_recognition(status, &bytes)).unwrap()
            }
            Case::Synthesis { bytes } => {
                to_raw_value(&speech::synthesis_error_message(&bytes)).unwrap()
            }
            Case::Schema {
                path,
                binding,
                input,
            } => {
                let schema = lookup(&path, &binding).expect("catalog schema");
                let raw: Box<RawValue> = serde_json::from_str(&input).unwrap();
                match schema.parse(&raw) {
                    Some(output) => RawValue::from_string(format!(
                        r#"{{"success":true,"data":{}}}"#,
                        output.get()
                    ))
                    .unwrap(),
                    None => RawValue::from_string(r#"{"success":false}"#.into()).unwrap(),
                }
            }
        })
        .collect();
    serde_json::to_writer(std::io::stdout().lock(), &result).unwrap();
}
