#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_IngestedInspectorRecord {
    #[serde(rename = "monotonicMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_monotonicMs: WireNumber,
    #[serde(rename = "topic", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_topic: WireText,
    #[serde(rename = "payload", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_payload: crate::wire_records::port_json_09a4a81a199a::T_InspectorJsonValue,
    #[serde(rename = "sequence", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sequence: WireNumber,
});
crate::named_wire_record!(T_InspectorSourceView {
    #[serde(rename = "sourceId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceId: WireText,
    #[serde(rename = "generation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_generation: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: crate::wire_records::port_observation_a03fa3b7de88::T_InspectorSourceKind,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "capabilities", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_capabilities: Vec<WireText>,
    #[serde(rename = "expectedSequence", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expectedSequence: WireNumber,
    #[serde(rename = "dropped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dropped: WireNumber,
    #[serde(rename = "topics", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_topics: crate::wire::WireMap<WireNumber>,
});
