//! Prompt receipts and manual continuation fold over the durable Session log.
use super::{get, Fields};
use crate::{
    string_lookups::port_continuation_dd0488ab6eeb::T_CONTINUABLE_FAILURES, wire::WireText,
};
use serde::Deserialize;
use serde_json::value::RawValue;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(super) struct PromptHistory {
    messages: HashSet<WireText>,
    requests: HashMap<WireText, bool>,
    continuation: Continuation,
}

#[derive(Default)]
struct Continuation {
    admitted: bool,
    failed_attempt: bool,
    eligible: bool,
}

#[derive(Deserialize)]
struct Source {
    kind: String,
    #[serde(rename = "rpcId")]
    rpc_id: Option<WireText>,
}

#[derive(Deserialize)]
struct Receipt {
    id: WireText,
    source: Source,
}

impl PromptHistory {
    pub(super) fn accepted(&self, id: &WireText) -> bool {
        self.requests.contains_key(id)
    }

    pub(super) fn was_observed(&self, id: &WireText) -> bool {
        self.requests.get(id) == Some(&true)
    }

    pub(super) fn can_continue(&self) -> bool {
        self.continuation.eligible
    }

    pub(super) fn apply(&mut self, name: &str, row: &Fields, inherited: bool) {
        if inherited {
            // Keep the inherited message identities even if the child later reinserts them.
            self.requests.clear();
        }
        match name {
            "agent/inbox/spliced" => {
                for message in get::<Fields>(row, "data")
                    .and_then(|data| get::<Vec<Receipt>>(&data, "inserted"))
                    .unwrap_or_default()
                {
                    self.record(message, false);
                }
            }
            "user/message" => {
                if let Some(message) = get::<Receipt>(row, "data") {
                    self.record(message, true);
                }
            }
            _ => {}
        }
        self.continuation.apply(name, row);
    }

    fn record(&mut self, message: Receipt, observed: bool) {
        let first = self.messages.insert(message.id);
        if let Some(id) = message.source.rpc_id {
            if first && matches!(message.source.kind.as_str(), "user" | "retry") {
                self.requests.insert(id, observed);
            } else if observed && message.source.kind == "user" {
                if let Some(value) = self.requests.get_mut(&id) {
                    *value = true;
                }
            }
        }
    }
}

impl Continuation {
    fn apply(&mut self, name: &str, row: &Fields) {
        match name {
            "turn/start" => *self = Self::default(),
            "step/start" | "assistant/message" => self.failed_attempt = false,
            "assistant/attempt" => self.failed_attempt = true,
            "user/message"
                if !self.admitted
                    && get::<String>(row, "surfaceOp").as_deref() == Some("append") =>
            {
                #[derive(Deserialize)]
                struct Message<'a> {
                    source: Source,
                    #[serde(borrow)]
                    content: Vec<&'a RawValue>,
                }

                let message = row
                    .get("data")
                    .and_then(|data| serde_json::from_str::<Message>(data.get()).ok());
                self.admitted = message.is_some_and(|message| match message.source.kind.as_str() {
                    "user" => !message.content.is_empty(),
                    "retry" => message.content.is_empty(),
                    _ => false,
                });
            }
            "turn/end" => {
                #[derive(Deserialize)]
                struct ErrorCode {
                    code: WireText,
                }
                #[derive(Deserialize)]
                #[serde(tag = "kind")]
                enum Reason {
                    #[serde(rename = "error")]
                    Error { error: ErrorCode },
                    #[serde(other)]
                    Other,
                }
                let reason =
                    get::<Fields>(row, "data").and_then(|data| get::<Reason>(&data, "reason"));
                let eligible = self.admitted
                    && self.failed_attempt
                    && matches!(reason, Some(Reason::Error { error }) if T_CONTINUABLE_FAILURES.contains(Some(&error.code.0)));
                *self = Self {
                    eligible,
                    ..Self::default()
                };
            }
            _ => {}
        }
    }
}
