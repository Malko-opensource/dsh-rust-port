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
    pub fn projections(&self, request: &ProjectionsRequest) -> Result<String, HostError> {
        let id = &request.session_id;
        if id.0.is_empty() {
            return Err(HostError::bad_request("sessionId must not be empty"));
        }
        let failed = |_| HostError::internal("Session projection read failed");
        let registry = self.projections.as_ref().ok_or_else(projections_unavailable)?;
        let sequenced = |baseline: crate::projection_cache::ProjectionBaseline| {
            let text = serde_json::to_string(&baseline).map_err(|e| HostError::internal(e.to_string()))?;
            // `{kind: 'sequenced', asOfSeq, values}`: the baseline already starts with asOfSeq.
            Ok::<_, HostError>(format!(r#"{{"kind":"sequenced",{}"#, &text[1..]))
        };
        if let Some((live, writer)) = self.live.as_ref().and_then(|live| Some((live, live.bound(id)?))) {
            if let Some(header) = self.header(id).map_err(failed)? {
                if let Ok(baseline) = live.observe_bound(&writer, |snapshot| registry.replay_snapshot(&header, snapshot)) {
                    return sequenced(baseline.map_err(failed)?);
                }
            }
        }
        let Some((header, _)) = self.store.workspace_file_session(id, false).map_err(failed)? else {
            return Ok("null".into());
        };
        if header.stored_version != crate::session_files::CURRENT {
            let values = self
                .store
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
                .transpose()
                .map_err(failed)?;
            let values = values.as_deref().map_or("{}", RawValue::get);
            return Ok(format!(r#"{{"kind":"migration-required","values":{values}}}"#));
        }
        match self.observe(id, |header, snapshot, _| self.baseline(header, snapshot)) {
            Ok(baseline) => sequenced(baseline),
            Err(error) if error.code == "session/not-found" => Ok("null".into()),
            Err(error) if error.code == "gateway/internal" => Err(HostError::internal("Session projection read failed")),
            Err(error) => Err(error),
        }
    }
}
