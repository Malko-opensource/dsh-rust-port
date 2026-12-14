//! `session/control` (`control.ts` `SessionControlController`): one complete
//! baseline of every attached Session's projections, then one `projection`
//! frame per committed event that changed at least one unit's view.
//!
//! The original drives one Host-wide registry and broadcasts its event
//! changes. Here each stream keeps its own projection cursors, seeded from the
//! attached writers' logs after it subscribes, and drives them with the events
//! each `Published` signal carries, skipping seqs the cursor already covers,
//! so the cut between the baseline and the first frame is exact. A Session
//! bound later is seeded from the log its `Created` signal carries; no
//! signal is resolved against whichever writer owns the id at poll time.
use super::{error::HostError, SessionHost};
use crate::{
    host_stream::FrameSource,
    plugin_host::BoxFuture,
    projection_cache::{ProjectionCursor, ProjectionRegistry},
    session_events::{QueuedFold, SessionSignal, Subscription},
    sqlite_sessions::LiveSqliteSessions,
    wire::WireText,
};
use serde::Serialize;
use serde_json::value::RawValue;
use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
};

/// One open `session/control` stream.
pub struct Control {
    registry: ProjectionRegistry,
    cursors: HashMap<WireText, ProjectionCursor>,
    /// `session/observeProjections`: the one Session followed; its frames omit `sessionId`.
    only: Option<WireText>,
    subscription: Option<Arc<Subscription>>,
    pending: VecDeque<String>,
    /// The bound writers a framing error reseeds a Session's cursor from.
    live: Option<Arc<LiveSqliteSessions>>,
}

#[derive(Serialize)]
struct Change<'a> {
    key: &'static str,
    val: &'a RawValue,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectionFrame<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    session_id: Option<&'a WireText>,
    seq: i64,
    changes: Vec<Change<'a>>,
}

fn json<T: Serialize + ?Sized>(value: &T) -> Result<String, HostError> {
    serde_json::to_string(value).map_err(|error| HostError::internal(error.to_string()))
}

impl SessionHost {
    /// Open one generation of Host-wide live control state.
    pub fn control(&self) -> Result<Control, HostError> {
        let registry = self.projections.clone().ok_or_else(super::history::projections_unavailable)?;
        let subscription = self.signals.as_ref().map(|signals| signals.subscribe());
        let mut control = Control {
            registry,
            cursors: HashMap::new(),
            only: None,
            subscription,
            pending: VecDeque::new(),
            live: self.live.clone(),
        };
        // Session ids keep unpaired surrogates, so the record is written by hand.
        let mut blocks = Vec::new();
        if let Some(live) = &self.live {
            let headers = self.headers().map_err(HostError::internal)?;
            for header in headers {
                let Some(writer) = live.bound(&header.id) else { continue };
                let Ok(folded) = live.observe_bound(&writer, |snapshot| control.registry.cursor_snapshot(&header, snapshot)) else {
                    continue;
                };
                let (cursor, baseline) = folded.map_err(HostError::internal)?;
                control.cursors.insert(header.id.clone(), cursor);
                blocks.push(format!("{}:{}", json(&header.id)?, json(&baseline)?));
            }
        }
        control.pending.push_back(format!(
            r#"{{"type":"baseline","value":{{"projections":{{{}}}}}}}"#,
            blocks.join(",")
        ));
        Ok(control)
    }
}

