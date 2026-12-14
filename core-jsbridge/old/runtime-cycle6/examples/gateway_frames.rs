use ported_runtime::gateway_protocol::{parse_frame, Direction};
use ported_runtime::wire_json::JsonRef;
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Deserialize)]
struct Request {
    from_client: bool,
    text: String,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Outcome {
    Accepted { value: String, numbers: Vec<String> },
    Rejected { error: &'static str, syntax: bool },
}

fn numeric_bits(root: JsonRef<'_>) -> Vec<String> {
    let mut numbers = Vec::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if let Some(number) = node.number() {
            numbers.push(format!("{:016x}", number.to_bits()));
        } else if let Some(items) = node.items() {
            let children: Vec<_> = items.collect();
            pending.extend(children.into_iter().rev());
        } else if let Some(keys) = node.keys() {
            pending.extend(keys.iter().rev().filter_map(|key| node.field(&key.0)));
        }
    }
    numbers
}

fn main() {
    use std::error::Error;
    let requests: Vec<Request> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let results: Vec<_> = requests
        .into_iter()
        .map(|request| {
            let direction = if request.from_client {
                Direction::FromClient
            } else {
                Direction::FromHost
            };
            match parse_frame(&request.text, direction) {
                Ok(frame) => Outcome::Accepted {
                    value: serde_json::to_string(&frame).unwrap(),
                    numbers: numeric_bits(frame.root()),
                },
                Err(err) => Outcome::Rejected {
                    error: err.message,
                    syntax: err.source().is_some(),
                },
            }
        })
        .collect();
    serde_json::to_writer(io::stdout().lock(), &results).unwrap();
}
