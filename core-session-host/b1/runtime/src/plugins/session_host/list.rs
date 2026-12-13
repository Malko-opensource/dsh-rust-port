//! `session/list` (`list.ts` `ApiSessionList.list`, `summaryFor`,
//! `summarizeCold`). Cold rows reuse `SessionReader::summarize`, which reads
//! the persisted projection cache by header alone; attached Sessions are
//! summarized from their live log with `sequenced` hints.
use super::{error::HostError, SessionHost};
use crate::{
    desktop_tasks::AgentRoster,
    session_files::Header,
    session_history::Snapshot,
    wire::WireText,
};
use serde::Serialize;
use serde_json::value::{to_raw_value, RawValue};
use std::collections::HashMap;

/// `SessionSummary`, in the original's key order.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryRow {
    pub session_id: WireText,
    pub updated_at: f64,
    pub agent_available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format_status: Option<&'static str>,
    pub running: bool,
    pub blank: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_session_id: Option<WireText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<WireText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projections: Option<Box<RawValue>>,
}

#[derive(Serialize)]
pub struct ListValue {
    pub items: Vec<SummaryRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LiveHints<'a> {
    kind: &'static str,
    as_of_seq: i64,
    values: indexmap::IndexMap<&'static str, &'a RawValue>,
}

/// Live Agent facts of one Session: (available, running).
type AgentFacts = HashMap<WireText, bool>;

impl SessionHost {
    fn agent_facts(&self) -> AgentFacts {
        // Thread policy layer A: the live registry is host state.
        crate::debug_assert_host_thread!();
        self.agents
            .as_ref()
            .and_then(|agents| agents.list().ok())
            .unwrap_or_default()
            .into_iter()
            .map(|view| (view.id, view.status == "running"))
            .collect()
    }

    /// `summaryFor(session)`: one attached Session row.
    pub(crate) fn live_summary(
        &self,
        header: &Header,
        snapshot: &Snapshot,
        agents: &AgentFacts,
    ) -> SummaryRow {
        let baseline = self.projections.as_ref().map(|registry| registry.replay_snapshot(header, snapshot));
        self.summary_row(header, baseline, agents)
    }

    /// `summaryFor(session)` of a Session at its creation, from the header and
    /// log the creation signal carried (the original runs it synchronously in
    /// the `session/created` listener, so a short-lived Session still has one).
    pub(crate) fn created_summary(
        &self,
        header: &Header,
        inherited: u64,
        seed: &[Box<RawValue>],
    ) -> SummaryRow {
        let baseline = self.projections.as_ref().map(|registry| {
            registry
                .cursor_events(header, inherited, seed.iter().map(AsRef::as_ref))
                .map(|(_, baseline)| baseline)
        });
        self.summary_row(header, baseline, &self.agent_facts())
    }

    /// `summaryFor(agent.session)` for an `agent/created` / `agent/disposed`
    /// signal, from the Session and Agent state it captured when it fired.
    pub(crate) fn agent_session_summary(&self, session: &crate::session_events::AgentSession) -> SummaryRow {
        let header = session.header.as_ref();
        let baseline = self.projections.as_ref().map(|registry| {
            registry
                .cursor_events(header, session.inherited, session.events.iter().map(AsRef::as_ref))
                .map(|(_, baseline)| baseline)
        });
        let agents: AgentFacts = session.running.map(|running| (header.id.clone(), running)).into_iter().collect();
        self.summary_row(header, baseline, &agents)
    }

