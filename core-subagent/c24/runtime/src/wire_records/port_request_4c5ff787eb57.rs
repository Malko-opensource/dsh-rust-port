#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SynthesisCall {
    #[serde(rename = "endpoint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endpoint: WireText,
    #[serde(rename = "headers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headers: crate::wire::WireMap<WireText>,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "voice", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voice: WireText,
});
