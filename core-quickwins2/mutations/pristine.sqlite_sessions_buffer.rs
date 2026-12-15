//! Ordered live writes and explicit durability barriers for one SQLite Session.
use super::row;
use super::write::{job_record_time, PendingSqliteSession, SqliteSessionWriter, PUBLICATION, UNKNOWN_COMMIT};
use crate::{
    local_jobs::{JobJournalEntry, SessionJobJournal},
    session_history::{Replay, Snapshot},
    session_inbox::{normalized_splice, Inbox, InboxMessage, InboxTarget, QueueChange, QueueError},
    wire::WireText,
};
use serde::Serialize;
use serde_json::value::RawValue;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    sync::{oneshot, watch, Notify},
    time::Instant,
};

#[path = "buffer_contract.rs"]
mod contract;
use contract::{BATCH_DELAY_MS, MAX_EVENTS};

type WriteResult = Result<(), String>;
pub type WriteCancellation = watch::Receiver<bool>;
pub(super) const HANDLE_CLOSED: &str = "Session handle is closed";

enum Backend {
    Open(SqliteSessionWriter),
    Pending(PendingSqliteSession),
    Jsonl(crate::session_files::JsonlSessionWriter),
}

impl Backend {
    fn append(&self, events: &[String]) -> WriteResult {
        match self {
            Self::Open(writer) => writer.append_batch(events),
            Self::Pending(writer) => writer.append_batch(events),
            Self::Jsonl(writer) => writer.append_batch(events),
        }
    }

    fn flush(&self) -> WriteResult {
        match self {
            Self::Open(_) => Ok(()),
            Self::Pending(writer) => writer.flush(),
            Self::Jsonl(writer) => writer.flush(),
        }
    }

    fn close(self) -> WriteResult {
        match self {
            Self::Open(writer) => writer.release(),
            Self::Pending(writer) => writer.release(),
            Self::Jsonl(writer) => writer.release(),
        }
    }
}

enum Command {
    Append(Vec<String>),
    Flush,
}

struct Request {
    command: Command,
    cancellation: Option<WriteCancellation>,
    reply: oneshot::Sender<WriteResult>,
}

enum Entry {
    Live(String),
    Request(Request),
}

enum Action {
    Live(Vec<String>),
    Request(Request),
    Sleep(Instant),
    Wait,
    Close(WriteResult),
}

#[derive(Default)]
struct State {
    queue: VecDeque<Entry>,
    deadline: Option<Instant>,
    draining: bool,
    paused: bool,
    closing: bool,
    closed: bool,
    fatal: Option<String>,
}

struct Shared {
    state: Mutex<State>,
    notify: Notify,
    closed: watch::Sender<Option<WriteResult>>,
    delay: Duration,
    max_events: usize,
}

/// This handle is the sole owner of its underlying mutable Session. Cloning an
/// outer Arc shares admission and close without creating another SQLite writer.
pub struct BufferedSessionWriter {
    shared: Arc<Shared>,
}

/// Validated Session publications and job records share one leased writer.
pub struct BufferedSessionEvents {
    pub(super) owner: WireText,
    live_log: Mutex<Option<Replay>>,
    pub(super) tool_results: Option<super::tool_results::ToolResults>,
    pub(super) signals: Option<std::sync::Arc<crate::session_events::SessionSignals>>,
    writer: BufferedSessionWriter,
}

pub enum SessionSurfaceOperation {
    Append,
    Replace { start_seq: u64, end_seq: u64 },
}

