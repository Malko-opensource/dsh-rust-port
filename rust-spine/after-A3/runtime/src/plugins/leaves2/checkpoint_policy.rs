//! `@deepseek-ai/dsh-session-checkpoint-policy`
//! (packages/session/session-checkpoint-policy/src/index.ts): semantic
//! durability checkpoints before model requests, top-level tool dispatch
//! and each agent step.
//!
//! - `llm/stream`: a request naming a live Session checkpoints it before the
//!   downstream stream (and so the adapter) is constructed.
//! - `tools/execute`: a top-level call checkpoints before the tool body; a
//!   cancellation landing meanwhile settles as aborted before dispatch;
//!   nested calls reuse the outer checkpoint.
//! - `agent/pre-step`: the step boundary checkpoints the preceding batch.
//!
//! A checkpoint is `AgentHandle::flush` (the port's `ctx.sessions.flush`).
//! The live Session of a request is looked up by id in the `agents` service
//! (the port's `ctx.sessions.get`).
//!
//! Known difference: the original's request checkpoint rejection is thrown
//! out of the stream (a middleware failure stays thrown); the port's
//! `ChunkStream` has no error channel, so the rejection ends the stream with
//! one terminal `finish` chunk of kind `error` (code `UNKNOWN`, the code
//! `normalizeLlmFailure` gives a plain error) and the adapter still is not
//! dispatched.
use crate::plugin_host::events::Next;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepNext};
use crate::plugin_host::registries::llm::{failure_chunk, BoxStream, ChunkStream, GenerateOptions, LlmStream, StreamNext};
use crate::plugin_host::registries::tools::{
    ToolErrorInfo, ToolExecution, ToolOutcome, ToolsExecute, TOOL_ABORTED_BEFORE_DISPATCH,
};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use serde_json::Value;
use std::sync::Arc;

pub const PACKAGE: &str = "@deepseek-ai/dsh-session-checkpoint-policy";
/// Cordis plugin name.
pub const NAME: &str = "session-checkpoint-policy";

/// The live Session of a request id (`ctx.sessions.get`).
pub type SessionLookup = Arc<dyn Fn(&str) -> Option<AgentRef> + Send + Sync>;

/// `abortedBeforeDispatchResult()`.
fn aborted_before_dispatch() -> ToolOutcome {
    ToolOutcome::failure(
        "tool call aborted before dispatch",
        Some(ToolErrorInfo {
            name: "AbortError".into(),
            code: TOOL_ABORTED_BEFORE_DISPATCH.into(),
            reason: None,
        }),
    )
}

enum Phase {
    Checkpoint(BoxFuture<'static, Result<bool, String>>, StreamNext),
    Streaming(BoxStream),
    Done,
}

/// `afterCheckpoint(ctx, session, next)`: a stream that checkpoints before
/// requesting its first chunk.
struct AfterCheckpoint {
    phase: Phase,
}

impl ChunkStream for AfterCheckpoint {
    fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
        Box::pin(async move {
            if matches!(self.phase, Phase::Checkpoint(..)) {
                let Phase::Checkpoint(flush, next) = std::mem::replace(&mut self.phase, Phase::Done) else {
                    unreachable!()
                };
                match flush.await {
                    Ok(_) => self.phase = Phase::Streaming(next()),
                    Err(error) => return Some(failure_chunk(&error, "UNKNOWN", false)),
                }
            }
            match &mut self.phase {
                Phase::Streaming(stream) => stream.next().await,
                _ => None,
            }
        })
    }
}

/// Install the checkpoint listeners on `ctx` with an explicit Session
/// lookup (test seam).
pub fn mount(ctx: &Context, lookup: SessionLookup) -> Result<(), String> {
    ctx.on::<LlmStream>(Arc::new(move |options: Arc<GenerateOptions>, next: StreamNext| -> BoxStream {
        if options.session_id.is_empty() {
            return next();
        }
        match lookup(&options.session_id) {
            None => next(),
            Some(session) => Box::new(AfterCheckpoint {
                phase: Phase::Checkpoint(session.flush(), next),
            }),
        }
    }))?;
    ctx.on::<ToolsExecute>(Arc::new(|exec: Arc<ToolExecution>, next: Next<ToolOutcome>| {
        Box::pin(async move {
            let agent = match (&exec.agent, &exec.parent) {
                (Some(agent), None) => agent.clone(),
                _ => return next().await,
            };
            agent.flush().await?;
            if *exec.signal.borrow() {
                return Ok(aborted_before_dispatch());
            }
            next().await
        })
    }))?;
    // Before each request, persist everything committed by the preceding
    // step; the first step's call is a no-op beyond any prompt intake.
    ctx.on::<AgentPreStep>(Arc::new(|input: Arc<PreStep>, next: PreStepNext| {
        Box::pin(async move {
            input.agent.flush().await?;
            next().await
        })
    }))?;
    Ok(())
}

