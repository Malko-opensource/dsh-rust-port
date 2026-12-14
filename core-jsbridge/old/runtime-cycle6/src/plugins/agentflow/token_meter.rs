//! `@deepseek-ai/dsh-token-meter` (packages/llm/token-meter): heuristic
//! token estimates (`estimate.ts`), the surface token fold
//! (`surface-fold.ts`), the measurement anchor (`measurement-projection.ts`)
//! and `ctx.tokenMeter.measure()`.
//!
//! The Rust `llm` service has no `imageRequestPricing` / `fileRequestText`,
//! so every node is priced by its heuristic (`route-pricing.ts` without a
//! route pricing). The client projections (`tokenUsage`, `contextPressure`,
//! `contextBreakdown`) are not registered: the Rust host has no session
//! projection wire registry yet.
use super::interim_host::{derive_event_message, session_of};
use super::{js_len, js_trim};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{Context, ServiceBridge};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

const CHARS_PER_TOKEN: usize = 4;
const BLOCK_OVERHEAD: u64 = 4;
/// `ROLE_OVERHEAD`.
pub const ROLE_OVERHEAD: u64 = 4;

fn ceil_div(chars: usize) -> u64 {
    chars.div_ceil(CHARS_PER_TOKEN) as u64
}

fn json_len(value: &Value) -> usize {
    js_len(&value.to_string())
}

/// `estimateStructuralBlock(block)`.
pub fn estimate_structural_block(block: &Value) -> u64 {
    if block["type"] == "image" {
        let mut reference = block.clone();
        if let Some(map) = reference.as_object_mut() {
            map.shift_remove("offloaded");
        }
        return BLOCK_OVERHEAD + ceil_div(json_len(&reference));
    }
    BLOCK_OVERHEAD + ceil_div(json_len(block))
}

fn text_len(value: &Value) -> usize {
    value.as_str().map_or(0, js_len)
}

/// `estimateContent(blocks)`.
pub fn estimate_content(blocks: &[Value]) -> u64 {
    blocks
        .iter()
        .map(|block| match block["type"].as_str().unwrap_or_default() {
            "text" | "reasoning" => ceil_div(text_len(&block["text"])) + BLOCK_OVERHEAD,
            "tool-call" => {
                ceil_div(text_len(&block["name"]))
                    + ceil_div(text_len(&block["arguments"]))
                    + BLOCK_OVERHEAD
            }
            _ => estimate_structural_block(block),
        })
        .sum()
}

/// `estimateSystemMessage(message)`.
pub fn estimate_system_message(message: &Value) -> u64 {
    let mut characters = 0usize;
    for block in message["content"].as_array().into_iter().flatten() {
        let length = if block["type"] == "text" {
            js_len(js_trim(block["text"].as_str().unwrap_or_default()))
        } else {
            json_len(block)
        };
        if length == 0 {
            continue;
        }
        if characters > 0 {
            characters += 2;
        }
        characters += length;
    }
    if characters == 0 {
        0
    } else {
        ceil_div(characters) + ROLE_OVERHEAD
    }
}

/// `estimateMessage(message)`.
pub fn estimate_message(message: &Value) -> u64 {
    if message["role"] == "system" {
        return estimate_system_message(message);
    }
    let blocks = message["content"].as_array().cloned().unwrap_or_default();
    estimate_content(&blocks) + ROLE_OVERHEAD
}

/// `estimateToolsTokens(header)`.
pub fn estimate_tools_tokens(header: Option<&Value>) -> u64 {
    match header.and_then(|header| header.get("tools")) {
        Some(Value::Array(tools)) if !tools.is_empty() => {
            ceil_div(json_len(&Value::Array(tools.clone()))) + BLOCK_OVERHEAD
        }
        _ => 0,
    }
}

/// One priced surface node (`TokenSurfaceNode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenSurfaceNode {
    pub seq: u64,
    pub tokens: u64,
    pub heuristic_tokens: u64,
}

/// `TokenMeasurementBaseline`.
#[derive(Clone, Debug, PartialEq)]
pub enum Baseline {
    None,
    Estimated(u64),
    Usage(u64, Value),
}

