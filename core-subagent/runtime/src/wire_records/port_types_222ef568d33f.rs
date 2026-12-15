#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionLogUploadRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "purpose", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_purpose: MaybeMissing<WireText>,
});
crate::wire_choices!(N_30_T_DeepSeekSessionLogWireHeader_f_origin, V0 => "subagent", V1 => "side");
crate::named_wire_record!(T_DeepSeekSessionLogWireHeader {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireNumber,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "parentSession", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_parentSession: MaybeMissing<WireText>,
    #[serde(rename = "seedLength", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_seedLength: MaybeMissing<WireNumber>,
    #[serde(rename = "origin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_origin: MaybeMissing<N_30_T_DeepSeekSessionLogWireHeader_f_origin>,
    #[serde(rename = "delegationDepth", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_delegationDepth: MaybeMissing<WireNumber>,
    #[serde(rename = "agentPreset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentPreset: MaybeMissing<WireText>,
});
crate::wire_choices!(N_33_T_DeepSeekSessionLogWireSurfaceOp_Text, V0 => "append");
crate::wire_choices!(N_45_N_33_T_DeepSeekSessionLogWireSurfaceOp_Object_f_op, V0 => "replace");
crate::named_wire_record!(N_33_T_DeepSeekSessionLogWireSurfaceOp_Object {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_45_N_33_T_DeepSeekSessionLogWireSurfaceOp_Object_f_op,
    #[serde(rename = "startSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startSeq: WireNumber,
    #[serde(rename = "endSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endSeq: WireNumber,
});
crate::wire_shape_union!(T_DeepSeekSessionLogWireSurfaceOp, Text(N_33_T_DeepSeekSessionLogWireSurfaceOp_Text), Object(N_33_T_DeepSeekSessionLogWireSurfaceOp_Object));
