//! The `api-session/*` Remote events (`index.ts` `Service.init` listeners):
//!
//! | original listener                  | Remote event                            |
//! |------------------------------------|-----------------------------------------|
//! | `session/created`                  | `api-session/added(summaryFor(session))`, from the carried header and log |
//! | `session/disposed`                 | `api-session/removed(sessionId)`        |
//! | `agent/created`, `agent/disposed`  | `api-session/added(summary)` while the Session is attached |
//! | `agent/status`                     | `api-session/status(id, status === 'running')` |
//! | `agent/error`                      | `api-session/error(id, errorChain(error))` |
//! | `session/event` user-source `user/message` | `api-session/activity(id, event.time)` |
use super::SessionHost;
use crate::{
    session_events::{SessionSignal, Subscription},
    wire::WireText,
    wire_json::WireJson,
};
use std::sync::Arc;

/// Host event emitter (`HostStreams::emit` on the desktop).
pub type Emit = Arc<dyn Fn(&str, &[WireJson]) -> Result<(), String> + Send + Sync>;

fn json(value: &impl serde::Serialize) -> Option<WireJson> {
    let raw = serde_json::value::to_raw_value(value).ok()?;
    WireJson::from_raw(&raw).ok()
}

impl SessionHost {
    /// Translate one signal into its Remote events, in emission order.
    pub fn remote_events(&self, signal: &SessionSignal) -> Vec<(&'static str, Vec<WireJson>)> {
        let id = |id: &WireText| json(id);
        let mut events = Vec::new();
        match signal {
            SessionSignal::Created { header, inherited, seed, .. } => {
                if let Some(summary) = json(&self.created_summary(header, *inherited, seed)) {
                    events.push(("api-session/added", vec![summary]));
                }
            }
            SessionSignal::Disposed { id: session } => {
                events.extend(id(session).map(|id| ("api-session/removed", vec![id])));
            }
            SessionSignal::AgentCreated { session, .. } | SessionSignal::AgentDisposed { session, .. } => {
                // Summarized from what the signal captured when it fired, not
                // from whichever writer owns the id by now.
                if let Some(summary) = session.as_ref().and_then(|session| json(&self.agent_session_summary(session))) {
                    events.push(("api-session/added", vec![summary]));
                }
            }
            SessionSignal::Status { id: session, running } => {
                if let (Some(id), Some(running)) = (id(session), json(running)) {
                    events.push(("api-session/status", vec![id, running]));
                }
            }
            SessionSignal::Error { id: session, message } => {
                if let (Some(id), Some(message)) = (id(session), json(message)) {
                    events.push(("api-session/error", vec![id, message]));
                }
            }
            SessionSignal::Published { id: session, activity, .. } => {
                for time in activity {
                    if let (Some(id), Some(time)) = (id(session), json(time)) {
                        events.push(("api-session/activity", vec![id, time]));
                    }
                }
            }
            SessionSignal::Assistant { .. } => {}
        }
        events
    }

    /// Subscribe now and return the task that forwards `api-session/*` events
    /// until the hub closes. `None` when the host has no signal hub.
    pub fn remote_event_task(
        &self,
        emit: Emit,
    ) -> Option<impl std::future::Future<Output = ()> + Send + 'static> {
        let subscription: Arc<Subscription> = self.signals.as_ref()?.subscribe();
        let host = self.clone();
        Some(async move {
            while let Some(signal) = subscription.next().await {
                // Summaries read storage; keep them off the async workers, in order.
                // (Thread policy: the live-writer reads move to the runtime
                // thread in the thread-policy pass.)
                let reader = host.clone();
                let events = crate::offthread::blocking(move || reader.remote_events(&signal)).await;
                for (event, args) in events {
                    // An unavailable event source drops the event, as a Remote emit without listeners does.
                    let _ = emit(event, &args);
                }
            }
        })
    }
}
