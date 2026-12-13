#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionStatsProjection {
    #[serde(rename = "turns", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turns: WireNumber,
    #[serde(rename = "steps", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_steps: WireNumber,
    #[serde(rename = "llmMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_llmMs: WireNumber,
    #[serde(rename = "toolMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolMs: WireNumber,
    #[serde(rename = "ttftMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ttftMs: WireNumber,
    #[serde(rename = "ttftSteps", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ttftSteps: WireNumber,
    #[serde(rename = "decodeMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_decodeMs: WireNumber,
    #[serde(rename = "decodeTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_decodeTokens: WireNumber,
});
