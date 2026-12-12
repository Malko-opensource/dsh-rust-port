//! `@deepseek-ai/dsh-compaction-image-offload`
//! (packages/compaction/compaction-image-offload): offloading the oldest
//! images when a summarizer route asks for it.
//!
//! The `image/offload` message projection is native in the Rust session
//! layer (`session_history.rs`). The `agent/request-error` recovery is not
//! installed: the Rust host does not publish that waterfall yet.
use super::compaction::{CompactionError, CompactionSummaryError};
use super::interim_host::{session_of, SessionSurface, SurfaceOp};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::Context;
use serde_json::{json, Value};
use std::sync::Arc;

/// `IMAGE_OFFLOAD_REQUIRED_CODE`.
pub const IMAGE_OFFLOAD_REQUIRED_CODE: &str = "IMAGE_OFFLOAD_REQUIRED";

/// The `image/offload` targets for the oldest `count` images among `seqs`.
pub fn offload_targets(surface: &SessionSurface, events: &[Value], seqs: &[u64], mut count: u64) -> Vec<Value> {
    let mut targets = Vec::new();
    for seq in seqs {
        if count == 0 {
            break;
        }
        let Some(event) = events.iter().find(|event| event["seq"].as_u64() == Some(*seq)) else {
            continue;
        };
        if event["type"] != "user/message" && event["type"] != "tool/result" {
            continue;
        }
        let Some(message) = surface.message(*seq) else {
            continue;
        };
        let mut indexes = Vec::new();
        let mut image_index = 0u64;
        for block in message["content"].as_array().into_iter().flatten() {
            if count == 0 {
                break;
            }
            if block["type"] == "image" {
                if block["offloaded"] != true {
                    indexes.push(image_index);
                    count -= 1;
                }
                image_index += 1;
            }
        }
        if !indexes.is_empty() {
            targets.push(json!({"seq": seq, "imageIndexes": indexes}));
        }
    }
    targets
}

/// `offloadOldestImages(session, sourceEventSeqs, count)`.
pub fn offload_oldest_images(agent: &AgentRef, seqs: &[u64], count: u64) -> Result<bool, String> {
    let session = session_of(agent)?;
    let events = session.events()?;
    let surface = SessionSurface::of_events(&events)?;
    let targets = offload_targets(&surface, &events, seqs, count);
    if targets.is_empty() {
        return Ok(false);
    }
    session.append("image/offload", json!({"targets": targets}), None, SurfaceOp::None)?;
    Ok(true)
}

struct ImageOffloadPlugin;

impl Plugin for ImageOffloadPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-compaction-image-offload"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        ctx.on::<CompactionSummaryError>(Arc::new(
            |agent: &AgentRef, seqs: &[u64], error: &CompactionError| {
                let offload = error
                    .failure
                    .as_ref()
                    .filter(|_| error.code.as_deref() == Some(IMAGE_OFFLOAD_REQUIRED_CODE))
                    .and_then(|failure| failure["offloadImages"].as_u64());
                let Some(count) = offload else {
                    return Ok(None);
                };
                Ok(offload_oldest_images(agent, seqs, count)?.then_some(true))
            },
        ))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-compaction-image-offload")
        .then(|| Arc::new(ImageOffloadPlugin) as Arc<dyn Plugin>)
}
