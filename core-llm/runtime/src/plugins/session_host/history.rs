//! `session/page` and `session/events` (`history/controller.ts` `events`,
//! `history`, `validateObservationAddress`; `history.ts` `validateAddress`,
//! `paginate` via the reused `session_history::Snapshot::page`).
use super::{
    error::{Detail, HostError},
    request::{self, Address, PageRequest, Resolved},
    SessionHost,
};
use crate::{
    projection_cache::ProjectionBaseline,
    session_files::Header,
    session_history::{Snapshot, TurnWindow, Window},
};

impl SessionHost {
    /// `session/page` / `session/events`: one cold-safe, message-aligned page.
    pub fn page(&self, request: &PageRequest) -> Result<String, HostError> {
        let spec = request::resolve(
            request.through_seq,
            request.before_seq,
            request.max_messages,
            request.turn_window,
        )?;
        self.observe(request.address.id(), |header, snapshot, _| {
            validate_observation_address(&request.address, header, snapshot, self)?;
            history(snapshot, &spec)
        })
        .map_err(|error| not_found_for(error, &request.address))
    }

    /// [`Self::page`] for a caller on the host thread; only the cold read
    /// leaves it ([`SessionHost::observe_async`]).
    pub async fn page_on_host(&self, request: &PageRequest) -> Result<String, HostError> {
        let spec = request::resolve(
            request.through_seq,
            request.before_seq,
            request.max_messages,
            request.turn_window,
        )?;
        self.observe_on_host(request.address.id(), |header, snapshot, _| {
            validate_observation_address(&request.address, header, snapshot, self)?;
            history(snapshot, &spec)
        })
        .await
        .map_err(|error| not_found_for(error, &request.address))
    }

    /// The exact projection baseline of one observation (`projections(observation)`).
    pub(crate) fn baseline(
        &self,
        header: &Header,
        snapshot: &Snapshot,
    ) -> Result<ProjectionBaseline, HostError> {
        let registry = self.projections.as_ref().ok_or_else(projections_unavailable)?;
        registry.replay_snapshot(header, snapshot).map_err(HostError::internal)
    }
}

pub(crate) fn projections_unavailable() -> HostError {
    HostError::new("session/projections-unavailable", "Session projections are unavailable")
}

/// Map the observation's `session/not-found` to the address-specific error.
pub(crate) fn not_found_for(error: HostError, address: &Address) -> HostError {
    if error.code == "session/not-found" {
        address.not_found()
    } else {
        error
    }
}

pub(crate) fn snapshot_cursor(snapshot: &Snapshot) -> i64 {
    snapshot.event_count() as i64 - 1
}

/// `history(observation, request)`: one chronological page at the requested cut.
pub(crate) fn history(snapshot: &Snapshot, spec: &Resolved) -> Result<String, HostError> {
    let observed = snapshot_cursor(snapshot);
    let cursor = spec.through_seq.unwrap_or(observed);
    if cursor > observed {
        return Err(HostError::bad_request(format!(
            "session history cut {cursor} exceeds {observed}"
        )));
    }
    let page = snapshot
        .page(&window(spec, Some(cursor)))
        .map_err(HostError::internal)?;
    serde_json::to_string(&page).map_err(|error| HostError::internal(error.to_string()))
}

pub(crate) fn window(spec: &Resolved, through: Option<i64>) -> Window {
    Window {
        max_messages: Some(spec.max_messages),
        turn_window: spec.turn_window.map(|(min_messages, min_turns)| TurnWindow { min_messages, min_turns }),
        before_seq: spec
            .before_seq
            .map(|before| usize::try_from(before).unwrap_or(usize::MAX)),
        through_seq: through,
    }
}

/// `validateObservationAddress` + `validateAddress`.
pub(crate) fn validate_observation_address(
    address: &Address,
    header: &Header,
    snapshot: &Snapshot,
    host: &SessionHost,
) -> Result<(), HostError> {
    if header.cwd.is_none() {
        return Err(address.not_found());
    }
    match address {
        Address::Session { .. } => {
            if header.origin.as_deref() == Some("subagent") {
                return Err(HostError::new(
                    "session/agent-busy",
                    "subagent Sessions require their durable parent address",
                )
                .with("reason", Detail::Fixed("use subagent delivery for this child session")));
            }
            Ok(())
        }
        Address::Subagent { parent_session_id, child_session_id, mode } => {
            if header.origin.as_deref() != Some("subagent")
                || header.parent.as_ref() != Some(parent_session_id)
            {
                return Err(HostError::new(
                    "subagent/unauthorized",
                    "subagent does not belong to the supplied parent",
                )
                .with("childSessionId", Detail::Text(child_session_id.clone())));
            }
            let diagnostic = |message: &str, reason: &'static str| {
                HostError::new("subagent/catalog-diagnostic", message)
                    .with("parentSessionId", Detail::Text(parent_session_id.clone()))
                    .with("childSessionId", Detail::Text(child_session_id.clone()))
                    .with("reason", Detail::Fixed(reason))
            };
            match super::subagent::identity(snapshot, header, host)? {
                super::subagent::Identity::Corrupt => {
                    Err(diagnostic("subagent descriptor is corrupt", "corrupt"))
                }
                super::subagent::Identity::Missing => {
                    Err(diagnostic("subagent descriptor is unavailable", "unsupported"))
                }
                super::subagent::Identity::Valid { mode: found, seq } => {
                    if (seq as usize) < snapshot.inherited_count() {
                        return Err(diagnostic("subagent descriptor is unavailable", "unsupported"));
                    }
                    if *mode != request::SubagentMode::Unknown && found != *mode {
                        return Err(HostError::new(
                            "subagent/unauthorized",
                            "subagent mode does not match the supplied address",
                        )
                        .with("childSessionId", Detail::Text(child_session_id.clone())));
                    }
                    Ok(())
                }
            }
        }
    }
}
