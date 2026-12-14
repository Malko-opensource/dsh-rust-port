//! Process-local Session notifications for the Host Session controller.
//!
//! Design note (original 841f76d → Rust): the original controller listens to
//! cordis events (`session/event`, `session/created`, `session/disposed`,
//! `agent/created`, `agent/disposed`, `agent/status`, `agent/error`,
//! `agent/assistant-stream`). The desktop runtime has no event bus, so the
//! writers that produce those facts (`BufferedSessionEvents`,
//! `LiveSqliteSessions`, `LiveAgent`) publish them here. Delivery is
//! synchronous under one lock, like a cordis emit: a subscriber registered
//! before a publication receives it, in publication order.
//!
//! The per-Session assistant accumulator of
//! `session-controller/src/history/assistant-stream.ts` and
//! `src/assistant-stream.ts` lives here as well, so that a follower takes its
//! opening baseline and its ordinal cut under the same lock (the original's
//! synchronous `snapshot()` + `setOrdinalCut`).
//!
//! Every signal carries the facts its consumers need as they were at
//! publication: the committed events, the bound header and its log. The
//! original's listeners receive the `Session` object and the event; a
//! consumer here never looks the writer up again by id, so a dispose or a
//! rebind between publication and delivery cannot drop or replace them.
use crate::{
    assistant_attempt::AssistantFrame, session_files::Header,
    session_generation::AssistantStreamAccumulator, wire::WireText,
};
use serde::Serialize;
use serde_json::value::{to_raw_value, RawValue};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex, MutexGuard, Weak},
};
use tokio::sync::Notify;

/// Wire events of one log range, in seq order.
pub type EventWires = Arc<[Box<RawValue>]>;

/// The Session an `agent/*` availability signal summarizes, as it was when
/// the event fired: the bound header, the whole live log, and the Agent's
/// running flag (`None` once the Agent is gone).
#[derive(Debug)]
pub struct AgentSession {
    pub header: Arc<Header>,
    pub inherited: u64,
    pub events: EventWires,
    pub running: Option<bool>,
}

/// One published Session fact.
#[derive(Clone, Debug)]
pub enum SessionSignal {
    /// The live log of `id` now holds `count` events (`session/event`);
    /// `events` are the ones this publication committed, seqs
    /// `count - events.len() .. count`. `activity` lists the times of
    /// user-source `user/message` events among them, in order.
    Published {
        id: WireText,
        count: usize,
        activity: Vec<f64>,
        events: EventWires,
    },
    /// A writer was bound for `id` (`session/created`). `seed` is its whole
    /// log at that moment (`count` events; a fork's seed or the opened
    /// history), `inherited` the fork-inherited count, `header` the bound one.
    Created {
        id: WireText,
        count: usize,
        header: Arc<Header>,
        inherited: u64,
        seed: EventWires,
    },
    /// The bound writer of `id` was disposed (`session/disposed`).
    Disposed { id: WireText },
    /// A live Agent was attached to `id` (`agent/created`). `session` is
    /// what `summaryFor(agent.session)` reads, captured when the event fired
    /// and only while `id`'s bound writer is the Agent's Session (the
    /// original's `ctx.sessions.get(agent.id) === agent.session`).
    AgentCreated { id: WireText, session: Option<Arc<AgentSession>> },
    /// The live Agent of `id` was detached (`agent/disposed`), with the same
    /// capture as `AgentCreated` (its `running` is `None`: no Agent).
    AgentDisposed { id: WireText, session: Option<Arc<AgentSession>> },
    /// `agent/status`, reduced to the running flag the Remote event carries.
    Status { id: WireText, running: bool },
    /// `agent/error` with its rendered error chain.
    Error { id: WireText, message: String },
    /// One wire `SessionAssistantStreamFrame` (JSON text). `ordinal` grows
    /// with every assistant frame the hub accepts; a baseline taken at
    /// ordinal `n` has folded every frame with `ordinal <= n`.
    Assistant { id: WireText, ordinal: u64, frame: Arc<str> },
}

impl SessionSignal {
    pub fn session_id(&self) -> &WireText {
        match self {
            Self::Published { id, .. }
            | Self::Created { id, .. }
            | Self::Disposed { id }
            | Self::AgentCreated { id, .. }
            | Self::AgentDisposed { id, .. }
            | Self::Status { id, .. }
            | Self::Error { id, .. }
            | Self::Assistant { id, .. } => id,
        }
    }
}

/// See [`Subscription::queued_fold`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueuedFold {
    /// Nothing is queued for the id: fold the whole log.
    Whole,
    /// Fold the events before this seq; the queued ones drive the rest.
    Before(usize),
    /// Fold nothing: a queued `session/created` seeds the bound writer.
    Skip,
}

