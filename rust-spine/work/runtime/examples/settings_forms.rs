use ported_runtime::settings_form::{self, Edit};
use serde_json::{json, Value};
use std::io;

fn main() {
    let requests: Vec<Value> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let results: Vec<_> = requests
        .iter()
        .map(|r| {
            let s = &r["schema"];
            match r["action"].as_str().unwrap() {
                "redact" => serde_json::to_value(settings_form::redact(s, r.get("value"))).unwrap(),
                "form" => json!({"value":settings_form::volatile_form(s)}),
                action => {
                    let ops;
                    let edit = match action {
                        "update" => Edit::Update(&r["change"]),
                        "replace" => Edit::Replace(&r["change"]),
                        "mutate" => {
                            ops = serde_json::from_value::<Vec<settings_form::PathOp>>(
                                r["change"].clone(),
                            )
                            .unwrap();
                            Edit::Mutate(&ops)
                        }
                        _ => panic!("unknown settings comparison operation"),
                    };
                    match settings_form::edit(s, "sample", &r["raw"], &r["base"], edit) {
                        Ok(result) => json!({"value":result}),
                        Err(error) => json!({"error":error}),
                    }
                }
            }
        })
        .collect();
    serde_json::to_writer(io::stdout().lock(), &results).unwrap();
}
