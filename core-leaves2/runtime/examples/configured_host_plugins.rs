use ported_runtime::plugin_config::configured_host;
use serde_json::{json, Value};

fn main() {
    let cases: Vec<Value> = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    let outputs: Vec<_> = cases
        .iter()
        .map(|case| {
            let id = case["specifier"].as_str().unwrap();
            let plugin = configured_host(id).expect("verified package root");
            match plugin.activate(case.get("input")) {
                Ok(Some(value)) => json!({"value": value}),
                Ok(None) => json!({"missing": true}),
                Err(message) => json!({"error": message}),
            }
        })
        .collect();
    serde_json::to_writer(std::io::stdout().lock(), &outputs).unwrap();
}