impl Baseline {
    pub fn tokens(&self) -> u64 {
        match self {
            Self::None => 0,
            Self::Estimated(tokens) | Self::Usage(tokens, _) => *tokens,
        }
    }
    pub fn to_json(&self) -> Value {
        match self {
            Self::None => json!({"kind": "none", "tokens": 0}),
            Self::Estimated(tokens) => json!({"kind": "estimated", "tokens": tokens}),
            Self::Usage(tokens, usage) => json!({"kind": "usage", "tokens": tokens, "usage": usage}),
        }
    }
}

/// `TokenMeasurement`.
#[derive(Clone, Debug, PartialEq)]
pub struct TokenMeasurement {
    pub log_revision: u64,
    pub baseline: Baseline,
    pub surface_delta_tokens: i64,
    pub total_tokens: u64,
    pub surface_tokens: u64,
    pub nodes: Vec<TokenSurfaceNode>,
}

impl TokenMeasurement {
    pub fn to_json(&self) -> Value {
        json!({
            "logRevision": self.log_revision,
            "baseline": self.baseline.to_json(),
            "surfaceDeltaTokens": self.surface_delta_tokens,
            "totalTokens": self.total_tokens,
            "surfaceTokens": self.surface_tokens,
            "nodes": self.nodes.iter().map(|node| json!({"seq": node.seq, "tokens": node.tokens, "heuristicTokens": node.heuristic_tokens})).collect::<Vec<_>>(),
        })
    }
}

/// `MeasurementState` anchor.
#[derive(Clone, Debug, PartialEq)]
pub struct Anchor {
    pub header_seq: Option<u64>,
    pub assistant_tokens: u64,
    pub usage: Option<Value>,
}

/// `MeasurementState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeasurementState {
    pub header_seq: Option<u64>,
    pub step_start: Option<(u64, u64)>,
    pub anchor: Option<Anchor>,
}

fn stream_blocks(stream: &[Value]) -> Result<Vec<Value>, String> {
    super::assembler::assemble_assistant_stream(stream)?.blocks()
}

/// `advanceMeasurement(state, event)`.
pub fn advance_measurement(state: &mut MeasurementState, event: &Value) -> Result<(), String> {
    let seq = event["seq"].as_u64().unwrap_or_default();
    let data = &event["data"];
    let at = |key: &str| (data["turn"].as_u64().unwrap_or(u64::MAX), data[key].as_u64().unwrap_or(u64::MAX));
    match event["type"].as_str().unwrap_or_default() {
        "request/header" => state.header_seq = Some(seq),
        "step/start" => {
            if let Some((turn, step)) = state.step_start {
                return Err(format!(
                    "token meter: step/start at seq {seq} arrived before turn {turn}/step {step} ended"
                ));
            }
            state.step_start = Some(at("step"));
        }
        "step/end" => {
            if state.step_start != Some(at("step")) {
                return Err(format!(
                    "token meter: step/end at seq {seq} has no matching step/start event"
                ));
            }
            state.step_start = None;
        }
        "assistant/message" => {
            if state.step_start != Some(at("step")) {
                return Err(format!(
                    "token meter: assistant/message at seq {seq} has no matching step/start event"
                ));
            }
            let (assistant_tokens, usage) = match (data.get("usage"), state.header_seq) {
                (Some(usage), Some(_)) => {
                    let content = stream_blocks(data["stream"].as_array().map_or(&[][..], Vec::as_slice))?;
                    let tokens = if content.is_empty() {
                        0
                    } else {
                        estimate_content(&content) + ROLE_OVERHEAD
                    };
                    (tokens, Some(usage.clone()))
                }
                _ => (
                    derive_event_message(event).map_or(0, |message| estimate_message(&message)),
                    None,
                ),
            };
            state.anchor = Some(Anchor {
                header_seq: state.header_seq,
                assistant_tokens,
                usage,
            });
        }
        _ => {}
    }
    Ok(())
}

fn usage_tokens(usage: &Value) -> u64 {
    let count = |key: &str| usage[key].as_f64().unwrap_or(0.0);
    (count("inputTokens") + count("cacheReadTokens") + count("cacheWriteTokens") + count("outputTokens"))
        as u64
}

