use super::{
    active, contract, output, Cancellation, Extension, Failure, KitRenderer, Priority, Reason,
    Result, Source,
};
use crate::digest;
use indexmap::{IndexMap, IndexSet};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::{oneshot, watch};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    pub max_concurrent_conversions: u64,
    pub max_queued_jobs: u64,
    pub max_readers: u64,
    pub max_source_bytes: u64,
    pub max_background_conversions: u64,
    pub max_cached_entries: u64,
    pub max_cached_bytes: u64,
    pub max_source_entries: u64,
    pub max_input_bytes: u64,
    pub max_output_bytes: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            max_concurrent_conversions: contract::MAX_CONCURRENT_CONVERSIONS,
            max_queued_jobs: contract::MAX_QUEUED_JOBS,
            max_readers: contract::MAX_READERS,
            max_source_bytes: contract::MAX_SOURCE_BYTES,
            max_background_conversions: contract::MAX_BACKGROUND_CONVERSIONS,
            max_cached_entries: contract::MAX_CACHED_ENTRIES,
            max_cached_bytes: contract::MAX_CACHED_BYTES,
            max_source_entries: contract::MAX_SOURCE_ENTRIES,
            max_input_bytes: contract::MAX_INPUT_BYTES,
            max_output_bytes: contract::MAX_OUTPUT_BYTES,
        }
    }
}
impl Limits {
    fn validate(&self) -> std::result::Result<(), String> {
        const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;
        let positive = [
            self.max_concurrent_conversions,
            self.max_queued_jobs,
            self.max_readers,
            self.max_source_bytes,
            self.max_cached_entries,
            self.max_cached_bytes,
            self.max_source_entries,
            self.max_input_bytes,
            self.max_output_bytes,
        ];
        if positive.iter().any(|n| *n == 0 || *n > MAX_SAFE_INTEGER)
            || self.max_background_conversions > MAX_SAFE_INTEGER
            || self.max_input_bytes == MAX_SAFE_INTEGER
            || self.max_output_bytes == MAX_SAFE_INTEGER
        {
            return Err("Invalid Office conversion limits".into());
        }
        if self.max_source_bytes < self.max_input_bytes {
            return Err("maxSourceBytes must be at least maxInputBytes.".into());
        }
        Ok(())
    }
}

