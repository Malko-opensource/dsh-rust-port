//! `session/projections` (`history/controller.ts` `HistoryController.projections`).
use super::{error::HostError, history::projections_unavailable, SessionHost};
use crate::wire::WireText;
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ProjectionsRequest {
    pub session_id: WireText,
}

impl SessionHost {
    /// Exact projections, migration cache hints, or `null` when the Session is absent.
    /// Synchronous: the store reads run on the calling thread.
    pub fn projections(&self, request: &ProjectionsRequest) -> Result<String, HostError> {
        if let Some(live) = self.live_projections(request)? {
            return Ok(live);
        }
        match stored_state(self.store.as_ref(), &request.session_id).map_err(failed)? {
            Stored::Current => self.finish(self.observe(&request.session_id, |header, snapshot, _| self.baseline(header, snapshot))),
            stored => Ok(stored.text()),
        }
    }

    /// [`Self::projections`] for a caller on the host thread: the live
    /// writer is read here; the store reads (the store handle and the id)
    /// run on the blocking pool.
    pub async fn projections_on_host(&self, request: &ProjectionsRequest) -> Result<String, HostError> {
        if let Some(live) = self.live_projections(request)? {
            return Ok(live);
        }
        let (store, id) = (self.store.clone(), request.session_id.clone());
        match crate::offthread::blocking(move || stored_state(store.as_ref(), &id)).await.map_err(failed)? {
            Stored::Current => {
                let observed = self
                    .observe_on_host(&request.session_id, |header, snapshot, _| self.baseline(header, snapshot))
                    .await;
                self.finish(observed)
            }
            stored => Ok(stored.text()),
        }
    }

    /// The bound writer's exact projections, read under its lock.
    fn live_projections(&self, request: &ProjectionsRequest) -> Result<Option<String>, HostError> {
        // Thread policy layer A: the live registry is host state.
        crate::debug_assert_host_thread!();
        let id = &request.session_id;
        if id.0.is_empty() {
            return Err(HostError::bad_request("sessionId must not be empty"));
        }
        let registry = self.projections.as_ref().ok_or_else(projections_unavailable)?;
        let Some((live, writer)) = self.live.as_ref().and_then(|live| Some((live, live.bound(id)?))) else {
            return Ok(None);
        };
        let Some(header) = live.bound_headers().into_iter().find(|header| &header.id == id) else {
            return Ok(None);
        };
        match live.observe_bound(&writer, |snapshot| registry.replay_snapshot(&header, snapshot)) {
            Ok(baseline) => sequenced(baseline.map_err(failed)?).map(Some),
            Err(_) => Ok(None),
        }
    }

    fn finish(&self, observed: Result<crate::projection_cache::ProjectionBaseline, HostError>) -> Result<String, HostError> {
        match observed {
            Ok(baseline) => sequenced(baseline),
            Err(error) if error.code == "session/not-found" => Ok("null".into()),
            Err(error) if error.code == "gateway/internal" => Err(HostError::internal("Session projection read failed")),
            Err(error) => Err(error),
        }
    }
}

fn failed(_: String) -> HostError {
    HostError::internal("Session projection read failed")
}

/// `{kind: 'sequenced', asOfSeq, values}`: the baseline already starts with asOfSeq.
fn sequenced(baseline: crate::projection_cache::ProjectionBaseline) -> Result<String, HostError> {
    let text = serde_json::to_string(&baseline).map_err(|e| HostError::internal(e.to_string()))?;
    Ok(format!(r#"{{"kind":"sequenced",{}"#, &text[1..]))
}

/// What the store holds for a Session that is not live.
enum Stored {
    Missing,
    /// An older format: the cache hints' values, as JSON text.
    Migration(String),
    Current,
}

impl Stored {
    fn text(self) -> String {
        match self {
            Self::Missing => "null".into(),
            Self::Migration(values) => format!(r#"{{"kind":"migration-required","values":{values}}}"#),
            Self::Current => unreachable!("a current log is observed"),
        }
    }
}

/// The store's stat of `id` and, for an older format, its summary's cache
/// hints. Cold I/O only.
fn stored_state(store: &dyn crate::session_files::SessionReader, id: &WireText) -> Result<Stored, String> {
    let Some((header, _)) = store.workspace_file_session(id, false)? else {
        return Ok(Stored::Missing);
    };
    if header.stored_version == crate::session_files::CURRENT {
        return Ok(Stored::Current);
    }
    let values = store
        .summarize(vec![header])
        .into_iter()
        .next()
        .and_then(|summary| summary.projections)
        .map(|hints| {
            #[derive(Deserialize)]
            struct Values {
                values: Box<RawValue>,
            }
            let text = serde_json::to_string(&hints).map_err(|e| e.to_string())?;
            serde_json::from_str::<Values>(&text).map(|v| v.values).map_err(|e| e.to_string())
        })
        .transpose()?;
    Ok(Stored::Migration(values.as_deref().map_or("{}", RawValue::get).to_owned()))
}
