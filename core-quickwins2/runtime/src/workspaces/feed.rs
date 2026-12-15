//! Ordered observations of successful commits to this Host's workspace registry.
use super::{with_registry, Order, Registry, WorkspaceFile};
use crate::wire_records::port_types_8f628b341b62::{
    T_WorkspaceBaseline as Baseline, T_WorkspaceFollowFrame as Frame,
};
use crate::{
    wire::{SessionId, WireText, WorkspaceId},
    workspace_protocol::view,
};
use std::{
    collections::{BTreeMap, HashSet},
    fmt,
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex, MutexGuard,
    },
};
use uuid::Uuid;

type Subscribers = BTreeMap<Uuid, Box<dyn Fn(&str) -> bool + Send>>;
pub struct WorkspaceFeed {
    pub(super) file: WorkspaceFile,
    subscribers: Mutex<Subscribers>,
    generation: AtomicU64,
}

impl fmt::Debug for WorkspaceFeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WorkspaceFeed")
            .field("file", &self.file)
            .finish_non_exhaustive()
    }
}

fn workspace_id(id: &str) -> WorkspaceId {
    WorkspaceId::new(WireText::from(id))
}
fn sessions(ids: &[WireText]) -> Vec<SessionId> {
    ids.iter().cloned().map(SessionId::new).collect()
}
fn encode(frame: Frame) -> Result<String, String> {
    serde_json::to_string(&frame).map_err(super::error)
}

impl WorkspaceFeed {
    pub fn observe(file: WorkspaceFile) -> WorkspaceFile {
        if matches!(file, WorkspaceFile::Observed(_)) {
            return file;
        }
        WorkspaceFile::Observed(std::sync::Arc::new(Self {
            file,
            subscribers: Mutex::default(),
            generation: AtomicU64::new(0),
        }))
    }
    pub(super) fn lock(&self) -> Result<MutexGuard<'_, Subscribers>, String> {
        self.subscribers
            .lock()
            .map_err(|_| "Workspace feed lock poisoned".to_string())
    }
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    pub fn follow(
        &self,
        id: Uuid,
        generation: u64,
        send: impl Fn(&str) -> bool + Send + 'static,
    ) -> Result<String, String> {
        let mut subscribers = self.lock()?;
        if self.generation() != generation {
            return Err("Workspace view was closed".into());
        }
        if subscribers.contains_key(&id) {
            return Err("Duplicate workspace subscription".into());
        }
        let first = with_registry(&self.file, |r| -> Result<_, String> {
            let items = r
                .order
                .workspace_ids
                .iter()
                .map(|id| r.records[id].view(id).map(view))
                .collect::<Result<_, _>>()?;
            encode(Frame::from_baseline(Baseline {
                f_items: items,
                f_archivedSessionIds: sessions(&r.order.archived_session_ids),
                f_pinnedSessionIds: sessions(&r.order.pinned_session_ids),
            }))
        })?;
        subscribers.insert(id, Box::new(send));
        Ok(first)
    }
    pub fn cancel(&self, id: Uuid) -> Result<(), String> {
        self.lock()?.remove(&id);
        Ok(())
    }
    pub fn reset(&self) {
        if let Ok(mut subscribers) = self.lock() {
            self.generation.fetch_add(1, Ordering::AcqRel);
            subscribers.clear();
        }
    }
}

// The source puts a new record before advertising its order. A deletion
// withdraws the id from that order before publishing the record removal.
pub(super) fn increments(before: &Order, r: &Registry) -> Result<Vec<String>, String> {
    if r.changed.is_empty() && !r.order_changed {
        return Ok(Vec::new());
    }
    let mut frames = Vec::new();
    let prior: HashSet<_> = before.workspace_ids.iter().collect();
    for id in &r.changed {
        if prior.contains(id) {
            if let Some(row) = r.records.get(id) {
                frames.push(encode(Frame::from_upsert(view(row.view(id)?)))?);
            }
        }
    }
    if r.order_changed {
        for id in &r.order.workspace_ids {
            if !prior.contains(id) {
                frames.push(encode(Frame::from_upsert(view(r.records[id].view(id)?)))?);
            }
        }
        if before.workspace_ids != r.order.workspace_ids {
            frames.push(encode(Frame::from_order(
                r.order
                    .workspace_ids
                    .iter()
                    .map(|id| workspace_id(id))
                    .collect(),
            ))?);
        }
        if before.archived_session_ids != r.order.archived_session_ids {
            frames.push(encode(Frame::from_archived(sessions(
                &r.order.archived_session_ids,
            )))?);
        }
        if before.pinned_session_ids != r.order.pinned_session_ids {
            frames.push(encode(Frame::from_pinned(sessions(
                &r.order.pinned_session_ids,
            )))?);
        }
    }
    for id in &r.changed {
        if prior.contains(id) && !r.records.contains_key(id) {
            frames.push(encode(Frame::from_remove(workspace_id(id)))?);
        }
    }
    Ok(frames)
}
