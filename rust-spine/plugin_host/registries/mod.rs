//! Registries the original plugins provide as services. Each registry keeps
//! its entries with the fiber that registered them, so a registration is
//! withdrawn when its plugin unloads, and every request and dispatch reads
//! the live registrations.
pub mod agents;
pub mod commands;
pub mod llm;
pub mod skills;
pub mod system_prompt;
pub mod tools;

use super::Context;
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::watch;

/// What tools, commands and hooks may do with the agent they serve.
pub trait AgentHandle: Send + Sync {
    /// Session id.
    fn id(&self) -> String;
    /// Session header as persisted.
    fn header(&self) -> Value;
    /// Current working directory of the session.
    fn cwd(&self) -> String;
    /// The agent-scoped context.
    fn context(&self) -> Context;
    /// Append one Session event; returns its sequence number.
    fn append(
        &self,
        kind: &str,
        data: Value,
        source_event_seqs: Option<Vec<u64>>,
        surface_append: bool,
    ) -> Result<u64, String>;
    /// The model-visible messages (`session.deriveMessages()`).
    fn messages(&self) -> Result<Vec<Value>, String>;
    /// Queue a message for the next step without waking the agent (`agent.inject`).
    fn inject(&self, message: Value) -> Result<(), String>;
}

pub type AgentRef = Arc<dyn AgentHandle>;

/// A cancellation signal that turns true once.
pub type Signal = watch::Receiver<bool>;

/// A signal that never fires.
pub fn never() -> Signal {
    let (sender, receiver) = watch::channel(false);
    std::mem::forget(sender);
    receiver
}

/// Resolve when `signal` fires; never when it cannot.
pub async fn aborted(signal: &mut Signal) {
    if signal.wait_for(|value| *value).await.is_err() {
        std::future::pending::<()>().await;
    }
}
