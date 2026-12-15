use ported_runtime::profile_compatibility::{evaluate, warning, Exemptions};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
struct Input {
    manifest: Value,
    exemptions: Exemptions,
    runtime: Value,
}

fn main() {
    let cases: Vec<Input> = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    let results = cases
        .iter()
        .map(|c| match evaluate(&c.manifest, &c.exemptions, &c.runtime) {
            Ok(Some(issue)) => json!({"warning":warning(&issue),"issue":issue}),
            Ok(None) => json!({"issue":null}),
            Err(error) => json!({"error":error}),
        })
        .collect::<Vec<_>>();
    serde_json::to_writer(std::io::stdout().lock(), &results).unwrap();
}
