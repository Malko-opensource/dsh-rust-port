use ported_runtime::{desktop_locale, desktop_update};
use serde::Deserialize;
use std::io::{self, Write};

#[derive(Deserialize)]
struct Cases {
    states: Vec<desktop_update::UpdateState>,
    languages: Vec<String>,
}

fn main() {
    let input: Cases = serde_json::from_reader(io::stdin().lock()).unwrap();
    let results: Vec<_> = input.states.iter().map(|state| {
        let summaries: Vec<_> = input.languages.iter().map(|id| {
            desktop_update::error_summary(state, desktop_locale::resolve(id).messages)
        }).collect();
        serde_json::json!({ "presentation":desktop_update::presentation(state, None), "summaries":summaries })
    }).collect();
    writeln!(io::stdout().lock(), "{}", serde_json::to_string(&results).unwrap()).unwrap();
}