/// `measure(session, requestHeader?)` over one Session event log.
pub fn measure_events(events: &[Value], request_header: Option<&Value>) -> Result<TokenMeasurement, String> {
    let mut measurement = MeasurementState::default();
    let mut headers: HashMap<u64, Value> = HashMap::new();
    let mut surface: Vec<TokenSurfaceNode> = Vec::new();
    let mut anchor_nodes: Vec<TokenSurfaceNode> = Vec::new();
    for event in events {
        let seq = event["seq"].as_u64().unwrap_or_default();
        advance_measurement(&mut measurement, event)?;
        if event["type"] == "request/header" {
            headers.insert(seq, event["data"]["header"].clone());
        }
        let plan = match event.get("surfaceOp") {
            None => None,
            Some(op) => {
                let tokens = derive_event_message(event).map_or(0, |message| estimate_message(&message));
                let node = TokenSurfaceNode {
                    seq,
                    tokens,
                    heuristic_tokens: tokens,
                };
                if op == "append" {
                    Some((node, None))
                } else {
                    let start = op["startSeq"].as_u64();
                    let end = op["endSeq"].as_u64();
                    let start_idx = surface.iter().position(|node| Some(node.seq) == start);
                    let end_idx = surface.iter().position(|node| Some(node.seq) == end);
                    match (start_idx, end_idx) {
                        (Some(start_idx), Some(end_idx)) if start_idx <= end_idx => {
                            Some((node, Some((start_idx, end_idx))))
                        }
                        _ => {
                            return Err(format!(
                                "token surface: replace at seq {seq} has invalid current range {}-{}",
                                start.map_or("undefined".into(), |seq| seq.to_string()),
                                end.map_or("undefined".into(), |seq| seq.to_string())
                            ))
                        }
                    }
                }
            }
        };
        if event["type"] == "assistant/message" {
            anchor_nodes = surface.clone();
        }
        if let Some((node, target)) = plan {
            match target {
                None => surface.push(node),
                Some((start, end)) => {
                    surface.splice(start..=end, [node]);
                }
            }
        }
    }
    let cached = |seq: Option<u64>| seq.and_then(|seq| headers.get(&seq).cloned());
    let header = match request_header {
        Some(header) => Some(header.clone()),
        None => cached(measurement.header_seq),
    };
    let surface_tokens: u64 = surface.iter().map(|node| node.heuristic_tokens).sum();
    let (baseline, delta) = match &measurement.anchor {
        Some(anchor) if cached(anchor.header_seq) == header => {
            let anchor_surface: u64 = anchor_nodes.iter().map(|node| node.heuristic_tokens).sum::<u64>()
                + anchor.assistant_tokens;
            let estimated = estimate_tools_tokens(header.as_ref()) + anchor_surface;
            let baseline = match &anchor.usage {
                Some(usage) if usage_tokens(usage) >= estimated => {
                    Baseline::Usage(usage_tokens(usage), usage.clone())
                }
                _ => Baseline::Estimated(estimated),
            };
            (baseline, surface_tokens as i64 - anchor_surface as i64)
        }
        _ if header.is_none() && surface_tokens == 0 => (Baseline::None, 0),
        _ => (
            Baseline::Estimated(estimate_tools_tokens(header.as_ref()) + surface_tokens),
            0,
        ),
    };
    Ok(TokenMeasurement {
        log_revision: events.last().and_then(|event| event["seq"].as_u64()).map_or(0, |seq| seq + 1),
        total_tokens: (baseline.tokens() as i64 + delta).max(0) as u64,
        baseline,
        surface_delta_tokens: delta,
        surface_tokens,
        nodes: surface,
    })
}

/// `ctx.tokenMeter`.
pub struct TokenMeter;

impl TokenMeter {
    /// `measure(agent.session, requestHeader?)`.
    pub fn measure(&self, agent: &AgentRef, request_header: Option<&Value>) -> Result<TokenMeasurement, String> {
        measure_events(&session_of(agent)?.events()?, request_header)
    }
    /// `estimateMessage(message)`.
    pub fn estimate_message(&self, message: &Value) -> u64 {
        estimate_message(message)
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

struct TokenMeterPlugin;

impl Plugin for TokenMeterPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-token-meter"
    }
    fn inject(&self) -> Inject {
        Inject::required(&[])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        if let Some(key) = config.as_object().and_then(|map| map.keys().next()) {
            return Err(format!(
                "TokenMeterConfig: unknown key \"{key}\" (no settings are supported)"
            ));
        }
        ctx.provide("tokenMeter", Arc::new(TokenMeter), Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-token-meter").then(|| Arc::new(TokenMeterPlugin) as Arc<dyn Plugin>)
}
