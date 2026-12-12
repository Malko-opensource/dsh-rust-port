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
    session_events::{SessionSignal, Subscription},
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
        };
        // Session ids keep unpaired surrogates, so the record is written by hand.
        let mut blocks = Vec::new();
        if let Some(live) = &self.live {
            let headers = self.headers().map_err(HostError::internal)?;
            for header in headers {
                let Some(writer) = live.bound(&header.id) else { continue };
                let Ok(folded) = writer.observe(|snapshot| control.registry.cursor_snapshot(&header, snapshot)) else {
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
    /// the listener registers reports its change. Here the bound writer's log
    /// is folded (not sent) under the writer's lock, and the subscription is
    /// taken under that same lock: every append is either in the folded
    /// cursor or delivered to the subscription, never in neither.
    pub fn observe_projections(&self, id: &WireText) -> Result<Control, HostError> {
        let registry = self.projections.clone().ok_or_else(super::history::projections_unavailable)?;
        let mut cursors = HashMap::new();
        let subscription = loop {
            let Some(writer) = self.live.as_ref().and_then(|live| live.bound(id)) else {
                // Not bound: a later bind publishes `session/created` to this
                // subscription. A bind between the check and the subscription
                // is seen by the re-check and takes the locked path.
                let subscription = self.subscribe_for_projections();
                if self.live.as_ref().and_then(|live| live.bound(id)).is_some() {
                    continue;
                }
                break subscription;
            };
            let Some(header) = self.header(id).map_err(HostError::internal)? else {
                break self.subscribe_for_projections();
            };
            let observed = writer.observe(|snapshot| {
                let subscription = self.subscribe_for_projections();
                (registry.cursor_snapshot(&header, snapshot), subscription)
            });
            match observed {
                Ok((folded, subscription)) => {
                    let (cursor, _) = folded.map_err(HostError::internal)?;
                    cursors.insert(id.clone(), cursor);
                    break subscription;
                }
                // A closed writer: its disposal (and any rebind's creation) follows.
                Err(_) => break self.subscribe_for_projections(),
            }
        };
        Ok(Control {
            registry,
            cursors,
            only: Some(id.clone()),
            subscription,
            pending: VecDeque::from([r#"{"type":"ready"}"#.to_owned()]),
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
            if let Err(error) = self.apply(signal) {
                // A framing error: this Session's cursor is dropped.
                eprintln!("Session control projection: {}", error.message_string());
            }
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
