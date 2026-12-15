//! Owner-scoped job notifications and lifecycle records for the owning Session.
use super::*;
use crate::{
    sqlite_sessions::SessionEventInput,
    wire::MaybeMissing,
    wire_records::port_types_fd6afd7962d7::{
        event_SessionEvent_0f0768d8a8f4, event_SessionEvent_64d401887224,
        N_16_T_JobSettledData_f_status, T_JobRegisteredData, T_JobSettleCause,
        T_JobSettledData, T_JobToolCall,
    },
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, VecDeque},
    ops::Bound::{Excluded, Unbounded},
    panic::{catch_unwind, AssertUnwindSafe},
    sync::Weak,
};

#[derive(Clone)]
pub struct Scope(Arc<Option<Scope>>);

impl Scope {
    pub fn new(parent: Option<Self>) -> Self {
        Self(Arc::new(parent))
    }

    pub(super) fn chain(&self) -> Vec<Self> {
        let mut chain = Vec::new();
        let mut current = Some(self.clone());
        while let Some(scope) = current {
            current = scope.0.as_ref().clone();
            chain.push(scope);
        }
        chain.reverse();
        chain
    }

    pub(super) fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

pub enum EventFilter {
    Owner(WireText),
    All,
    Scope(Option<Scope>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SettleCause {
    #[default]
    Producer,
    Kill,
    Teardown,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum JobEvent {
    Registered {
        job: View,
    },
    Progress {
        job: View,
    },
    Stopping {
        job: View,
    },
    Removed {
        job: View,
    },
    Settled {
        job: View,
        cause: SettleCause,
        awaited: bool,
    },
    Output {
        id: WireText,
        #[serde(skip_serializing_if = "Option::is_none")]
        owner: Option<WireText>,
        total: u64,
    },
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolCall {
    pub call_id: WireText,
    pub root_call_id: WireText,
}

#[derive(Serialize)]
#[serde(tag = "type", content = "data")]
pub enum JobJournalEntry {
    #[serde(rename = "job/registered")]
    Registered(T_JobRegisteredData),
    #[serde(rename = "job/settled")]
    Settled(T_JobSettledData),
}

impl JobJournalEntry {
    pub fn owner(&self) -> &WireText {
        match self {
            Self::Registered(record) => record.f_owner.value(),
            Self::Settled(record) => record.f_owner.value(),
        }
    }

    pub(crate) fn session_input(&self) -> Result<SessionEventInput, String> {
        match self {
            Self::Registered(record) => event_SessionEvent_0f0768d8a8f4(record),
            Self::Settled(record) => event_SessionEvent_64d401887224(record),
        }
    }
}

pub trait SessionJobJournal: Send + Sync {
    fn append(&self, entry: &JobJournalEntry) -> Result<(), String>;
}

#[derive(Default)]
pub struct JobBindings {
    pub scope: Option<Scope>,
    pub journal: Option<Arc<dyn SessionJobJournal>>,
    pub tool_call: Option<ToolCall>,
}

type Listener = Arc<dyn Fn(&JobEvent) + Send + Sync>;

#[derive(Default)]
struct Subscriptions {
    next: u64,
    closed: bool,
    entries: BTreeMap<u64, (EventFilter, Listener)>,
}

#[derive(Default)]
pub(super) struct Hub(Mutex<Subscriptions>);

pub struct Subscription {
    hub: Weak<Hub>,
    id: u64,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(hub) = self.hub.upgrade() {
            let entry = hub.0.lock().unwrap().entries.remove(&self.id);
            drop(entry);
        }
    }
}

impl Hub {
    fn subscribe(
        self: &Arc<Self>,
        filter: EventFilter,
        listener: Listener,
    ) -> Option<Subscription> {
        let mut state = self.0.lock().unwrap();
        if state.closed {
            return None;
        }
        let id = state.next;
        state.next = id.checked_add(1).expect("subscription id overflow");
        state.entries.insert(id, (filter, listener));
        Some(Subscription {
            hub: Arc::downgrade(self),
            id,
        })
    }

    pub(super) fn close(&self) {
        let entries = {
            let mut state = self.0.lock().unwrap();
            state.closed = true;
            std::mem::take(&mut state.entries)
        };
        drop(entries);
    }

    fn deliver_in(&self, event: &JobEvent, matches: impl Fn(&EventFilter) -> bool) {
        let mut after = None;
        loop {
            let next = {
                let state = self.0.lock().unwrap();
                state
                    .entries
                    .range((after.map_or(Unbounded, Excluded), Unbounded))
                    .find(|(_, (filter, _))| matches(filter))
                    .map(|(&id, (_, listener))| (id, listener.clone()))
            };
            let Some((id, listener)) = next else { return };
            after = Some(id);
            if catch_unwind(AssertUnwindSafe(|| listener(event))).is_err() {
                eprintln!("jobs: event listener threw");
            }
        }
    }
}

impl LocalJobs {
    pub fn subscribe(
        &self,
        filter: EventFilter,
        listener: impl Fn(&JobEvent) + Send + Sync + 'static,
    ) -> Option<Subscription> {
        self.events.subscribe(filter, Arc::new(listener))
    }
}

enum Delivery {
    Event(JobEvent),
    Journal(Arc<dyn SessionJobJournal>, JobJournalEntry),
    Release(watch::Sender<bool>),
}

pub(super) struct Publications {
    hub: Arc<Hub>,
    pub(super) bindings: JobBindings,
    committed: bool,
    draining: bool,
    queue: VecDeque<Delivery>,
    idle: watch::Sender<bool>,
}

impl Publications {
    pub(super) fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            bindings: JobBindings::default(),
            committed: false,
            draining: false,
            queue: VecDeque::new(),
            idle: watch::channel(true).0,
        }
    }

    fn enqueue(&mut self, item: Delivery) {
        self.idle.send_replace(false);
        self.queue.push_back(item);
    }
}

impl Record {
    fn registered_data(&self) -> Option<T_JobRegisteredData> {
        let entry = &self.registration;
        Some(T_JobRegisteredData {
            f_jobId: entry.id.clone().into(),
            f_owner: entry.owner.clone()?.into(),
            f_kind: entry.kind.clone(),
            f_label: entry.label.clone(),
            f_startedAt: WireNumber::from_finite(entry.started_at as f64)?,
            f_toolCall: self.publications.bindings.tool_call.as_ref().map_or(
                MaybeMissing::Missing,
                |call| MaybeMissing::Present(T_JobToolCall {
                    f_callId: call.call_id.clone().into(),
                    f_rootCallId: call.root_call_id.clone().into(),
                }),
            ),
        })
    }

