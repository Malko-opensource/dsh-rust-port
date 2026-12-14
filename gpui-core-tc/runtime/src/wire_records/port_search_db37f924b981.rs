#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WebSearchMeta {
    #[serde(rename = "sources", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sources: Vec<crate::wire_records::port_presentation_7a79d814faa9::T_WebSource>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "answer", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_answer: MaybeMissing<WireText>,
});
