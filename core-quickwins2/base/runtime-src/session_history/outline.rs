//! Replay the original whole-log projection into its source-generated wire types.
use super::Fields;
use crate::brands::port_types_22a48cfd3f08::T_SessionSeq;
use crate::js_text::{prefix_from_json, space};
use crate::wire::{WireNumber, WireText};
use crate::wire_records::port_types_b14ec194bcd8::{T_TurnOutlineEntry, T_TurnOutlineState};
use serde::Deserialize;
use serde_json::value::RawValue;

pub(super) struct Outline(pub T_TurnOutlineState);

impl Default for Outline {
    fn default() -> Self {
        Self(T_TurnOutlineState {
            f_turns: Vec::new(),
            f_draft: WireText(Vec::new()),
        })
    }
}

#[derive(Deserialize)]
struct Block<'a> {
    #[serde(rename = "type")]
    kind: String,
    #[serde(borrow)]
    text: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct Content<'a> {
    #[serde(borrow)]
    content: Vec<Block<'a>>,
}

#[derive(Deserialize)]
struct User<'a> {
    source: Source,
    #[serde(borrow)]
    content: Vec<Block<'a>>,
}
#[derive(Deserialize)]
struct Source {
    kind: String,
}

#[derive(Deserialize)]
struct Assistant<'a> {
    #[serde(borrow)]
    message: Content<'a>,
}

fn preview(blocks: &[Block<'_>], limit: usize) -> Option<Vec<u16>> {
    let mut text = Vec::new();
    let mut unread = false;
    for block in blocks.iter().filter(|block| block.kind == "text") {
        if text.len() >= 2 * limit {
            unread = true;
            break;
        }
        let (chunk, clipped) = prefix_from_json(block.text?, 2 * limit).ok()?;
        if !text.is_empty() {
            text.push(32);
        }
        text.extend(chunk);
        if clipped {
            unread = true;
            break;
        }
    }
    let mut normalized = Vec::new();
    let mut gap = false;
    for unit in text {
        if space(&unit) {
            gap = !normalized.is_empty();
        } else {
            if gap {
                normalized.push(32);
                gap = false;
            }
            normalized.push(unit);
        }
    }
    if normalized.len() >= limit {
        normalized.truncate(limit - 1);
        if normalized.last() == Some(&32) {
            normalized.pop();
        }
        unread = true;
    }
    if unread {
        normalized.push(0x2026);
    }
    Some(normalized)
}

impl Outline {
    pub(super) fn apply(&mut self, name: &str, row: &Fields, seq: usize) {
        let Some(data) = row.get("data") else { return };
        let state = &mut self.0;
        match name {
            "turn/start" => {
                #[derive(Deserialize)]
                struct Start {
                    turn: WireNumber,
                }
                let Ok(Start { turn }) = serde_json::from_str(data.get()) else {
                    return;
                };
                if (turn.get() != 0.0 && crate::session_files::format_count(turn.get()).is_none())
                    || state
                        .f_turns
                        .last()
                        .is_some_and(|last| last.f_turn.get() >= turn.get())
                {
                    return;
                }
                state.f_turns.push(T_TurnOutlineEntry {
                    f_turn: turn,
                    f_seq: T_SessionSeq::new(seq as f64),
                    f_prompt: WireText(Vec::new()),
                    f_response: WireText(Vec::new()),
                });
                state.f_draft.0.clear();
            }
            "user/message" => {
                let Some(last) = state
                    .f_turns
                    .last_mut()
                    .filter(|entry| entry.f_prompt.0.is_empty())
                else {
                    return;
                };
                let Ok(user) = serde_json::from_str::<User>(data.get()) else {
                    return;
                };
                if user.source.kind == "user" {
                    if let Some(value) = preview(&user.content, 50) {
                        last.f_prompt = WireText(value);
                    }
                }
            }
            "assistant/message" => {
                let Ok(assistant) = serde_json::from_str::<Assistant>(data.get()) else {
                    return;
                };
                if let Some(value) =
                    preview(&assistant.message.content, 120).filter(|v| !v.is_empty())
                {
                    state.f_draft = WireText(value);
                }
            }
            "turn/end" if !state.f_draft.0.is_empty() => {
                let response = std::mem::take(&mut state.f_draft.0);
                if let Some(last) = state.f_turns.last_mut() {
                    last.f_response = WireText(response);
                }
            }
            _ => {}
        }
    }
}
