#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SanitizedChunk {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: bool,
    #[serde(rename = "promptTail", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_promptTail: MaybeMissing<WireText>,
});