struct CheckpointPolicy;

impl Plugin for CheckpointPolicy {
    fn name(&self) -> &str {
        NAME
    }
    /// The original injects `sessions`; the port's live-Session registry is
    /// `agents`.
    fn inject(&self) -> Inject {
        Inject::required(&["llm", "sessionPersistence", "agents", "tools"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let agents = ctx.clone();
        mount(
            ctx,
            Arc::new(move |id: &str| {
                agents
                    .get::<crate::plugins::agent_loop::Agents>("agents")?
                    .get(id)
                    .map(|agent| agent as AgentRef)
            }),
        )
    }
}

pub fn plugin() -> Arc<dyn Plugin> {
    Arc::new(CheckpointPolicy)
}

#[cfg(test)]
mod tests {
    //! packages/session/session-checkpoint-policy/tests/session-checkpoint-policy.spec.ts
    use super::*;
    use crate::plugin_host::context::Scope;
    use crate::plugin_host::events::waterfall;
    use crate::plugin_host::registries::agents::{pre_step_chain, PreStepDecision};
    use crate::plugin_host::registries::llm::{Adapter, Chunks, Llm, ModelInfo};
    use crate::plugin_host::registries::{AgentHandle, AgentStatusKind};
    use crate::plugins::context::testkit;
    use serde_json::json;
    use std::collections::HashMap;
    use std::future::Future;
    use std::sync::Mutex;
    use std::task::Poll;
    use tokio::sync::watch;

    type Order = Arc<Mutex<Vec<String>>>;

    /// A Session whose checkpoint logs to `order`, optionally waits for a
    /// gate, and optionally fails.
    struct Session {
        id: String,
        order: Order,
        gate: Option<watch::Receiver<bool>>,
        fail: Option<String>,
    }

    impl AgentHandle for Session {
        fn id(&self) -> String {
            self.id.clone()
        }
        fn header(&self) -> Value {
            json!({"id": self.id})
        }
        fn cwd(&self) -> String {
            String::new()
        }
        fn context(&self) -> Context {
            unreachable!()
        }
        fn append(&self, _: &str, _: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
            Ok(0)
        }
        fn messages(&self) -> Result<Vec<Value>, String> {
            Ok(Vec::new())
        }
        fn inject(&self, _: Value) -> Result<(), String> {
            Ok(())
        }
        fn event_at(&self, _: u64) -> Option<Arc<Value>> {
            None
        }
        fn snapshot_events(&self, _: u64, _: Option<u64>) -> Vec<Arc<Value>> {
            Vec::new()
        }
        fn status(&self) -> AgentStatusKind {
            AgentStatusKind::Idle
        }
        fn flush(&self) -> BoxFuture<'static, Result<bool, String>> {
            let order = self.order.clone();
            let gate = self.gate.clone();
            let fail = self.fail.clone();
            let id = self.id.clone();
            Box::pin(async move {
                if let Some(error) = fail {
                    return Err(error);
                }
                order.lock().unwrap().push(format!("flush:start:{id}"));
                if let Some(mut gate) = gate {
                    let _ = gate.wait_for(|open| *open).await;
                }
                order.lock().unwrap().push("flush:end".into());
                Ok(true)
            })
        }
    }

    struct Recording(Order);
    impl Adapter for Recording {
        fn model_info(&self, _: &str, _: &str) -> Result<ModelInfo, String> {
            Ok(ModelInfo::default())
        }
        fn stream(&self, _: GenerateOptions) -> BoxStream {
            self.0.lock().unwrap().push("adapter".into());
            Box::new(Chunks([json!({"type": "finish", "reason": {"kind": "stop"}})].into()))
        }
    }

    struct Harness {
        ctx: Context,
        fiber: Arc<crate::plugin_host::Fiber>,
        order: Order,
        sessions: Arc<Mutex<HashMap<String, AgentRef>>>,
        llm: Arc<Llm>,
        _dir: tempfile::TempDir,
    }

    fn setup() -> Harness {
        let dir = testkit::scratch("checkpoint");
        let ctx = testkit::root_at(dir.path(), HashMap::new());
        let llm = Llm::new();
        ctx.provide("llm", llm.clone(), None).unwrap();
        let order: Order = Arc::default();
        llm.register_adapter(&ctx, vec!["mock".into()], Arc::new(Recording(order.clone())))
            .unwrap();
        let sessions: Arc<Mutex<HashMap<String, AgentRef>>> = Arc::default();
        let lookup = sessions.clone();
        struct Policy(SessionLookup);
        impl Plugin for Policy {
            fn name(&self) -> &str {
                NAME
            }
            fn apply(&self, ctx: &Context, _: Value) -> Result<(), String> {
                mount(ctx, self.0.clone())
            }
        }
        let fiber = ctx
            .plugin(
                Arc::new(Policy(Arc::new(move |id: &str| lookup.lock().unwrap().get(id).cloned()))),
                Value::Null,
                Scope::default(),
            )
            .unwrap();
        Harness { ctx, fiber, order, sessions, llm, _dir: dir }
    }

    impl Harness {
        fn session(&self, id: &str, gate: Option<watch::Receiver<bool>>, fail: Option<&str>) -> AgentRef {
            let session: AgentRef = Arc::new(Session {
                id: id.into(),
                order: self.order.clone(),
                gate,
                fail: fail.map(str::to_owned),
            });
            self.sessions.lock().unwrap().insert(id.into(), session.clone());
            session
        }
        fn order(&self) -> Vec<String> {
            self.order.lock().unwrap().clone()
        }
        fn stream(&self, session_id: &str) -> BoxStream {
            let (_tx, signal) = watch::channel(false);
            self.llm.stream(
                &self.ctx,
                GenerateOptions {
                    provider: "mock".into(),
                    model: "mock".into(),
                    body: json!({"provider": "mock", "model": "mock", "messages": []}),
                    session_id: session_id.into(),
                    signal,
                },
            )
        }
    }

    async fn drain(mut stream: BoxStream) -> Vec<Value> {
        let mut out = Vec::new();
        while let Some(chunk) = stream.next().await {
            out.push(chunk);
        }
        out
    }

    /// Poll a future once without a runtime waker.
    fn poll_once<F: Future + Unpin>(future: &mut F) -> Poll<F::Output> {
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        std::pin::Pin::new(future).poll(&mut cx)
    }

    #[tokio::test]
    async fn awaits_the_live_session_checkpoint_before_constructing_the_downstream_stream() {
        let h = setup();
        let (open, gate) = watch::channel(false);
        h.session("request-checkpoint", Some(gate), None);
        let mut pending = Box::pin(drain(h.stream("request-checkpoint")));
        assert!(poll_once(&mut pending).is_pending());
        assert_eq!(h.order(), ["flush:start:request-checkpoint"]);
        open.send_replace(true);
        let chunks = pending.await;
        assert_eq!(h.order(), ["flush:start:request-checkpoint", "flush:end", "adapter"]);
        assert_eq!(chunks, [json!({"type": "finish", "reason": {"kind": "stop"}})]);
    }

    #[tokio::test]
    async fn delegates_a_request_without_a_live_session_without_checkpointing() {
        let h = setup();
        h.session("other", None, None);
        drain(h.stream("")).await;
        assert_eq!(h.order(), ["adapter"]);
    }

    #[tokio::test]
    async fn delegates_an_already_detached_session_id_without_checkpointing() {
        let h = setup();
        drain(h.stream("detached")).await;
        assert_eq!(h.order(), ["adapter"]);
    }

    /// Known difference: the rejection ends the stream with an error finish
    /// chunk instead of throwing; the adapter is not dispatched either way.
    #[tokio::test]
    async fn does_not_dispatch_the_adapter_when_the_checkpoint_rejects() {
        let h = setup();
        h.session("request-failure", None, Some("disk unavailable"));
        let chunks = drain(h.stream("request-failure")).await;
        assert_eq!(
            chunks,
            [json!({"type": "finish", "reason": {"kind": "error", "failure": {"message": "disk unavailable", "code": "UNKNOWN"}}})]
        );
        assert!(h.order().is_empty());
    }

    fn execution(agent: Option<AgentRef>, parent: Option<&str>, signal: watch::Receiver<bool>) -> Arc<ToolExecution> {
        Arc::new(ToolExecution {
            agent,
            parent: parent.map(str::to_owned),
            root_call_id: "write-1".into(),
            turn: 1,
            step: 1,
            call_id: "write-1".into(),
            name: "write".into(),
            arguments: json!({}),
            call_seq: 0,
            signal,
        })
    }

    /// The `tools/execute` chain the registry runs, with a body that logs.
    fn execute(h: &Harness, exec: Arc<ToolExecution>) -> BoxFuture<'static, Result<ToolOutcome, String>> {
        let order = h.order.clone();
        let body: Next<ToolOutcome> = Box::new(move || {
            Box::pin(async move {
                order.lock().unwrap().push("tool".into());
                Ok(ToolOutcome::success(vec![], Value::Null))
            })
        });
        waterfall(h.ctx.listeners::<ToolsExecute>(), exec, body)
    }

