//! Process-local job records, shared by the producer and session-scoped readers.
use crate::{
    desktop_tasks::JobRoster,
    job_output_pump::{start_pump, OutputSource, PumpSink},
    job_output_ring::{AppendOptions, Chunk, OutputRead, OutputRing},
    update_admission::Admission,
    wire::{WireNumber, WireText},
};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::{
    future::Future,
    sync::{Arc, Mutex, Weak},
};
use tokio::{sync::watch, task::JoinHandle};

#[path = "local_jobs/events.rs"]
mod events;
pub use events::{
    EventFilter, JobBindings, JobEvent, JobJournalEntry, Scope, SessionJobJournal, SettleCause,
    Subscription, ToolCall,
};

#[path = "local_jobs/ownership.rs"]
mod ownership;
pub use ownership::{Controller, JobConfig, JobOwners, JobRequest, LiveJobOwner};

#[path = "local_jobs/lifecycle.rs"]
mod lifecycle;
pub use lifecycle::{Cancellation, Hooks, Kill};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Running,
    Stopping,
    Completed,
    Killed,
    Failed,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TerminalStatus {
    Completed,
    Killed,
    Failed,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub status: TerminalStatus,
    pub detail: Option<WireText>,
    pub exit_code: Option<WireNumber>,
    pub result: Option<WireText>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Registration {
    pub id: WireText,
    pub kind: WireText,
    pub label: WireText,
    pub owner: Option<WireText>,
    pub output_limit_bytes: Option<u64>,
    pub started_at: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    id: WireText,
    kind: WireText,
    label: WireText,
    #[serde(skip_serializing_if = "Option::is_none")]
    owner: Option<WireText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output_limit_bytes: Option<u64>,
    status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    progress: Option<WireText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<WireText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    exit_code: Option<WireNumber>,
    started_at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    finished_at: Option<u64>,
    output: OutputView,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OutputView {
    total: u64,
    earliest: u64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    spill_paths: Vec<WireText>,
}

#[derive(Serialize)]
pub struct Read {
    chunks: Vec<Chunk>,
    lossy: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<WireText>,
    job: View,
}

struct Record {
    registration: Registration,
    owner_instance: Option<Arc<LiveJobOwner>>,
    status: Status,
    progress: Option<WireText>,
    detail: Option<WireText>,
    kill_reason: Option<WireText>,
    exit_code: Option<WireNumber>,
    result: Option<WireText>,
    finished_at: Option<u64>,
    output: OutputRing,
    spill_paths: Vec<Option<WireText>>,
    model_cursor: u64,
    result_delivered: bool,
    retain_bytes: u64,
    settled_retain_bytes: u64,
    lifecycle: lifecycle::Life,
    publications: events::Publications,
}

#[derive(Debug, Serialize)]
pub struct AccessError {
    pub code: &'static str,
    pub message: String,
}

#[derive(Clone)]
pub struct Producer(Arc<Mutex<Record>>);

impl Producer {
    pub fn id(&self) -> WireText {
        self.0.lock().unwrap().registration.id.clone()
    }

    pub fn append(&self, text: WireText, options: AppendOptions) -> bool {
        let mut record = self.0.lock().unwrap();
        if record.status.terminal() {
            return false;
        }
        let cap = record.retain_bytes;
        if !record.output.append(text, options, cap) {
            return false;
        }
        record.publish_output();
        drop(record);
        self.flush();
        true
    }

    pub fn update_progress(&self, line: WireText) -> bool {
        let mut record = self.0.lock().unwrap();
        if record.status.terminal() {
            return false;
        }
        record.progress = Some(line);
        let job = record.view();
        record.event(JobEvent::Progress { job });
        drop(record);
        self.flush();
        true
    }

    /// Called after the producer's cancellation hook accepts the request.
    #[cfg(test)]
    fn mark_stopping(&self, reason: Option<WireText>) -> bool {
        let mut record = self.0.lock().unwrap();
        if record.status.terminal() {
            return false;
        }
        record.status = Status::Stopping;
        if reason.is_some() {
            record.kill_reason = reason;
        }
        true
    }

    /// An owner awaits this handle after producer completion before calling settle.
    fn pump<F>(
        &self,
        sources: Vec<OutputSource>,
        poll_ms: f64,
        until: F,
    ) -> Result<JoinHandle<Result<Self, String>>, String>
    where
        F: Future + Send + 'static,
    {
        start_pump(sources, self.clone(), poll_ms, until)
    }

    fn settle(&self, outcome: Outcome, finished_at: u64, producer_reported: bool) -> bool {
        let committed = self
            .0
            .lock()
            .unwrap()
            .finish(outcome, finished_at, producer_reported);
        self.flush();
        committed
    }
}

impl PumpSink for Producer {
    fn append(&mut self, text: WireText, options: AppendOptions) {
        Producer::append(self, text, options);
    }

    fn spill(&mut self, source_index: usize, path: Option<WireText>) {
        let mut record = self.0.lock().unwrap();
        if record.status.terminal() {
            return;
        }
        if record.spill_paths.len() <= source_index {
            record.spill_paths.resize_with(source_index + 1, || None);
        }
        record.spill_paths[source_index] = path;
    }
}

/// Holds committed records in insertion order, as the original Host's Map does.
#[derive(Default)]
pub struct LocalJobs {
    records: Mutex<IndexMap<WireText, Producer>>,
    starting: Mutex<IndexMap<WireText, Option<Arc<LiveJobOwner>>>>,
    admission: Admission,
    shutdown: tokio::sync::Mutex<()>,
    events: Arc<events::Hub>,
    owners: Option<Arc<dyn JobOwners>>,
    attached_owners: Mutex<Vec<Weak<LiveJobOwner>>>,
    controllers: Arc<ownership::Controllers>,
    config: JobConfig,
}

impl LocalJobs {
    fn stage(&self, registration: Registration) -> Producer {
        Producer(Arc::new(Mutex::new(Record {
            registration,
            owner_instance: None,
            status: Status::Running,
            progress: None,
            detail: None,
            kill_reason: None,
            exit_code: None,
            result: None,
            finished_at: None,
            output: OutputRing::default(),
            spill_paths: Vec::new(),
            model_cursor: 0,
            result_delivered: false,
            retain_bytes: self.config.retain_bytes.get(),
            settled_retain_bytes: self.config.settled_retain_bytes.get(),
            lifecycle: lifecycle::Life::default(),
            publications: events::Publications::new(self.events.clone()),
        })))
    }

    fn commit(&self, job: &Producer) -> Result<(), AccessError> {
        let id = job.0.lock().unwrap().registration.id.clone();
        let mut records = self.records.lock().unwrap();
        match records.entry(id) {
            indexmap::map::Entry::Vacant(entry) => {
                let mut record = job.0.lock().unwrap();
                record.publish_registered();
                entry.insert(job.clone());
                drop(records);
                drop(record);
                job.flush();
                Ok(())
            }
            indexmap::map::Entry::Occupied(_) => Err(AccessError {
                code: "JOB_ID_COLLISION",
                message: "A job already has this ID".into(),
            }),
        }
    }
}

include!("local_jobs/derived.rs");

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> WireText {
        WireText(value.encode_utf16().collect())
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "job record parity is verified on Windows")]
    fn staged_output_is_private_then_consumed_at_most_once_after_settlement() {
        let jobs = LocalJobs::default();
        let id = text("test-1");
        let owner = text("session-1");
        let producer = jobs.stage(Registration {
            id: id.clone(),
            kind: text("test"),
            label: text("Background work"),
            owner: Some(owner.clone()),
            output_limit_bytes: None,
            started_at: 10,
        });
        let original = text(&"a".repeat(17_000));
        producer.append(original.clone(), AppendOptions::default());
        producer.update_progress(text("initializing"));
        assert!(jobs.list(Some(&owner)).is_empty());

        jobs.commit(&producer).unwrap();
        assert_eq!(jobs.list(Some(&owner)).len(), 1);
        assert!(jobs.list(None).is_empty());
        assert!(matches!(
            jobs.get(&id, None),
            Err(AccessError {
                code: "JOB_FOREIGN_SESSION",
                ..
            })
        ));
        assert_eq!(
            jobs.read_at(&id, 0, Some(&owner)).unwrap().chunks[0].text,
            original
        );

        producer.mark_stopping(Some(text("user request")));
        assert!(producer.settle(
            Outcome {
                status: TerminalStatus::Killed,
                detail: Some(text("producer stopped")),
                exit_code: None,
                result: Some(text("one result")),
            },
            20,
            true
        ));
        assert!(!producer.settle(
            Outcome {
                status: TerminalStatus::Completed,
                detail: None,
                exit_code: None,
                result: None,
            },
            21,
            true
        ));
        assert!(!producer.append(text("late text"), AppendOptions::default()));

        let first = jobs.read(&id, Some(&owner)).unwrap();
        assert_eq!(first.chunks[0].text, original);
        assert_eq!(first.result, Some(text("one result")));
        assert_eq!(
            first.job.detail,
            Some(text("producer stopped; user request"))
        );
        assert_eq!(first.job.progress, None);
        assert_eq!(first.job.output.earliest, 17_000 - 16_384);
        let second = jobs.read(&id, Some(&owner)).unwrap();
        assert!(second.chunks.is_empty());
        assert_eq!(second.result, None);
        assert_eq!(second.job.finished_at, Some(20));
    }
}