type Response = Result<Arc<output::Pdf>>;
type ReaderId = u64;
type JobId = u64;
struct Reader {
    priority: Priority,
    alias: String,
    reply: oneshot::Sender<Response>,
}
struct Running {
    background: bool,
    reserved: u64,
}
struct Job {
    source: Source,
    priority: Priority,
    running: Option<Running>,
    cancelled: Cancellation,
    readers: IndexMap<ReaderId, Reader>,
    sources: IndexSet<String>,
    key: Option<String>,
}
#[derive(Default)]
struct State {
    disposed: bool,
    request_leases: usize,
    sequence: u64,
    jobs: IndexMap<JobId, Job>,
    owners: HashMap<ReaderId, JobId>,
    sources: HashMap<String, JobId>,
    digests: HashMap<String, JobId>,
    ready: IndexMap<String, Arc<output::Pdf>>,
    aliases: IndexMap<String, String>,
    cached_bytes: u64,
}
impl State {
    fn next_id(&mut self) -> u64 {
        self.sequence += 1;
        self.sequence
    }
    fn from_content(&mut self, key: &str) -> Option<Arc<output::Pdf>> {
        let (key, value) = self.ready.shift_remove_entry(key)?;
        self.ready.insert(key, value.clone());
        Some(value)
    }
    fn from_alias(&mut self, alias: &str) -> Option<Arc<output::Pdf>> {
        let (alias, key) = self.aliases.shift_remove_entry(alias)?;
        let result = self.from_content(&key)?;
        self.aliases.insert(alias, key);
        Some(result)
    }
    fn retain(&mut self, key: &str, pdf: &Arc<output::Pdf>, limits: &Limits) {
        let size = pdf.data.len() as u64;
        if size > limits.max_cached_bytes {
            return;
        }
        while self.ready.len() as u64 >= limits.max_cached_entries
            || self.cached_bytes + size > limits.max_cached_bytes
        {
            let (old, value) = self.ready.shift_remove_index(0).unwrap();
            self.cached_bytes -= value.data.len() as u64;
            self.aliases.retain(|_, key| *key != old);
        }
        self.ready.insert(key.to_owned(), pdf.clone());
        self.cached_bytes += size;
    }
    fn finish(&mut self, id: JobId, result: Response, limits: &Limits) {
        let Some(job) = self.jobs.shift_remove(&id) else {
            return;
        };
        let retained = job
            .key
            .as_ref()
            .filter(|key| result.is_ok() && self.ready.contains_key(*key));
        for alias in job.sources {
            if self.sources.get(&alias) == Some(&id) {
                self.sources.remove(&alias);
            }
            if let Some(key) = retained {
                self.aliases.shift_remove(&alias);
                self.aliases.insert(alias, key.clone());
                if self.aliases.len() as u64 > limits.max_source_entries {
                    self.aliases.shift_remove_index(0);
                }
            }
        }
        for (reader_id, reader) in job.readers {
            self.owners.remove(&reader_id);
            let _ = reader.reply.send(result.clone());
        }
        if let Some(key) = &job.key {
            if self.digests.get(key) == Some(&id) {
                self.digests.remove(key);
            }
        }
    }
    fn cancel_reader(&mut self, reader_id: ReaderId) {
        let Some(id) = self.owners.remove(&reader_id) else {
            return;
        };
        let job = self.jobs.get_mut(&id).unwrap();
        let reader = job.readers.shift_remove(&reader_id).unwrap();
        if !job
            .readers
            .values()
            .any(|other| other.alias == reader.alias)
            && self.sources.get(&reader.alias) == Some(&id)
        {
            self.sources.remove(&reader.alias);
            job.sources.shift_remove(&reader.alias);
        }
        if job.readers.is_empty() {
            job.cancelled.cancel();
            if job.running.is_none() {
                self.jobs.shift_remove(&id);
            }
        } else if job.running.is_none() {
            job.priority = if job
                .readers
                .values()
                .any(|r| r.priority == Priority::V_foreground)
            {
                Priority::V_foreground
            } else {
                Priority::V_background
            };
        }
    }
    fn merge(&mut self, from: JobId, to: JobId) {
        let job = self.jobs.shift_remove(&from).unwrap();
        let shared = self.jobs.get_mut(&to).unwrap();
        if job.priority == Priority::V_foreground {
            shared.priority = job.priority;
        }
        for alias in job.sources {
            self.sources.insert(alias.clone(), to);
            shared.sources.insert(alias);
        }
        for (reader_id, reader) in job.readers {
            self.owners.insert(reader_id, to);
            shared.readers.insert(reader_id, reader);
        }
    }
    fn next_job(&self, limits: &Limits) -> Option<(JobId, Running)> {
        let running = self.jobs.values().filter_map(|job| job.running.as_ref());
        if running.clone().count() as u64 >= limits.max_concurrent_conversions {
            return None;
        }
        let source_bytes: u64 = running.clone().map(|job| job.reserved).sum();
        let background = running.filter(|job| job.background).count() as u64;
        let foreground_waiting = self
            .jobs
            .values()
            .any(|job| job.running.is_none() && job.priority == Priority::V_foreground);
        self.jobs
            .iter()
            .filter(|(_, job)| job.running.is_none())
            .find_map(|(&id, job)| {
                let reserved = contract::reservation(job.source.stat.bytes, limits.max_input_bytes);
                let is_background = job.priority == Priority::V_background;
                if is_background && foreground_waiting
                    || !contract::eligible(
                        source_bytes,
                        reserved,
                        is_background,
                        background,
                        limits,
                    )
                {
                    return None;
                }
                Some((
                    id,
                    Running {
                        background: is_background,
                        reserved,
                    },
                ))
            })
    }
}

pub(super) struct Queue {
    pub generation: String,
    limits: Limits,
    renderer: Arc<dyn KitRenderer>,
    state: Mutex<State>,
    changed: watch::Sender<()>,
}

pub(super) struct RequestLease(Arc<Queue>);
impl Drop for RequestLease {
    fn drop(&mut self) {
        self.0.state.lock().unwrap().request_leases -= 1;
        self.0.changed.send_replace(());
    }
}
pub(super) struct Ticket(Arc<Queue>, ReaderId);
impl Drop for Ticket {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().unwrap();
        state.cancel_reader(self.1);
        self.0.drain(&mut state);
    }
}

fn content_key(generation: &str, extension: Extension, bytes: &[u8]) -> String {
    let mut hash = Sha256::new();
    hash.update(extension.as_str());
    hash.update([0]);
    hash.update(contract::PDF_OPERATION);
    hash.update([0]);
    hash.update(bytes);
    format!("{generation}:{}", digest::hex(&hash.finalize()))
}

