//! The manager's events (`declare module '@deepseek-ai/cordis' { interface Events }`).
//! Each payload is the original's record as JSON.
use crate::plugin_host::{BoxFuture, Context, Event};
use serde_json::Value;

/// `plugin-manager/operation` (mode parallel).
pub struct Operation;
impl Event for Operation {
    const NAME: &'static str = "plugin-manager/operation";
    type Listener = dyn Fn(Value) -> BoxFuture<'static, Result<(), String>> + Send + Sync;
}

/// `plugin-manager/changed` (`{ reason }`).
pub struct Changed;
impl Event for Changed {
    const NAME: &'static str = "plugin-manager/changed";
    type Listener = dyn Fn(&Value) + Send + Sync;
}

/// `plugin-manager/install-log` (`PluginInstallLogChunk`).
pub struct InstallLog;
impl Event for InstallLog {
    const NAME: &'static str = "plugin-manager/install-log";
    type Listener = dyn Fn(&Value) + Send + Sync;
}

/// `plugin-manager/install-state` (`PluginInstallProgress`).
pub struct InstallState;
impl Event for InstallState {
    const NAME: &'static str = "plugin-manager/install-state";
    type Listener = dyn Fn(&Value) + Send + Sync;
}

/// `plugin-manager/update-state` (`PluginUpdateProgress`).
pub struct UpdateState;
impl Event for UpdateState {
    const NAME: &'static str = "plugin-manager/update-state";
    type Listener = dyn Fn(&Value) + Send + Sync;
}

/// `ctx.emit(name, payload)` for one of the synchronous events.
pub fn emit<E: Event<Listener = dyn Fn(&Value) + Send + Sync>>(ctx: &Context, payload: &Value) {
    for listener in ctx.listeners::<E>() {
        listener(payload);
    }
}

/// `ctx.parallel('plugin-manager/operation', operation)`: every subscriber
/// runs; a failure is reported once and never changes the result.
pub fn report_operation(ctx: &Context, operation: Value) {
    let listeners = ctx.listeners::<Operation>();
    if listeners.is_empty() {
        return;
    }
    let calls: Vec<_> = listeners.iter().map(|listener| listener(operation.clone())).collect();
    tokio::spawn(async move {
        let mut failed = false;
        for call in calls {
            failed |= call.await.is_err();
        }
        if failed {
            eprintln!("dsh plugin-manager: operation diagnostic delivery failed");
        }
    });
}
