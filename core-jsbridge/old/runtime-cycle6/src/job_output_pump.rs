//! Poll the job's output sources in order and drain them at producer settlement.
use crate::{
    job_output_ring::{AppendOptions, Channel},
    wire::{LiteralBool, WireText},
};
use std::{future::Future, time::Duration};
use tokio::time::Instant;

pub struct SourceRead {
    pub text: WireText,
    pub next_offset: u64,
    pub lossy: bool,
    pub spill_path: Option<WireText>,
}

type ReadSource = dyn FnMut(u64) -> Result<SourceRead, String> + Send;

pub struct OutputSource {
    channel: Option<Channel>,
    cursor: u64,
    read: Box<ReadSource>,
}

impl OutputSource {
    pub fn new(
        channel: Option<Channel>,
        read: impl FnMut(u64) -> Result<SourceRead, String> + Send + 'static,
    ) -> Self {
        Self {
            channel,
            cursor: 0,
            read: Box::new(read),
        }
    }
    pub(crate) fn contain_read_failure(
        mut self,
        report: impl FnOnce(String) + Send + 'static,
    ) -> Self {
        let mut report = Some(report);
        Self::new(self.channel, move |cursor| {
            if report.is_some() {
                match (self.read)(cursor) {
                    Ok(read) => return Ok(read),
                    Err(error) => report.take().unwrap()(error),
                }
            }
            Ok(SourceRead {
                text: WireText(Vec::new()),
                next_offset: cursor,
                lossy: false,
                spill_path: None,
            })
        })
    }
}

pub trait PumpSink {
    fn append(&mut self, text: WireText, options: AppendOptions);
    fn spill(&mut self, source_index: usize, path: Option<WireText>);
}

// Node's setTimeout truncates fractional millisecond delays and clamps invalid bounds to 1 ms.
pub(crate) fn node_timer(poll_ms: f64) -> Duration {
    let millis = if (1.0..=f64::from(i32::MAX)).contains(&poll_ms) {
        poll_ms as u64
    } else {
        1
    };
    Duration::from_millis(millis)
}

pub(crate) fn timer_error_value(value: f64) -> String {
    let magnitude = value.abs();
    if !value.is_finite() {
        "null".into()
    } else if value == 0.0 {
        "0".into()
    } else if magnitude >= 1e21 {
        format!("{value:e}").replace('e', "e+")
    } else if magnitude < 1e-6 {
        format!("{value:e}")
    } else {
        value.to_string()
    }
}

include!("job_output_pump/derived.rs");