    pub(super) fn publish_registered(&mut self) {
        self.publications.committed = true;
        if let (Some(journal), Some(data)) = (
            self.publications.bindings.journal.clone(),
            self.registered_data(),
        ) {
            self.publications.enqueue(Delivery::Journal(
                journal,
                JobJournalEntry::Registered(data),
            ));
        }
        self.event(JobEvent::Registered { job: self.view() });
    }

    pub(super) fn event(&mut self, event: JobEvent) {
        if self.publications.committed {
            self.publications.enqueue(Delivery::Event(event));
        }
    }

    pub(super) fn publish_output(&mut self) {
        self.event(JobEvent::Output {
            id: self.registration.id.clone(),
            owner: self.registration.owner.clone(),
            total: self.output.total(),
        });
    }

    pub(super) fn publish_settled(
        &mut self,
        cause: SettleCause,
        awaited: bool,
        producer_reported: bool,
        signal: watch::Sender<bool>,
    ) {
        let status = match self.status {
            Status::Completed => "completed",
            Status::Killed => "killed",
            Status::Failed => "failed",
            Status::Running => "running",
            Status::Stopping => "stopping",
        };
        let wire_cause = match cause {
            SettleCause::Producer => "producer",
            SettleCause::Kill => "kill",
            SettleCause::Teardown => "teardown",
        };
        if let (Some(journal), Some(registration), Some(finished_at), Some(status), Some(wire_cause)) = (
            self.publications.bindings.journal.clone(),
            self.registered_data(),
            self.finished_at.and_then(|time| WireNumber::from_finite(time as f64)),
            N_16_T_JobSettledData_f_status::from_wire_value(status),
            T_JobSettleCause::from_wire_value(wire_cause),
        ) {
            self.publications.enqueue(Delivery::Journal(
                journal,
                JobJournalEntry::Settled(T_JobSettledData {
                    f_jobId: registration.f_jobId,
                    f_owner: registration.f_owner,
                    f_kind: registration.f_kind,
                    f_label: registration.f_label,
                    f_startedAt: registration.f_startedAt,
                    f_toolCall: registration.f_toolCall,
                    f_finishedAt: finished_at,
                    f_status: status,
                    f_cause: wire_cause,
                    f_producerReported: producer_reported,
                    f_detail: self.detail.clone().map_or(MaybeMissing::Missing, MaybeMissing::Present),
                }),
            ));
        }
        self.publications.enqueue(Delivery::Release(signal));
        self.event(JobEvent::Settled {
            job: self.view(),
            cause,
            awaited,
        });
        self.publish_output();
    }
}

impl Producer {
    /// The record lock orders publication with mutation. Foreign callbacks run
    /// outside it and may enqueue further events, which the same drain picks up.
    pub(super) fn flush(&self) {
        let (hub, owner, scope) = {
            let mut record = self.0.lock().unwrap();
            if record.publications.draining || record.publications.queue.is_empty() {
                return;
            }
            record.publications.draining = true;
            let owner = record.registration.owner.clone();
            let scope = owner
                .as_ref()
                .and(record.publications.bindings.scope.clone());
            (record.publications.hub.clone(), owner, scope)
        };
        loop {
            let next = {
                let mut record = self.0.lock().unwrap();
                match record.publications.queue.pop_front() {
                    Some(delivery) => delivery,
                    None => {
                        record.publications.draining = false;
                        record.publications.idle.send_replace(true);
                        return;
                    }
                }
            };
            match next {
                Delivery::Event(event) => hub.emit(owner.as_ref(), scope.as_ref(), &event),
                Delivery::Journal(journal, entry) => {
                    match catch_unwind(AssertUnwindSafe(|| journal.append(&entry))) {
                        Ok(Ok(())) => {}
                        Ok(Err(error)) => eprintln!("jobs: failed to record lifecycle: {error}"),
                        Err(_) => eprintln!("jobs: lifecycle recorder panicked"),
                    }
                }
                Delivery::Release(signal) => {
                    signal.send_replace(true);
                }
            }
        }
    }