impl SessionHost {
    /// `session/observeProjections` (`HistoryController.observeProjections`):
    /// `ready`, then one change frame per committed event of `id` that
    /// changed a projection, without a baseline. The original's Host-wide
    /// registry already tracks a live Session, so every event committed after
    /// the listener registers reports its change. Here the stream subscribes
    /// first; then, under the bound writer's lock (appends publish under it),
    /// the log is folded only up to the first event already queued for this
    /// subscription, so every event committed after the subscription drives a
    /// frame. A writer bound after the subscription is not folded here: its
    /// queued `session/created` seeds it (see [`Subscription::queued_fold`]).
    pub fn observe_projections(&self, id: &WireText) -> Result<Control, HostError> {
        let registry = self.projections.clone().ok_or_else(super::history::projections_unavailable)?;
        let subscription = self.subscribe_for_projections();
        let mut cursors = HashMap::new();
        let writer = self.live.as_ref().and_then(|live| Some((live, live.bound(id)?)));
        let header = match &writer {
            Some(_) => self.header(id).map_err(HostError::internal)?,
            None => None,
        };
        if let (Some((live, writer)), Some(header)) = (writer, header) {
            // Under the writer's lock (appends publish under it), so the
            // queue read here and the log agree. A closed writer still bound
            // is folded from its final log.
            let folded = live.observe_bound(&writer, |snapshot| {
                let limit = match subscription.as_ref().map(|queue| queue.queued_fold(id)) {
                    None | Some(QueuedFold::Whole) => usize::MAX,
                    Some(QueuedFold::Before(seq)) => seq,
                    Some(QueuedFold::Skip) => return None,
                };
                let before = snapshot.event_wires().take(limit);
                Some(registry.cursor_events(&header, snapshot.inherited_count() as u64, before))
            });
            // `Err`: the writer is gone; a replacement binds after the
            // subscription, so its `session/created` is queued.
            if let Ok(Some(folded)) = folded {
                let (cursor, _) = folded.map_err(HostError::internal)?;
                cursors.insert(id.clone(), cursor);
            }
        }
        Ok(Control {
            registry,
            cursors,
            only: Some(id.clone()),
            subscription,
            pending: VecDeque::from([r#"{"type":"ready"}"#.to_owned()]),
            live: self.live.clone(),
        })
    }

    fn subscribe_for_projections(&self) -> Option<Arc<crate::session_events::Subscription>> {
        let subscription = self.signals.as_ref().map(|signals| signals.subscribe());
        #[cfg(test)]
        if let Some(hook) = &self.after_subscribe {
            hook();
        }
        subscription
    }
}

impl Control {
    /// Start tracking a Session attached after the baseline, at the log its
    /// creation carried; later events drive frames, as the original's eager
    /// drive reports every event committed after creation.
    fn attach(
        &mut self,
        id: &WireText,
        header: &crate::session_files::Header,
        inherited: u64,
        seed: &[Box<RawValue>],
    ) -> Result<(), HostError> {
        if self.cursors.contains_key(id) {
            return Ok(());
        }
        let (cursor, _) = self
            .registry
            .cursor_events(header, inherited, seed.iter().map(AsRef::as_ref))
            .map_err(HostError::internal)?;
        self.cursors.insert(id.clone(), cursor);
        Ok(())
    }

    /// Drive the carried events (first seq `first`) after the cursor.
    fn drive(&mut self, id: &WireText, first: usize, events: &[Box<RawValue>]) -> Result<(), HostError> {
        let Some(cursor) = self.cursors.get_mut(id) else {
            return Ok(());
        };
        let registry = &self.registry;
        let pending = &mut self.pending;
        let only = &self.only;
        let result = (|| {
            for (offset, event) in events.iter().enumerate() {
                if ((first + offset) as i64) <= cursor.seq() {
                    continue;
                }
                let changes = registry.advance(cursor, event).map_err(HostError::internal)?;
                if let Some(failure) = cursor.take_failure() {
                    // The original's drive throws this to the appender; the units
                    // before the failing one keep folding.
                    eprintln!("Session control projection: {failure}");
                }
                if changes.is_empty() {
                    continue;
                }
                pending.push_back(json(&ProjectionFrame {
                    kind: "projection",
                    session_id: only.is_none().then_some(id),
                    seq: cursor.seq(),
                    changes: changes.iter().map(|(key, val)| Change { key, val }).collect(),
                })?);
            }
            Ok(())
        })();
        if result.is_err() {
            self.cursors.remove(id);
        }
        result
    }

    fn apply(&mut self, signal: SessionSignal) -> Result<(), HostError> {
        if self.only.as_ref().is_some_and(|only| only != signal.session_id()) {
            return Ok(());
        }
        match signal {
            SessionSignal::Created { id, header, inherited, seed, .. } => self.attach(&id, &header, inherited, &seed),
            SessionSignal::Published { id, count, events, .. } => {
                self.drive(&id, count.saturating_sub(events.len()), &events)
            }
            SessionSignal::Disposed { id } => {
                self.cursors.remove(&id);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// The next frame; `None` when the Host closes the stream source.
    pub async fn next_frame(&mut self) -> Option<Result<String, String>> {
        loop {
            if let Some(frame) = self.pending.pop_front() {
                return Some(Ok(frame));
            }
            let Some(subscription) = self.subscription.clone() else {
                return std::future::pending().await;
            };
            let signal = subscription.next().await?;
            let id = signal.session_id().clone();
            if let Err(error) = self.apply(signal) {
                self.resync(&id, error);
            }
        }
    }

    /// A framing error (a sequence gap, an unreadable event, a log that does
    /// not fold): this stream's cursor of `id` no longer matches the log. The
    /// original's projections are one Host-wide registry driven by the
    /// appender, so its control and projection streams never fail on one
    /// Session (`control.ts` ends only on abort). The cursor is reseeded from
    /// the bound writer's current log, and one `projection` frame at its seq
    /// carries every value, replacing whatever the consumer held. Without a
    /// bound writer the Session is no longer tracked; its next creation
    /// attaches it again.
    fn resync(&mut self, id: &WireText, error: HostError) {
        eprintln!("Session control projection resync: {}", error.into_ipc());
        self.cursors.remove(id);
        let registry = &self.registry;
        let reseeded = self.live.as_ref().and_then(|live| {
            let writer = live.bound(id)?;
            let header = live.bound_headers().into_iter().find(|header| &header.id == id)?;
            live.observe_bound(&writer, |snapshot| registry.cursor_snapshot(&header, snapshot)).ok()
        });
        let (cursor, baseline) = match reseeded {
            Some(Ok(reseeded)) => reseeded,
            Some(Err(error)) => {
                eprintln!("Session control projection resync: {error}");
                return;
            }
            None => return,
        };
        let frame = json(&ProjectionFrame {
            kind: "projection",
            session_id: self.only.is_none().then_some(id),
            seq: baseline.as_of_seq,
            changes: baseline.values.iter().map(|(key, val)| Change { key, val }).collect(),
        });
        match frame {
            Ok(frame) => {
                self.cursors.insert(id.clone(), cursor);
                self.pending.push_back(frame);
            }
            Err(error) => eprintln!("Session control projection resync: {}", error.into_ipc()),
        }
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        if let Some(subscription) = &self.subscription {
            subscription.close();
        }
    }
}

impl FrameSource for Control {
    fn next(&mut self) -> BoxFuture<'_, Option<Result<String, String>>> {
        Box::pin(self.next_frame())
    }
}