impl Queue {
    pub fn new(
        renderer: Arc<dyn KitRenderer>,
        limits: Limits,
    ) -> std::result::Result<Arc<Self>, String> {
        limits.validate()?;
        Ok(Arc::new(Self {
            generation: uuid::Uuid::new_v4().to_string(),
            limits,
            renderer,
            state: Mutex::new(State::default()),
            changed: watch::channel(()).0,
        }))
    }
    pub fn begin_request(self: &Arc<Self>) -> Result<RequestLease> {
        let mut state = self.state.lock().unwrap();
        if state.disposed {
            return Err(Failure::Cancelled);
        }
        state.request_leases += 1;
        Ok(RequestLease(self.clone()))
    }
    pub async fn read(
        self: &Arc<Self>,
        source: Source,
        priority: Priority,
        caller: &Cancellation,
    ) -> Response {
        let (rx, ticket) = {
            let mut state = self.state.lock().unwrap();
            active(&|| caller.is_cancelled())?;
            if state.disposed {
                return Err(Reason::V_unavailable.into());
            }
            if source
                .stat
                .bytes
                .is_some_and(|n| n > self.limits.max_input_bytes)
            {
                return Err(Reason::V_input_too_large.into());
            }
            if let Some(result) = state.from_alias(&source.alias) {
                return Ok(result);
            }
            let bg = priority == Priority::V_background;
            if state.owners.len() as u64 >= contract::reader_capacity(self.limits.max_readers, bg)
                || bg && self.limits.max_background_conversions == 0
            {
                return Err(Reason::V_busy.into());
            }
            let alias = source.alias.clone();
            let id = match state.sources.get(&alias).copied() {
                Some(id) => id,
                None => {
                    let queued = state.jobs.iter().filter(|(_, job)| job.running.is_none());
                    if queued.clone().count() as u64 >= self.limits.max_queued_jobs {
                        let obsolete = queued
                            .into_iter()
                            .find(|(_, job)| job.priority == Priority::V_background)
                            .map(|(&id, _)| id)
                            .filter(|_| !bg)
                            .ok_or(Reason::V_busy)?;
                        state.finish(obsolete, Err(Reason::V_busy.into()), &self.limits);
                    }
                    let id = state.next_id();
                    state.sources.insert(alias.clone(), id);
                    state.jobs.insert(
                        id,
                        Job {
                            source,
                            priority,
                            running: None,
                            cancelled: Cancellation::default(),
                            readers: IndexMap::new(),
                            sources: IndexSet::from([alias.clone()]),
                            key: None,
                        },
                    );
                    id
                }
            };
            let reader = state.next_id();
            let (reply, rx) = oneshot::channel();
            let job = state.jobs.get_mut(&id).unwrap();
            if !bg {
                job.priority = priority;
            }
            job.readers.insert(
                reader,
                Reader {
                    alias,
                    priority,
                    reply,
                },
            );
            state.owners.insert(reader, id);
            self.drain(&mut state);
            (rx, Ticket(self.clone(), reader))
        };
        let _registration = caller.attach(ticket)?;
        let result = rx.await;
        active(&|| caller.is_cancelled())?;
        result.unwrap_or_else(|_| Err(Reason::V_failed.into()))
    }
    fn drain(self: &Arc<Self>, state: &mut State) {
        while !state.disposed {
            let Some((id, running)) = state.next_job(&self.limits) else {
                break;
            };
            let job = state.jobs.get_mut(&id).unwrap();
            let source = job.source.clone();
            let cancelled = job.cancelled.clone();
            let reserved = running.reserved;
            job.running = Some(running);
            let queue = self.clone();
            let worker = std::thread::Builder::new()
                .name("office-preview".into())
                .spawn(move || {
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        queue.execute(id, source, reserved, &cancelled)
                    }))
                    .unwrap_or(Err(Reason::V_failed.into()));
                    let mut state = queue.state.lock().unwrap();
                    if let Err(error) = result {
                        state.finish(id, Err(error), &queue.limits);
                    }
                    queue.drain(&mut state);
                    queue.changed.send_replace(());
                });
            if worker.is_err() {
                state.finish(id, Err(Reason::V_failed.into()), &self.limits);
            }
        }
    }
    fn execute(
        &self,
        id: JobId,
        source: Source,
        reserved: u64,
        cancel: &Cancellation,
    ) -> Result<()> {
        let cancelled = || cancel.is_cancelled();
        active(&cancelled)?;
        let bytes = source.read(reserved, &cancelled)?;
        active(&cancelled)?;
        let key = content_key(&self.generation, source.extension, &bytes);
        {
            let mut state = self.state.lock().unwrap();
            active(&cancelled)?;
            if let Some(cached) = state.from_content(&key) {
                state.jobs.get_mut(&id).unwrap().key = Some(key);
                state.finish(id, Ok(cached), &self.limits);
                return Ok(());
            }
            if let Some(other) = state
                .digests
                .get(&key)
                .copied()
                .filter(|other| !state.jobs[other].cancelled.is_cancelled())
            {
                state.merge(id, other);
                return Ok(());
            }
            state.digests.insert(key.clone(), id);
            state.jobs.get_mut(&id).unwrap().key = Some(key.clone());
        }
        let pdf = Arc::new(output::render(
            &*self.renderer,
            &bytes,
            source.extension,
            self.limits.max_output_bytes,
            &cancelled,
        )?);
        let mut state = self.state.lock().unwrap();
        active(&cancelled)?;
        state.retain(&key, &pdf, &self.limits);
        state.finish(id, Ok(pdf), &self.limits);
        Ok(())
    }
    pub async fn close(&self) {
        let mut changed = self.changed.subscribe();
        {
            let mut state = self.state.lock().unwrap();
            state.disposed = true;
            for job in state.jobs.values() {
                job.cancelled.cancel();
            }
            let ids: Vec<_> = state.owners.keys().copied().collect();
            for id in ids {
                state.cancel_reader(id);
            }
            state.ready.clear();
            state.aliases.clear();
            state.cached_bytes = 0;
        }
        loop {
            {
                let state = self.state.lock().unwrap();
                if state.request_leases == 0 && state.jobs.is_empty() {
                    return;
                }
            }
            if changed.changed().await.is_err() {
                return;
            }
        }
    }
}
