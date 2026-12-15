//! `@deepseek-ai/dsh-command-compact` (packages/compaction/command-compact):
//! the `/compact` command over `ctx.compaction.compactNow`.
use super::compaction::{CompactionError, ManualCode};
use super::compaction_basic::Engine;
use super::js_trim;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::commands::{
    CommandDefinition, CommandInvocation, CommandResult, Commands,
};
use crate::plugin_host::{BoxFuture, Context};
use serde_json::Value;
use std::sync::Arc;

const USAGE: &str = "Usage: /compact (no arguments)";

/// `expectedFailure(error)` text.
pub fn expected_failure(code: ManualCode) -> &'static str {
    match code {
        ManualCode::Busy => "Compaction is unavailable because this process has an active compaction, or the agent is not idle.",
        ManualCode::Cancelled => "Compaction cancelled.",
        ManualCode::Changed => "The history selected for compaction changed before it could be replaced. The attempt is recorded in the session log.",
        ManualCode::Summary => "Compaction could not produce a useful summary. The attempt is recorded in the session log.",
        ManualCode::Commit => "Compaction did not finish cleanly; some session history may have changed. Inspect the current session state before retrying.",
        ManualCode::Persistence => "Compaction finished, but the session could not be saved.",
    }
}

/// `executeCompact(ctx, invocation)` over a compaction outcome.
pub fn settle(
    outcome: Result<Option<super::compaction::CompactionResult>, CompactionError>,
    aborted: bool,
) -> Result<CommandResult, String> {
    match outcome {
        Ok(None) => Ok(CommandResult::Success {
            text: Some("No compactable history yet.".into()),
            source_event_seq: None,
        }),
        Ok(Some(result)) => Ok(CommandResult::Success {
            text: Some(format!(
                "Compacted {} history items (~{} tokens).",
                result.shadowed_seqs.len(),
                result.shadowed_token_count
            )),
            source_event_seq: Some(result.summary_seq),
        }),
        Err(_) if aborted => Ok(CommandResult::Error {
            text: "Compaction cancelled.".into(),
        }),
        Err(error) => match error.manual {
            Some(code) => Ok(CommandResult::Error {
                text: expected_failure(code).into(),
            }),
            None => Err(error.message),
        },
    }
}

/// One started `/compact` handler (`active` set membership).
struct Operation(Arc<tokio::sync::watch::Sender<usize>>);

impl Operation {
    fn start(active: &Arc<tokio::sync::watch::Sender<usize>>) -> Self {
        active.send_modify(|count| *count += 1);
        Self(active.clone())
    }
}

impl Drop for Operation {
    fn drop(&mut self) {
        self.0.send_modify(|count| *count -= 1);
    }
}

struct CommandCompactPlugin;

impl Plugin for CommandCompactPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-command-compact"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["commands", "compaction"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let commands = ctx
            .get::<Commands>("commands")
            .ok_or("commands service is unavailable")?;
        let engine = ctx
            .get::<Engine>("compaction")
            .ok_or("compaction service is unavailable")?;
        // Drain before registration: teardown is newest-first, so the
        // command leaves the registry before started handlers are joined.
        let (active, _) = tokio::sync::watch::channel(0usize);
        let active = Arc::new(active);
        let drain = active.clone();
        // Interim for the registry gap (spine ask 36): the registry clones a
        // handler before `command/run`, so one can start after the drain
        // saw zero. Such a late handler finds this set and does nothing.
        let disposed = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let closing = disposed.clone();
        ctx.effect_async(move || {
            closing.store(true, std::sync::atomic::Ordering::SeqCst);
            let mut idle = drain.subscribe();
            Box::pin(async move {
                let _ = idle.wait_for(|count| *count == 0).await;
            }) as BoxFuture<'static, ()>
        })?;
        commands.register(
            ctx,
            CommandDefinition {
                definition_id: Some("@deepseek-ai/dsh-command-compact".into()),
                name: "compact".into(),
                description: "Compact older conversation history".into(),
                accepts_attachments: false,
                record_input: true,
                handler: Arc::new(move |invocation: CommandInvocation| {
                    let engine = engine.clone();
                    let operation = Operation::start(&active);
                    let disposed = disposed.load(std::sync::atomic::Ordering::SeqCst);
                    Box::pin(async move {
                        let _operation = operation;
                        if disposed {
                            return Ok(CommandResult::Error { text: "Compaction cancelled.".into() });
                        }
                        if !js_trim(&invocation.raw_input).is_empty() {
                            return Ok(CommandResult::Error { text: USAGE.into() });
                        }
                        let outcome = engine
                            .compact_now(
                                &invocation.agent,
                                &invocation.signal,
                                Some(invocation.command_id.clone()),
                            )
                            .await;
                        settle(outcome, *invocation.signal.borrow())
                    })
                }),
            },
        )?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-command-compact")
        .then(|| Arc::new(CommandCompactPlugin) as Arc<dyn Plugin>)
}
