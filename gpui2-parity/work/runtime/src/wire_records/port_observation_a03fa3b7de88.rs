#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_InspectorSourceKind, V0 => "host", V1 => "client");
crate::tagged_wire_union!(T_InspectorSourceCapability, "type",
    V0(crate::wire_records::port_frames_564a31419d79::T_ClientRuntimeCapability) => ["client-runtime"],
    V1(crate::wire_records::port_console_frames_666382710a96::T_ClientConsoleCapability) => ["client-console"],
    V2(crate::wire_records::port_frames_9f895eeb7b91::T_ClientSourcesCapability) => ["client-sources"],
);
crate::named_wire_record!(T_InspectorRecordInput {
    #[serde(rename = "monotonicMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_monotonicMs: WireNumber,
    #[serde(rename = "topic", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_topic: WireText,
    #[serde(rename = "payload", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_payload: crate::wire_records::port_json_09a4a81a199a::T_InspectorJsonValue,
});
