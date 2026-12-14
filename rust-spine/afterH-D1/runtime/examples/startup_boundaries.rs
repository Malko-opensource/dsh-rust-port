use ported_runtime::desktop_backend::error::{BackendFailure, Observation};
use serde::Deserialize;
use std::io::{stdin, BufReader};

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Stage {
    Prepare,
    Mount,
}

#[derive(Deserialize)]
struct Case {
    stage: Stage,
    root: usize,
    values: Vec<Observation>,
}

fn main() {
    let cases: Vec<Case> = serde_json::from_reader(BufReader::new(stdin().lock())).unwrap();
    let output = cases
        .into_iter()
        .map(|case| {
            let cause = BackendFailure::from_observations(case.values, case.root).unwrap();
            let failure = match case.stage {
                Stage::Prepare => BackendFailure::boot_preparation_failure("dsh", cause),
                Stage::Mount => BackendFailure::boot_plugin_failure("dsh", cause),
            };
            failure.desktop_message()
        })
        .collect::<Vec<_>>();
    println!("{}", serde_json::to_string(&output).unwrap());
}
