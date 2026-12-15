//! Driver-owned pending messages and claims, folded from Session events.
use crate::{session_files::format_count, session_history::Fields, wire::WireText};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::{collections::HashSet, sync::Arc};

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum InboxTarget {
    NextTurn,
    NextStep,
}

#[derive(Clone, Debug)]
pub struct InboxMessage(Arc<Message>);

#[derive(Debug)]
struct Message {
    id: WireText,
    raw: Box<RawValue>,
}

impl InboxMessage {
    pub fn from_json(raw: Box<RawValue>) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Identity {
            id: WireText,
        }
        let identity: Identity =
            serde_json::from_str(raw.get()).map_err(|error| error.to_string())?;
        Ok(Self(Arc::new(Message {
            id: identity.id,
            raw,
        })))
    }

    pub fn id(&self) -> &WireText {
        &self.0.id
    }
    pub fn json(&self) -> &RawValue {
        &self.0.raw
    }

    pub(crate) fn with_content(&self, content: &[&RawValue]) -> Result<Self, String> {
        let mut fields: Fields = serde_json::from_str(self.json().get()).map_err(|error| error.to_string())?;
        fields.insert("content".into(), serde_json::value::to_raw_value(content).map_err(|error| error.to_string())?);
        Self::from_json(serde_json::value::to_raw_value(&fields).map_err(|error| error.to_string())?)
    }

    pub(crate) fn owner_request(&self) -> Option<WireText> {
        #[derive(Deserialize)]
        struct Source {
            kind: String,
            #[serde(rename = "rpcId")]
            rpc_id: Option<WireText>,
        }
        #[derive(Deserialize)]
        struct Message { source: Source }
        let source = serde_json::from_str::<Message>(self.json().get()).ok()?.source;
        (source.kind == "user").then_some(source.rpc_id).flatten()
    }

    pub(crate) fn is_user_prompt(&self) -> bool {
        #[derive(Deserialize)]
        struct Source { kind: String }
        #[derive(Deserialize)]
        struct Data { source: Source }

        serde_json::from_str::<Data>(self.json().get())
            .is_ok_and(|message| message.source.kind == "user")
    }

    pub(crate) fn owner_prompt(
        request_id: &WireText,
        content: &[&RawValue],
        client_time_zone: Option<&WireText>,
    ) -> Result<Self, String> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Source<'a> {
            kind: &'static str,
            rpc_id: &'a WireText,
            #[serde(skip_serializing_if = "Option::is_none")]
            client_time_zone: Option<&'a WireText>,
        }
        #[derive(Serialize)]
        struct User<'a> {
            content: &'a [&'a RawValue],
            source: Source<'a>,
            role: &'static str,
            id: &'a WireText,
        }

        let id = WireText::from(uuid::Uuid::new_v4().to_string().as_str());
        let raw = serde_json::value::to_raw_value(&User {
            content,
            source: Source {
                kind: if content.is_empty() { "retry" } else { "user" },
                rpc_id: request_id,
                client_time_zone,
            },
            role: "user",
            id: &id,
        }).map_err(|error| error.to_string())?;
        Ok(Self(Arc::new(Message { id, raw })))
    }

    pub fn schedule_reminder(text: &WireText) -> Result<Self, String> {
        let id = WireText::from(uuid::Uuid::new_v4().to_string().as_str());
        #[derive(Serialize)]
        struct TextBlock<'a> {
            #[serde(rename = "type")]
            kind: &'static str,
            text: &'a WireText,
        }
        #[derive(Serialize)]
        struct Source {
            kind: &'static str,
        }
        #[derive(Serialize)]
        struct User<'a> {
            content: [TextBlock<'a>; 1],
            source: Source,
            role: &'static str,
            id: &'a WireText,
        }
        let raw = serde_json::value::to_raw_value(&User {
            content: [TextBlock { kind: "text", text }],
            source: Source { kind: "schedule" },
            role: "user",
            id: &id,
        })
        .map_err(|error| error.to_string())?;
        Ok(Self(Arc::new(Message { id, raw })))
    }
}

impl Serialize for InboxMessage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.json().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for InboxMessage {
    fn deserialize<D: serde::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        Self::from_json(Box::<RawValue>::deserialize(decoder)?).map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Default)]
