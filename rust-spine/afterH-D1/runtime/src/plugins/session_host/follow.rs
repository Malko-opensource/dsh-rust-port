//! `session/follow` (`web/controller.ts` `WebController.follow`,
//! `history/listener.ts` `EventListener`, `history/assistant-stream.ts`).
//!
//! The follower subscribes to the signal hub before it observes the
//! Session, so no publication between the opening cut and the first
//! increment is missed. Event frames come from the events each signal
//! carries (`session/event` the committed events, `session/created` the
//! bound log), selected by seq after the delivered cursor exactly as
//! `eventItem` does; nothing is read back from a writer, so a dispose or a
//! rebind before the poll changes nothing. The assistant baseline is read
//! after the history opening is built, with the ordinal cut that drops the
//! queued frames it already folded (`controller.ts` `follow`).
use super::{
    error::HostError,
    history::{not_found_for, snapshot_cursor, validate_observation_address, window},
    request::{self, FollowRequest},
    SessionHost, Source,
};
use crate::{
    host_stream::FrameSource,
    plugin_host::BoxFuture,
    session_events::{SessionSignal, Subscription},
    wire::WireText,
};
use serde::Serialize;
use serde_json::value::RawValue;
use std::{collections::VecDeque, sync::Arc};

/// One open `session/follow` stream.
pub struct Follower {
    id: WireText,
    cursor: i64,
    assistant: bool,
    /// Assistant frames with an ordinal at or below this are in the baseline.
    cut: u64,
    subscription: Option<Arc<Subscription>>,
    pending: VecDeque<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Opening<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    header: &'a crate::session_files::Header,
    projections: &'a crate::projection_cache::ProjectionBaseline,
    cursor: i64,
    records: &'a [crate::session_history::Record<'a>],
    has_more: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    assistant_stream: Option<&'a RawValue>,
}

impl SessionHost {
    /// Open a history snapshot and follow uncovered events (and assistant frames when asked).
    pub fn follow(&self, request: &FollowRequest) -> Result<Follower, HostError> {
        let id = request.address.id().clone();
        let spec = request::resolve(None, None, request.max_messages, request.turn_window)?;
        let assistant = request.assistant_stream.is_some();
        let subscription = self.signals.as_ref().map(|signals| signals.subscribe());
        #[cfg(test)]
        if let Some(hook) = &self.before_observe {
            hook();
        }
        let (opening, cursor, promote) = self
            .observe(&id, |header, snapshot, source| {
                validate_observation_address(&request.address, header, snapshot, self)?;
                let projections = self.baseline(header, snapshot)?;
                let cursor = snapshot_cursor(snapshot);
                let page = snapshot
                    .page(&window(&spec, Some(cursor)))
                    .map_err(HostError::internal)?;
                let opening = serde_json::to_string(&Opening {
                    kind: "snapshot",
                    header,
                    projections: &projections,
                    cursor: page.cursor,
                    records: &page.records,
                    has_more: page.has_more,
                    assistant_stream: None,
                })
                .map_err(|error| HostError::internal(error.to_string()))?;
                let promote = (request.activate == Some(true)
                    && header.origin.as_deref() != Some("subagent")
                    && source == Source::Prepared)
                    .then(|| header.clone());
                Ok((opening, cursor, promote))
            })
            .map_err(|error| {
                if let Some(subscription) = &subscription {
                    subscription.close();
                }
                not_found_for(error, &request.address)
            })?;
        // The assistant snapshot is taken after the history opening, so a frame
        // that arrived while history was observed is folded, not lost.
        let (opening, cut) = match (&self.signals, assistant) {
            (_, false) => (opening, 0),
            (None, true) => (with_assistant(&opening, r#"{"revision":0}"#)?, 0),
            (Some(signals), true) => {
                let (baseline, cut) = signals.assistant_baseline(&id);
                (with_assistant(&opening, &baseline)?, cut)
            }
        };
        // Promotion starts before the opening is delivered, so a consumer that
        // stops after the snapshot still gets the activation it asked for.
        if let Some(header) = promote {
            if let Some(activate) = &self.activator {
                activate(&header);
            }
        }
        Ok(Follower {
            id,
            cursor,
            assistant,
            cut,
            subscription,
            pending: VecDeque::from([opening]),
        })
    }
}

/// Add `assistantStream` as the last member of a serialized opening.
fn with_assistant(opening: &str, baseline: &str) -> Result<String, HostError> {
    let raw = RawValue::from_string(baseline.to_owned()).map_err(|e| HostError::internal(e.to_string()))?;
    let body = opening
        .strip_suffix('}')
        .ok_or_else(|| HostError::internal("session follow opening is not an object"))?;
    Ok(format!(r#"{body},"assistantStream":{}}}"#, raw.get()))
}

impl Follower {
    /// Queue `events` (first seq `first`) after the delivered cursor
    /// (`eventItem`): older events are covered, a gap is an internal error.
    fn take(&mut self, first: usize, events: &[Box<RawValue>]) -> Result<(), HostError> {
        for (offset, event) in events.iter().enumerate() {
            let seq = (first + offset) as i64;
            if seq <= self.cursor {
                continue;
            }
            if seq != self.cursor + 1 {
                return Err(HostError::internal(format!(
                    "session event stream skipped seq {}",
                    self.cursor + 1
                )));
            }
            self.pending.push_back(format!(r#"{{"type":"event","event":{}}}"#, event.get()));
            self.cursor = seq;
        }
        Ok(())
    }

    fn apply(&mut self, signal: SessionSignal) -> Result<(), HostError> {
        if signal.session_id() != &self.id {
            return Ok(());
        }
        match signal {
            SessionSignal::Published { count, events, .. } => {
                self.take(count.saturating_sub(events.len()), &events)
            }
            // `created` adds the bound log from the next required seq on.
            SessionSignal::Created { seed, .. } => {
                let start = (self.cursor + 1).max(0) as usize;
                if start >= seed.len() {
                    return Ok(());
                }
                self.take(start, &seed[start..])
            }
            SessionSignal::Assistant { frame, ordinal, .. } if self.assistant && ordinal > self.cut => {
                self.pending.push_back(format!(r#"{{"type":"assistant-stream","frame":{frame}}}"#));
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
                // Without a live source nothing follows the opening; the stream stays open.
                return std::future::pending().await;
            };
            let signal = subscription.next().await?;
            if let Err(error) = self.apply(signal) {
                subscription.close();
                return Some(Err(error.into_ipc()));
            }
        }
    }
}

impl Drop for Follower {
    fn drop(&mut self) {
        if let Some(subscription) = &self.subscription {
            subscription.close();
        }
    }
}

impl FrameSource for Follower {
    fn next(&mut self) -> BoxFuture<'_, Option<Result<String, String>>> {
        Box::pin(self.next_frame())
    }
}