/// One consumer's ordered, unbounded queue.
pub struct Subscription {
    inner: Mutex<Queue>,
    notify: Notify,
    #[cfg(test)]
    pub(crate) after_empty: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

#[derive(Default)]
struct Queue {
    signals: VecDeque<SessionSignal>,
    closed: bool,
}

impl Subscription {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::default(),
            notify: Notify::new(),
            #[cfg(test)]
            after_empty: Mutex::new(None),
        })
    }

    fn queue(&self) -> MutexGuard<'_, Queue> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn push(&self, signal: SessionSignal) {
        let mut queue = self.queue();
        if queue.closed {
            return;
        }
        queue.signals.push_back(signal);
        drop(queue);
        self.notify.notify_one();
    }

    /// How far a reader that folds `id`'s bound log after subscribing may
    /// fold: up to the earliest `session/event` already queued for `id`, so
    /// the queued events still drive changes instead of vanishing into it.
    ///
    /// A `session/created` queued for `id` means the bound writer was bound
    /// after the subscription (a dispose and rebind in between): every
    /// `session/event` queued before it belongs to the previous generation,
    /// and the queued creation seeds the bound one, so the reader folds
    /// nothing ([`QueuedFold::Skip`]).
    pub fn queued_fold(&self, id: &WireText) -> QueuedFold {
        let queue = self.queue();
        let mut fold = QueuedFold::Whole;
        for signal in &queue.signals {
            match signal {
                SessionSignal::Created { id: queued, .. } if queued == id => return QueuedFold::Skip,
                SessionSignal::Published { id: queued, count, events, .. }
                    if queued == id && fold == QueuedFold::Whole =>
                {
                    fold = QueuedFold::Before(count - events.len());
                }
                _ => {}
            }
        }
        fold
    }

    /// Pop the next queued signal without waiting.
    pub fn try_next(&self) -> Option<SessionSignal> {
        self.queue().signals.pop_front()
    }

    /// Wait for the next signal; after [`Self::close`] the signals queued
    /// before it are still delivered, then `None`. The original emits its
    /// listeners synchronously, so a fact published before Host unload (for
    /// example `session/disposed`) is never lost to the close. The empty and
    /// closed checks read one locked queue, so a signal pushed before the
    /// close is never skipped.
    pub async fn next(&self) -> Option<SessionSignal> {
        loop {
            {
                let mut queue = self.queue();
                if let Some(signal) = queue.signals.pop_front() {
                    return Some(signal);
                }
                if queue.closed {
                    return None;
                }
            }
            #[cfg(test)]
            if let Some(hook) = self.after_empty.lock().unwrap().take() {
                hook();
            }
            // `notify_one` keeps a permit when nobody waits, so a push or a
            // close between the check above and this await still wakes it.
            self.notify.notified().await;
        }
    }

    pub fn close(&self) {
        self.queue().closed = true;
        self.notify.notify_one();
    }

    pub fn is_closed(&self) -> bool {
        self.queue().closed
    }
}

#[derive(Default)]
struct State {
    subscribers: Vec<Weak<Subscription>>,
    streams: HashMap<WireText, StreamState>,
    /// Ordinal of the last accepted assistant frame (Host-wide).
    ordinal: u64,
    closed: bool,
}

/// Host-wide Session notification hub.
#[derive(Default)]
pub struct SessionSignals {
    state: Mutex<State>,
}

impl SessionSignals {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Register a consumer of every later publication.
    pub fn subscribe(&self) -> Arc<Subscription> {
        let subscription = Subscription::new();
        let mut state = self.state();
        if state.closed {
            subscription.close();
        } else {
            state.subscribers.push(Arc::downgrade(&subscription));
        }
        subscription
    }

