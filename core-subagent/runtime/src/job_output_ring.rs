//! Process-local bounded output for a job. Offsets count Node-compatible UTF-8 bytes.
use crate::wire::{LiteralBool, True, WireText};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Stdout,
    Stderr,
    Log,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppendOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<Channel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap_before: Option<True>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Chunk {
    pub at: u64,
    pub text: WireText,
    #[serde(flatten)]
    pub options: AppendOptions,
}

#[derive(Debug, Serialize)]
pub struct OutputRead {
    pub chunks: Vec<Chunk>,
    pub next: u64,
    pub lossy: bool,
}

struct RingChunk {
    bytes: u64,
    wire: Chunk,
}

#[derive(Default)]
pub struct OutputRing {
    chunks: VecDeque<RingChunk>,
    retained_bytes: u64,
    total: u64,
    earliest: u64,
}

impl OutputRing {
    pub fn retained_bytes(&self) -> u64 {
        self.retained_bytes
    }

    pub fn total(&self) -> u64 {
        self.total
    }

    pub fn earliest(&self) -> u64 {
        self.earliest
    }
}

include!("job_output_ring/derived.rs");
