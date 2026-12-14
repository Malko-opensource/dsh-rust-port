use ported_runtime::data_values::{Modules, Value};
use serde_json::{json, Value as Json};
use std::{collections::HashMap, io, rc::Rc};

#[path = "compare_exports/brands.rs"]
mod brands;
#[path = "compare_exports/contracts.rs"]
mod contracts;
#[path = "compare_exports/initializers.rs"]
mod initializers;

fn snapshot(v: &Value, seen: &mut HashMap<usize, usize>) -> Json {
    match v {
        Value::Null => Json::Null,
        Value::Bool(x) => json!(x),
        Value::Text(x) => json!({ "text": x }),
        Value::Number(x) => {
            json!({ "number": if x.is_nan() { "nan".into() } else { format!("{:016x}", x.to_bits()) } })
        }
        Value::Object(_) | Value::Array(_) => {
            let identity = match v {
                Value::Object(x) => Rc::as_ptr(x) as usize,
                Value::Array(x) => Rc::as_ptr(x) as usize,
                _ => unreachable!(),
            };
            if let Some(id) = seen.get(&identity) {
                return json!({ "ref": id });
            }
            seen.insert(identity, seen.len());
            match v {
                Value::Object(x) => {
                    let obj = x.borrow();
                    let pairs: Vec<_> = obj
                        .own_keys()
                        .into_iter()
                        .map(|k| json!([k, snapshot(obj.get(k).unwrap(), seen)]))
                        .collect();
                    json!({ "object": pairs })
                }
                Value::Array(x) => {
                    json!({ "array": x.borrow().iter().map(|i| snapshot(i, seen)).collect::<Vec<_>>() })
                }
                _ => unreachable!(),
            }
        }
    }
}

fn main() {
    let paths: Vec<String> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let mut result = serde_json::Map::new();
    let mut modules = Modules::default();
    for path in paths {
        let exports = modules.load(&path).unwrap();
        let mut keys: Vec<_> = exports.keys().copied().collect();
        keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        let mut seen = HashMap::new();
        let values: Vec<_> = keys
            .into_iter()
            .map(|key| json!([key, snapshot(&exports[key], &mut seen)]))
            .collect();
        result.insert(path, json!(values));
    }
    println!(
        "{}",
        json!({ "data": result, "contracts": contracts::inspect(), "brandFactories": brands::inspect(), "initializers": initializers::inspect() })
    );
}
