//! packages/interaction/action-cards/src/projection.ts: cards from
//! `action-card` blocks in answers, decisions from `action-cards/decision`
//! events and earlier `plugin:action-cards/decision` records.
use super::fence::action_card_fences;
use crate::plugin_host::registries::projections::ProjectionDefinition;
use serde_json::{json, Map, Value};

/// `ActionCardState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActionCardState {
    pub inherited_event_count: u64,
    pub offers: bool,
    /// `{ proposals, decisions }`, the Client wire view.
    pub proposals: Map<String, Value>,
    pub decisions: Map<String, Value>,
    /// `admittedTurn`: `None` before any card (`null`), then the turn of the
    /// latest admitted card, which may itself be absent (`undefined`).
    pub admitted_turn: Option<Option<i64>>,
    /// Decisions not yet reported to the model, by card id, with their seq.
    pub pending_status: Map<String, Value>,
}

impl ActionCardState {
    pub fn view(&self) -> Value {
        json!({"proposals": self.proposals, "decisions": self.decisions})
    }
}

fn nonempty(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str).filter(|s| !s.is_empty())
}

fn trimmed_nonempty(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).map(|s| super::super::plugin_manager::install_spec::js_trim(s).to_owned()).filter(|s| !s.is_empty())
}

/// `decisionSchema.safeParse(data)`: strict, with the original's key order.
pub fn parse_decision(data: &Value) -> Option<Value> {
    let object = data.as_object()?;
    if object.keys().any(|key| !matches!(key.as_str(), "cardId" | "action" | "phase" | "data")) {
        return None;
    }
    let mut out = Map::new();
    out.insert("cardId".into(), json!(nonempty(object.get("cardId"))?));
    out.insert("action".into(), json!(nonempty(object.get("action"))?));
    out.insert("phase".into(), json!(nonempty(object.get("phase"))?));
    match object.get("data") {
        None => {}
        Some(Value::Object(fields)) => {
            out.insert("data".into(), Value::Object(fields.clone()));
        }
        Some(_) => return None,
    }
    Some(Value::Object(out))
}

/// The first valid card block of an answer's text blocks (`cardFieldsOf`).
fn card_fields_of(message: &Value) -> Option<(String, String, String, Value)> {
    for block in message.get("content").and_then(Value::as_array).into_iter().flatten() {
        if block["type"] != "text" {
            continue;
        }
        for fence in action_card_fences(block["text"].as_str().unwrap_or_default()) {
            let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(&fence) else { continue };
            let (Some(action), Some(title), Some(brief), Some(details @ Value::Object(_))) = (
                nonempty(fields.get("action")),
                trimmed_nonempty(fields.get("title")),
                trimmed_nonempty(fields.get("brief")),
                fields.get("details"),
            ) else {
                continue;
            };
            return Some((action.to_owned(), title, brief, details.clone()));
        }
    }
    None
}

fn decided(state: &mut ActionCardState, data: &Value, seq: u64) {
    let Some(decision) = parse_decision(data) else { return };
    let card = decision["cardId"].as_str().unwrap_or_default().to_owned();
    state.decisions.insert(card.clone(), decision);
    state.pending_status.insert(card, json!(seq));
}

/// `actionCardProjection` (key `actionCards`, stateVersion 4).
pub struct ActionCardProjection;

impl ProjectionDefinition for ActionCardProjection {
    type State = ActionCardState;
    fn key(&self) -> &'static str {
        "actionCards"
    }
    fn state_version(&self) -> u32 {
        4
    }
    fn init(&self, header: &Value, inherited_event_count: u64) -> ActionCardState {
        ActionCardState { inherited_event_count, offers: header["origin"] != "subagent", ..Default::default() }
    }
    fn apply(&self, state: &mut ActionCardState, event: &Value) {
        let seq = event["seq"].as_u64().unwrap_or(0);
        if seq < state.inherited_event_count {
            return;
        }
        let data = &event["data"];
        match event["type"].as_str().unwrap_or_default() {
            "user/message" => {
                if data["source"]["kind"] != "action-cards" {
                    return;
                }
                let through = data["source"]["through"].as_f64().unwrap_or(f64::INFINITY);
                state.pending_status.retain(|_, seq| seq.as_f64().is_some_and(|seq| seq > through));
            }
            "assistant/message" => {
                let turn = data["turn"].as_i64();
                if !state.offers || data["interrupted"] == true || state.admitted_turn == Some(turn) {
                    return;
                }
                let Some((action, title, brief, details)) = card_fields_of(&data["message"]) else { return };
                let card = data["message"]["id"].as_str().unwrap_or_default().to_owned();
                state.proposals.insert(
                    card.clone(),
                    json!({"cardId": card, "turn": data["turn"], "action": action, "title": title, "brief": brief, "details": details}),
                );
                state.admitted_turn = Some(turn);
            }
            "action-cards/decision" => decided(state, data, seq),
            "plugin:action-cards/decision" if event["ignorable"] == true => decided(state, data, seq),
            _ => {}
        }
    }
}
