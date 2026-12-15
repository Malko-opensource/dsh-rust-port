//! SQLite writer bindings follow the live session and host lifetimes.
use super::{BufferedSessionEvents, ForkSource};
use crate::{
    session_files::{Header, SessionReader},
    update_admission::Admission,
    wire::WireText,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::task::JoinSet;

type Binding = Arc<BufferedSessionEvents>;

#[derive(Default)]
struct State {
    closing: bool,
    writers: HashMap<WireText, Binding>,
    /// Header of each bound writer; a new log may not be materialized in the store yet.
    headers: HashMap<WireText, Header>,
    /// The final log of a bound writer closed by [`LiveSqliteSessions::close_writer`]
    /// and not yet released: the original's in-memory Session, still
    /// registered and readable after its stored handle closed.
    closed_logs: HashMap<WireText, (Binding, Arc<crate::session_history::Snapshot>)>,
}

pub struct LiveSqliteSessions {
    store: Arc<dyn SessionReader>,
    state: Mutex<State>,
    opening: Admission,
    max_tool_results: Option<usize>,
    /// Set once, by the builder or later by the session host on the shared
    /// store (ask 26). Writers bound before it is set publish nothing.
    signals: std::sync::OnceLock<Arc<crate::session_events::SessionSignals>>,
    /// Test seam: runs in `bind` right after the binding is inserted.
    #[cfg(test)]
    pub(crate) after_insert: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl LiveSqliteSessions {
    pub fn new(store: Arc<dyn SessionReader>) -> Self {
        Self {
            store,
            state: Mutex::default(),
            opening: Admission::default(),
            max_tool_results: None,
            signals: std::sync::OnceLock::new(),
            #[cfg(test)]
            after_insert: Mutex::new(None),
        }
    }

    pub fn with_tool_results(mut self, max: Option<usize>) -> Self {
        self.max_tool_results = max;
        self
    }

    /// Publish `session/created`, `session/event` and `session/disposed` for bound writers.
    pub fn with_signals(self, signals: Option<Arc<crate::session_events::SessionSignals>>) -> Self {
        if let Some(signals) = signals {
            let _ = self.signals.set(signals);
        }
        self
    }

    /// Attach the signal hub to a store that is already shared (the one
    /// `SessionPersistence.live`, ask 26). Setting the same hub again is a
    /// no-op; a different hub is refused, since bound writers keep the first.
    pub fn set_signals(&self, signals: Arc<crate::session_events::SessionSignals>) -> Result<(), String> {
        let current = self.signals.get_or_init(|| signals.clone());
        if Arc::ptr_eq(current, &signals) {
            Ok(())
        } else {
            Err("the live session store already publishes to another signal hub".into())
        }
    }

    pub fn signals(&self) -> Option<&Arc<crate::session_events::SessionSignals>> {
        self.signals.get()
    }

    pub(crate) fn watch_tool_result(&self, id: &WireText, seq: Option<u64>) -> super::ToolResultWatch {
        let binding = self.bound(id);
        match (binding.as_ref().and_then(|writer| writer.tool_results.as_ref()), seq) {
            (Some(results), Some(seq)) => results.watch(seq),
            _ => super::ToolResultWatch::cold(),
        }
    }

    pub fn open(&self, header: &Header) -> Result<Option<Binding>, String> {
        crate::debug_assert_host_thread!();
        self.bind(header, |store| {
            if let Some(writer) = store.open_sqlite_session(header)? {
                return writer.buffered_events(store.read_history(header)?).map(Some);
            }
            store.open_jsonl_session(header)?
                .map(|(writer, history)| BufferedSessionEvents::jsonl(writer, history))
                .transpose()
        })
    }

    pub fn create(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
    ) -> Result<Option<Binding>, String> {
        crate::debug_assert_host_thread!();
        self.bind(header, |store| {
            if let Some(writer) = store.create_sqlite_session(header, inherited_count)? {
                return writer.buffered_events().map(Some);
            }
            store.create_jsonl_session(header, inherited_count)?
                .map(|writer| BufferedSessionEvents::jsonl(writer, Default::default()))
                .transpose()
        })
    }

    pub fn fork(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
        source: ForkSource<'_>,
    ) -> Result<Option<Binding>, String> {
        crate::debug_assert_host_thread!();
        self.bind(header, |store| {
            if let Some(writer) = store.fork_sqlite_session(header, inherited_count, source)? {
                return writer.buffered_events(store.read_history(header)?).map(Some);
            }
            store.fork_jsonl_session(header, inherited_count, source)?
                .map(|(writer, history)| BufferedSessionEvents::jsonl(writer, history))
                .transpose()
        })
    }

    fn bind(
        &self,
        header: &Header,
        open: impl FnOnce(&dyn SessionReader) -> Result<Option<BufferedSessionEvents>, String>,
    ) -> Result<Option<Binding>, String> {
        let _opening = self.opening.enter().ok_or("SQLite persistence is closing")?;
        if self.state.lock().unwrap().writers.contains_key(&header.id) {
            return Err("Session already has a live SQLite writer".into());
        }
        let Some(mut writer) = open(self.store.as_ref())? else {
            return Ok(None);
        };
        writer.tool_results = self.max_tool_results.map(super::tool_results::ToolResults::new);
        // One read of the hub, so the writer and its creation agree.
        let signals = self.signals.get().cloned();
        writer.signals = signals.clone();
        // Read the seed before the writer is shared: nobody else can append yet.
        let created = match &signals {
            Some(_) => Some(writer.observe(|snapshot| {
                let seed: crate::session_events::EventWires =
                    snapshot.event_wires().map(ToOwned::to_owned).collect();
                (seed, snapshot.inherited_count() as u64)
            })?),
            None => None,
        };
        let writer = Arc::new(writer);
        // The binding, its header and `session/created` are published under one
        // lock: no other thread can obtain the writer (and append) before the
        // creation signal, so every later `session/event` follows it.
        let mut state = self.state.lock().unwrap();
        if state.writers.contains_key(&header.id) {
            return Err("Session already has a live SQLite writer".into());
        }
        state.writers.insert(header.id.clone(), writer.clone());
        state.headers.insert(header.id.clone(), header.clone());
        #[cfg(test)]
        if let Some(hook) = self.after_insert.lock().unwrap().take() {
            hook();
        }
        if let (Some(signals), Some((seed, inherited))) = (&signals, created) {
            signals.publish(crate::session_events::SessionSignal::Created {
                id: header.id.clone(),
                count: seed.len(),
                header: Arc::new(header.clone()),
                inherited,
                seed,
            });
        }
        drop(state);
        Ok(Some(writer))
    }

    pub(crate) fn owns(&self, writer: &Binding) -> bool {
        let state = self.state.lock().unwrap();
        !state.closing && state.writers.get(writer.id()).is_some_and(|entry| Arc::ptr_eq(entry, writer))
    }

    /// Headers of every bound live writer (`ctx.sessions.list()` headers).
    pub(crate) fn bound_headers(&self) -> Vec<Header> {
        let state = self.state.lock().unwrap();
        if state.closing {
            return Vec::new();
        }
        state.writers.keys().filter_map(|id| state.headers.get(id).cloned()).collect()
    }

    /// Ids of every bound live writer (`ctx.sessions.list()`).
    pub(crate) fn bound_ids(&self) -> Vec<WireText> {
        let state = self.state.lock().unwrap();
        if state.closing {
            return Vec::new();
        }
        state.writers.keys().cloned().collect()
    }

    pub(crate) fn bound(&self, id: &WireText) -> Option<Binding> {
        let state = self.state.lock().unwrap();
        if state.closing {
            return None;
        }
        state.writers.get(id).cloned()
    }

    /// What an `agent/created` / `agent/disposed` signal summarizes, read now:
    /// `None` unless `id` is bound and, when `session` is given, bound to that
    /// writer (`ctx.sessions.get(agent.id) === agent.session`).
    pub fn agent_session(
        &self,
        id: &WireText,
        session: Option<&Binding>,
        running: Option<bool>,
    ) -> Option<Arc<crate::session_events::AgentSession>> {
        let (writer, header) = {
            let state = self.state.lock().unwrap();
            if state.closing {
                return None;
            }
            let writer = state.writers.get(id)?.clone();
            if session.is_some_and(|session| !Arc::ptr_eq(session, &writer)) {
                return None;
            }
            (writer, state.headers.get(id)?.clone())
        };
        let (events, inherited) = self
            .observe_bound(&writer, |snapshot| {
                let events: crate::session_events::EventWires = snapshot.event_wires().map(ToOwned::to_owned).collect();
                (events, snapshot.inherited_count() as u64)
            })
            .ok()?;
        Some(Arc::new(crate::session_events::AgentSession { header: Arc::new(header), inherited, events, running }))
    }

    /// Read `writer`'s log: its live log while open, then, while it is closed
    /// but still bound (between [`Self::close_writer`] and [`Self::release`]),
    /// its final log: the original's in-memory Session stays registered and
    /// readable until `detachSession`. `Err` once the writer is gone.
    pub fn observe_bound<R>(
        &self,
        writer: &Binding,
        read: impl FnOnce(&crate::session_history::Snapshot) -> R,
    ) -> Result<R, String> {
        let read = match writer.try_observe(read) {
            Ok(result) => return Ok(result),
            Err(read) => read,
        };
        // `close_writer` takes the live log and records it under this lock, so
        // a log already gone from the handle is recorded by the time it is free.
        let closed = {
            let state = self.state.lock().unwrap();
            state
                .closed_logs
                .get(&writer.owner)
                .filter(|(closed, _)| Arc::ptr_eq(closed, writer))
                .map(|(_, log)| log.clone())
        };
        match closed {
            Some(log) => Ok(read(&log)),
            None => Err(super::buffer::HANDLE_CLOSED.into()),
        }
    }

    /// Close the exact session's handle, even if its id is reused later.
    pub async fn dispose(&self, writer: &Binding) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        let result = self.close_writer(writer).await;
        self.release(writer);
        result
    }

    /// Close the exact writer (its final generation is published) but keep it
    /// bound, its final log readable through [`Self::agent_session`]: the
    /// original closes the stored handle, then detaches the Agent
    /// (`agent/disposed` still sees the registered Session), then the Session.
    pub async fn close_writer(&self, writer: &Binding) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        {
            // Taken under the state lock, so `observe_bound` finds the final
            // log as soon as the handle reads as closed: no append can land
            // between the last live read and the record.
            let mut state = self.state.lock().unwrap();
            if let Some(log) = writer.take_live_log() {
                let id = &writer.owner;
                if !state.closing && state.writers.get(id).is_some_and(|current| Arc::ptr_eq(current, writer)) {
                    state.closed_logs.insert(id.clone(), (writer.clone(), Arc::new(log)));
                }
            }
        }
        writer.close().await
    }

    /// Unbind the exact writer (after [`Self::close_writer`]) and publish
    /// `session/disposed`; a writer no longer bound is left alone.
    pub fn release(&self, writer: &Binding) {
        crate::debug_assert_host_thread!();
        let mut state = self.state.lock().unwrap();
        let id = &writer.owner;
        if state.closed_logs.get(id).is_some_and(|(closed, ..)| Arc::ptr_eq(closed, writer)) {
            state.closed_logs.remove(id);
        }
        if !state.closing
            && state.writers.get(id).is_some_and(|current| Arc::ptr_eq(current, writer))
        {
            state.writers.remove(id);
            state.headers.remove(id);
            // Published before a rebind of the same id can publish its creation.
            if let Some(signals) = self.signals.get() {
                signals.publish(crate::session_events::SessionSignal::Disposed { id: id.clone() });
            }
            drop(state);
        }
    }

    pub async fn flush(&self) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        let writers = {
            let state = self.state.lock().unwrap();
            if state.closing {
                return Err("SQLite persistence is closing".into());
            }
            state.writers.clone()
        };
        let mut flushes = JoinSet::new();
        for (id, writer) in writers {
            flushes.spawn(async move { with_id(&id, writer.flush_or_join_close().await) });
        }
        let mut errors = Vec::new();
        while let Some(result) = flushes.join_next().await {
            match result {
                Ok(Ok(())) => {}
                Ok(Err(error)) => errors.push(error),
                Err(error) => errors.push(error.to_string()),
            }
        }
        aggregate("SQLite flush failed", errors)
    }

    pub async fn close(&self) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        self.opening.stop();
        self.state.lock().unwrap().closing = true;
        self.opening.drain().await;
        let writers = self.state.lock().unwrap().writers.clone();
        for writer in writers.values() {
            writer.begin_close();
        }
        let mut errors = Vec::new();
        for (id, writer) in writers {
            if let Err(error) = with_id(&id, writer.close().await) {
                errors.push(error);
            }
        }
        aggregate("SQLite close failed", errors)
    }
}

fn with_id(id: &WireText, result: Result<(), String>) -> Result<(), String> {
    result.map_err(|error| format!("{}: {error}", String::from_utf16_lossy(&id.0)))
}

fn aggregate(message: &str, failures: Vec<String>) -> Result<(), String> {
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!("{message}: {}", failures.join("; ")))
    }
}
