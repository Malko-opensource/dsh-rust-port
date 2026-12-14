#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CdpExecutionContextSelector {
    #[serde(rename = "contextId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_contextId: MaybeMissing<WireNumber>,
    #[serde(rename = "executionContextId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executionContextId: MaybeMissing<WireNumber>,
    #[serde(rename = "uniqueContextId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_uniqueContextId: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ParsedEvaluate {
    #[serde(rename = "contextId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_contextId: MaybeMissing<WireNumber>,
    #[serde(rename = "executionContextId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executionContextId: MaybeMissing<WireNumber>,
    #[serde(rename = "uniqueContextId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_uniqueContextId: MaybeMissing<WireText>,
    #[serde(rename = "request", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_request: crate::wire_records::port_operations_e171ed3884d6::T_RuntimeEvaluateRequest,
});
crate::wire_choices!(N_25_N_17_T_CdpCallArgument_V0_f_kind, V0 => "value");
crate::named_wire_record!(N_17_T_CdpCallArgument_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_CdpCallArgument_V0_f_kind,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: crate::wire_records::port_json_09a4a81a199a::T_InspectorJsonValue,
});
crate::wire_choices!(N_25_N_17_T_CdpCallArgument_V1_f_kind, V0 => "unserializable");
crate::named_wire_record!(N_17_T_CdpCallArgument_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_CdpCallArgument_V1_f_kind,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: WireText,
});
crate::wire_choices!(N_25_N_17_T_CdpCallArgument_V2_f_kind, V0 => "object");
crate::named_wire_record!(N_17_T_CdpCallArgument_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_CdpCallArgument_V2_f_kind,
    #[serde(rename = "objectId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_objectId: WireText,
});
crate::wire_choices!(N_25_N_17_T_CdpCallArgument_V3_f_kind, V0 => "undefined");
crate::named_wire_record!(N_17_T_CdpCallArgument_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_CdpCallArgument_V3_f_kind,
});
crate::tagged_wire_union!(T_CdpCallArgument, "kind",
    V0(N_17_T_CdpCallArgument_V0) => ["value"],
    V1(N_17_T_CdpCallArgument_V1) => ["unserializable"],
    V2(N_17_T_CdpCallArgument_V2) => ["object"],
    V3(N_17_T_CdpCallArgument_V3) => ["undefined"],
);
impl T_CdpCallArgument {
    pub fn from_value(f_value: crate::wire_records::port_json_09a4a81a199a::T_InspectorJsonValue) -> Self { Self::V0(N_17_T_CdpCallArgument_V0 { f_kind: N_25_N_17_T_CdpCallArgument_V0_f_kind::V0, f_value }) }
    pub fn from_unserializable(f_value: WireText) -> Self { Self::V1(N_17_T_CdpCallArgument_V1 { f_kind: N_25_N_17_T_CdpCallArgument_V1_f_kind::V0, f_value }) }
    pub fn from_object(f_objectId: WireText) -> Self { Self::V2(N_17_T_CdpCallArgument_V2 { f_kind: N_25_N_17_T_CdpCallArgument_V2_f_kind::V0, f_objectId }) }
    pub fn from_undefined() -> Self { Self::V3(N_17_T_CdpCallArgument_V3 { f_kind: N_25_N_17_T_CdpCallArgument_V3_f_kind::V0 }) }
}
