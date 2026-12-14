//! `@deepseek-ai/dsh-compaction-image-offload`
//! (packages/compaction/compaction-image-offload): offloading the oldest
//! images when a summarizer route asks for it.
//!
//! The `image/offload` message projection is native in the Rust session
//! layer (`session_history.rs`).
use super::compaction::{CompactionError, CompactionSummaryError};
use super::interim_host::{session_of, SessionSurface, SurfaceOp};
use crate::plugin_host::events::Next;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentRequestError, RequestError, RequestErrorAction};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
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
        // A durable surface repair, not a provider retry: it spends no retry
        // budget and logs no retry event (index.ts:27).
        ctx.on::<AgentRequestError>(Arc::new(
            |input: Arc<RequestError>, next: Next<Option<RequestErrorAction>>| {
                Box::pin(async move {
                    let count = input.failure["offloadImages"].as_f64().filter(|count| *count >= 0.0);
                    let Some(count) = count.filter(|_| {
                        input.failure["code"] == IMAGE_OFFLOAD_REQUIRED_CODE && !*input.signal.borrow()
                    }) else {
                        return next().await;
                    };
                    let nodes = SessionSurface::of_events(&session_of(&input.agent)?.events()?)?.nodes;
                    if !offload_oldest_images(&input.agent, &nodes, count as u64)? {
                        return next().await;
                    }
                    Ok(Some(RequestErrorAction::Retry))
                }) as BoxFuture<'static, Result<Option<RequestErrorAction>, String>>
            },
        ))?;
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
