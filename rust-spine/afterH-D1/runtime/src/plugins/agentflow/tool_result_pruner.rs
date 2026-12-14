//! `@deepseek-ai/dsh-compaction-tool-result-pruner`
//! (packages/compaction/compaction-tool-result-pruner): head/tail pruning of
//! oversized `tool/result` text on the surface (`ctx.toolResultPruner`).
use super::interim_host::{session_of, SessionSurface, SurfaceOp};
use super::token_meter::estimate_message;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{Context, ServiceBridge};
use serde_json::{json, Value};
use std::sync::Arc;

/// `PRUNE_MARKER`.
pub const PRUNE_MARKER: &str = "\n\n[... tool result middle pruned ...]\n\n";

/// `codePointLength(text)`.
pub fn code_point_length(text: &str) -> usize {
    text.chars().count()
}

/// `ResolvedConfig`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PruneConfig {
    pub threshold_chars: usize,
    pub head_chars: usize,
    pub tail_chars: usize,
}

fn js_text(value: &Value) -> String {
    match value {
        Value::Number(number) => super::js_number(number.as_f64().unwrap_or(f64::NAN)),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// `resolveConfig(config)`.
pub fn resolve_config(config: &Value) -> Result<PruneConfig, String> {
    if let Some(map) = config.as_object() {
        for key in map.keys() {
            if !["thresholdChars", "headChars", "tailChars"].contains(&key.as_str()) {
                return Err(format!(
                    "ToolResultPruneConfig: unknown key \"{key}\" (allowed: thresholdChars, headChars, tailChars)"
                ));
            }
        }
    }
    let field = |key: &str, default: u64, min: f64, label: &str| -> Result<usize, String> {
        let value = config.get(key).filter(|value| !value.is_null()).cloned().unwrap_or(json!(default));
        match value.as_f64() {
            Some(number) if number.fract() == 0.0 && number >= min => Ok(number as usize),
            _ => Err(format!("ToolResultPruneConfig: {key} ({}) must be a {label}", js_text(&value))),
        }
    };
    let resolved = PruneConfig {
        threshold_chars: field("thresholdChars", 8192, 1.0, "positive integer")?,
        head_chars: field("headChars", 4096, 0.0, "non-negative integer")?,
        tail_chars: field("tailChars", 1024, 0.0, "non-negative integer")?,
    };
    let emitted = resolved.head_chars + code_point_length(PRUNE_MARKER) + resolved.tail_chars;
    if emitted > resolved.threshold_chars {
        return Err(format!(
            "ToolResultPruneConfig: headChars + marker + tailChars ({emitted}) must be at most thresholdChars ({})",
            resolved.threshold_chars
        ));
    }
    Ok(resolved)
}

/// `ctx.toolResultPruner`.
pub struct ToolResultPruner {
    pub config: PruneConfig,
}

/// One `PrunedEntry`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrunedEntry {
    pub original_seq: u64,
    pub replacement_seq: u64,
    pub call_id: String,
    pub chars_before: usize,
    pub chars_after: usize,
}

impl ToolResultPruner {
    /// `measureContent(blocks)`.
    pub fn measure_content(blocks: &[Value]) -> usize {
        blocks
            .iter()
            .filter(|block| block["type"] == "text")
            .map(|block| code_point_length(block["text"].as_str().unwrap_or_default()))
            .sum()
    }

    /// `pruneContent(blocks)`.
    pub fn prune_content(&self, blocks: &[Value]) -> Result<Option<Vec<Value>>, String> {
        let total = Self::measure_content(blocks);
        if total <= self.config.threshold_chars {
            return Ok(None);
        }
        let removed_start = self.config.head_chars as i64;
        let removed_end = total as i64 - self.config.tail_chars as i64;
        let mut pruned = Vec::new();
        let mut consumed = 0i64;
        let mut marker_inserted = false;
        for block in blocks {
            if block["type"] != "text" {
                pruned.push(block.clone());
                continue;
            }
            let points: Vec<char> = block["text"].as_str().unwrap_or_default().chars().collect();
            let length = points.len() as i64;
            let block_start = consumed;
            let block_end = block_start + length;
            let head_end = length.min((removed_start - block_start).max(0)) as usize;
            let tail_start = length.min((removed_end - block_start).max(0)) as usize;
            let intersects = block_start < removed_end && block_end > removed_start;
            let marker = if intersects && !marker_inserted {
                marker_inserted = true;
                PRUNE_MARKER
            } else {
                ""
            };
            let text: String = points[..head_end].iter().collect::<String>()
                + marker
                + &points[tail_start..].iter().collect::<String>();
            if !text.is_empty() {
                let mut next = block.clone();
                next["text"] = text.into();
                pruned.push(next);
            }
            consumed = block_end;
        }
        if !marker_inserted {
            return Err("tool-result prune: failed to locate the removed text span".into());
        }
        let after = Self::measure_content(&pruned);
        if after > self.config.threshold_chars || after >= total {
            return Err("tool-result prune: replacement must be smaller and within threshold".into());
        }
        Ok(Some(pruned))
    }

    /// `pruneSession(session)`: returns the pruned entries and `charsRemoved`.
    pub fn prune_session(&self, agent: &AgentRef) -> Result<(Vec<PrunedEntry>, usize), String> {
        let session = session_of(agent)?;
        let events = session.events()?;
        let surface = SessionSurface::of_events(&events)?;
        let candidates: Vec<(u64, Value)> = surface
            .nodes
            .iter()
            .filter_map(|seq| {
                events
                    .iter()
                    .find(|event| event["seq"].as_u64() == Some(*seq) && event["type"] == "tool/result")
                    .map(|event| (*seq, event.clone()))
            })
            .collect();
        let mut pruned = Vec::new();
        let mut chars_removed = 0;
        for (seq, event) in candidates {
            let Some(original) = surface.message(seq).cloned() else {
                continue;
            };
            let content = original["content"].as_array().cloned().unwrap_or_default();
            let Some(replacement) = self.prune_content(&content)? else {
                continue;
            };
            let chars_before = Self::measure_content(&content);
            let chars_after = Self::measure_content(&replacement);
            let mut message = original.clone();
            message["content"] = Value::Array(replacement);
            session.append(
                "compaction/prune",
                json!({
                    "shadowedRange": {"start": seq, "end": seq},
                    "shadowedSeqs": [seq],
                    "shadowedTokenCount": estimate_message(&original),
                }),
                None,
                SurfaceOp::None,
            )?;
            let mut data = event["data"].clone();
            data["message"] = message;
            let replacement_seq = session.append(
                "tool/result",
                data,
                Some(vec![seq]),
                SurfaceOp::Replace { start: seq, end: seq },
            )?;
            pruned.push(PrunedEntry {
                original_seq: seq,
                replacement_seq,
                call_id: event["data"]["message"]["source"]["callId"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                chars_before,
                chars_after,
            });
            chars_removed += chars_before - chars_after;
        }
        Ok((pruned, chars_removed))
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

struct PrunerPlugin;

impl Plugin for PrunerPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-compaction-tool-result-pruner"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tokenMeter"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let pruner = ToolResultPruner {
            config: resolve_config(&config)?,
        };
        ctx.provide("toolResultPruner", Arc::new(pruner), Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-compaction-tool-result-pruner")
        .then(|| Arc::new(PrunerPlugin) as Arc<dyn Plugin>)
}
