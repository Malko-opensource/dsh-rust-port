//! Host half of `@deepseek-ai/dsh-api-session-controller` (original 841f76d,
//! `packages/api/session-controller/src`, everything except `src/client`).
//!
//! Design note (original → Rust):
//! - The original `SessionController` is a cordis service whose Remote
//!   methods read `ctx.sessionQuery` (cold) and `ctx.sessions` (live). This
//!   port keeps the logic free of any front end: [`SessionHost`] holds the
//!   desktop runtime's existing readers — the `SessionReader` store, the
//!   bound live writers (`LiveSqliteSessions`), the live Agent roster
//!   (`LiveAgents`), the projection registry — and the
//!   [`crate::session_events::SessionSignals`] hub that replaces the cordis
//!   events. The desktop shell serves the methods as Tauri commands and Host
//!   stream routes; a plugin-host wrapper can provide the same object later.
//! - Live observation reads the bound writer's in-memory log under its lock
//!   (the original's `Session` object); cold observation reads the store.
//! - `remoteAccess.allows` filtering is the identity for the owner Peer, the
//!   only Peer the desktop serves.
pub mod agent_events;
pub mod commands;
pub mod control;
pub mod error;
pub mod events;
pub mod follow;
pub mod history;
pub mod list;
pub mod projections;
pub mod request;
pub mod routes;
pub mod search;
pub mod session_query;
pub mod subagent;

use crate::{
    live_agents::LiveAgents,
    projection_cache::ProjectionRegistry,
    session_events::SessionSignals,
    session_files::{Header, SessionReader},
    session_history::Snapshot,
    sqlite_sessions::LiveSqliteSessions,
    wire::WireText,
};
use error::HostError;
use std::sync::Arc;

/// Background activation requested by `follow({activate: true})`, given the
/// observed header (the original's `promote(observation)` resolves the Agent
/// from the observation it already holds, never by a second lookup).
pub type Activator = Arc<dyn Fn(&Header) + Send + Sync>;

/// The Session capability assembly the controller reads.
#[derive(Clone)]
pub struct SessionHost {
    pub store: Arc<dyn SessionReader>,
    pub live: Option<Arc<LiveSqliteSessions>>,
    pub agents: Option<Arc<LiveAgents>>,
    pub projections: Option<ProjectionRegistry>,
    pub signals: Option<Arc<SessionSignals>>,
    pub activator: Option<Activator>,
    /// `sessionTitle` `maxTitleBytes`; `None` when no session-title service is mounted.
    pub title_max_bytes: Option<usize>,
    /// The content-addressed attachment store (`attachments.readImage`).
    pub attachments: Option<crate::attachment_store::LocalAttachments>,
    /// `sessionQuery.searchSessions`; `None` when no session-query engine is mounted.
    pub search: Option<Arc<dyn search::SessionSearchProvider>>,
    /// Unary requests in flight that the caller can cancel by id.
    pub cancellations: Arc<search::Cancellations>,
    /// Test seam: runs inside `follow` after it subscribes, before it observes.
    #[cfg(test)]
    pub(crate) before_observe: Option<Arc<dyn Fn() + Send + Sync>>,
    /// Test seam: runs inside `observe_projections` right after it subscribes.
    #[cfg(test)]
    pub(crate) after_subscribe: Option<Arc<dyn Fn() + Send + Sync>>,
    /// Test seam: `false` serves a stored log as recorded from a live
    /// original Session, without the cold-read closers.
    #[cfg(test)]
    pub(crate) cold_closers: bool,
}

/// Where an observation came from (`SessionObservation.source`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// An attached live Session.
    Live,
    /// A cold read of persisted storage.
    Prepared,
}

impl SessionHost {
    pub fn new(store: Arc<dyn SessionReader>) -> Self {
        Self {
            store,
            live: None,
            agents: None,
            projections: None,
            signals: None,
            activator: None,
            title_max_bytes: None,
            attachments: None,
            search: None,
            cancellations: Arc::default(),
            #[cfg(test)]
            before_observe: None,
            #[cfg(test)]
            after_subscribe: None,
            #[cfg(test)]
            cold_closers: true,
        }
    }

    /// One Session's header: a bound live writer's first (`ctx.sessions.get`), else the store's.
    pub fn header(&self, id: &WireText) -> Result<Option<Header>, String> {
        if let Some(header) = self
            .live
            .as_ref()
            .and_then(|live| live.bound_headers().into_iter().find(|header| &header.id == id))
        {
            return Ok(Some(header));
        }
        Ok(self.store.workspace_file_session(id, false)?.map(|(header, _)| header))
    }

    /// Every Session header: the store's, then live Sessions whose logs are not stored yet.
    pub fn headers(&self) -> Result<Vec<Header>, String> {
        let mut headers = self.store.headers()?;
        if let Some(live) = &self.live {
            for header in live.bound_headers() {
                if !headers.iter().any(|stored| stored.id == header.id) {
                    headers.push(header);
                }
            }
        }
        Ok(headers)
    }

