<<<<
//! The `image/offload` message projection is native in the Rust session
//! layer (`session_history.rs`). The `agent/request-error` recovery is not
//! installed: the Rust host does not publish that waterfall yet.
use super::compaction::{CompactionError, CompactionSummaryError};
use super::interim_host::{session_of, SessionSurface, SurfaceOp};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::Context;
====
//! The `image/offload` message projection is native in the Rust session
//! layer (`session_history.rs`).
use super::compaction::{CompactionError, CompactionSummaryError};
use super::interim_host::{session_of, SessionSurface, SurfaceOp};
use crate::plugin_host::events::Next;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentRequestError, RequestError, RequestErrorAction};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
>>>>
<<<<
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
====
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
>>>>
