use ported_runtime::terminal_output::{SanitizedChunk, TerminalSanitizer};
use ported_runtime::wire::WireText;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Trace {
    limit: f64,
    ops: Vec<Option<Vec<u16>>>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Output {
    Chunk(SanitizedChunk),
    Flushed(WireText),
}

fn main() -> Result<(), serde_json::Error> {
    let traces: Vec<Trace> = serde_json::from_reader(std::io::stdin().lock())?;
    let rows: Vec<Vec<_>> = traces
        .into_iter()
        .map(|trace| {
            let mut sanitizer = TerminalSanitizer::new(trace.limit);
            trace
                .ops
                .into_iter()
                .map(|op| match op {
                    Some(text) => Output::Chunk(sanitizer.push(&text)),
                    None => Output::Flushed(WireText(sanitizer.flush())),
                })
                .collect()
        })
        .collect();
    serde_json::to_writer(std::io::stdout().lock(), &rows)
}