    /// The assistant baseline of `id` and the ordinal it covers, read at one
    /// cut (`SessionAssistantStreamsListener.snapshot`): a subscription opened
    /// earlier skips queued frames with `ordinal <= cut`.
    pub fn assistant_baseline(&self, id: &WireText) -> (String, u64) {
        let state = self.state();
        let baseline = state
            .streams
            .get(id)
            .map_or_else(|| r#"{"revision":0}"#.to_owned(), StreamState::baseline);
        (baseline, state.ordinal)
    }

    /// Deliver one fact to every live subscriber.
    pub fn publish(&self, signal: SessionSignal) {
        let mut state = self.state();
        if let SessionSignal::AgentDisposed { id, .. } = &signal {
            state.streams.remove(id);
        }
        Self::deliver(&mut state, signal);
    }

    /// Fold one Agent frame and deliver its wire form.
    /// `durable_cursor` is the last live seq when the frame was observed.
    pub fn publish_assistant(&self, id: &WireText, frame: &AssistantFrame, durable_cursor: i64) {
        if let Ok(wire) = wire_frame(frame, durable_cursor) {
            self.publish_incoming(id, Incoming::from_frame(frame), wire, durable_cursor);
        }
    }

    /// The spine's `agent/assistant-stream` event (`AgentAssistantStream`):
    /// `frame` is the original `AssistantStreamFrame` JSON and
    /// `session_seq` the Agent Session's committed event count when the frame
    /// was emitted (`SessionAssistantStreamsListener`: `seq === 0 ? -1 :
    /// seq - 1`). A frame that is not a start/chunk/end object is refused
    /// without touching the accumulator.
    pub fn publish_assistant_value(&self, id: &WireText, session_seq: u64, frame: &serde_json::Value) -> Result<(), String> {
        let durable_cursor = if session_seq == 0 { -1 } else { session_seq as i64 - 1 };
        let incoming = Incoming::from_value(frame)?;
        let mut wire = frame.clone();
        if matches!(incoming, Incoming::Start { .. }) {
            wire["startedAfterSeq"] = durable_cursor.into();
        }
        // The wire text is built before folding: a frame that cannot be sent
        // is not folded either, so baselines and frames never disagree.
        let wire = serde_json::to_string(&wire).map_err(|error| error.to_string())?;
        self.publish_incoming(id, incoming, wire, durable_cursor);
        Ok(())
    }

    fn publish_incoming(&self, id: &WireText, incoming: Incoming, wire: String, durable_cursor: i64) {
        let mut state = self.state();
        if state.closed {
            return;
        }
        state
            .streams
            .entry(id.clone())
            .or_default()
            .accept(incoming, durable_cursor);
        state.ordinal += 1;
        let ordinal = state.ordinal;
        Self::deliver(
            &mut state,
            SessionSignal::Assistant {
                id: id.clone(),
                ordinal,
                frame: wire.into(),
            },
        );
    }

    fn deliver(state: &mut State, signal: SessionSignal) {
        if state.closed {
            return;
        }
        state.subscribers.retain(|weak| match weak.upgrade() {
            Some(subscriber) if !subscriber.is_closed() => {
                subscriber.push(signal.clone());
                true
            }
            _ => false,
        });
    }

    /// End every subscription (Host shutdown).
    pub fn close(&self) {
        let subscribers = {
            let mut state = self.state();
            state.closed = true;
            state.streams.clear();
            std::mem::take(&mut state.subscribers)
        };
        for subscriber in subscribers.iter().filter_map(Weak::upgrade) {
            subscriber.close();
        }
    }
}

/// Wire `SessionAssistantStreamFrame`: the Agent frame, with `startedAfterSeq`
/// added to a start frame.
pub fn wire_frame(frame: &AssistantFrame, durable_cursor: i64) -> Result<String, String> {
    if let AssistantFrame::Start {
        attempt_id,
        revision,
        turn,
        step,
    } = frame
    {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Start<'a> {
            #[serde(rename = "type")]
            kind: &'static str,
            attempt_id: &'a WireText,
            revision: u64,
            turn: u64,
            step: u64,
            started_after_seq: i64,
        }
        return serde_json::to_string(&Start {
            kind: "start",
            attempt_id,
            revision: *revision,
            turn: *turn,
            step: *step,
            started_after_seq: durable_cursor,
        })
        .map_err(|error| error.to_string());
    }
    serde_json::to_string(frame).map_err(|error| error.to_string())
}

struct Attempt {
    attempt_id: WireText,
    started_after_seq: i64,
    turn: u64,
    step: u64,
    next_index: usize,
    chunks: Vec<(i64, Box<RawValue>)>,
}

/// Port of `SessionAssistantStreamAccumulator`.
#[derive(Default)]
struct StreamState {
    active: Option<Attempt>,
    revision: u64,
}

/// One Agent frame as the accumulator reads it, from either producer.
#[derive(Clone)]
enum Incoming {
    Start { attempt_id: WireText, revision: u64, turn: u64, step: u64 },
    /// `chunk` is `None` when the chunk cannot be held as JSON text.
    Chunk { attempt_id: WireText, revision: u64, index: u64, time: i64, chunk: Option<Box<RawValue>> },
    End { revision: u64 },
}

