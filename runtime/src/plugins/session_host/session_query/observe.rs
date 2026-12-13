//! `sessionQuery.observeSession` (`session-query/src/observation.ts`
//! `SessionObservationReader.read`): one live-preferred exact cut of a Session.
//!
//! A bound live writer is read under its lock; otherwise the stored log is
//! read cold without making the Session live. Projection values are the
//! registry's baseline of that cut (every unit the registry has registered).
use super::super::{error::HostError, ObserveFailure, SessionHost};
use crate::wire::WireText;
use serde_json::Value;
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

/// Same shape as `plugin_host::BoxFuture`.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
/// Same shape as `plugin_host::registries::Signal`: `true` once aborted.
pub type Signal = tokio::sync::watch::Receiver<bool>;

/// `SessionObservation` (projection mode `all`).
#[derive(Debug, Clone, PartialEq)]
pub struct SessionObservation {
    pub header: Value,
    pub events: Vec<Arc<Value>>,
    pub inherited_event_count: u64,
    /// `None` when no projection registry is mounted (`ctx.get('sessionProjections')` absent).
    pub projections: Option<BTreeMap<String, Value>>,
}

/// A `SessionQueryError` from `observeSession`: its code and message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObserveError {
    /// One of the `SESSION_QUERY_*` codes below.
    pub code: &'static str,
    pub message: String,
}

pub const NOT_FOUND: &str = "SESSION_QUERY_SESSION_NOT_FOUND";
pub const ABORTED: &str = "SESSION_QUERY_ABORTED";
pub const CORRUPT_SESSION: &str = "SESSION_QUERY_CORRUPT_SESSION";
pub const SOURCE_CONFLICT: &str = "SESSION_QUERY_SOURCE_CONFLICT";
pub const PERSISTENCE_FAILED: &str = "SESSION_QUERY_PERSISTENCE_FAILED";

impl ObserveError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }
}

impl std::fmt::Display for ObserveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ObserveError {}

/// The observation face of `sessionQuery`, for consumers such as the subagent worker.
pub trait SessionObserver: Send + Sync {
    fn observe_session(&self, id: &str, signal: Signal) -> BoxFuture<'static, Result<SessionObservation, ObserveError>>;
}

fn aborted(signal: &Signal) -> Result<(), ObserveError> {
    if *signal.borrow() {
        return Err(ObserveError::new(ABORTED, "session observation was aborted"));
    }
    Ok(())
}

/// Rust persistence reports failures as text; I/O failures keep their OS
/// cause, an identity mismatch names it, and everything else is a log the
/// stored-read validation rejected (the original's restore failure).
fn read_failure(id: &str, error: String) -> ObserveError {
    if error.contains("identity mismatch") {
        ObserveError::new(SOURCE_CONFLICT, format!("session persistence returned another session for \"{id}\": {error}"))
    } else if error.contains("(os error") || error.contains("database is locked") || error.contains("unable to open") {
        ObserveError::new(PERSISTENCE_FAILED, format!("failed to observe session \"{id}\": {error}"))
    } else {
        ObserveError::new(CORRUPT_SESSION, format!("stored session \"{id}\" is corrupt: {error}"))
    }
}

impl SessionHost {
    /// Synchronous body of [`SessionObserver::observe_session`] (the cold
    /// read runs on the calling thread).
    pub fn observe_session_now(&self, id: &str) -> Result<SessionObservation, ObserveError> {
        let key = WireText::from(id);
        let observed = self.observe_with(&key, |header, snapshot, _| self.observation(id, header, snapshot));
        observed.map_err(|failure| observe_failure(id, failure))
    }

    /// [`Self::observe_session_now`] for a caller on the host thread: only
    /// the cold read leaves it.
    pub async fn observe_session_on_host(&self, id: &str) -> Result<SessionObservation, ObserveError> {
        let key = WireText::from(id);
        let observed = self.observe_async(&key, |header, snapshot, _| self.observation(id, header, snapshot)).await;
        observed.map_err(|failure| observe_failure(id, failure))
    }

    /// The observation of one cut: its events and the registry's projections.
    fn observation(
        &self,
        id: &str,
        header: &crate::session_files::Header,
        snapshot: &crate::session_history::Snapshot,
    ) -> Result<SessionObservation, HostError> {
        let registry = self.projections.clone();
        let failed = |e: String| HostError::internal(format!("failed to project session \"{id}\": {e}"));
        let events = snapshot
            .event_wires()
            .map(|raw| serde_json::from_str::<Value>(raw.get()).map(Arc::new))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| HostError::internal(format!("stored session \"{id}\" is corrupt: {e}")))?;
        let projections = match &registry {
            None => None,
            Some(registry) => {
                let baseline = registry.replay_snapshot(header, snapshot).map_err(failed)?;
                let mut values = BTreeMap::new();
                for (key, raw) in baseline.values {
                    let value = serde_json::from_str(raw.get()).map_err(|e| failed(e.to_string()))?;
                    values.insert(key.to_string(), value);
                }
                Some(values)
            }
        };
        Ok(SessionObservation {
            header: serde_json::to_value(header).map_err(|e| HostError::internal(e.to_string()))?,
            events,
            inherited_event_count: snapshot.inherited_count() as u64,
            projections,
        })
    }
}

fn observe_failure(id: &str, failure: ObserveFailure) -> ObserveError {
    match failure {
        ObserveFailure::NotFound => ObserveError::new(NOT_FOUND, format!("session \"{id}\" not found")),
        ObserveFailure::Header(error) => {
            if error.contains("identity mismatch") {
                read_failure(id, error)
            } else {
                ObserveError::new(PERSISTENCE_FAILED, format!("failed to observe session \"{id}\": {error}"))
            }
        }
        ObserveFailure::Read(error) => read_failure(id, error),
        // Projection and event decoding failures are `SESSION_QUERY_CORRUPT_SESSION`.
        ObserveFailure::Callback(error) => ObserveError::new(CORRUPT_SESSION, error.message_string()),
    }
}

impl SessionObserver for SessionHost {
    fn observe_session(&self, id: &str, signal: Signal) -> BoxFuture<'static, Result<SessionObservation, ObserveError>> {
        let host = self.clone();
        let id = id.to_string();
        Box::pin(async move {
            aborted(&signal)?;
            // The live registry is read on the task that polls this future;
            // only the cold read goes to the blocking pool (thread policy
            // layer A). The original passes the signal into the persistence
            // stat and load, so an abort ends a stalled read at once; the
            // blocking job is left to finish and its result dropped.
            let read = host.observe_session_on_host(&id);
            let mut abort = signal.clone();
            let read = tokio::select! {
                read = read => read,
                Ok(_) = abort.wait_for(|aborted| *aborted) => return Err(ObserveError::new(ABORTED, "session observation was aborted")),
            };
            aborted(&signal)?;
            read
        })
    }
}
