use ported_runtime::plugin_config;
use serde_json::{json, Value};
use std::io;

fn main() {
    let cases: Vec<Value> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let outputs: Vec<_> = cases
        .iter()
        .map(|c| {
            let owner = c["owner"].as_str().unwrap();
            let path = c["path"].as_str().unwrap();
            let result = if c["synced"] == true {
                plugin_config::desktop_synced(path, c.get("input"))
            } else {
                plugin_config::resolve(path, owner, c.get("input"))
            };
            match result {
                Ok(Some(value)) => json!({"value":value}),
                Ok(None) => json!({"missing":true}),
                Err(error) => json!({"error":error}),
            }
        })
        .collect();
    serde_json::to_writer(io::stdout().lock(), &outputs).unwrap();
}