impl Incoming {
    fn from_frame(frame: &AssistantFrame) -> Self {
        match frame {
            AssistantFrame::Start { attempt_id, revision, turn, step } => Self::Start {
                attempt_id: attempt_id.clone(),
                revision: *revision,
                turn: *turn,
                step: *step,
            },
            AssistantFrame::Chunk { attempt_id, revision, index, time, chunk } => Self::Chunk {
                attempt_id: attempt_id.clone(),
                revision: *revision,
                index: *index as u64,
                time: *time,
                chunk: to_raw_value(chunk).ok(),
            },
            AssistantFrame::End { revision, .. } => Self::End { revision: *revision },
        }
    }

    fn from_value(frame: &serde_json::Value) -> Result<Self, String> {
        // JS numbers: an integral float counts like the integer.
        let count = |key: &str| -> Result<u64, String> {
            let value = &frame[key];
            value
                .as_u64()
                .or_else(|| value.as_f64().filter(|n| n.fract() == 0.0 && *n >= 0.0 && *n <= 9007199254740991.0).map(|n| n as u64))
                .ok_or_else(|| format!("assistant stream frame field {key:?} is not a count"))
        };
        let attempt = || -> Result<WireText, String> {
            serde_json::from_value(frame["attemptId"].clone())
                .map_err(|_| "assistant stream frame field \"attemptId\" is not a string".to_owned())
        };
        match frame["type"].as_str() {
            Some("start") => Ok(Self::Start {
                attempt_id: attempt()?,
                revision: count("revision")?,
                turn: count("turn")?,
                step: count("step")?,
            }),
            Some("chunk") => Ok(Self::Chunk {
                attempt_id: attempt()?,
                revision: count("revision")?,
                index: count("index")?,
                time: frame["time"]
                    .as_i64()
                    .or_else(|| frame["time"].as_f64().filter(|n| n.fract() == 0.0).map(|n| n as i64))
                    .ok_or("assistant stream frame field \"time\" is not a number")?,
                chunk: to_raw_value(&frame["chunk"]).ok(),
            }),
            Some("end") => Ok(Self::End { revision: count("revision")? }),
            _ => Err("assistant stream frame has no start/chunk/end type".to_owned()),
        }
    }

    fn revision(&self) -> u64 {
        match self {
            Self::Start { revision, .. } | Self::Chunk { revision, .. } | Self::End { revision } => *revision,
        }
    }
}

impl StreamState {
    fn accept(&mut self, frame: Incoming, durable_cursor: i64) {
        let revision = frame.revision();
        if matches!(frame, Incoming::Start { .. }) && revision == 1 && self.revision != 0 {
            self.active = None;
            self.revision = 0;
        }
        if revision != self.revision + 1 {
            self.active = None;
            self.revision = revision;
            return;
        }
        self.revision = revision;
        match frame {
            Incoming::Start { attempt_id, turn, step, .. } => {
                self.active = Some(Attempt {
                    attempt_id,
                    started_after_seq: durable_cursor,
                    turn,
                    step,
                    next_index: 0,
                    chunks: Vec::new(),
                });
            }
            Incoming::Chunk { attempt_id, index, time, chunk, .. } => {
                let accepted = self
                    .active
                    .as_mut()
                    .filter(|attempt| attempt.attempt_id == attempt_id && attempt.next_index as u64 == index);
                match (accepted, chunk) {
                    (Some(attempt), Some(raw)) => {
                        attempt.chunks.push((time, raw));
                        attempt.next_index += 1;
                    }
                    _ => self.active = None,
                }
            }
            Incoming::End { .. } => self.active = None,
        }
    }

    fn baseline(&self) -> String {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Active<'a> {
            attempt_id: &'a WireText,
            started_after_seq: i64,
            turn: u64,
            step: u64,
            next_index: usize,
            stream: Vec<crate::session_history::Fields>,
        }
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Baseline<'a> {
            revision: u64,
            #[serde(skip_serializing_if = "Option::is_none")]
            active_attempt: Option<Active<'a>>,
        }
        let active = self.active.as_ref().and_then(|attempt| {
            let mut stream = AssistantStreamAccumulator::default();
            for (time, chunk) in &attempt.chunks {
                stream.chunk(*time, chunk).ok()?;
            }
            Some(Active {
                attempt_id: &attempt.attempt_id,
                started_after_seq: attempt.started_after_seq,
                turn: attempt.turn,
                step: attempt.step,
                next_index: attempt.next_index,
                stream: stream.serialize().ok()?,
            })
        });
        serde_json::to_string(&Baseline {
            revision: self.revision,
            active_attempt: active,
        })
        .unwrap_or_else(|_| format!(r#"{{"revision":{}}}"#, self.revision))
    }
}

#[cfg(test)]
#[path = "session_events_tests.rs"]
mod tests;