    pub(super) async fn flushed(&self) {
        let mut idle = self.0.lock().unwrap().publications.idle.subscribe();
        let _ = idle.wait_for(|value| *value).await;
    }
}

include!("events_derived.rs");

#[cfg(test)]
mod tests {
    use super::*;
    use std::{future::Future, task::Poll};

    fn text(value: &str) -> WireText {
        WireText(value.encode_utf16().collect())
    }

    fn stage(jobs: &LocalJobs, id: &str, owner: Option<&str>) -> Producer {
        jobs.stage(Registration {
            id: text(id),
            kind: text("test"),
            label: text("test job"),
            owner: owner.map(text),
            output_limit_bytes: None,
            started_at: 100,
        })
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "job event routing is verified on Windows")]
    fn owner_and_scope_filters_preserve_layer_order_and_disposal() {
        let jobs = LocalJobs::default();
        let root = Scope::new(None);
        let child = Scope::new(Some(root.clone()));
        let other = Scope::new(None);
        let seen = Arc::new(Mutex::new(Vec::new()));
        let add = |filter, label| {
            let seen = seen.clone();
            jobs.subscribe(filter, move |_| seen.lock().unwrap().push(label))
                .unwrap()
        };
        let _child = add(EventFilter::Scope(Some(child.clone())), "child");
        let wrong_owner = add(EventFilter::Owner(text("other")), "other owner");
        let _other_scope = add(EventFilter::Scope(Some(other)), "other scope");
        let _root = add(EventFilter::Scope(Some(root)), "root");
        let _global = add(EventFilter::Scope(None), "global");
        let _failed = jobs
            .subscribe(EventFilter::All, |_| panic!("listener failure"))
            .unwrap();
        let _all = add(EventFilter::All, "all");
        let _owner = add(EventFilter::Owner(text("owner")), "owner");

        let owned = stage(&jobs, "owned", Some("owner"));
        owned.0.lock().unwrap().publications.bindings.scope = Some(child);
        jobs.commit(&owned).unwrap();
        assert_eq!(
            std::mem::take(&mut *seen.lock().unwrap()),
            ["all", "owner", "global", "root", "child"]
        );

        drop(wrong_owner);
        jobs.commit(&stage(&jobs, "unowned", None)).unwrap();
        assert_eq!(*seen.lock().unwrap(), ["all", "owner", "global"]);
    }

