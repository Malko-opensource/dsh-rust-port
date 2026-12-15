use ported_runtime::{
    job_output_pump::{OutputSource, PumpSink, SourceRead, start_pump},
    job_output_ring::{AppendOptions, Channel, OutputRead, OutputRing},
    wire::WireText,
};
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, io, time::Duration};
use tokio::sync::oneshot;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Read {
    text: WireText,
    next_offset: u64,
    lossy: bool,
    spill_path: Option<WireText>,
}

#[derive(Deserialize)]
struct Source {
    channel: Option<Channel>,
    reads: VecDeque<Read>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Scenario {
    sources: Vec<Source>,
    settle_after: usize,
    reject: bool,
}

#[derive(Serialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Delivery {
    Spill {
        index: usize,
        path: Option<WireText>,
    },
    Append {
        text: WireText,
        options: AppendOptions,
    },
}

struct Sink {
    deliveries: Vec<Delivery>,
    spills: usize,
    settle_after: usize,
    reject: bool,
    signal: Option<oneshot::Sender<Result<(), &'static str>>>,
    observed: Option<oneshot::Sender<()>>,
    output: OutputRing,
}

impl PumpSink for Sink {
    fn append(&mut self, text: WireText, options: AppendOptions) {
        self.output.append(text.clone(), options, 16);
        self.deliveries.push(Delivery::Append { text, options });
    }

    fn spill(&mut self, index: usize, path: Option<WireText>) {
        self.deliveries.push(Delivery::Spill { index, path });
        self.spills += 1;
        if self.spills == self.settle_after {
            let result = if self.reject {
                Err("producer failed")
            } else {
                Ok(())
            };
            let _ = self.signal.take().unwrap().send(result);
            let _ = self.observed.take().unwrap().send(());
        }
    }
}

#[derive(Serialize)]
struct Observation {
    deliveries: Vec<Delivery>,
    output: OutputRead,
}

async fn observe(scenario: Scenario) -> Result<Observation, Box<dyn std::error::Error>> {
    let sources = scenario
        .sources
        .into_iter()
        .map(|mut source| {
            let mut cursor = 0;
            OutputSource::new(source.channel, move |offset| {
                assert_eq!(offset, cursor);
                let read = source.reads.pop_front().map_or_else(
                    || SourceRead {
                        text: WireText(Vec::new()),
                        next_offset: offset,
                        lossy: false,
                        spill_path: None,
                    },
                    |read| SourceRead {
                        text: read.text,
                        next_offset: read.next_offset,
                        lossy: read.lossy,
                        spill_path: read.spill_path,
                    },
                );
                cursor = read.next_offset;
                Ok(read)
            })
        })
        .collect();
    let (finished, until) = oneshot::channel();
    let (observed, notification) = oneshot::channel();
    let mut sink = Sink {
        deliveries: Vec::new(),
        spills: 0,
        settle_after: scenario.settle_after,
        reject: scenario.reject,
        signal: Some(finished),
        observed: Some(observed),
        output: OutputRing::default(),
    };
    if scenario.settle_after == 0 {
        let _ = sink.signal.take().unwrap().send(Ok(()));
        let _ = sink.observed.take().unwrap().send(());
    }
    let done = start_pump(sources, sink, 10.0, until)?;
    // Producer settlement must happen while the handle is still unobserved.
    tokio::time::timeout(Duration::from_secs(5), notification).await??;
    let completion = tokio::time::timeout(Duration::from_secs(5), done).await?;
    let sink = completion??;
    Ok(Observation {
        deliveries: sink.deliveries,
        output: sink.output.read_from(0),
    })
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scenarios: Vec<Scenario> = serde_json::from_reader(io::stdin().lock())?;
    let mut results = Vec::new();
    for scenario in scenarios {
        results.push(observe(scenario).await?);
    }
    serde_json::to_writer(io::stdout().lock(), &results)?;
    Ok(())
}
