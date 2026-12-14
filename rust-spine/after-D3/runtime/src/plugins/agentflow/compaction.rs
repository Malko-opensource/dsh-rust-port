//! `@deepseek-ai/dsh-compaction` (packages/compaction/compaction): the
//! compaction seam shared by engines and commands: `ManualCompactionError`,
//! the checkpoint message source (`checkpoint.ts`), the tool-pairing balance
//! (`tool-pairing.ts`), `CompactionResult` and the
//! `compaction/summary-error` waterfall.
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::Event;
use serde_json::{json, Value};

/// `ManualCompactionErrorCode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManualCode {
    Busy,
    Cancelled,
    Changed,
    Summary,
    Commit,
    Persistence,
}

/// A compaction failure: `ManualCompactionError` (with a code) or another
/// error with its message and optional `code` / LLM failure.
#[derive(Clone, Debug, PartialEq)]
pub struct CompactionError {
    pub manual: Option<ManualCode>,
    pub message: String,
    pub code: Option<String>,
    /// The `LlmError.failure` of a summarizer stream failure.
    pub failure: Option<Value>,
    /// Set for `SurfaceChangedError`.
    pub surface_changed: bool,
    /// `cause.message` chain, outermost first.
    pub causes: Vec<String>,
}

impl CompactionError {
    pub fn plain(message: impl Into<String>) -> Self {
        Self {
            manual: None,
            message: message.into(),
            code: None,
            failure: None,
            surface_changed: false,
            causes: Vec::new(),
        }
    }
    pub fn manual(code: ManualCode, message: impl Into<String>, cause: Option<CompactionError>) -> Self {
        let mut error = Self::plain(message);
        error.manual = Some(code);
        if let Some(cause) = cause {
            error.causes.push(cause.message.clone());
            error.causes.extend(cause.causes);
        }
        error
    }
    pub fn surface_changed(message: impl Into<String>) -> Self {
        let mut error = Self::plain(message);
        error.surface_changed = true;
        error
    }
}

impl std::fmt::Display for CompactionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<String> for CompactionError {
    fn from(message: String) -> Self {
        Self::plain(message)
    }
}

/// `CompactionResult`.
#[derive(Clone, Debug, PartialEq)]
pub struct CompactionResult {
    pub compaction_id: String,
    pub source_command_id: Option<String>,
    pub start_seq: u64,
    pub summary_seq: u64,
    pub end_seq: u64,
    pub summary: Vec<Value>,
    pub shadowed_range: (u64, u64),
    pub shadowed_seqs: Vec<u64>,
    pub shadowed_token_count: u64,
}

/// `compactCheckpointSource(compactionId, sourceCommandId?)`.
pub fn compact_checkpoint_source(compaction_id: &str, source_command_id: Option<&str>) -> Value {
    let mut source = json!({"kind": "compact-checkpoint", "compactionId": compaction_id});
    if let Some(command) = source_command_id {
        source["sourceCommandId"] = command.into();
    }
    source
}

/// `isCompactCheckpointSource(source)`.
pub fn is_compact_checkpoint_source(source: &Value) -> bool {
    source["kind"] == "compact-checkpoint"
}

fn event_delta(event: &Value) -> i64 {
    match event["type"].as_str().unwrap_or_default() {
        "assistant/message" => event["data"]["message"]["content"]
            .as_array()
            .map_or(0, |blocks| {
                blocks.iter().filter(|block| block["type"] == "tool-call").count() as i64
            }),
        "tool/result" => -1,
        _ => 0,
    }
}

/// The balance of every cut of the surface `nodes` (`cutBalanced`): index
/// `i` is the cut before `nodes[i]`; the last is after the tail.
pub fn cut_balance(events: &[Value], nodes: &[u64]) -> Result<Vec<bool>, String> {
    let by_seq: std::collections::HashMap<u64, &Value> = events
        .iter()
        .filter_map(|event| Some((event["seq"].as_u64()?, event)))
        .collect();
    let mut cuts = vec![true];
    let mut in_progress = 0i64;
    for seq in nodes {
        let event = by_seq.get(seq).ok_or_else(|| {
            format!("tool-pairing balance: surface seq {seq} has no matching session event (corrupt surface)")
        })?;
        in_progress += event_delta(event);
        if in_progress < 0 {
            return Err(format!(
                "tool-pairing balance: tool/result at surface seq {seq} has no matching tool-call (corrupt surface)"
            ));
        }
        cuts.push(in_progress == 0);
    }
    Ok(cuts)
}

fn balance_at(events: &[Value], nodes: &[u64], seq: u64, offset: usize) -> Result<bool, String> {
    let cuts = cut_balance(events, nodes)?;
    nodes
        .iter()
        .position(|node| *node == seq)
        .and_then(|index| cuts.get(index + offset).copied())
        .ok_or_else(|| format!("tool-pairing balance: surface seq {seq} not found"))
}

/// `toolPairingBalancedBefore(session, seq)`.
pub fn tool_pairing_balanced_before(events: &[Value], nodes: &[u64], seq: u64) -> Result<bool, String> {
    balance_at(events, nodes, seq, 0)
}

/// `toolPairingBalancedAfter(session, seq)`.
pub fn tool_pairing_balanced_after(events: &[Value], nodes: &[u64], seq: u64) -> Result<bool, String> {
    balance_at(events, nodes, seq, 1)
}

/// `compaction/summary-error` (waterfall, default `false`): a listener that
/// recovered the failure returns `Some(true)`; `None` delegates.
pub struct CompactionSummaryError;
impl Event for CompactionSummaryError {
    const NAME: &'static str = "compaction/summary-error";
    type Listener = dyn Fn(&AgentRef, &[u64], &CompactionError) -> Result<Option<bool>, String>
        + Send
        + Sync;
}