    struct Journal(Arc<Mutex<Vec<serde_json::Value>>>);
    impl SessionJobJournal for Journal {
        fn append(&self, entry: &JobJournalEntry) -> Result<(), String> {
            self.0
                .lock()
                .unwrap()
                .push(serde_json::to_value(entry).unwrap());
            Ok(())
        }
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "job event ordering is verified on Windows")]
    async fn journal_and_waiter_release_precede_settlement_notification() {
        let jobs = LocalJobs::default();
        let trace = Arc::new(Mutex::new(Vec::new()));
        let job = stage(&jobs, "owned", Some("owner"));
        job.0.lock().unwrap().publications.bindings = JobBindings {
            scope: None,
            journal: Some(Arc::new(Journal(trace.clone()))),
            tool_call: Some(ToolCall {
                call_id: text("subcall"),
                root_call_id: text("root-call"),
            }),
        };
        let listener = {
            let trace = trace.clone();
            let job = job.clone();
            jobs.subscribe(EventFilter::All, move |event| {
                if matches!(event, JobEvent::Settled { .. }) {
                    assert!(job.0.lock().unwrap().lifecycle.is_settled());
                }
                trace
                    .lock()
                    .unwrap()
                    .push(serde_json::to_value(event).unwrap());
            })
            .unwrap()
        };
        job.append(text("before registration"), AppendOptions::default());
        assert!(trace.lock().unwrap().is_empty());
        jobs.commit(&job).unwrap();
        job.append(text("after registration"), AppendOptions::default());

        let id = text("owned");
        let owner = text("owner");
        let mut waiting = std::pin::pin!(jobs.wait(&id, Some(&owner), 3000.0, None));
        std::future::poll_fn(|context| {
            assert!(waiting.as_mut().poll(context).is_pending());
            Poll::Ready(())
        })
        .await;
        job.settle(
            Outcome {
                status: TerminalStatus::Completed,
                detail: None,
                exit_code: None,
                result: None,
            },
            150,
            true,
        );
        assert_eq!(waiting.await.unwrap().status, Status::Completed);
        jobs.remove(&id, Some(&owner)).unwrap();
        drop(listener);

        let trace = trace.lock().unwrap();
        let types = trace
            .iter()
            .map(|event| event["type"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            types,
            [
                "job/registered",
                "registered",
                "output",
                "job/settled",
                "settled",
                "output",
                "removed"
            ]
        );
        assert_eq!(trace[0]["data"]["toolCall"]["rootCallId"], "root-call");
        assert_eq!(trace[3]["data"]["producerReported"], true);
        assert_eq!(trace[4]["awaited"], true);
    }
}
