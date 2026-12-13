//! projection.spec.ts cases over the fold.
use super::projection::{parse_decision, ActionCardProjection};
use crate::plugin_host::registries::projections::ProjectionDefinition;
use serde_json::{json, Value};

fn answer(seq: u64, turn: i64, id: &str, text: &str) -> Value {
    json!({"seq": seq, "type": "assistant/message", "data": {"turn": turn, "message": {"id": id, "role": "assistant", "content": [{"type": "text", "text": text}]}}})
}

fn card(action: &str, title: &str) -> String {
    format!("```action-card\n{}\n```", json!({"action": action, "title": title, "brief": " Do it ", "details": {"name": "x"}}))
}

#[test]
fn admits_the_first_valid_card_of_a_turn_and_trims_its_text() {
    let unit = ActionCardProjection;
    let mut state = unit.init(&json!({"origin": "user"}), 0);
    unit.apply(&mut state, &answer(0, 1, "m1", &format!("text\n{}\n{}", card("a", "  First "), card("b", "Second"))));
    unit.apply(&mut state, &answer(1, 1, "m2", &card("c", "Same turn")));
    unit.apply(&mut state, &answer(2, 2, "m3", "```action-card\n{\"action\":\"x\",\"title\":\" \",\"brief\":\"b\",\"details\":{}}\n```"));
    assert_eq!(
        state.view(),
        json!({"proposals": {"m1": {"cardId": "m1", "turn": 1, "action": "a", "title": "First", "brief": "Do it", "details": {"name": "x"}}}, "decisions": {}})
    );
}

#[test]
fn subagents_interrupted_answers_and_inherited_events_offer_no_card() {
    let unit = ActionCardProjection;
    let mut sub = unit.init(&json!({"origin": "subagent"}), 0);
    unit.apply(&mut sub, &answer(0, 1, "m1", &card("a", "T")));
    assert_eq!(sub.view()["proposals"], json!({}));
    let mut forked = unit.init(&json!({}), 2);
    unit.apply(&mut forked, &answer(1, 1, "m1", &card("a", "T")));
    assert_eq!(forked.view()["proposals"], json!({}));
    let mut interrupted = unit.init(&json!({}), 0);
    let mut event = answer(0, 1, "m1", &card("a", "T"));
    event["data"]["interrupted"] = json!(true);
    unit.apply(&mut interrupted, &event);
    assert_eq!(interrupted.view()["proposals"], json!({}));
}

#[test]
fn folds_decisions_and_acknowledges_them_through_a_status_notice() {
    let unit = ActionCardProjection;
    let mut state = unit.init(&json!({}), 0);
    unit.apply(&mut state, &json!({"seq": 3, "type": "action-cards/decision", "data": {"cardId": "m1", "action": "a", "phase": "enabled"}}));
    unit.apply(&mut state, &json!({"seq": 4, "type": "plugin:action-cards/decision", "ignorable": true, "data": {"cardId": "m2", "action": "a", "phase": "failed", "data": {"errorCode": "x"}}}));
    unit.apply(&mut state, &json!({"seq": 5, "type": "action-cards/decision", "data": {"cardId": "m3", "action": "a", "phase": "x", "extra": 1}}));
    assert_eq!(state.decisions.len(), 2);
    assert_eq!(state.pending_status, serde_json::from_value::<serde_json::Map<String, Value>>(json!({"m1": 3, "m2": 4})).unwrap());
    unit.apply(&mut state, &json!({"seq": 6, "type": "user/message", "data": {"source": {"kind": "action-cards", "through": 3}}}));
    assert_eq!(state.pending_status, serde_json::from_value::<serde_json::Map<String, Value>>(json!({"m2": 4})).unwrap());
    assert_eq!(parse_decision(&json!({"cardId": "", "action": "a", "phase": "p"})), None);
    assert_eq!(parse_decision(&json!({"cardId": "c", "action": "a", "phase": "p", "data": []})), None);
}