impl Serialize for SessionSurfaceOperation {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Replacement {
            op: &'static str,
            start_seq: u64,
            end_seq: u64,
        }
        match *self {
            Self::Append => serializer.serialize_str("append"),
            Self::Replace { start_seq, end_seq } => Replacement {
                op: "replace",
                start_seq,
                end_seq,
            }.serialize(serializer),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionEventInput {
    #[serde(rename = "type")]
    pub event_type: WireText,
    pub data: Box<RawValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_event_seqs: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface_op: Option<SessionSurfaceOperation>,
}

impl SessionEventInput {
    pub fn from_payload(
        event_type: WireText,
        payload: &impl Serialize,
    ) -> Result<Self, String> {
        Ok(Self {
            event_type,
            data: serde_json::value::to_raw_value(payload).map_err(|error| error.to_string())?,
            source_event_seqs: None,
            surface_op: None,
        })
    }
}

impl BufferedSessionEvents {
    pub(crate) fn request_state(&self) -> Result<crate::step_request::RequestState, String> {
        let log = self.live_log.lock().unwrap();
        let boundary = log.as_ref().ok_or(HANDLE_CLOSED)?.request_boundary();
        Ok(crate::step_request::RequestState {
            logged: false,
            surface_generation: boundary.surface_generation,
        })
    }

    pub(crate) fn record_step_request(
        &self, state: &mut crate::step_request::RequestState, position: (u64, u64),
        request: &crate::step_request::ResolvedStepRequest<'_>,
        runtime_context: crate::runtime_context::Context<'_>,
    ) -> Result<crate::request_history::RequestHistory, String> {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        let mut boundary = log.request_boundary();
        use crate::runtime_context::Context;
        let context = match runtime_context {
            Context::Disabled => None,
            Context::Empty => log.runtime_context_update(None)?,
            Context::WorkingDirectory { original, default } => log.runtime_context_update(Some(
                log.working_directory().or(original).unwrap_or(default),
            ))?,
        };
        boundary.next_seq += usize::from(context.is_some());
        let (request_events, next) = crate::step_request::plan(boundary, *state, position, request)?;
        let inputs: Vec<_> = context.into_iter().chain(request_events).collect();
        if !inputs.is_empty() {
            self.append_locked(log, inputs)?;
        }
        *state = next;
        log.request_history(request.tool_update)
    }

    pub(crate) fn working_directory(&self) -> Result<Option<WireText>, String> {
        let log = self.live_log.lock().unwrap();
        Ok(log.as_ref().ok_or(HANDLE_CLOSED)?.working_directory().cloned())
    }

    pub(crate) fn commit_working_directory(
        &self, expected: Option<&WireText>, directory: &WireText, previous: Option<&WireText>,
        cancelled: impl FnOnce() -> bool,
    ) -> Result<bool, String> {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        if log.working_directory() != expected { return Ok(false); }
        if cancelled() {
            return Err("Working directory validation was cancelled".into());
        }
        #[derive(Serialize)]
        struct Changed<'a> { cwd: &'a WireText }
        self.append_locked(log, vec![SessionEventInput::from_payload(
            "workspace-root/change".into(), &Changed { cwd: directory },
        )?])?;
        if let Some(previous) = previous {
            let notice = crate::runtime_context::recovery_notice(previous, directory)
                .and_then(|input| InboxMessage::from_json(input.data))
                .and_then(|message| {
                    let target = InboxTarget::NextStep;
                    let tail = log.inbox()?.queue(target).len() as f64;
                    self.mutate_inbox(log, target, tail, 0.0, vec![message], true)
                });
            if let Err(error) = notice {
                eprintln!("Working directory committed, but the recovery notice could not be queued: {error}");
            }
        }
        Ok(true)
    }

    pub(crate) fn offload_step_images(
        &self, position: (u64, u64), surface_generation: u64, count: u64,
        cancelled: impl FnOnce() -> bool,
    ) -> Result<bool, String> {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        let boundary = log.request_boundary();
        if boundary.open_step != Some(position) || boundary.surface_generation != surface_generation {
            return Err("Image offload belongs to an obsolete Session request".into());
        }
        let targets = log.oldest_retained_images(count)?;
        if targets.is_empty() || cancelled() {
            return Ok(false);
        }
        #[derive(Serialize)]
        struct Selection {
            targets: Vec<crate::session_history::ImageOffloadTarget>,
        }
        let input = SessionEventInput::from_payload("image/offload".into(), &Selection { targets })?;
        self.append_locked(log, vec![input])?;
        Ok(true)
    }

    pub fn request_history(&self, mode: crate::request_history::ToolUpdateMode) -> Result<crate::request_history::RequestHistory, String> {
        let log = self.live_log.lock().unwrap();
        log.as_ref().ok_or(HANDLE_CLOSED)?.request_history(mode)
    }

    pub(crate) fn logical_events(&self) -> Result<Vec<String>, String> {
        let live = self.live_log.lock().unwrap();
        live.as_ref().ok_or(HANDLE_CLOSED)?.logical_events()
    }
    /// Number of logical rows, the header included (`logical_events().len()`).
    pub(crate) fn len(&self) -> Result<usize, String> {
        let live = self.live_log.lock().unwrap();
        Ok(live.as_ref().ok_or(HANDLE_CLOSED)?.len())
    }
    /// Logical rows from `from` on (`logical_events()[from..]`).
    pub(crate) fn logical_events_from(&self, from: usize) -> Result<Vec<String>, String> {
        let live = self.live_log.lock().unwrap();
        live.as_ref().ok_or(HANDLE_CLOSED)?.logical_events_from(from)
    }
    pub(super) fn jsonl(
        writer: crate::session_files::JsonlSessionWriter,
        history: Snapshot,
    ) -> Result<Self, String> {
        let owner = writer.id().clone();
        let log = Replay::from_snapshot(history);
        if writer.cursor() != log.len() {
            return Err("JSONL Session replay length differs from the durable cursor".into());
        }
        Ok(Self {
            owner,
            live_log: Mutex::new(Some(log)),
            tool_results: None,
            signals: None,
            writer: BufferedSessionWriter::spawn(
                Backend::Jsonl(writer), Duration::from_millis(BATCH_DELAY_MS), MAX_EVENTS,
            )?,
        })
    }
    pub fn id(&self) -> &WireText {
        &self.owner
    }

    pub(crate) fn observes_live_tools(&self) -> bool {
        self.tool_results.is_some()
    }

    pub(crate) fn publish_tool_result(&self, seq: u64, value: Box<RawValue>) {
        if let Some(results) = &self.tool_results {
            results.record(seq, value);
        }
    }

    /// Admit already materialized events, such as a seed suffix.
    pub fn publish(&self, events: Vec<String>) -> WriteResult {
        crate::debug_assert_host_thread!();
        let mut log = self.live_log.lock().unwrap();
        self.accept(log.as_mut().ok_or(HANDLE_CLOSED)?, events)
    }

    /// Snapshot payloads and surface intent, assigning sequences at publication.
    pub fn append(&self, inputs: Vec<SessionEventInput>) -> Result<Vec<Box<RawValue>>, String> {
        crate::debug_assert_host_thread!();
        let mut log = self.live_log.lock().unwrap();
        self.append_locked(log.as_mut().ok_or(HANDLE_CLOSED)?, inputs)
    }

    /// Append only while the log holds exactly `expected` events; the check
    /// and the write happen under the commit lock. `Ok(None)` when not.
    pub fn append_if_len(
        &self,
        expected: usize,
        inputs: Vec<SessionEventInput>,
    ) -> Result<Option<Vec<Box<RawValue>>>, String> {
        let mut live = self.live_log.lock().unwrap();
        let log = live.as_mut().ok_or(HANDLE_CLOSED)?;
        if log.len() != expected {
            return Ok(None);
        }
        self.append_locked(log, inputs).map(Some)
    }

    pub(crate) fn name_if_untitled(&self, title: WireText) -> Result<(), String> {
        use crate::wire_records::{
            port_index_2e0651680c30::{event_SessionEvent_5bcd9e91c867, T_SessionTitleEventData},
            port_types_3c6919c1ca5e::T_SessionTitleSource,
        };
        let mut live = self.live_log.lock().unwrap();
        let log = live.as_mut().ok_or(HANDLE_CLOSED)?;
        if log.has_title() {
            return Ok(());
        }
        let event = event_SessionEvent_5bcd9e91c867(&T_SessionTitleEventData {
            f_title: title,
            f_messageSeqs: Vec::new(),
            f_source: T_SessionTitleSource::from_user(),
        })?;
        self.append_locked(log, vec![event]).map(|_| ())
    }

    fn append_locked(&self, log: &mut Replay, inputs: Vec<SessionEventInput>) -> Result<Vec<Box<RawValue>>, String> {
        #[derive(Serialize)]
        struct Envelope {
            #[serde(flatten)]
            input: SessionEventInput,
            seq: usize,
            time: u64,
        }
        let mut events = Vec::with_capacity(inputs.len());
        for (offset, input) in inputs.into_iter().enumerate() {
            events.push(serde_json::value::to_raw_value(&Envelope {
                input,
                seq: log.len() + offset,
                time: job_record_time()?,
            }).map_err(|error| error.to_string())?);
        }
        self.accept(log, events.iter().map(|event| event.get().to_owned()).collect())?;
        Ok(events)
    }

    /// The latest `request/header` header of the log.
    pub(crate) fn request_header(&self) -> Result<Option<Box<RawValue>>, String> {
        let log = self.live_log.lock().unwrap();
        Ok(log.as_ref().ok_or(HANDLE_CLOSED)?.request_header().map(ToOwned::to_owned))
    }

    /// The latest `request/context` data of the log.
    pub(crate) fn request_context(&self) -> Result<Option<Box<RawValue>>, String> {
        let log = self.live_log.lock().unwrap();
        Ok(log.as_ref().ok_or(HANDLE_CLOSED)?.request_context().map(ToOwned::to_owned))
    }

    /// Whether a turn is open on the log (started, not yet ended).
    pub(crate) fn has_open_turn(&self) -> Result<bool, String> {
        let log = self.live_log.lock().unwrap();
        Ok(log.as_ref().ok_or(HANDLE_CLOSED)?.turn_cursor().1.is_some())
    }

    pub fn inbox(&self) -> Result<Inbox, String> {
        let log = self.live_log.lock().unwrap();
        Ok(log.as_ref().ok_or(HANDLE_CLOSED)?.inbox()?.clone())
    }

    pub fn append_inbox(&self, target: InboxTarget, message: InboxMessage) -> WriteResult {
        crate::debug_assert_host_thread!();
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        let tail = log.inbox()?.queue(target).len() as f64;
        self.mutate_inbox(log, target, tail, 0.0, vec![message], true).map(|_| ())
    }

    pub(crate) fn selected_model(&self) -> Result<Option<crate::wire_records::port_call_config_36dc490ab4d6::T_LlmCallConfig>, String> {
        let log = self.live_log.lock().unwrap();
        log.as_ref().ok_or(HANDLE_CLOSED)?.selected_model()
    }

    pub(crate) fn has_started_turn(&self) -> Result<bool, String> {
        let log = self.live_log.lock().unwrap();
        Ok(log.as_ref().ok_or(HANDLE_CLOSED)?.turn_cursor().0 > 0)
    }

    pub(crate) fn select_model(&self, selected: &crate::wire_records::port_types_bff8ad47a5fd::T_ModelSelection) -> WriteResult {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        if log.selected_model()?.is_some_and(|current| {
            let effort = match &current.f_reasoningEffort {
                crate::wire::MaybeMissing::Missing => None,
                crate::wire::MaybeMissing::Present(value) => Some(value.value()),
            };
            let selected_effort = match &selected.f_reasoningEffort {
                crate::wire::MaybeMissing::Missing => None,
                crate::wire::MaybeMissing::Present(value) => Some(value),
            };
            current.f_provider == selected.f_provider && current.f_model == selected.f_model && effort == selected_effort
        }) {
            return Ok(());
        }
        let input = SessionEventInput::from_payload("model/selection".into(), selected)?;
        self.append_locked(log, vec![input]).map(|_| ())
    }

    pub(crate) fn has_prompt_receipt(&self, request_id: &WireText) -> Result<bool, String> {
        let log = self.live_log.lock().unwrap();
        Ok(log.as_ref().ok_or(HANDLE_CLOSED)?.accepted_prompt(request_id))
    }

    /// Whether an empty prompt may continue a failed generation (the
    /// continuation projection's `ending`).
    pub(crate) fn can_continue_prompt(&self) -> Result<bool, String> {
        let log = self.live_log.lock().unwrap();
        Ok(log.as_ref().ok_or(HANDLE_CLOSED)?.can_continue_prompt())
    }

    pub(crate) fn observed_prompts(&self, mut observe: impl FnMut(&dyn Fn(&WireText) -> bool)) {
        let log = self.live_log.lock().unwrap();
        observe(&|id| log.as_ref().is_none_or(|log| log.prompt_was_observed(id)));
    }

    /// Admit already validated prompt content and atomically record the request receipt.
    pub(crate) fn accept_owner_prompt(
        &self,
        request_id: &WireText,
        target: InboxTarget,
        content: &[&RawValue],
        client_time_zone: Option<&WireText>,
        prior_receipt_owners: &[WireText],
    ) -> WriteResult {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        if prior_receipt_owners.iter().any(|owner| log.prompt_was_observed(owner)) {
            return Err("FILE_NOT_STAGED".into());
        }
        if !log.accepted_prompt(request_id) {
            let inbox = log.inbox()?;
            if content.is_empty()
                && (!matches!(target, InboxTarget::NextTurn) || !log.can_continue_prompt()
                    || !inbox.queue(InboxTarget::NextTurn).is_empty()
                    || inbox.queue(InboxTarget::NextStep).iter().any(InboxMessage::is_user_prompt))
            {
                return Err("NO_CONTINUABLE_FAILURE_OR_PENDING_INPUT".into());
            }
            let tail = inbox.queue(target).len() as f64;
            let message = InboxMessage::owner_prompt(request_id, content, client_time_zone)?;
            self.mutate_inbox(log, target, tail, 0.0, vec![message], true)?;
        }
        Ok(())
    }

    pub fn splice_inbox(
        &self,
        target: InboxTarget,
        start: f64,
        delete_count: f64,
        inserted: Vec<InboxMessage>,
    ) -> Result<Vec<InboxMessage>, String> {
        crate::debug_assert_host_thread!();
        let mut log = self.live_log.lock().unwrap();
        self.mutate_inbox(log.as_mut().ok_or(HANDLE_CLOSED)?, target, start, delete_count, inserted, true)
    }

    pub fn replace_inbox(&self, id: &WireText, replacement: Option<InboxMessage>) -> Result<bool, String> {
        crate::debug_assert_host_thread!();
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        let Some((target, index)) = log.inbox()?.locate(id) else { return Ok(false) };
        self.mutate_inbox(log, target, index as f64, 1.0, replacement.into_iter().collect(), true)?;
        Ok(true)
    }

    pub(crate) fn update_queue(&self, id: &WireText, change: QueueChange<'_>) -> Result<Option<WireText>, QueueError> {
        let mut live = self.live_log.lock().unwrap();
        let log = live.as_mut().ok_or_else(|| QueueError::Storage(HANDLE_CLOSED.into()))?;
        let inbox = log.inbox()?;
        let (target, index) = inbox.locate(id).ok_or(QueueError::NotFound)?;
        let item = &inbox.queue(target)[index];
        match change {
            QueueChange::Edit(content) => {
                let edited = item.with_content(content)?;
                self.mutate_inbox(log, target, index as f64, 1.0, vec![edited], true)?;
                Ok(None)
            }
            QueueChange::Remove => {
                let removed_request = item.owner_request();
                self.mutate_inbox(log, target, index as f64, 1.0, Vec::new(), true)?;
                Ok(removed_request)
            }
            QueueChange::Steer { running, destination } => {
                if !running || !matches!(target, InboxTarget::NextTurn) {
                    return Err(QueueError::SteerUnavailable);
                }
                let turn_count = inbox.queue(InboxTarget::NextTurn).len();
                let destination_count = match destination {
                    InboxTarget::NextTurn => turn_count - 1,
                    InboxTarget::NextStep => inbox.queue(InboxTarget::NextStep).len(),
                };
                let remove = normalized_splice(target, turn_count, index as f64, 1.0, Vec::new(), true)
                    .ok_or_else(|| QueueError::Storage("Missing inbox removal".into()))?;
                let insert = normalized_splice(destination, destination_count, destination_count as f64, 0.0, vec![item.clone()], false)
                    .ok_or_else(|| QueueError::Storage("Missing inbox insertion".into()))?;
                self.append_locked(log, vec![
                    SessionEventInput::from_payload("agent/inbox/spliced".into(), &remove)?,
                    SessionEventInput::from_payload("agent/inbox/spliced".into(), &insert)?,
                ])?;
                Ok(None)
            }
        }
    }

    pub fn claim_inbox(&self, target: InboxTarget) -> Result<Vec<InboxMessage>, String> {
        crate::debug_assert_host_thread!();
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        let inbox = log.inbox()?;
        let step_count = inbox.queue(InboxTarget::NextStep).len();
        let turn_count = usize::from(matches!(target, InboxTarget::NextTurn) && !inbox.queue(InboxTarget::NextTurn).is_empty());
        let mut claimed = Vec::with_capacity(step_count + turn_count);
        let mut inputs = Vec::new();
        for (target, count) in [(InboxTarget::NextStep, step_count), (InboxTarget::NextTurn, turn_count)] {
            let length = inbox.queue(target).len();
            let Some(splice) = normalized_splice(target, length, 0.0, count as f64, Vec::new(), false)
                else { continue; };
            let (_, removed) = inbox.preview(&splice)?;
            claimed.extend(removed);
            inputs.push(SessionEventInput::from_payload("agent/inbox/spliced".into(), &splice)?);
        }
        if !inputs.is_empty() {
            self.append_locked(log, inputs)?;
        }
        log.claim_discarded = false;
        Ok(claimed)
    }

    pub(crate) fn recover_interrupted_turn(&self) -> WriteResult {
        self.close_interrupted_turn()?;
        self.restore_interrupted_claims()
    }

    /// Append the synthetic closers of a turn the previous process left open.
    pub(crate) fn close_interrupted_turn(&self) -> WriteResult {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        if log.turn_cursor().1.is_some() {
            let closers = crate::session_fork::interrupted_turn_closers(&log.logical_events()?)?;
            self.accept(log, closers)?;
        }
        Ok(())
    }

    /// The restore marker (session index.ts constructor): a restored log
    /// that does not already end in `session/end-seed` receives a plain one
    /// after its interrupted-turn closers.
    pub(crate) fn end_restored_seed(&self) -> WriteResult {
        let mut live = self.live_log.lock().unwrap();
        let log = live.as_mut().ok_or(HANDLE_CLOSED)?;
        let last = log.logical_events_from(log.len().saturating_sub(1))?;
        let marked = last.last().is_some_and(|row| {
            serde_json::from_str::<serde_json::Value>(row)
                .is_ok_and(|event| event["type"] == "session/end-seed")
        });
        if !marked {
            self.append_locked(
                log,
                vec![SessionEventInput::from_payload("session/end-seed".into(), &serde_json::json!({}))?],
            )?;
        }
        Ok(())
    }

    /// Return the claim an interrupted turn left for an unopened step to the
    /// next-turn head (`inbox.restoreInterrupted`).
    pub(crate) fn restore_interrupted_claims(&self) -> WriteResult {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        let returned = log.inbox()?.unqueued_claims(true);
        self.mutate_inbox(log, InboxTarget::NextTurn, 0.0, 0.0, returned, true)?;
        Ok(())
    }

    pub(crate) fn open_turn(&self) -> Result<u64, String> {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        let (last, open, _) = log.turn_cursor();
        if open.is_some() { return Err("Another Session turn is already open".into()); }
        let turn = last.checked_add(1).filter(|turn| *turn <= 9_007_199_254_740_991)
            .ok_or("Session turn counter overflow")?;
        self.append_locked(log, vec![SessionEventInput::from_payload("turn/start".into(), &serde_json::json!({"turn":turn}))?])?;
        Ok(turn)
    }

    pub(crate) fn close_turn(&self, turn: u64, input: SessionEventInput) -> WriteResult {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        let (_, open, step) = log.turn_cursor();
        if open != Some(turn) || step.is_some() {
            return Err("Cannot close a different Session turn or cross an open step".into());
        }
        self.append_locked(log, vec![input]).map(|_| ())
    }

    /// The names of the system-prompt sections this Session has admitted.
    pub(crate) fn admitted_system_sections(&self) -> Result<std::collections::HashSet<String>, String> {
        let log = self.live_log.lock().unwrap();
        Ok(log.as_ref().ok_or(HANDLE_CLOSED)?.admitted_system_sections())
    }

    pub(crate) fn open_step(
        &self, turn: u64, step: u64, system_prompt: Option<crate::system_prompt::Presentation>, messages: Vec<InboxMessage>,
    ) -> WriteResult {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        let (_, open, open_step) = log.turn_cursor();
        if open != Some(turn) || open_step.is_some() { return Err("Session turn cannot open another step".into()); }
        let mut events = vec![SessionEventInput::from_payload("step/start".into(), &serde_json::json!({"turn":turn,"step":step}))?];
        if let Some(presentation) = system_prompt {
            events.extend(log.system_prompt_updates(&presentation, (turn, step))?);
        }
        events.extend(messages.into_iter().map(|message| SessionEventInput {
            event_type: "user/message".into(),
            data: message.json().to_owned(),
            source_event_seqs: None,
            surface_op: Some(SessionSurfaceOperation::Append),
        }));
        self.append_locked(log, events).map(|_| ())
    }

    pub(crate) fn close_step(&self, turn: u64, step: u64) -> Result<bool, String> {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        let (_, open, open_step) = log.turn_cursor();
        if open != Some(turn) || open_step != Some(step) { return Err("Cannot close a different Session step".into()); }
        let pending = crate::session_fork::interrupted_tool_results(&log.logical_events()?)?;
        let incomplete = !pending.is_empty();
        if incomplete { self.accept(log, pending)?; }
        self.append_locked(log, vec![SessionEventInput::from_payload("step/end".into(), &serde_json::json!({"turn":turn,"step":step}))?])?;
        Ok(incomplete)
    }

    pub fn clear_inbox(&self) -> WriteResult {
        crate::debug_assert_host_thread!();
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        log.claim_discarded = true;
        for target in [InboxTarget::NextStep, InboxTarget::NextTurn] {
            let count = log.inbox()?.queue(target).len() as f64;
            self.mutate_inbox(log, target, 0.0, count, Vec::new(), true)?;
        }
        Ok(())
    }

    pub fn return_inbox_claims(&self, interrupted: bool) -> WriteResult {
        crate::debug_assert_host_thread!();
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        if interrupted || !log.claim_discarded {
            let returned = log.inbox()?.unqueued_claims(interrupted);
            self.mutate_inbox(log, InboxTarget::NextTurn, 0.0, 0.0, returned, true)?;
        }
        Ok(())
    }

    fn mutate_inbox(
        &self,
        log: &mut Replay,
        target: InboxTarget,
        start: f64,
        delete_count: f64,
        inserted: Vec<InboxMessage>,
        discard_removed: bool,
    ) -> Result<Vec<InboxMessage>, String> {
        let inbox = log.inbox()?;
        let Some(splice) = normalized_splice(target, inbox.queue(target).len(), start, delete_count, inserted, discard_removed)
            else { return Ok(Vec::new()) };
        let (_, removed) = inbox.preview(&splice)?;
        let input = SessionEventInput::from_payload("agent/inbox/spliced".into(), &splice)?;
        self.append_locked(log, vec![input])?;
        Ok(removed)
    }

    fn accept(&self, log: &mut Replay, events: Vec<String>) -> WriteResult {
        let rows = events.iter()
            .map(|event| serde_json::from_str(event).map_err(|error| error.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        let activity = self.signals.as_ref().map(|_| user_activity(&rows));
        let before = log.len();
        log.publish(rows)?;
        if let (Some(signals), Some(activity)) = (&self.signals, activity) {
            // The committed events travel with the signal, so a consumer that
            // polls after a dispose or a rebind still sees exactly these.
            let events = log.snapshot().event_wires().skip(before).map(ToOwned::to_owned).collect();
            signals.publish(crate::session_events::SessionSignal::Published {
                id: self.owner.clone(), count: log.len(), activity, events,
            });
        }
        if let Err(error) = self.writer.enqueue_live(events) {
            eprintln!("SQLite persistence failed for {}: {error}", String::from_utf16_lossy(&self.owner.0));
        }
        Ok(())
    }

    /// Read the live log under its lock (the original's in-memory Session observation).
    pub(crate) fn observe<R>(&self, read: impl FnOnce(&crate::session_history::Snapshot) -> R) -> Result<R, String> {
        let log = self.live_log.lock().unwrap();
        Ok(read(log.as_ref().ok_or(HANDLE_CLOSED)?.snapshot()))
    }

    /// [`Self::observe`] that hands `read` back when the handle is closed, so
    /// the caller can read the closed writer's final log instead.
    pub(super) fn try_observe<R, F: FnOnce(&crate::session_history::Snapshot) -> R>(&self, read: F) -> Result<R, F> {
        let log = self.live_log.lock().unwrap();
        match log.as_ref() {
            Some(log) => Ok(read(log.snapshot())),
            None => Err(read),
        }
    }

    /// Take the live log out: from here on the handle reads as closed. The
    /// caller keeps the final in-memory Session (see `LiveSqliteSessions::close_writer`).
    pub(super) fn take_live_log(&self) -> Option<crate::session_history::Snapshot> {
        self.live_log.lock().unwrap().take().map(Replay::into_snapshot)
    }

    pub(crate) fn signals(&self) -> Option<&std::sync::Arc<crate::session_events::SessionSignals>> {
        self.signals.as_ref()
    }

    /// Last live seq, or -1 for an empty log.
    pub(crate) fn live_cursor(&self) -> Result<i64, String> {
        let log = self.live_log.lock().unwrap();
        Ok(log.as_ref().ok_or(HANDLE_CLOSED)?.len() as i64 - 1)
    }

    pub(crate) async fn flush_with_cursor(&self) -> Result<i64, String> {
        let cursor = {
            let log = self.live_log.lock().unwrap();
            log.as_ref().ok_or(HANDLE_CLOSED)?.len() as i64 - 1
        };
        self.flush(None).await?;
        Ok(cursor)
    }

    pub async fn flush(&self, cancellation: Option<WriteCancellation>) -> WriteResult {
        crate::debug_assert_host_thread!();
        self.writer.flush(cancellation).await
    }

    pub async fn close(&self) -> WriteResult {
        crate::debug_assert_host_thread!();
        self.begin_close();
        self.writer.close().await
    }

    pub(super) fn begin_close(&self) {
        *self.live_log.lock().unwrap() = None;
        if let Some(results) = &self.tool_results {
            results.dispose();
        }
        self.writer.begin_close();
    }

    pub(super) async fn flush_or_join_close(&self) -> WriteResult {
        let result = self.flush(None).await;
        if matches!(&result, Err(error) if error == HANDLE_CLOSED) {
            return self.close().await;
        }
        result
    }
}

impl SessionJobJournal for BufferedSessionEvents {
    fn append(&self, entry: &JobJournalEntry) -> WriteResult {
        if entry.owner() != &self.owner {
            return Err("Job record belongs to another Session".into());
        }
        BufferedSessionEvents::append(self, vec![entry.session_input()?]).map(|_| ())
    }
}

/// Times of `user/message` events whose source kind is `user` (`api-session/activity`).
fn user_activity(rows: &[crate::session_history::Fields]) -> Vec<f64> {
    use crate::session_history::{get, Fields};
    rows.iter()
        .filter(|row| get::<String>(row, "type").as_deref() == Some("user/message"))
        .filter(|row| {
            get::<Fields>(row, "data")
                .and_then(|data| get::<Fields>(&data, "source"))
                .and_then(|source| get::<String>(&source, "kind"))
                .as_deref() == Some("user")
        })
        .filter_map(|row| get::<f64>(row, "time"))
        .collect()
}

fn cancelled(cancellation: Option<&WriteCancellation>) -> bool {
    cancellation.is_some_and(|signal| *signal.borrow())
}

impl BufferedSessionWriter {
    fn spawn(backend: Backend, delay: Duration, max_events: usize) -> Result<Self, String> {
        let runtime = tokio::runtime::Handle::try_current().map_err(|error| error.to_string())?;
        let shared = Arc::new(Shared {
            state: Mutex::default(),
            notify: Notify::new(),
            closed: watch::channel(None).0,
            delay,
            max_events,
        });
        runtime.spawn(run(shared.clone(), backend));
        Ok(Self { shared })
    }

    /// Admit one independent event snapshot. Durability is provided by a barrier.
    pub fn receive(&self, event: String) -> WriteResult {
        row::parse_envelope(&event, None).map_err(|error| error.to_string())?;
        self.enqueue_live([event])
    }

    fn enqueue_live(&self, events: impl IntoIterator<Item = String>) -> WriteResult {
        let mut state = self.shared.state.lock().unwrap();
        if state.closed {
            return Err(HANDLE_CLOSED.into());
        }
        if let Some(error) = &state.fatal {
            return Err(error.clone());
        }
        let mut events = events.into_iter().peekable();
        if events.peek().is_none() {
            return Ok(());
        }
        state.queue.extend(events.map(Entry::Live));
        if state.deadline.is_none() {
            state.deadline = Some(Instant::now() + self.shared.delay);
        }
        self.shared.notify.notify_one();
        Ok(())
    }

    pub async fn append(
        &self,
        batch: Vec<String>,
        cancellation: Option<WriteCancellation>,
    ) -> WriteResult {
        if batch.is_empty() {
            return self.check_open();
        }
        for event in &batch {
            row::parse_envelope(event, None).map_err(|error| error.to_string())?;
        }
        self.command(Command::Append(batch), cancellation).await
    }

    pub async fn flush(&self, cancellation: Option<WriteCancellation>) -> WriteResult {
        self.command(Command::Flush, cancellation).await
    }

    fn check_open(&self) -> WriteResult {
        let state = self.shared.state.lock().unwrap();
        if state.closing || state.closed {
            return Err(HANDLE_CLOSED.into());
        }
        state.fatal.clone().map_or(Ok(()), Err)
    }

    async fn command(
        &self,
        command: Command,
        cancellation: Option<WriteCancellation>,
    ) -> WriteResult {
        if cancelled(cancellation.as_ref()) {
            return Err("Session write cancelled".into());
        }
        let (reply, result) = oneshot::channel();
        {
            let mut state = self.shared.state.lock().unwrap();
            if state.closing || state.closed {
                return Err(HANDLE_CLOSED.into());
            }
            if let Some(error) = &state.fatal {
                return Err(error.clone());
            }
            state.queue.push_back(Entry::Request(Request {
                command,
                cancellation,
                reply,
            }));
            state.paused = false;
        }
        self.shared.notify.notify_one();
        result
            .await
            .map_err(|_| "SQLite Session writer stopped".to_owned())?
    }

    pub async fn close(&self) -> WriteResult {
        let mut result = self.shared.closed.subscribe();
        self.begin_close();
        let completed = result
            .wait_for(Option::is_some)
            .await
            .map_err(|_| "SQLite Session writer stopped".to_owned())?
            .clone();
        completed.expect("close result published")
    }

    fn begin_close(&self) {
        let mut state = self.shared.state.lock().unwrap();
        if !state.closing {
            state.closing = true;
            state.paused = false;
            self.shared.notify.notify_one();
        }
    }
}

impl Drop for BufferedSessionWriter {
    fn drop(&mut self) {
        self.begin_close();
    }
}

impl SqliteSessionWriter {
    pub(super) fn buffered_events(self, history: Snapshot) -> Result<BufferedSessionEvents, String> {
        let (owner, seq) = self.session_position()?;
        let log = Replay::from_snapshot(history);
        if usize::try_from(seq).ok() != Some(log.len()) {
            return Err("Session history changed during SQLite writer binding".into());
        }
        Ok(BufferedSessionEvents {
            owner,
            live_log: Mutex::new(Some(log)),
            tool_results: None,
            signals: None,
            writer: self.buffered()?,
        })
    }

    pub fn buffered(self) -> Result<BufferedSessionWriter, String> {
        BufferedSessionWriter::spawn(
            Backend::Open(self),
            Duration::from_millis(BATCH_DELAY_MS),
            MAX_EVENTS,
        )
    }
}

impl PendingSqliteSession {
    pub(super) fn buffered_events(self) -> Result<BufferedSessionEvents, String> {
        let (owner, seq) = self.session_position()?;
        if seq != 0 {
            return Err("Expected an unmaterialized Session log".into());
        }
        Ok(BufferedSessionEvents {
            owner,
            live_log: Mutex::new(Some(Replay::default())),
            tool_results: None,
            signals: None,
            writer: self.buffered()?,
        })
    }

    pub fn buffered(self) -> Result<BufferedSessionWriter, String> {
        BufferedSessionWriter::spawn(
            Backend::Pending(self),
            Duration::from_millis(BATCH_DELAY_MS),
            MAX_EVENTS,
        )
    }
}

impl Shared {
    fn next(&self) -> Action {
        let mut state = self.state.lock().unwrap();
        if state.closing {
            if let Some(failure) = state.fatal.clone() {
                state.closed = true;
                return Action::Close(Err(failure));
            }
        }
        if state.paused || state.fatal.is_some() {
            return Action::Wait;
        }
        match state.queue.front() {
            Some(Entry::Request(_)) => {
                let Some(Entry::Request(request)) = state.queue.pop_front() else {
                    unreachable!()
                };
                Action::Request(request)
            }
            Some(Entry::Live(_)) => {
                let count = state
                    .queue
                    .iter()
                    .take(self.max_events)
                    .take_while(|item| matches!(item, Entry::Live(_)))
                    .count();
                let immediate = state.closing
                    || state.draining
                    || count >= self.max_events
                    || count < state.queue.len();
                if !immediate {
                    let deadline = state.deadline.unwrap_or_else(Instant::now);
                    if Instant::now() < deadline {
                        return Action::Sleep(deadline);
                    }
                }
                state.draining = true;
                state.deadline = None;
                let batch = state
                    .queue
                    .drain(..count)
                    .map(|item| match item {
                        Entry::Live(event) => event,
                        Entry::Request(_) => unreachable!(),
                    })
                    .collect();
                Action::Live(batch)
            }
            None if state.closing => {
                state.closed = true;
                Action::Close(Ok(()))
            }
            None => {
                state.deadline = None;
                state.draining = false;
                Action::Wait
            }
        }
    }

    fn live_failed(&self, batch: Vec<String>, failure: String) {
        let mut state = self.state.lock().unwrap();
        let retry = !state.closing && !terminal_failure(&failure);
        if !retry {
            state.fatal = Some(failure.clone());
        }
        let queued = std::mem::take(&mut state.queue);
        if retry {
            state.queue.extend(batch.into_iter().map(Entry::Live));
        }
        let mut pending = Vec::new();
        for item in queued {
            match item {
                Entry::Live(_) if retry => state.queue.push_back(item),
                Entry::Live(_) => {}
                Entry::Request(request) => pending.push(request.reply),
            }
        }
        state.paused = true;
        state.draining = false;
        state.deadline = None;
        drop(state);
        if pending.is_empty() {
            eprintln!("SQLite Session live write failed: {failure}");
        }
        for reply in pending {
            let _ = reply.send(Err(failure.clone()));
        }
    }
}

fn terminal_failure(error: &str) -> bool {
    error.starts_with(PUBLICATION) || error.starts_with(UNKNOWN_COMMIT)
}

async fn run(shared: Arc<Shared>, backend: Backend) {
    let backend = Arc::new(backend);
    loop {
        match shared.next() {
            Action::Wait => shared.notify.notified().await,
            Action::Sleep(at) => {
                tokio::select! {
                    _ = shared.notify.notified() => {},
                    _ = tokio::time::sleep_until(at) => {},
                }
            }
            Action::Live(batch) => {
                let writer = backend.clone();
                let response = tokio::task::spawn_blocking(move || {
                    let result = writer.append(&batch);
                    (batch, result)
                })
                .await;
                match response {
                    Ok((_, Ok(()))) => {}
                    Ok((batch, Err(error))) => shared.live_failed(batch, error),
                    Err(error) => {
                        shared.live_failed(Vec::new(), format!("{UNKNOWN_COMMIT}: {error}"))
                    }
                }
            }
            Action::Request(request) => {
                let Request {
                    command,
                    cancellation,
                    reply,
                } = request;
                if cancelled(cancellation.as_ref()) {
                    let _ = reply.send(Err("Session write cancelled".into()));
                    continue;
                }
                let writer = backend.clone();
                let result = tokio::task::spawn_blocking(move || match command {
                    Command::Append(batch) => writer.append(&batch),
                    Command::Flush => writer.flush(),
                })
                .await
                .unwrap_or_else(|error| Err(format!("{UNKNOWN_COMMIT}: {error}")));
                if let Err(error) = &result {
                    if terminal_failure(error) {
                        shared.live_failed(Vec::new(), error.clone());
                    }
                }
                let _ = reply.send(result);
            }
            Action::Close(drained) => {
                let closing = tokio::task::spawn_blocking(move || {
                    Arc::try_unwrap(backend)
                        .map_err(|_| "SQLite Session writer is still in use".to_owned())?
                        .close()
                })
                .await
                .unwrap_or_else(|error| Err(error.to_string()));
                let result = match (drained, closing) {
                    (Err(write), Err(close)) => Err(format!(
                        "{write}; releasing Session ownership failed: {close}"
                    )),
                    (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
                    (Ok(()), Ok(())) => Ok(()),
                };
                shared.closed.send_replace(Some(result));
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn logical_events_from_matches_the_full_clone() {
        use crate::session_files::{Encoding, Header, SessionStore, CURRENT};
        use crate::session_inbox::{InboxMessage, InboxTarget};
        let root = tempfile::tempdir().unwrap();
        let sessions = super::super::LiveSqliteSessions::new(std::sync::Arc::new(SessionStore {
            root: root.path().join("sessions"),
            encoding: Encoding::Plain,
            cache: None,
        }));
        let header = Header {
            version: CURRENT,
            stored_version: CURRENT,
            id: WireText::from("range"),
            created_at: 1,
            cwd: Some(root.path().to_string_lossy().as_ref().into()),
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let session = sessions.create(&header, None).unwrap().unwrap();
        for text in ["one", "two", "three"] {
            let message = InboxMessage::schedule_reminder(&WireText::from(text)).unwrap();
            session.append_inbox(InboxTarget::NextTurn, message).unwrap();
        }
        let all = session.logical_events().unwrap();
        assert_eq!(session.len().unwrap(), all.len());
        for from in 0..=all.len() {
            assert_eq!(session.logical_events_from(from).unwrap(), all[from..].to_vec());
        }
        assert!(session.logical_events_from(all.len() + 1).unwrap().is_empty());
        sessions.dispose(&session).await.unwrap();
        sessions.close().await.unwrap();
    }
    use crate::{
        session_files::{sqlite_header, Encoding, Header, SessionStore},
        session_sql::SQLITE_SESSION_FORMAT_VERSION,
        sqlite_sessions::SqliteSessions,
    };

    fn fixture() -> (tempfile::TempDir, SqliteSessions, Header) {
        let root = tempfile::tempdir().unwrap();
        let store = SqliteSessions::new(
            SessionStore {
                root: root.path().join("sessions"),
                encoding: Encoding::Plain,
                cache: None,
            },
            &serde_json::json!({"coldAfterDays":0}),
        )
        .unwrap();
        let header = sqlite_header(&format!(
            r#"{{"id":"buffered","version":{SQLITE_SESSION_FORMAT_VERSION},"createdAt":10,"isSeeded":false}}"#
        ))
        .unwrap();
        (root, store, header)
    }

    fn event(seq: u64) -> String {
        format!(
            r#"{{"type":"job/registered","seq":{seq},"time":50,"data":{{"jobId":"buffered","owner":"buffered","kind":"test","label":"test","startedAt":50}}}}"#
        )
    }

    #[tokio::test]
    #[cfg_attr(
        not(windows),
        ignore = "SQLite live buffer parity is verified on Windows"
    )]
    async fn threshold_flushes_and_idle_close_does_not_materialize() {
        let (_root, store, header) = fixture();
        let abandoned = store
            .create_pending(&header, None)
            .unwrap()
            .buffered()
            .unwrap();
        abandoned.close().await.unwrap();
        assert!(!store.database.exists());

        let pending = store.create_pending(&header, None).unwrap();
        let writer =
            BufferedSessionWriter::spawn(Backend::Pending(pending), Duration::from_secs(60), 2)
                .unwrap();
        writer.receive(event(0)).unwrap();
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().event_count,
            None
        );
        writer.receive(event(1)).unwrap();
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if store.stat_sqlite(&header.id).unwrap().unwrap().event_count == Some(2) {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        writer.receive(event(2)).unwrap();
        let (first, second) = tokio::join!(writer.close(), writer.close());
        first.unwrap();
        second.unwrap();
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().event_count,
            Some(3)
        );
        let reopened = store.open_existing_writer(&header).unwrap().unwrap();
        let timer =
            BufferedSessionWriter::spawn(Backend::Open(reopened), Duration::from_millis(10), 10)
                .unwrap();
        timer.receive(event(3)).unwrap();
        tokio::time::timeout(Duration::from_secs(5), async {
            while store.stat_sqlite(&header.id).unwrap().unwrap().event_count != Some(4) {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        timer.close().await.unwrap();
    }

    #[tokio::test]
    #[cfg_attr(
        not(windows),
        ignore = "SQLite live buffer parity is verified on Windows"
    )]
    async fn retry_prepends_failed_live_rows_before_later_live_and_explicit_rows() {
        let (_root, store, header) = fixture();
        let pending = store.create_pending(&header, None).unwrap();
        pending.flush().unwrap();
        let db = store.open().unwrap().unwrap();
        db.execute_batch(
            "CREATE TRIGGER reject_second BEFORE INSERT ON events WHEN NEW.seq=1 BEGIN SELECT RAISE(ABORT, 'fixture'); END;"
        ).unwrap();
        let writer =
            BufferedSessionWriter::spawn(Backend::Pending(pending), Duration::from_secs(60), 2)
                .unwrap();
        writer.receive(event(0)).unwrap();
        writer.receive(event(1)).unwrap();
        assert!(writer.flush(None).await.unwrap_err().contains("fixture"));
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().event_count,
            Some(0)
        );

        writer.receive(event(2)).unwrap();
        let (_cancel, cancelled) = watch::channel(true);
        assert!(writer
            .append(vec![event(3)], Some(cancelled))
            .await
            .is_err());
        db.execute_batch("DROP TRIGGER reject_second").unwrap();
        writer.append(vec![event(3)], None).await.unwrap();
        writer.close().await.unwrap();
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().event_count,
            Some(4)
        );
        let rows = db
            .prepare("SELECT seq FROM events ORDER BY seq")
            .unwrap()
            .query_map([], |row| row.get::<_, i64>(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(rows, [0, 1, 2, 3]);
    }
}
