use ported_runtime::package_resources::plugin_meta;
use serde_json::{Map, Value};
use std::io;

fn main() {
    let requests: Vec<String> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let metadata: Map<String, Value> = requests
        .into_iter()
        .map(|specifier| {
            let value = plugin_meta(&specifier).unwrap_or(Value::Null);
            (specifier, value)
        })
        .collect();
    println!("{}", Value::Object(metadata));
}
