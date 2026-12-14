//! Start, cancellation, settlement, and service shutdown for local jobs.
use super::*;
use crate::job_output_pump::{node_timer, timer_error_value};
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::oneshot;

type CancelFn = dyn Fn(Option<WireText>) -> Result<(), WireText> + Send + Sync;
pub type Cancellation = watch::Receiver<bool>;

pub struct Hooks<F> {
    pub cancel: Arc<CancelFn>,
    pub done: F,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Kill {
    Requested,
    AlreadyFinished,
}

#[derive(Default)]
pub(super) struct Life {
    cancel: Option<Arc<CancelFn>>,
    cancelling: usize,
    teardown_started: bool,
    deferred: Option<(Outcome, u64, bool)>,
    cause: SettleCause,
    waiters: usize,
    settled: watch::Sender<bool>,
}

#[cfg(test)]
impl Life {
    pub(super) fn is_settled(&self) -> bool {
        *self.settled.borrow()
    }
}

struct Reservation<'a> {
    registry: &'a LocalJobs,
    id: WireText,
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        self.registry
            .starting
            .lock()
            .unwrap()
            .shift_remove(&self.id);
    }
}

struct WaitTicket(Option<Producer>);

impl WaitTicket {
    fn leave(&mut self, record: &mut Record) {
        if self.0.take().is_some() {
            record.lifecycle.waiters -= 1;
        }
    }
}

impl Drop for WaitTicket {
    fn drop(&mut self) {
        if let Some(job) = self.0.take() {
            job.0.lock().unwrap().lifecycle.waiters -= 1;
        }
    }
}

fn text(s: &str) -> WireText {
    WireText(s.encode_utf16().collect())
}

fn failure(detail: WireText) -> Outcome {
    Outcome {
        status: TerminalStatus::Failed,
        detail: Some(detail),
        exit_code: None,
        result: None,
    }
}

