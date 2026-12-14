#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_34_N_26_T_SharedTextureHostRequest_V0_f_op, V0 => "capabilities");
crate::named_wire_record!(N_26_T_SharedTextureHostRequest_V0 {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_34_N_26_T_SharedTextureHostRequest_V0_f_op,
});
crate::wire_choices!(N_34_N_26_T_SharedTextureHostRequest_V1_f_op, V0 => "adapter-luid");
crate::named_wire_record!(N_26_T_SharedTextureHostRequest_V1 {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_34_N_26_T_SharedTextureHostRequest_V1_f_op,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
});
crate::tagged_wire_union!(T_SharedTextureHostRequest, "op",
    V0(N_26_T_SharedTextureHostRequest_V0) => ["capabilities"],
    V1(N_26_T_SharedTextureHostRequest_V1) => ["adapter-luid"],
);
impl T_SharedTextureHostRequest {
    pub fn from_capabilities() -> Self { Self::V0(N_26_T_SharedTextureHostRequest_V0 { f_op: N_34_N_26_T_SharedTextureHostRequest_V0_f_op::V0 }) }
}
crate::named_wire_record!(N_31_T_SharedTextureMainCapabilities_f_hop {
    #[serde(rename = "addon", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_addon: WireText,
});
crate::named_wire_record!(N_31_T_SharedTextureMainCapabilities_f_ingress {
    #[serde(rename = "endpoint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endpoint: WireText,
});
crate::named_wire_record!(T_SharedTextureMainCapabilities {
    #[serde(rename = "supported", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_supported: bool,
    #[serde(rename = "reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reason: MaybeMissing<WireText>,
    #[serde(rename = "pid", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pid: WireNumber,
    #[serde(rename = "hop", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_hop: MaybeMissing<N_31_T_SharedTextureMainCapabilities_f_hop>,
    #[serde(rename = "ingress", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ingress: MaybeMissing<N_31_T_SharedTextureMainCapabilities_f_ingress>,
});
crate::wire_choices!(N_26_T_SharedTextureHostMessage_f_type, V0 => "shared-texture");
crate::named_wire_record!(T_SharedTextureHostMessage {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_26_T_SharedTextureHostMessage_f_type,
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireNumber,
    #[serde(rename = "request", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_request: T_SharedTextureHostRequest,
});
