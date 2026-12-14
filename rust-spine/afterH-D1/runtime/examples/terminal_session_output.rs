use ported_runtime::terminal_session_output::{
    ReadRequest, ReadResult, SendOutput, TerminalSessionOutput,
};
use ported_runtime::wire::WireText;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Trace {
    scroll_bytes: f64,
    lines: f64,
    max_read: f64,
    requests: Vec<ReadRequest>,
    ops: Vec<Op>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Op {
    Bytes { bytes: Vec<u8> },
    Text { text: Vec<u16> },
    Event(String),
}

#[derive(Serialize)]
#[serde(untagged)]
enum Read {
    Ok(ReadResult),
    Error(&'static str),
}

fn replay(trace: Trace) -> Vec<Value> {
    let mut session =
        TerminalSessionOutput::new(trace.scroll_bytes, trace.lines, trace.max_read, 0.0);
    let mut send = SendOutput::new(trace.max_read);
    let mut rows = Vec::new();
    for (i, op) in trace.ops.into_iter().enumerate() {
        let now = (i + 1) as f64;
        let mut raw = Vec::new();
        let mut capture = |data: &[u16]| {
            if !data.is_empty() {
                raw.push(WireText(data.to_vec()));
            }
        };
        let mut delta = None;
        let mut settled = None;
        match op {
            Op::Bytes { bytes } => session.on_bytes(&bytes, now, Some(&mut send), &mut capture),
            Op::Text { text } => session.on_text(&text, now, Some(&mut send), &mut capture),
            Op::Event(event) => match event.as_str() {
                "end" => session.on_end(now, Some(&mut send)),
                "reset" => session.reset_readiness_evidence(now),
                "readSend" => delta = Some(send.read_output()),
                "settle" => settled = send.settle(&session),
                _ => panic!("unknown session event {event}"),
            },
        }
        let reads: Vec<_> = trace
            .requests
            .iter()
            .map(|request| match session.read(request) {
                Ok(result) => Read::Ok(result),
                Err(message) => Read::Error(message),
            })
            .collect();
        rows.push(json!({
            "raw": raw, "reads": reads, "delta": delta, "settled": settled,
            "promptSeen":session.prompt_seen(), "promptTextSeen":session.prompt_text_seen(),
            "tail":WireText(session.prompt_tail().to_vec()), "empty":session.is_empty(), "last":session.last_output_at(),
        }));
    }
    rows
}

fn main() -> Result<(), serde_json::Error> {
    let input: Vec<Trace> = serde_json::from_reader(std::io::stdin().lock())?;
    let results: Vec<_> = input.into_iter().map(replay).collect();
    serde_json::to_writer(std::io::stdout().lock(), &results)
}
