use ported_runtime::operation_history::{JournalLimits, OperationJournal};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs,
    io::{stdin, BufReader},
    path::PathBuf,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Scenario {
    directory: PathBuf,
    segment_bytes: usize,
    initial: Vec<String>,
    after_drain: Vec<String>,
}

fn run(scenario: Scenario) -> Value {
    let journal = OperationJournal::new(
        scenario.directory.clone(),
        JournalLimits {
            segment_bytes: scenario.segment_bytes,
            record_bytes: 32,
            queued_bytes: 32_000,
        },
    )
    .unwrap();
    let initial: Vec<_> = scenario
        .initial
        .iter()
        .map(|line| journal.enqueue(line))
        .collect();
    let drained = journal.drain(5000).unwrap();
    let resumed: Vec<_> = scenario
        .after_drain
        .iter()
        .map(|line| journal.enqueue(line))
        .collect();
    journal.close();
    let closed = journal.enqueue("{}");
    let segments: Vec<_> = ["operations.jsonl", "operations.previous.jsonl"]
        .iter()
        .map(|name| fs::read_to_string(scenario.directory.join(name)).ok())
        .collect();
    json!({
        "initial": initial,
        "drained": drained,
        "resumed": resumed,
        "closed": closed,
        "segments": segments,
        "status": journal.status()
    })
}

fn main() {
    let scenarios: Vec<Scenario> = serde_json::from_reader(BufReader::new(stdin().lock())).unwrap();
    let result: Vec<_> = scenarios.into_iter().map(run).collect();
    println!("{}", serde_json::to_string(&result).unwrap());
}