    /// `sessionQuery.observeSession`: read one Session without activating it.
    /// The callback runs while a live log is locked, so its cut is exact. A
    /// cold read is balanced like `readColdSessionLog` (stored events plus the
    /// in-memory interrupted-turn closers), and a writer that attached while
    /// it was read wins: the live path is retried, as `SessionObservationReader.read` does.
    pub fn observe<R>(
        &self,
        id: &WireText,
        read: impl FnOnce(&Header, &Snapshot, Source) -> Result<R, HostError>,
    ) -> Result<R, HostError> {
        self.observe_with(id, read).map_err(|failure| match failure {
            ObserveFailure::NotFound => HostError::session_not_found(id),
            ObserveFailure::Header(error) | ObserveFailure::Read(error) => HostError::internal(error),
            ObserveFailure::Callback(error) => error,
        })
    }

    /// [`Self::observe`] with the failure kept by stage, for `sessionQuery` codes.
    pub(crate) fn observe_with<R>(
        &self,
        id: &WireText,
        read: impl FnOnce(&Header, &Snapshot, Source) -> Result<R, HostError>,
    ) -> Result<R, ObserveFailure> {
        let mut read = Some(read);
        // A writer that is closing still occupies its id until its dispose
        // returns; it is not a fresher owner to retry.
        let mut closed: Option<Arc<crate::sqlite_sessions::BufferedSessionEvents>> = None;
        loop {
            let header = self.header(id).map_err(ObserveFailure::Header)?.ok_or(ObserveFailure::NotFound)?;
            if let Some((live, writer)) = self.live.as_ref().and_then(|live| Some((live, live.bound(id)?))) {
                // A writer closed but still bound is served from its final
                // log, as the original's registered in-memory Session.
                let observed = live.observe_bound(&writer, |snapshot| {
                    (read.take().expect("read once"))(&header, snapshot, Source::Live)
                });
                match observed {
                    Ok(result) => return result.map_err(ObserveFailure::Callback),
                    Err(_) => closed = Some(writer),
                }
            }
            #[cfg(test)]
            let snapshot = if self.cold_closers {
                cold_snapshot(self.store.as_ref(), &header)
            } else {
                self.store.read_history(&header)
            };
            #[cfg(not(test))]
            let snapshot = cold_snapshot(self.store.as_ref(), &header);
            let snapshot = snapshot.map_err(ObserveFailure::Read)?;
            let attached = self.live.as_ref().and_then(|live| live.bound(id));
            if attached.is_some_and(|writer| !closed.as_ref().is_some_and(|stale| Arc::ptr_eq(stale, &writer))) {
                continue;
            }
            return (read.take().expect("read once"))(&header, &snapshot, Source::Prepared)
                .map_err(ObserveFailure::Callback);
        }
    }
}

/// Where an observation failed.
pub(crate) enum ObserveFailure {
    NotFound,
    /// Resolving the header (`persistence.stat`).
    Header(String),
    /// Reading and restoring the stored log (`readColdSessionLog` + `prepare`).
    Read(String),
    /// The caller's read of the observed cut.
    Callback(HostError),
}

/// `readColdSessionLog`: the stored log plus `interruptedTurnClosers`, so a
/// log whose writer stopped mid-turn folds as a balanced transcript. Nothing
/// is written back.
pub(crate) fn cold_snapshot(store: &dyn SessionReader, header: &Header) -> Result<Snapshot, String> {
    let snapshot = store.read_history(header)?;
    balance(snapshot)
}

pub(crate) fn balance(snapshot: Snapshot) -> Result<Snapshot, String> {
    let mut replay = crate::session_history::Replay::from_snapshot(snapshot);
    let (_, open_turn, open_step) = replay.turn_cursor();
    if open_turn.is_none() && open_step.is_none() {
        return Ok(replay.into_snapshot());
    }
    let closers = crate::session_fork::interrupted_turn_closers(&replay.logical_events()?)?;
    let rows = closers
        .iter()
        .map(|event| serde_json::from_str(event).map_err(|error| error.to_string()))
        .collect::<Result<Vec<_>, String>>()?;
    replay.publish(rows)?;
    Ok(replay.into_snapshot())
}

/// A store for a profile that mounts no Session controller: every read fails with the reason.
struct UnavailableStore(String);
impl SessionReader for UnavailableStore {
    fn workspace_file_session(&self, _: &WireText, _: bool) -> Result<Option<(Header, Option<WireText>)>, String> {
        Err(self.0.clone())
    }
    fn headers(&self) -> Result<Vec<Header>, String> {
        Err(self.0.clone())
    }
    fn read_history(&self, _: &Header) -> Result<Snapshot, String> {
        Err(self.0.clone())
    }
    fn summarize(&self, _: Vec<Header>) -> Vec<crate::session_files::Summary> {
        Vec::new()
    }
}

/// The reader a host uses when the Session store could not be mounted.
pub fn unavailable_store(reason: String) -> Arc<dyn SessionReader> {
    Arc::new(UnavailableStore(reason))
}

/// A registry with every configured unit plus the subagent identity unit,
/// as a Host that mounts `dsh-subagent` has it.
#[cfg(test)]
pub(crate) fn with_subagent_unit(
    registry: crate::projection_cache::ProjectionRegistry,
) -> crate::projection_cache::ProjectionRegistry {
    use crate::projection_cache::spine_subagent_projection::{IdentityState, SubagentIdentityProjection};
    registry.with_native(Arc::new(crate::projection_cache::native::subagent_identity(
        SubagentIdentityProjection,
        IdentityState::view,
    )))
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod live_tests;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
mod inbox_tests;
#[cfg(test)]
mod assistant_tests;