    fn summary_row(
        &self,
        header: &Header,
        baseline: Option<Result<crate::projection_cache::ProjectionBaseline, String>>,
        agents: &AgentFacts,
    ) -> SummaryRow {
        let mut projections = None;
        let mut metadata = None;
        if let Some(baseline) = baseline {
            match baseline {
                Ok(baseline) => {
                    let keys = self.projections.as_ref().map(|registry| registry.summary_keys()).unwrap_or_default();
                    let values: indexmap::IndexMap<&'static str, &RawValue> = baseline
                        .values
                        .iter()
                        .filter(|(key, _)| keys.contains(key))
                        .map(|(key, value)| (*key, value.as_ref()))
                        .collect();
                    metadata = values
                        .get("sessionListMetadata")
                        .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw.get()).ok());
                    if !values.is_empty() {
                        projections = to_raw_value(&LiveHints {
                            kind: "sequenced",
                            as_of_seq: baseline.as_of_seq,
                            values,
                        })
                        .ok();
                    }
                }
                Err(error) => eprintln!(
                    "api-session.list: projection column for \"{}\" failed; serving the row without it: {error}",
                    String::from_utf16_lossy(&header.id.0)
                ),
            }
        }
        let last_prompt = metadata
            .as_ref()
            .and_then(|m| m.get("lastPromptAt"))
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(0.0);
        let running = agents.get(&header.id);
        SummaryRow {
            session_id: header.id.clone(),
            updated_at: (header.created_at as f64).max(last_prompt),
            agent_available: running.is_some(),
            format_status: Some("current"),
            running: running.copied().unwrap_or(false),
            blank: metadata
                .as_ref()
                .and_then(|m| m.get("blank"))
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false),
            parent_session_id: header.parent.clone(),
            origin: header.origin.clone(),
            cwd: header.cwd.clone(),
            projections,
        }
    }

    /// `summaryFor` for one Session id when it is attached.
    pub fn summary_for(&self, id: &WireText) -> Option<SummaryRow> {
        let live = self.live.as_ref()?;
        let writer = live.bound(id)?;
        let header = self.header(id).ok()??;
        let agents = self.agent_facts();
        live.observe_bound(&writer, |snapshot| self.live_summary(&header, snapshot, &agents))
            .ok()
    }

    /// `session/list`: every visible attached and persisted Session, newest activity first.
    /// Synchronous: the store reads run on the calling thread.
    pub fn list(&self) -> Result<ListValue, HostError> {
        let (live, cold) = self.split_rows(self.headers().map_err(HostError::internal)?);
        let cold = cold_rows(self.store.as_ref(), cold);
        Ok(finish(live, cold))
    }

    /// [`Self::list`] for a caller on the host thread: the bound writers are
    /// summarized here; the stored headers and the cold summaries are read on
    /// the blocking pool from the store handle and owned headers alone.
    pub async fn list_on_host(&self) -> Result<ListValue, HostError> {
        let headers = self.headers_on_host().await.map_err(HostError::internal)?;
        let (live, cold) = self.split_rows(headers);
        let store = self.store.clone();
        let cold = crate::offthread::blocking(move || cold_rows(store.as_ref(), cold)).await;
        Ok(finish(live, cold))
    }

    /// `summaryFor` of every bound header, read under its writer's lock, and
    /// the remaining headers that have a workspace.
    fn split_rows(&self, headers: Vec<Header>) -> (Vec<SummaryRow>, Vec<Header>) {
        // Thread policy layer A: the live registry is host state.
        crate::debug_assert_host_thread!();
        let agents = self.agent_facts();
        let mut live = Vec::new();
        let mut cold = Vec::new();
        for header in headers {
            let row = self.live.as_ref().and_then(|live| {
                let writer = live.bound(&header.id)?;
                live.observe_bound(&writer, |snapshot| self.live_summary(&header, snapshot, &agents))
                    .ok()
            });
            match row {
                Some(row) => live.push(row),
                None if header.cwd.is_some() => cold.push(header),
                None => {}
            }
        }
        (live, cold)
    }
}

/// The store's summaries of Sessions that are not live. Cold I/O only.
fn cold_rows(store: &dyn crate::session_files::SessionReader, cold: Vec<Header>) -> Vec<SummaryRow> {
    store
        .summarize(cold)
        .into_iter()
        .map(|summary| SummaryRow {
            projections: summary.projections.as_ref().and_then(|hints| to_raw_value(hints).ok()),
            session_id: summary.session_id,
            updated_at: summary.updated_at,
            agent_available: false,
            format_status: Some(summary.format_status),
            running: false,
            blank: summary.blank,
            parent_session_id: summary.parent_session_id,
            origin: summary.origin,
            cwd: Some(summary.cwd),
        })
        .collect()
}

fn finish(mut items: Vec<SummaryRow>, cold: Vec<SummaryRow>) -> ListValue {
    items.extend(cold);
    // Stable, like Array.prototype.sort.
    items.sort_by(|a, b| b.updated_at.total_cmp(&a.updated_at));
    ListValue { items }
}