    #[tokio::test]
    async fn awaits_the_checkpoint_before_a_top_level_tool_body() {
        let h = setup();
        let (open, gate) = watch::channel(false);
        let agent = h.session("tool-checkpoint", Some(gate), None);
        let (_tx, signal) = watch::channel(false);
        let mut pending = execute(&h, execution(Some(agent), None, signal));
        assert!(poll_once(&mut pending).is_pending());
        assert_eq!(h.order(), ["flush:start:tool-checkpoint"]);
        open.send_replace(true);
        let result = pending.await.unwrap();
        assert!(!result.is_error);
        assert_eq!(h.order(), ["flush:start:tool-checkpoint", "flush:end", "tool"]);
    }

    #[tokio::test]
    async fn does_not_dispatch_when_cancellation_lands_during_the_tool_checkpoint() {
        let h = setup();
        let (open, gate) = watch::channel(false);
        let agent = h.session("tool-checkpoint-cancel", Some(gate), None);
        let (cancel, signal) = watch::channel(false);
        let mut pending = execute(&h, execution(Some(agent), None, signal));
        assert!(poll_once(&mut pending).is_pending());
        assert_eq!(h.order(), ["flush:start:tool-checkpoint-cancel"]);
        cancel.send_replace(true);
        open.send_replace(true);
        let result = pending.await.unwrap();
        assert_eq!(result.content, [json!({"type": "text", "text": "Error: tool call aborted before dispatch"})]);
        assert!(result.is_error);
        let failure = result.error.unwrap();
        assert_eq!(failure.message, "tool call aborted before dispatch");
        let info = failure.info.unwrap();
        assert_eq!((info.name.as_str(), info.code.as_str()), ("AbortError", TOOL_ABORTED_BEFORE_DISPATCH));
        assert_eq!(h.order(), ["flush:start:tool-checkpoint-cancel", "flush:end"]);
    }

