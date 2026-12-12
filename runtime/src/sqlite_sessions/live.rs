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
}

pub struct LiveSqliteSessions {
    store: Arc<dyn SessionReader>,
    state: Mutex<State>,
    opening: Admission,
    max_tool_results: Option<usize>,
}

impl LiveSqliteSessions {
    pub fn new(store: Arc<dyn SessionReader>) -> Self {
        Self {
            store,
            state: Mutex::default(),
            opening: Admission::default(),
            max_tool_results: None,
        }
    }

    pub fn with_tool_results(mut self, max: Option<usize>) -> Self {
        self.max_tool_results = max;
        self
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
        let writer = Arc::new(writer);
        self.state
            .lock()
            .unwrap()
            .writers
            .insert(header.id.clone(), writer.clone());
        Ok(Some(writer))
    }

    pub(crate) fn owns(&self, writer: &Binding) -> bool {
        let state = self.state.lock().unwrap();
        !state.closing && state.writers.get(writer.id()).is_some_and(|entry| Arc::ptr_eq(entry, writer))
    }

    pub(crate) fn bound(&self, id: &WireText) -> Option<Binding> {
        let state = self.state.lock().unwrap();
        if state.closing {
            return None;
        }
        state.writers.get(id).cloned()
    }

    /// Close the exact session's handle, even if its id is reused later.
    pub async fn dispose(&self, writer: &Binding) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        let result = writer.close().await;
        let mut state = self.state.lock().unwrap();
        let id = &writer.owner;
        if !state.closing
            && state.writers.get(id).is_some_and(|current| Arc::ptr_eq(current, writer))
        {
            state.writers.remove(id);
        }
        result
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
