use ported_runtime::{
    job_output_ring::{AppendOptions, OutputRead, OutputRing},
    wire::WireText,
};
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Step {
    Append {
        text: WireText,
        #[serde(default)]
        options: AppendOptions,
        cap: u64,
    },
    Trim {
        cap: u64,
    },
    Read {
        from: u64,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Observation {
    retained_bytes: u64,
    total: u64,
    earliest: u64,
    appended: Option<bool>,
    read: Option<OutputRead>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scenarios: Vec<Vec<Step>> = serde_json::from_reader(io::stdin().lock())?;
    let results: Vec<Vec<Observation>> = scenarios
        .into_iter()
        .map(|steps| {
            let mut ring = OutputRing::default();
            steps
                .into_iter()
                .map(|step| {
                    let (appended, read) = match step {
                        Step::Append { text, options, cap } => {
                            (Some(ring.append(text, options, cap)), None)
                        }
                        Step::Trim { cap } => {
                            ring.trim(cap);
                            (None, None)
                        }
                        Step::Read { from } => (None, Some(ring.read_from(from))),
                    };
                    Observation {
                        retained_bytes: ring.retained_bytes(),
                        total: ring.total(),
                        earliest: ring.earliest(),
                        appended,
                        read,
                    }
                })
                .collect()
        })
        .collect();
    serde_json::to_writer(io::stdout().lock(), &results)?;
    Ok(())
}