    /// The registry turns the rejected wrapper into `Error: disk unavailable`
    /// (`ToolOutcome::failure`); here the chain's rejection itself.
    #[tokio::test]
    async fn rejects_without_running_the_tool_body_when_the_checkpoint_rejects() {
        let h = setup();
        let agent = h.session("tool-failure", None, Some("disk unavailable"));
        let (_tx, signal) = watch::channel(false);
        let result = execute(&h, execution(Some(agent), None, signal)).await;
        assert_eq!(result.err().as_deref(), Some("disk unavailable"));
        assert!(h.order().is_empty());
    }

    #[tokio::test]
    async fn reuses_the_outer_checkpoint_for_a_nested_tool_dispatch() {
        let h = setup();
        let agent = h.session("nested-tool", None, None);
        let (_tx, signal) = watch::channel(false);
        execute(&h, execution(Some(agent), Some("outer"), signal)).await.unwrap();
        assert_eq!(h.order(), ["tool"]);
    }

    #[tokio::test]
    async fn checkpoints_during_pre_step_processing() {
        let h = setup();
        let agent = h.session("post-step", None, None);
        let (_tx, signal) = watch::channel(false);
        let input = Arc::new(PreStep {
            agent,
            turn: 1,
            step: 1,
            messages: vec![],
            provider: "mock".into(),
            model: "mock".into(),
            signal,
        });
        let order = h.order.clone();
        let decision = pre_step_chain(
            h.ctx.listeners::<AgentPreStep>(),
            input,
            Box::new(move || {
                Box::pin(async move {
                    order.lock().unwrap().push("enter".into());
                    Ok(PreStepDecision::Enter { messages: vec![] })
                })
            }),
        )
        .await
        .unwrap();
        assert!(matches!(decision, PreStepDecision::Enter { .. }));
        assert_eq!(h.order(), ["flush:start:post-step", "flush:end", "enter"]);
    }

    #[tokio::test]
    async fn removes_its_wrappers_when_the_owning_fiber_is_disposed() {
        let h = setup();
        h.session("disposed-policy", None, None);
        drain(h.stream("disposed-policy")).await;
        assert_eq!(h.order().iter().filter(|e| e.starts_with("flush:start")).count(), 1);
        h.fiber.stop(&h.ctx);
        drain(h.stream("disposed-policy")).await;
        assert_eq!(h.order().iter().filter(|e| e.starts_with("flush:start")).count(), 1);
        assert!(h.ctx.listeners::<ToolsExecute>().is_empty());
        assert!(h.ctx.listeners::<AgentPreStep>().is_empty());
    }

    #[test]
    fn keeps_the_plugin_shape() {
        let plugin = plugin();
        assert_eq!(plugin.name(), "session-checkpoint-policy");
        assert_eq!(plugin.inject().required, ["llm", "sessionPersistence", "agents", "tools"]);
    }
}