fn error(code: &'static str, message: impl Into<String>) -> AccessError {
    AccessError {
        code,
        message: message.into(),
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

async fn signalled(mut signal: watch::Receiver<bool>) {
    if signal.wait_for(|value| *value).await.is_err() {
        // Dropping an upstream handle without sending is not an abort.
        std::future::pending::<()>().await;
    }
}

impl Record {
    pub(super) fn finish(
        &mut self,
        outcome: Outcome,
        finished_at: u64,
        producer_reported: bool,
    ) -> bool {
        if self.lifecycle.cancelling > 0 {
            if self.lifecycle.deferred.is_none() {
                self.lifecycle.deferred = Some((outcome, finished_at, producer_reported));
                return true;
            }
            return false;
        }
        if !self.settle(outcome, finished_at) {
            return false;
        }
        self.lifecycle.cancel = None;
        self.publish_settled(
            self.lifecycle.cause,
            self.lifecycle.waiters > 0,
            producer_reported,
            self.lifecycle.settled.clone(),
        );
        true
    }
}

impl Producer {
    fn settled(&self) -> watch::Receiver<bool> {
        self.0.lock().unwrap().lifecycle.settled.subscribe()
    }

    fn cancel(&self, reason: Option<WireText>, teardown: bool) -> Result<Kill, AccessError> {
        let cancel = {
            let mut record = self.0.lock().unwrap();
            if record.status.terminal() {
                return Ok(Kill::AlreadyFinished);
            }
            if teardown && record.lifecycle.teardown_started {
                return Ok(Kill::Requested);
            }
            let cancel = record
                .lifecycle
                .cancel
                .clone()
                .expect("a committed live producer has a cancel hook");
            record.lifecycle.cancelling += 1;
            if teardown {
                record.lifecycle.teardown_started = true;
                record.lifecycle.cause = SettleCause::Teardown;
            }
            cancel
        };
        // A producer may append output or settle from inside cancellation.
        let reply = catch_unwind(AssertUnwindSafe(|| cancel(reason.clone())))
            .unwrap_or_else(|_| Err(text("producer cancel panicked")));
        let mut record = self.0.lock().unwrap();
        record.lifecycle.cancelling -= 1;
        if reply.is_ok() {
            record.status = Status::Stopping;
            if !teardown {
                record.lifecycle.cause = SettleCause::Kill;
                if reason.is_some() {
                    record.kill_reason = reason;
                }
            }
            let job = record.view();
            record.event(JobEvent::Stopping { job });
        }
        if let Err(detail) = &reply {
            if teardown {
                let mut explanation = text(TEARDOWN_CANCEL_PREFIX);
                explanation.0.extend_from_slice(&detail.0);
                eprintln!("{}", String::from_utf16_lossy(&explanation.0));
                record.lifecycle.deferred = Some((failure(explanation), now(), false));
            }
        }
        if record.lifecycle.cancelling == 0 {
            if let Some((outcome, finished_at, reported)) = record.lifecycle.deferred.take() {
                record.finish(outcome, finished_at, reported);
            }
        }
        drop(record);
        self.flush();
        reply
            .map(|()| Kill::Requested)
            .map_err(|detail| error("JOB_CANCEL_FAILED", String::from_utf16_lossy(&detail.0)))
    }
}

impl LocalJobs {
    pub fn start<F, R>(
        self: &Arc<Self>,
        request: JobRequest,
        sources: Vec<OutputSource>,
        run: R,
    ) -> Result<WireText, AccessError>
    where
        F: Future<Output = Result<Outcome, WireText>> + Send + 'static,
        R: FnOnce(Producer) -> Result<Hooks<F>, WireText>,
    {
        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|failure| error("JOB_RUNTIME_UNAVAILABLE", failure.to_string()))?;
        let _admission = self
            .admission
            .enter()
            .ok_or_else(|| error("JOB_REGISTRY_STOPPED", "jobs service disposed"))?;
        let owner = self.resolve_owner(request.owner.as_ref())?;
        if !self.can_serve(owner.as_deref()) {
            return Err(error("JOB_CONTROLLER_UNAVAILABLE", CONTROLLER_MISSING));
        }
        if request.kind.0.is_empty() {
            return Err(error(
                "INVALID_JOB_KIND",
                "invalid job kind: expected a non-empty string",
            ));
        }
        if request.label.0.is_empty() {
            return Err(error(
                "INVALID_JOB_LABEL",
                "invalid job label: expected a non-empty string",
            ));
        }
        if let Some(limit) = request.output_limit_bytes {
            if limit == 0 || limit > 9_007_199_254_740_991 {
                return Err(error(
                    "INVALID_OUTPUT_LIMIT",
                    format!(
                        "invalid outputLimitBytes: expected a positive safe integer, got {limit}"
                    ),
                ));
            }
        }
        let _owner = owner
            .as_ref()
            .map(|owner| {
                owner
                    .admit(self)
                    .ok_or_else(|| ownership::owner_not_live(owner.id()))
            })
            .transpose()?;
        if let Some(owner) = &owner {
            self.remember_owner(owner);
        }
        let reservation = self.reserve(&request.kind, owner.as_ref())?;
        let id = reservation.id.clone();
        let bindings = match &owner {
            Some(owner) => owner.bindings(request.tool_call),
            None => JobBindings::default(),
        };
        let job = self.stage(Registration {
            id: id.clone(),
            kind: request.kind,
            label: request.label,
            owner: request.owner,
            output_limit_bytes: request.output_limit_bytes,
            started_at: 0,
        });
        job.0.lock().unwrap().owner_instance = owner;
        let hooks = run(job.clone())
            .map_err(|detail| error("JOB_START_FAILED", String::from_utf16_lossy(&detail.0)))?;
        {
            let mut record = job.0.lock().unwrap();
            record.registration.started_at = now();
            record.lifecycle.cancel = Some(hooks.cancel);
            record.publications.bindings = bindings;
        }
        self.commit(&job)?;
        let settled = job.settled();
        let (finished, pump_until) = oneshot::channel();
        let pump = if sources.is_empty() {
            None
        } else {
            let sources = sources
                .into_iter()
                .map(|source| {
                    source.contain_read_failure(|message| {
                        eprintln!("jobs: output source failed; its stream stops here: {message}")
                    })
                })
                .collect();
            let pump_settled = settled.clone();
            Some(
                job.pump(sources, self.config.pump_poll_ms.get() as f64, async move {
                    tokio::select! {
                        _ = pump_until => {},
                        _ = signalled(pump_settled) => {},
                    }
                })
                .expect("configured polling interval is valid"),
            )
        };
        let mut done = runtime.spawn(hooks.done);
        runtime.spawn(async move {
            let completion = tokio::select! {
                biased;
                _ = signalled(settled) => {
                    done.abort();
                    return;
                },
                completion = &mut done => completion,
            };
            let (outcome, reported) = match completion {
                Ok(Ok(outcome)) => (outcome, true),
                Ok(Err(detail)) => {
                    eprintln!(
                        "jobs: producer completion failed: {}",
                        String::from_utf16_lossy(&detail.0)
                    );
                    (failure(detail), false)
                }
                Err(error) => {
                    eprintln!("jobs: producer completion task failed: {error}");
                    (failure(text(&error.to_string())), false)
                }
            };
            let _ = finished.send(());
            if let Some(pump) = pump {
                let _ = pump.await;
            }
            job.settle(outcome, now(), reported);
        });
        Ok(id)
    }

    fn reserve(
        &self,
        kind: &WireText,
        owner: Option<&Arc<LiveJobOwner>>,
    ) -> Result<Reservation<'_>, AccessError> {
        let mut pending = self.starting.lock().unwrap();
        let records = self.records.lock().unwrap();
        let active = records
            .values()
            .filter(|job| {
                let record = job.0.lock().unwrap();
                ownership::same_owner(record.owner_instance.as_ref(), owner)
                    && !record.status.terminal()
            })
            .count();
        let starting = pending
            .iter()
            .filter(|(id, candidate)| {
                !records.contains_key(*id) && ownership::same_owner(candidate.as_ref(), owner)
            })
            .count();
        let limit = self.config.max_concurrent_jobs_per_owner.get();
        if (active + starting) as u64 >= limit {
            return Err(error(
                "JOB_LIMIT_REACHED",
                format!("{LIMIT_PREFIX}{limit}{LIMIT_SUFFIX}"),
            ));
        }
        let id = loop {
            let mut id = kind.clone();
            let uuid = uuid::Uuid::new_v4().simple().to_string();
            id.0.push(u16::from(b'-'));
            id.0.extend(uuid[..16].encode_utf16());
            if !pending.contains_key(&id) && !records.contains_key(&id) {
                break id;
            }
        };
        pending.insert(id.clone(), owner.cloned());
        Ok(Reservation { registry: self, id })
    }

    pub fn kill(
        &self,
        id: &WireText,
        caller: Option<&WireText>,
        reason: Option<WireText>,
    ) -> Result<Kill, AccessError> {
        self.expect(id, caller)?.cancel(reason, false)
    }

    pub async fn wait(
        &self,
        id: &WireText,
        caller: Option<&WireText>,
        timeout_ms: f64,
        cancellation: Option<Cancellation>,
    ) -> Result<View, AccessError> {
        let job = self.expect(id, caller)?;
        if !timeout_ms.is_finite() || timeout_ms <= 0.0 {
            return Err(error(
                "INVALID_WAIT_TIMEOUT",
                format!("{WAIT_TIMEOUT_PREFIX}{}", timer_error_value(timeout_ms)),
            ));
        }
        let (settled, mut ticket) = {
            let mut record = job.0.lock().unwrap();
            let signal = record.lifecycle.settled.subscribe();
            if record.status.terminal() {
                (signal, WaitTicket(None))
            } else {
                if cancellation.as_ref().is_some_and(|signal| *signal.borrow()) {
                    return Err(error("AbortError", WAIT_ABORTED));
                }
                if timeout_ms > f64::from(i32::MAX) {
                    return Err(error("INVALID_WAIT_TIMEOUT", "deadline timeoutMs must be a positive finite number no greater than 2147483647"));
                }
                record.lifecycle.waiters += 1;
                (signal, WaitTicket(Some(job.clone())))
            }
        };
        if ticket.0.is_some() {
            let cancelled = async move {
                match cancellation {
                    Some(signal) => signalled(signal).await,
                    None => std::future::pending::<()>().await,
                }
            };
            let aborted = tokio::select! {
                biased;
                _ = signalled(settled.clone()) => false,
                _ = cancelled => true,
                _ = tokio::time::sleep(node_timer(timeout_ms)) => false,
            };
            let mut record = job.0.lock().unwrap();
            ticket.leave(&mut record);
            if !record.status.terminal() {
                return if aborted {
                    Err(error("AbortError", WAIT_ABORTED))
                } else {
                    Ok(record.view())
                };
            }
        }
        signalled(settled).await;
        let record = job.0.lock().unwrap();
        Ok(record.view())
    }

    pub fn remove(&self, id: &WireText, caller: Option<&WireText>) -> Result<(), AccessError> {
        self.remove_record(id, caller, None)
    }

    fn remove_record(
        &self,
        id: &WireText,
        caller: Option<&WireText>,
        expected: Option<&Producer>,
    ) -> Result<(), AccessError> {
        let mut records = self.records.lock().unwrap();
        let job = records.get(id).cloned().ok_or_else(|| {
            error(
                "JOB_NOT_FOUND",
                format!("unknown job {}", String::from_utf16_lossy(&id.0)),
            )
        })?;
        if expected.is_some_and(|expected| !Arc::ptr_eq(&expected.0, &job.0)) {
            return Ok(());
        }
        let mut record = job.0.lock().unwrap();
        if !record.visible_to(caller) {
            return Err(error(
                "JOB_FOREIGN_SESSION",
                format!(
                    "job {} belongs to another session",
                    String::from_utf16_lossy(&id.0)
                ),
            ));
        }
        if !record.status.terminal() {
            return Err(error(
                "JOB_STILL_ACTIVE",
                format!(
                    "job {} is still {}; kill it and wait for settlement before removing it",
                    String::from_utf16_lossy(&id.0),
                    record.status.as_str()
                ),
            ));
        }
        records.shift_remove(id);
        let view = record.view();
        record.event(JobEvent::Removed { job: view });
        drop(record);
        drop(records);
        job.flush();
        Ok(())
    }

    pub(super) async fn dispose_owned(&self, owner: &Arc<LiveJobOwner>) {
        let jobs = self
            .records
            .lock()
            .unwrap()
            .values()
            .filter(|job| {
                ownership::same_owner(job.0.lock().unwrap().owner_instance.as_ref(), Some(owner))
            })
            .cloned()
            .collect();
        self.dispose_records(jobs, OWNER_DISPOSED).await;
    }

    pub async fn dispose(&self) {
        let _shutdown = self.shutdown.lock().await;
        self.admission.stop();
        self.admission.drain().await;
        let jobs: Vec<_> = self.records.lock().unwrap().values().cloned().collect();
        self.dispose_records(jobs, SERVICE_DISPOSED).await;
        let owners = std::mem::take(&mut *self.attached_owners.lock().unwrap());
        for owner in owners.into_iter().filter_map(|owner| owner.upgrade()) {
            owner.detach(self);
        }
        self.events.close();
    }

    async fn dispose_records(&self, jobs: Vec<Producer>, reason: &str) {
        for job in &jobs {
            let _ = job.cancel(Some(text(reason)), true);
        }
        for job in &jobs {
            signalled(job.settled()).await;
        }
        for job in jobs {
            let (id, owner) = {
                let entry = job.0.lock().unwrap();
                (
                    entry.registration.id.clone(),
                    entry.registration.owner.clone(),
                )
            };
            let _ = self.remove_record(&id, owner.as_ref(), Some(&job));
            job.flushed().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job_output_pump::SourceRead;
    use std::{
        sync::atomic::{AtomicBool, Ordering},
        time::Duration,
    };

    fn request() -> JobRequest {
        JobRequest {
            kind: text("test"),
            label: text("test work"),
            owner: None,
            tool_call: None,
            output_limit_bytes: None,
        }
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "job lifecycle is verified on Windows")]
    async fn cancellation_finishes_output_before_terminal_reads() {
        let jobs = Arc::new(LocalJobs::default());
        let _controller = jobs.attach_controller(None);
        let (finished, until) = oneshot::channel();
        let finished = Mutex::new(Some(finished));
        let stopping = Arc::new(AtomicBool::new(false));
        let output_stopping = stopping.clone();
        let source = OutputSource::new(None, move |offset| {
            let (value, next_offset) = match offset {
                0 => ("first", 1),
                1 if output_stopping.load(Ordering::Acquire) => ("last", 2),
                _ => ("", offset),
            };
            Ok(SourceRead {
                text: text(value),
                next_offset,
                lossy: false,
                spill_path: None,
            })
        });
        let id = jobs
            .start(request(), vec![source], |producer| {
                producer.append(text("initial"), AppendOptions::default());
                Ok(Hooks {
                    cancel: Arc::new(move |_| {
                        stopping.store(true, Ordering::Release);
                        let _ = finished.lock().unwrap().take().unwrap().send(Outcome {
                            status: TerminalStatus::Killed,
                            detail: Some(text("process stopped")),
                            exit_code: None,
                            result: Some(text("report")),
                        });
                        Ok(())
                    }),
                    done: async move { until.await.map_err(|_| text("producer lost")) },
                })
            })
            .unwrap();

        assert_eq!(
            jobs.wait(&id, None, 1.0, None).await.unwrap().status,
            Status::Running
        );
        let (_abort, signal) = watch::channel(true);
        assert!(matches!(
            jobs.wait(&id, None, 100.0, Some(signal)).await,
            Err(AccessError {
                code: "AbortError",
                ..
            })
        ));
        assert_eq!(
            jobs.kill(&id, None, Some(text("user stop"))).unwrap(),
            Kill::Requested
        );
        let settled = jobs.wait(&id, None, 3000.0, None).await.unwrap();
        assert_eq!(settled.status, Status::Killed);
        assert_eq!(settled.detail, Some(text("process stopped; user stop")));
        let read = jobs.read(&id, None).unwrap();
        assert_eq!(
            read.chunks
                .into_iter()
                .map(|chunk| chunk.text)
                .collect::<Vec<_>>(),
            [text("initial"), text("first"), text("last")]
        );
        assert_eq!(read.result, Some(text("report")));
        assert_eq!(jobs.kill(&id, None, None).unwrap(), Kill::AlreadyFinished);
        jobs.remove(&id, None).unwrap();
        assert!(jobs.list(None).is_empty());
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "job lifecycle is verified on Windows")]
    async fn disposal_force_fails_a_rejected_cancel_and_releases_waiters() {
        let jobs = Arc::new(LocalJobs::default());
        let _controller = jobs.attach_controller(None);
        let mut producer = None;
        let id = jobs
            .start(request(), vec![], |handle| {
                producer = Some(handle);
                Ok(Hooks {
                    cancel: Arc::new(|_| Err(text("cancel failed"))),
                    done: std::future::pending::<Result<Outcome, WireText>>(),
                })
            })
            .unwrap();
        assert!(matches!(
            jobs.kill(&id, None, None),
            Err(AccessError {
                code: "JOB_CANCEL_FAILED",
                ..
            })
        ));
        assert_eq!(jobs.get(&id, None).unwrap().status, Status::Running);
        tokio::time::timeout(Duration::from_secs(3), jobs.dispose())
            .await
            .unwrap();

        let producer = producer.unwrap();
        let record = producer.0.lock().unwrap();
        assert_eq!(record.status, Status::Failed);
        assert_eq!(
            record.detail,
            Some(text(
                "cancel threw during teardown; work may be orphaned: cancel failed"
            ))
        );
        assert!(jobs.list(None).is_empty());
    }
}