pub struct Inbox {
    next_turn: Vec<InboxMessage>,
    next_step: Vec<InboxMessage>,
    pending: Vec<InboxMessage>,
    interrupted: Vec<InboxMessage>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Splice {
    pub target: InboxTarget,
    pub start: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_count: Option<f64>,
    pub inserted: Vec<InboxMessage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
}

pub(crate) enum QueueChange<'a> {
    Edit(&'a [&'a RawValue]),
    Remove,
    Steer { running: bool, destination: InboxTarget },
}

pub(crate) enum QueueError {
    NotFound,
    SteerUnavailable,
    Storage(String),
}

impl From<String> for QueueError {
    fn from(message: String) -> Self {
        Self::Storage(message)
    }
}

impl Inbox {
    pub fn queue(&self, target: InboxTarget) -> &[InboxMessage] {
        match target {
            InboxTarget::NextTurn => &self.next_turn,
            InboxTarget::NextStep => &self.next_step,
        }
    }

    pub fn has_pending(&self) -> bool {
        !self.next_turn.is_empty() || !self.next_step.is_empty()
    }

    /// An inbox from its queues and claim lists (the projection state `{queues, claim}`).
    #[cfg(test)]
    pub(crate) fn from_parts(
        next_turn: Vec<InboxMessage>,
        next_step: Vec<InboxMessage>,
        pending: Vec<InboxMessage>,
        interrupted: Vec<InboxMessage>,
    ) -> Self {
        Self { next_turn, next_step, pending, interrupted }
    }

    /// The claim lists: `(pending, interrupted)`.
    #[cfg(test)]
    pub(crate) fn claims(&self) -> (&[InboxMessage], &[InboxMessage]) {
        (&self.pending, &self.interrupted)
    }

    pub(crate) fn locate(&self, id: &WireText) -> Option<(InboxTarget, usize)> {
        [InboxTarget::NextTurn, InboxTarget::NextStep]
            .into_iter()
            .find_map(|target| {
                self.queue(target)
                    .iter()
                    .position(|message| message.id() == id)
                    .map(|index| (target, index))
            })
    }

    pub(crate) fn unqueued_claims(&self, interrupted: bool) -> Vec<InboxMessage> {
        let claims = if interrupted {
            &self.interrupted
        } else {
            &self.pending
        };
        let queued: HashSet<_> = self
            .next_turn
            .iter()
            .chain(&self.next_step)
            .map(InboxMessage::id)
            .collect();
        claims
            .iter()
            .filter(|claim| !queued.contains(claim.id()))
            .cloned()
            .collect()
    }

    pub(crate) fn preview(
        &self,
        splice: &Splice,
    ) -> Result<(Vec<InboxMessage>, Vec<InboxMessage>), String> {
        let original = self.queue(splice.target);
        let count = |n| format_count(n).and_then(|n| usize::try_from(n).ok());
        let start = count(splice.start)
            .filter(|&start| start <= original.len())
            .ok_or("invalid inbox start")?;
        let removed_count = count(splice.removed_count.unwrap_or(0.0))
            .filter(|&count| count <= original.len() - start)
            .ok_or("invalid inbox removal count")?;
        let mut next = original.to_vec();
        let removed = next
            .splice(
                start..start + removed_count,
                splice.inserted.iter().cloned(),
            )
            .collect();
        let other = match splice.target {
            InboxTarget::NextTurn => &self.next_step,
            InboxTarget::NextStep => &self.next_turn,
        };
        let mut ids = HashSet::new();
        if next
            .iter()
            .chain(other)
            .any(|message| !ids.insert(message.id()))
        {
            return Err("message is already pending".into());
        }
        Ok((next, removed))
    }

