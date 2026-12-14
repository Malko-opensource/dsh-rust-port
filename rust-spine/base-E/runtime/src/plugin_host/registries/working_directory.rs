//! The `workingDirectory` service contract (packages/runtime working
//! directory): the effective directory of each agent's Session.
//!
//! Providers publish an `Arc<dyn WorkingDirectoryRead>` under
//! `"workingDirectory"` with [`provide`]; consumers read it with
//! [`working_directory`] and never downcast to a provider type.
use super::{AgentHandle, AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, Effect, ServiceBridge};
use std::sync::Arc;

pub trait WorkingDirectoryRead: Send + Sync {
    /// The agent's current directory, without waiting.
    fn get(&self, agent: &dyn AgentHandle) -> String;
    /// The agent's directory once any pending change settled.
    fn ensure<'a>(
        &'a self,
        agent: &'a AgentRef,
        signal: Option<Signal>,
    ) -> BoxFuture<'a, Result<String, String>>;
    /// Change the agent's directory; the error text is the failure message.
    fn set<'a>(
        &'a self,
        agent: &'a AgentRef,
        path: &'a str,
        signal: Option<Signal>,
    ) -> BoxFuture<'a, Result<String, String>>;
}

/// The stored form of the service.
pub type WorkingDirectoryService = Arc<dyn WorkingDirectoryRead>;

/// Provide `service` as `"workingDirectory"` on `ctx`.
pub fn provide(
    ctx: &Context,
    service: WorkingDirectoryService,
    bridge: Option<Arc<dyn ServiceBridge>>,
) -> Result<Effect, String> {
    ctx.provide("workingDirectory", Arc::new(service), bridge)
}

/// The `workingDirectory` service visible from `ctx`, whichever provider
/// stored it (the trait object, or the interim concrete service).
pub fn working_directory(ctx: &Context) -> Option<WorkingDirectoryService> {
    if let Some(service) = ctx.get::<WorkingDirectoryService>("workingDirectory") {
        return Some((*service).clone());
    }
    ctx.get::<crate::plugins::interim::WorkingDirectory>("workingDirectory")
        .map(|service| service as WorkingDirectoryService)
}
