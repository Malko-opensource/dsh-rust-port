//! `@deepseek-ai/dsh-terminal`: provides the owner-scoped PTY sessions
//! service ([`TerminalSessionService`]) as `terminals`.
//!
//! Integration glue (integ-batch-1, 2026-12-13): owner hooks over the
//! `agents` service — an owner is live while `agents.get(owner.id)` is that
//! same agent object, and its sessions are disposed with the owner's
//! context — plus a teardown effect that disposes every session when this
//! plugin's context ends. Mirrors the test host in
//! `shell/tool_persistent_tests.rs` (TerminalsHost).
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::Context;
use crate::plugins::agent_loop::Agents;
use crate::plugins::terminal::{OwnerHooks, TerminalSessionService};
use crate::plugins::FnPlugin;
use crate::plugin_host::fiber::Plugin;
use serde_json::Value;
use std::sync::Arc;

pub const PACKAGE: &str = "@deepseek-ai/dsh-terminal";

fn apply(ctx: &Context, _config: Value) -> Result<(), String> {
    let agents_ctx = ctx.clone();
    let service = TerminalSessionService::new(OwnerHooks {
        live: Arc::new(move |owner: &AgentRef| {
            agents_ctx
                .get::<Agents>("agents")
                .and_then(|agents| agents.get(&owner.id()))
                .is_some_and(|agent| {
                    Arc::as_ptr(&agent) as *const () == Arc::as_ptr(owner) as *const ()
                })
        }),
        // A failed registration leaves the session without its owner disposer:
        // say so (the original's `owner.ctx.effect` throws into the spawn).
        on_dispose: Arc::new(|owner: &AgentRef, dispose| {
            let owner_ctx = owner.context();
            if let Err(error) = owner_ctx.effect_async(dispose) {
                owner_ctx.warn(format!("pty owner cleanup was not registered: {error}"));
            }
        }),
    });
    let teardown = service.clone();
    let log = ctx.clone();
    // The host's async disposers cannot fail, so an aggregated close failure
    // is logged, as Cordis logs a rejected `pty teardown` effect.
    ctx.effect_async(move || {
        Box::pin(async move {
            if let Err(error) = teardown.dispose_all().await {
                log.warn(format!("pty teardown failed: {}", error.message));
            }
        })
    })?;
    ctx.provide("terminals", service, None)?;
    Ok(())
}

pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == PACKAGE).then(|| {
        Arc::new(FnPlugin {
            name: PACKAGE,
            inject: &[],
            apply,
        }) as Arc<dyn Plugin>
    })
}