    pub(crate) fn apply(&mut self, name: &str, event: &Fields, seq: usize) -> Result<(), String> {
        fn payload<T: serde::de::DeserializeOwned>(event: &Fields) -> Result<T, String> {
            let raw = event.get("data").ok_or("missing inbox event data")?;
            serde_json::from_str(raw.get()).map_err(|error| error.to_string())
        }
        match name {
            "agent/inbox/spliced" => {
                let splice: Splice = payload(event)?;
                let (queue, removed) = self.preview(&splice).map_err(|error| {
                    format!("invalid persisted inbox splice at session seq {seq}: {error}")
                })?;
                match splice.target {
                    InboxTarget::NextTurn => self.next_turn = queue,
                    InboxTarget::NextStep => self.next_step = queue,
                }
                if splice.outcome.as_deref() == Some("canceled") && !removed.is_empty() {
                    let mut discarded: HashSet<_> = removed.iter().map(InboxMessage::id).collect();
                    for message in &splice.inserted {
                        discarded.remove(message.id());
                    }
                    self.pending.retain(|m| !discarded.contains(m.id()));
                    self.interrupted.retain(|m| !discarded.contains(m.id()));
                } else {
                    self.pending.extend(removed);
                }
            }
            "step/start" => self.pending.clear(),
            "turn/end" if !self.pending.is_empty() || !self.interrupted.is_empty() => {
                #[derive(Deserialize)]
                struct Reason {
                    kind: String,
                }
                #[derive(Deserialize)]
                struct TurnEnd {
                    reason: Reason,
                }
                let end: TurnEnd = payload(event)?;
                self.interrupted = if end.reason.kind == "interrupted" {
                    std::mem::take(&mut self.pending)
                } else {
                    self.pending.clear();
                    Vec::new()
                };
            }
            "session/end-seed" => {
                #[derive(Deserialize)]
                struct EndSeed {
                    inherited: Option<bool>,
                }
                if payload::<EndSeed>(event).ok().and_then(|end| end.inherited) == Some(true) {
                    self.pending.clear();
                    self.interrupted.clear();
                }
            }
            _ => {}
        }
        Ok(())
    }
}

pub(crate) fn normalized_splice(
    target: InboxTarget,
    queue_len: usize,
    start: f64,
    delete_count: f64,
    inserted: Vec<InboxMessage>,
    discard_removed: bool,
) -> Option<Splice> {
    let offset = start.trunc();
    let start = if offset < 0.0 {
        queue_len as f64 + offset
    } else {
        offset
    };
    let start = start.max(0.0).min(queue_len as f64);
    let count = delete_count.trunc().max(0.0).min(queue_len as f64 - start);
    (count > 0.0 || !inserted.is_empty()).then_some(Splice {
        target,
        start,
        removed_count: (count > 0.0).then_some(count),
        inserted,
        outcome: (discard_removed && count > 0.0).then(|| "canceled".into()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(not(windows), ignore = "Session inbox parity is verified on Windows")]
    fn restores_interrupted_claims_and_clears_inherited_claims() {
        let mut inbox = Inbox::default();
        let event = |data: serde_json::Value| {
            serde_json::from_str::<Fields>(&serde_json::json!({ "data":data }).to_string()).unwrap()
        };
        inbox
            .apply(
                "agent/inbox/spliced",
                &event(serde_json::json!({
                    "target":"next-turn", "start":0, "inserted":[{"id":"message-a"}],
                })),
                0,
            )
            .unwrap();
        assert!(inbox
            .apply(
                "agent/inbox/spliced",
                &event(serde_json::json!({
                    "target":"next-step", "start":0, "inserted":[{"id":"message-a"}],
                })),
                1
            )
            .is_err());
        inbox
            .apply(
                "agent/inbox/spliced",
                &event(serde_json::json!({
                    "target":"next-turn", "start":0, "removedCount":1, "inserted":[],
                })),
                1,
            )
            .unwrap();
        assert!(!inbox.has_pending());
        assert_eq!(
            inbox.unqueued_claims(false)[0].id(),
            &WireText::from("message-a")
        );
        inbox
            .apply(
                "turn/end",
                &event(serde_json::json!({ "reason":{"kind":"interrupted"} })),
                2,
            )
            .unwrap();
        assert!(inbox.unqueued_claims(false).is_empty());
        assert_eq!(inbox.unqueued_claims(true).len(), 1);
        inbox
            .apply(
                "session/end-seed",
                &event(serde_json::json!({"inherited":true})),
                3,
            )
            .unwrap();
        assert!(inbox.unqueued_claims(true).is_empty());
    }
}
