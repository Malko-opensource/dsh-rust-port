//! Port of `BlockAssembler` (packages/llm/llm/src/assembler.ts:38) and
//! `assembleAssistantStream` (assistant-stream.ts:424), as used by the
//! compaction summarizer and the token meter replay.
//!
//! Interim: the shared crate keeps its typed assembler private to the agent
//! loop (`assistant_attempt.rs`); this is the JSON-level copy the agent-flow
//! packages read recorded streams with.
use serde_json::{json, Value};
use std::collections::HashMap;

#[derive(Default)]
struct PartialBlock {
    block_type: String,
    text: String,
    tool_call_id: Option<Value>,
    tool_call_name: Option<String>,
    tool_call_arguments: String,
    /// Set by `block-end`: authoritative, and freezes the partial.
    block: Option<Value>,
}

/// Incremental chunk-to-block assembler (`BlockAssembler`).
#[derive(Default)]
pub struct BlockAssembler {
    partials: HashMap<i64, PartialBlock>,
    order: Vec<i64>,
    usage: Option<Value>,
    finish: Option<Value>,
}

fn index_of(chunk: &Value) -> i64 {
    chunk["index"].as_f64().unwrap_or_default() as i64
}

impl BlockAssembler {
    fn ensure(&mut self, index: i64, block_type: &str) -> &mut PartialBlock {
        if !self.partials.contains_key(&index) {
            self.order.push(index);
            self.partials.insert(
                index,
                PartialBlock {
                    block_type: block_type.to_owned(),
                    ..PartialBlock::default()
                },
            );
        }
        self.partials.get_mut(&index).expect("partial")
    }

    /// `push(chunk)`; an unknown chunk type fails as `assertNever` does.
    pub fn push(&mut self, chunk: &Value) -> Result<(), String> {
        match chunk["type"].as_str().unwrap_or_default() {
            "block-start" => {
                let index = index_of(chunk);
                if !self.partials.contains_key(&index) {
                    self.ensure(index, chunk["blockType"].as_str().unwrap_or_default());
                }
            }
            kind @ ("text-delta" | "reasoning-delta") => {
                let block_type = if kind == "text-delta" { "text" } else { "reasoning" };
                let partial = self.ensure(index_of(chunk), block_type);
                if partial.block.is_none() {
                    partial.text.push_str(chunk["text"].as_str().unwrap_or_default());
                }
            }
            "tool-call-delta" => {
                let partial = self.ensure(index_of(chunk), "tool-call");
                if partial.block.is_some() {
                    return Ok(());
                }
                partial.tool_call_id = Some(chunk["id"].clone());
                if let Some(name) = chunk["name"].as_str().filter(|name| !name.is_empty()) {
                    partial.tool_call_name = Some(name.to_owned());
                }
                partial
                    .tool_call_arguments
                    .push_str(chunk["argumentsDelta"].as_str().unwrap_or_default());
            }
            "block-end" => {
                let block_type = chunk["block"]["type"].as_str().unwrap_or_default().to_owned();
                let partial = self.ensure(index_of(chunk), &block_type);
                // First close wins.
                if partial.block.is_none() {
                    partial.block = Some(chunk["block"].clone());
                }
            }
            "usage" => self.usage = Some(chunk["usage"].clone()),
            "finish" => self.finish = Some(chunk["reason"].clone()),
            _ => return Err(unreachable_variant("BlockAssembler.push", chunk)),
        }
        Ok(())
    }

    fn assemble(partial: &PartialBlock, index: i64) -> Result<Value, String> {
        if let Some(block) = &partial.block {
            return Ok(block.clone());
        }
        match partial.block_type.as_str() {
            "text" => Ok(json!({"type": "text", "text": partial.text})),
            "reasoning" => Ok(json!({"type": "reasoning", "text": partial.text})),
            "tool-call" => Ok(json!({
                "type": "tool-call",
                "id": partial
                    .tool_call_id
                    .clone()
                    .filter(|id| !id.is_null())
                    .unwrap_or_else(|| json!(format!("call-{index}"))),
                "name": partial.tool_call_name.clone().unwrap_or_default(),
                "arguments": partial.tool_call_arguments,
            })),
            other => Err(format!("cannot assemble incomplete block of type \"{other}\"")),
        }
    }

    /// `blocks()`: every seen block in first-seen order; max-token truncation
    /// drops tool calls.
    pub fn blocks(&self) -> Result<Vec<Value>, String> {
        let truncated = self.finish()["kind"] == "max-tokens";
        let mut blocks = Vec::new();
        for index in &self.order {
            let block = Self::assemble(&self.partials[index], *index)?;
            if truncated && block["type"] == "tool-call" {
                continue;
            }
            blocks.push(block);
        }
        Ok(blocks)
    }

    /// `usage`.
    pub fn usage(&self) -> Option<Value> {
        self.usage.clone()
    }

    /// `finish`: `{kind: 'stop'}` when the stream ended without one.
    pub fn finish(&self) -> Value {
        self.finish.clone().unwrap_or_else(|| json!({"kind": "stop"}))
    }
}

/// `assertNever(value, context)` (util-values index.ts:12).
fn unreachable_variant(context: &str, value: &Value) -> String {
    format!("unreachable variant in {context}: {value}")
}

/// `assembleAssistantStream(stream)`: replay packed stream records.
pub fn assemble_assistant_stream(stream: &[Value]) -> Result<BlockAssembler, String> {
    let mut assembler = BlockAssembler::default();
    for record in stream {
        match record["type"].as_str().unwrap_or_default() {
            "chunk" => assembler.push(&record["chunk"])?,
            kind @ ("text-chunks" | "reasoning-chunks") => {
                let text: String = record["texts"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect();
                let delta = if kind == "text-chunks" { "text-delta" } else { "reasoning-delta" };
                assembler.push(&json!({"type": delta, "index": record["index"], "text": text}))?;
            }
            "tool-call-chunks" => {
                let args: String = record["args"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect();
                let mut chunk = json!({
                    "type": "tool-call-delta",
                    "index": record["index"],
                    "id": record["id"],
                    "argumentsDelta": args,
                });
                if let Some(name) = record.get("name") {
                    chunk["name"] = name.clone();
                }
                assembler.push(&chunk)?;
            }
            _ => return Err(unreachable_variant("assembleAssistantStream", record)),
        }
    }
    Ok(assembler)
}
