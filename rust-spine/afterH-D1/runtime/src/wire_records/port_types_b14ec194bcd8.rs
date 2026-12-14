#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_TurnOutlineEntry {
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: WireNumber,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "response", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_response: WireText,
});
crate::named_wire_record!(T_TurnOutlineState {
    #[serde(rename = "turns", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turns: Vec<T_TurnOutlineEntry>,
    #[serde(rename = "draft", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_draft: WireText,
});
